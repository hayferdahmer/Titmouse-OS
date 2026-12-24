//! Early CPU table activation for the bootstrap processor.
//!
//! Static storage is kernel-owned. GDT/TSS are installed before the complete
//! IDT; IF remains disabled throughout this initialization.

use core::arch::asm;
use core::mem::{MaybeUninit, size_of};
use core::ptr;

use crate::serial;

use kernel::gdt::{
    DescriptorTablePointer, GDT_ENTRY_COUNT, GDT_LIMIT, KERNEL_CODE_SELECTOR, KERNEL_DATA_SELECTOR,
    TSS_SELECTOR, TaskStateSegment, initial_gdt, tss_descriptor,
};

#[path = "idt_init.rs"]
mod idt_init;

#[cfg(target_os = "none")]
core::arch::global_asm!(include_str!("trap_entry.S"));

const IST_STACK_SIZE: usize = 16 * 1024;

#[repr(C, align(16))]
struct IstStack([u8; IST_STACK_SIZE]);

static mut DOUBLE_FAULT_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);
static mut NMI_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);
static mut MACHINE_CHECK_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);
static mut TSS: TaskStateSegment = TaskStateSegment::new();
static mut GDT: [u64; GDT_ENTRY_COUNT] = initial_gdt();

#[cfg(target_os = "none")]
core::arch::global_asm!(
    ".global titmouse_load_gdt_and_tss",
    ".type titmouse_load_gdt_and_tss, @function",
    "titmouse_load_gdt_and_tss:",
    "    lgdt [rdi]",
    "    push 0x08",
    "    lea rax, [rip + 2f]",
    "    push rax",
    "    retfq",
    "2:",
    "    mov ax, 0x10",
    "    mov ds, ax",
    "    mov es, ax",
    "    mov ss, ax",
    "    mov ax, si",
    "    ltr ax",
    "    ret",
    ".size titmouse_load_gdt_and_tss, .-titmouse_load_gdt_and_tss",
);

#[cfg(target_os = "none")]
unsafe extern "C" {
    fn titmouse_load_gdt_and_tss(gdtr: *const DescriptorTablePointer, tss_selector: u16);
}

