//! Early CPU table activation for the bootstrap processor.
//!
//! The storage is static and kernel-owned. This module does not install an IDT;
//! M1.3b must install a complete IDT before any exception-dependent operation.

use core::arch::asm;
use core::mem::{MaybeUninit, size_of};
use core::ptr;

use kernel::gdt::{
    DescriptorTablePointer, GDT_ENTRY_COUNT, GDT_LIMIT, KERNEL_CODE_SELECTOR,
    KERNEL_DATA_SELECTOR, TSS_SELECTOR, TaskStateSegment, initial_gdt, tss_descriptor,
};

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

unsafe extern "C" {
    fn titmouse_load_gdt_and_tss(gdtr: *const DescriptorTablePointer, tss_selector: u16);
}

/// Install the static GDT and TSS, then verify GDTR/TR and the hardware busy bit.
/// This is called with interrupts disabled and before LIDT is introduced.
pub fn initialize() -> bool {
    // SAFETY: These are unique, static kernel-owned objects. Initialization
    // runs once on the bootstrap CPU before concurrency or interrupt enabling.
    unsafe {
        let gdt_ptr = ptr::addr_of_mut!(GDT).cast::<u64>();
        let tss_ptr = ptr::addr_of_mut!(TSS);

        let mut tss = TaskStateSegment::new();
        let df_top = ptr::addr_of_mut!(DOUBLE_FAULT_STACK.0)
            .cast::<u8>()
            .add(IST_STACK_SIZE) as u64;
        let nmi_top = ptr::addr_of_mut!(NMI_STACK.0)
            .cast::<u8>()
            .add(IST_STACK_SIZE) as u64;
        let mc_top = ptr::addr_of_mut!(MACHINE_CHECK_STACK.0)
            .cast::<u8>()
            .add(IST_STACK_SIZE) as u64;

        if df_top & 0xf != 0 || nmi_top & 0xf != 0 || mc_top & 0xf != 0 {
            return false;
        }
        if df_top == nmi_top || df_top == mc_top || nmi_top == mc_top {
            return false;
        }

        // IST is architecturally one-based: IST1=#DF, IST2=NMI, IST3=#MC.
        tss.interrupt_stack_table[0] = df_top;
        tss.interrupt_stack_table[1] = nmi_top;
        tss.interrupt_stack_table[2] = mc_top;
        if tss.iomap_base as usize != size_of::<TaskStateSegment>() {
            return false;
        }
        ptr::write(tss_ptr, tss);

        let tss_base = tss_ptr as u64;
        let mut entries = initial_gdt();
        let [tss_low, tss_high] = tss_descriptor(tss_base, 103);
        entries[5] = tss_low;
        entries[6] = tss_high;
        ptr::copy_nonoverlapping(entries.as_ptr(), gdt_ptr, GDT_ENTRY_COUNT);

        let gdtr = DescriptorTablePointer {
            limit: GDT_LIMIT,
            base: gdt_ptr as u64,
        };
        titmouse_load_gdt_and_tss(&gdtr, TSS_SELECTOR);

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
        observed_base == gdt_ptr as u64
            && observed_limit == GDT_LIMIT
            && tr_selector == TSS_SELECTOR
            && loaded_tss_type == 0x0b
            && KERNEL_CODE_SELECTOR == 0x08
            && KERNEL_DATA_SELECTOR == 0x10
    }
}
