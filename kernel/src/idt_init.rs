//! Runtime IDT population and activation for the bootstrap CPU.

use core::arch::asm;
use core::mem::MaybeUninit;
use core::ptr;

use kernel::idt::{
    IDT_ENTRY_COUNT, IDT_LIMIT, IST_DOUBLE_FAULT, IST_MACHINE_CHECK, IST_NMI, IST_NONE,
    IdtDescriptorTablePointer, IdtTable,
};

static mut IDT: IdtTable = IdtTable::empty();

#[cfg(target_os = "none")]
unsafe extern "C" {
    fn titmouse_isr_0();
    fn titmouse_isr_1();
    fn titmouse_isr_2();
    fn titmouse_isr_3();
    fn titmouse_isr_4();
    fn titmouse_isr_5();
    fn titmouse_isr_6();
    fn titmouse_isr_7();
    fn titmouse_isr_8();
    fn titmouse_isr_9();
    fn titmouse_isr_10();
    fn titmouse_isr_11();
    fn titmouse_isr_12();
    fn titmouse_isr_13();
    fn titmouse_isr_14();
    fn titmouse_isr_15();
    fn titmouse_isr_16();
    fn titmouse_isr_17();
    fn titmouse_isr_18();
    fn titmouse_isr_19();
    fn titmouse_isr_20();
    fn titmouse_isr_21();
    fn titmouse_isr_22();
    fn titmouse_isr_23();
    fn titmouse_isr_24();
    fn titmouse_isr_25();
    fn titmouse_isr_26();
    fn titmouse_isr_27();
    fn titmouse_isr_28();
    fn titmouse_isr_29();
    fn titmouse_isr_30();
    fn titmouse_isr_31();
    fn titmouse_isr_unexpected();
}

#[cfg(target_os = "none")]
pub fn initialize() -> bool {
    let mut handlers = [titmouse_isr_unexpected as usize as u64; IDT_ENTRY_COUNT];
    let mut ist = [IST_NONE; IDT_ENTRY_COUNT];

    handlers[..32].copy_from_slice(&[
        titmouse_isr_0 as usize as u64,
        titmouse_isr_1 as usize as u64,
        titmouse_isr_2 as usize as u64,
        titmouse_isr_3 as usize as u64,
        titmouse_isr_4 as usize as u64,
        titmouse_isr_5 as usize as u64,
        titmouse_isr_6 as usize as u64,
        titmouse_isr_7 as usize as u64,
        titmouse_isr_8 as usize as u64,
        titmouse_isr_9 as usize as u64,
        titmouse_isr_10 as usize as u64,
        titmouse_isr_11 as usize as u64,
        titmouse_isr_12 as usize as u64,
        titmouse_isr_13 as usize as u64,
        titmouse_isr_14 as usize as u64,
        titmouse_isr_15 as usize as u64,
        titmouse_isr_16 as usize as u64,
        titmouse_isr_17 as usize as u64,
        titmouse_isr_18 as usize as u64,
        titmouse_isr_19 as usize as u64,
        titmouse_isr_20 as usize as u64,
        titmouse_isr_21 as usize as u64,
        titmouse_isr_22 as usize as u64,
        titmouse_isr_23 as usize as u64,
        titmouse_isr_24 as usize as u64,
        titmouse_isr_25 as usize as u64,
        titmouse_isr_26 as usize as u64,
        titmouse_isr_27 as usize as u64,
        titmouse_isr_28 as usize as u64,
        titmouse_isr_29 as usize as u64,
        titmouse_isr_30 as usize as u64,
        titmouse_isr_31 as usize as u64,
    ]);

    ist[2] = IST_NMI;
    ist[8] = IST_DOUBLE_FAULT;
    ist[18] = IST_MACHINE_CHECK;

    let Some(table) = IdtTable::build(&handlers, &ist) else {
        return false;
    };
    if !table.is_fully_valid() {
        return false;
    }

    // SAFETY: Runs once on the bootstrap CPU with IF=0. IDT storage is static
    // and immutable after LIDT; no references to static mut escape.
    unsafe {
        ptr::write(ptr::addr_of_mut!(IDT), table);
        let idtr = IdtDescriptorTablePointer {
            limit: IDT_LIMIT,
            base: ptr::addr_of!(IDT) as u64,
        };
        asm!(
            "lidt [{pointer}]",
            pointer = in(reg) ptr::addr_of!(idtr),
            options(readonly, nostack, preserves_flags)
        );

        #[cfg(feature = "fault-test-df")]
        {
            // Keep the #NP gate's type/selector/offset intact and clear only
            // Present (bit 47 = byte 5, bit 7). Delivery of #NP will then fail
            // a second time and the processor must escalate to genuine #DF.
            let present_byte = ptr::addr_of_mut!(IDT).cast::<u8>().add(11 * 16 + 5);
            let gate_flags = present_byte.read_volatile();
            present_byte.write_volatile(gate_flags & !0x80);
        }

        let mut observed = MaybeUninit::<IdtDescriptorTablePointer>::uninit();
        asm!(
            "sidt [{pointer}]",
            pointer = in(reg) observed.as_mut_ptr(),
            options(nostack, preserves_flags)
        );
        let observed = observed.assume_init();
        let limit = ptr::addr_of!(observed.limit).read_unaligned();
        let base = ptr::addr_of!(observed.base).read_unaligned();
        limit == IDT_LIMIT && base == ptr::addr_of!(IDT) as u64 && base & 0xf == 0
    }
}

#[cfg(not(target_os = "none"))]
pub fn initialize() -> bool {
    false
}