/// Install the GDT/TSS, then the complete IDT. Called once with IF=0.
pub fn initialize() -> bool {
    // SAFETY: Initialization runs once on the bootstrap CPU before concurrency.
    unsafe {
        let gdt_ptr = ptr::addr_of_mut!(GDT).cast::<u64>();
        let tss_ptr = ptr::addr_of_mut!(TSS);

        let df_base = ptr::addr_of_mut!(DOUBLE_FAULT_STACK.0).cast::<u8>() as u64;
        let nmi_base = ptr::addr_of_mut!(NMI_STACK.0).cast::<u8>() as u64;
        let mc_base = ptr::addr_of_mut!(MACHINE_CHECK_STACK.0).cast::<u8>() as u64;
        let Some(df_top) = df_base.checked_add(IST_STACK_SIZE as u64) else {
            return false;
        };
        let Some(nmi_top) = nmi_base.checked_add(IST_STACK_SIZE as u64) else {
            return false;
        };
        let Some(mc_top) = mc_base.checked_add(IST_STACK_SIZE as u64) else {
            return false;
        };

        if !is_canonical_48(df_base)
            || !is_canonical_48(df_top)
            || !is_canonical_48(nmi_base)
            || !is_canonical_48(nmi_top)
            || !is_canonical_48(mc_base)
            || !is_canonical_48(mc_top)
            || df_top & 0xf != 0
            || nmi_top & 0xf != 0
            || mc_top & 0xf != 0
            || ranges_overlap(df_base, df_top, nmi_base, nmi_top)
            || ranges_overlap(df_base, df_top, mc_base, mc_top)
            || ranges_overlap(nmi_base, nmi_top, mc_base, mc_top)
        {
            return false;
        }

        let mut tss = TaskStateSegment::new();
        // TSS uses packed(4); IST1 begins at byte offset 36 and is not
        // naturally 8-byte aligned. Never create aligned references to it.
        let ist = ptr::addr_of_mut!(tss).cast::<u8>().add(36).cast::<u64>();
        ist.write_unaligned(df_top);
        ist.add(1).write_unaligned(nmi_top);
        ist.add(2).write_unaligned(mc_top);
        let iomap_base = ptr::addr_of!(tss.iomap_base).read_unaligned();
        if iomap_base as usize != size_of::<TaskStateSegment>() {
            return false;
        }
        ptr::write(tss_ptr, tss);

        let tss_base = tss_ptr as u64;
        if !is_canonical_48(tss_base) {
            return false;
        }
        let [tss_low, tss_high] =
            tss_descriptor(tss_base, size_of::<TaskStateSegment>() as u32 - 1);
        let mut entries = initial_gdt();
        entries[5] = tss_low;
        entries[6] = tss_high;
        ptr::copy_nonoverlapping(entries.as_ptr(), gdt_ptr, GDT_ENTRY_COUNT);

        let gdtr = DescriptorTablePointer {
            limit: GDT_LIMIT,
            base: gdt_ptr as u64,
        };
        if !is_canonical_48(gdtr.base) {
            return false;
        }

        #[cfg(target_os = "none")]
        titmouse_load_gdt_and_tss(&gdtr, TSS_SELECTOR);

        #[cfg(not(target_os = "none"))]
        return false;

        let mut observed = MaybeUninit::<DescriptorTablePointer>::uninit();
        asm!(
            "sgdt [{pointer}]",
            pointer = in(reg) observed.as_mut_ptr(),
            options(nostack, preserves_flags)
        );
        let observed = observed.assume_init();
        let observed_limit = ptr::addr_of!(observed.limit).read_unaligned();
        let observed_base = ptr::addr_of!(observed.base).read_unaligned();

        let tr_selector: u16;
        asm!(
            "str {selector:x}",
            selector = out(reg) tr_selector,
            options(nomem, nostack, preserves_flags)
        );
        let loaded_tss_type = (ptr::read_volatile(gdt_ptr.add(5)) >> 40) & 0x0f;

        let valid = observed_base == gdt_ptr as u64
            && observed_limit == GDT_LIMIT
            && tr_selector == TSS_SELECTOR
            && loaded_tss_type == 0x0b
            && KERNEL_CODE_SELECTOR == 0x08
            && KERNEL_DATA_SELECTOR == 0x10;
        if !valid {
            return false;
        }

        serial::write_str("TITMOUSE_GDT_OK base=");
        serial::write_u64(observed_base);
        serial::write_str(" limit=");
        serial::write_u64(observed_limit as u64);
        serial::write_str("\n");
        serial::write_str("TITMOUSE_TSS_OK selector=");
        serial::write_u64(tr_selector as u64);
        serial::write_str(" ist1=");
        serial::write_u64(df_top);
        serial::write_str(" ist2=");
        serial::write_u64(nmi_top);
        serial::write_str(" ist3=");
        serial::write_u64(mc_top);
        serial::write_str("\n");

        if !idt_init::initialize() {
            return false;
        }
        serial::write_str("TITMOUSE_IDT_OK\n");
        #[cfg(feature = "fault-test-df")]
        serial::write_str("TITMOUSE_DF_TEST_NP_GATE_NOT_PRESENT\n");
        true
    }
}

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
pub extern "C" fn titmouse_trap_dispatch(frame: *const kernel::traps::TrapFrame, cr2: u64) {
    if frame.is_null() {
        serial::write_str("TITMOUSE_EXCEPTION:INVALID_FRAME\n");
        halt_from_trap();
    }

    // SAFETY: The assembly common entry passes the address of its normalized,
    // fully saved TrapFrame on the active kernel/IST stack.
    let frame = unsafe { &*frame };
    match frame.vector {
        3 => {
            serial::write_str("TITMOUSE_EXCEPTION_BP rip=");
            serial::write_u64(frame.rip);
            serial::write_str("\n");
            // INT3 already saved the address after the one-byte instruction.
            // Returning unchanged lets the common epilogue restore state via IRETQ.
        }
        14 => {
            serial::write_str("TITMOUSE_EXCEPTION_PF error=");
            serial::write_u64(frame.error_code);
            serial::write_str(" cr2=");
            serial::write_u64(cr2);
            serial::write_str(" rip=");
            serial::write_u64(frame.rip);
            serial::write_str("\n");

            #[cfg(feature = "fault-test-pf")]
            {
                let expected_cr2 = ptr::addr_of_mut!(crate::PF_TEST_READ_ONLY) as u64;
                let is_supervisor_write_protection_fault = frame.error_code & 0x1f == 0x3;
                if cr2 == expected_cr2 && is_supervisor_write_protection_fault {
                    serial::write_str("TITMOUSE_FAULT_TEST_PF_OK\n");
                } else {
                    serial::write_str("TITMOUSE_FAULT_TEST_PF_MISMATCH\n");
                }
            }

            serial::write_str("TITMOUSE_TRAP_FATAL\n");
            halt_from_trap();
        }
        6 => {
            serial::write_str("TITMOUSE_EXCEPTION_UD rip=");
            serial::write_u64(frame.rip);
            serial::write_str("\nTITMOUSE_TRAP_FATAL\n");
            halt_from_trap();
        }
        8 => {
            serial::write_str("TITMOUSE_EXCEPTION_DF error=");
            serial::write_u64(frame.error_code);
            serial::write_str(" rip=");
            serial::write_u64(frame.rip);
            serial::write_str("\n");
            #[cfg(feature = "fault-test-df")]
            if frame.error_code == 0 {
                serial::write_str("TITMOUSE_FAULT_TEST_DF_OK\n");
            } else {
                serial::write_str("TITMOUSE_FAULT_TEST_DF_MISMATCH\n");
            }
            serial::write_str("TITMOUSE_TRAP_FATAL\n");
            halt_from_trap();
        }
        2 => {
            serial::write_str("TITMOUSE_EXCEPTION_NMI rip=");
            serial::write_u64(frame.rip);
            serial::write_str("\nTITMOUSE_TRAP_FATAL\n");
            halt_from_trap();
        }
        _ => {
            serial::write_str("TITMOUSE_EXCEPTION_UNHANDLED vector=");
            serial::write_u64(frame.vector);
            serial::write_str(" error=");
            serial::write_u64(frame.error_code);
            serial::write_str(" rip=");
            serial::write_u64(frame.rip);
            serial::write_str("\nTITMOUSE_TRAP_FATAL\n");
            halt_from_trap();
        }
    }
}

#[cfg(target_os = "none")]
fn halt_from_trap() -> ! {
    loop {
        // SAFETY: Fatal exception path; never return to the interrupted context.
        unsafe {
            asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

fn is_canonical_48(address: u64) -> bool {
    let sign = (address >> 47) & 1;
    let upper = address >> 48;
    (sign == 0 && upper == 0) || (sign == 1 && upper == 0xffff)
}

fn ranges_overlap(a_start: u64, a_end: u64, b_start: u64, b_end: u64) -> bool {
    a_start < b_end && b_start < a_end
}
