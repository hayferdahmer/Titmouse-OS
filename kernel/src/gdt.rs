//! Minimal x86-64 GDT and Task State Segment definitions.
//! This module contains pure descriptor encoding and ABI layout only.

use core::mem::size_of;

pub const NULL_SELECTOR: u16 = 0x00;
pub const KERNEL_CODE_SELECTOR: u16 = 0x08;
pub const KERNEL_DATA_SELECTOR: u16 = 0x10;
pub const USER_DATA_SELECTOR: u16 = 0x18;
pub const USER_CODE_SELECTOR: u16 = 0x20;
pub const TSS_SELECTOR: u16 = 0x28;

const DESCRIPTOR_LIMIT: u64 = 0x000f_ffff;
const PRESENT: u64 = 1 << 47;
#[cfg(test)]
const CODE_OR_DATA: u64 = 1 << 44;

const fn segment_descriptor(access: u8, flags: u8) -> u64 {
    (DESCRIPTOR_LIMIT & 0xffff)
        | (((access as u64) & 0xff) << 40)
        | (((DESCRIPTOR_LIMIT >> 16) & 0x0f) << 48)
        | (((flags as u64) & 0x0f) << 52)
}

pub const fn kernel_code_descriptor() -> u64 {
    // P=1, DPL=0, S=1, executable/readable; G=1, L=1, D=0.
    segment_descriptor(0x9b, 0x0a)
}

pub const fn kernel_data_descriptor() -> u64 {
    // P=1, DPL=0, S=1, writable data; G=1, L=0, D/B=0.
    segment_descriptor(0x92, 0x08)
}

pub const fn user_data_descriptor() -> u64 {
    // P=1, DPL=3, S=1, writable data; G=1, L=0, D/B=0.
    segment_descriptor(0xf2, 0x08)
}

pub const fn user_code_descriptor() -> u64 {
    // P=1, DPL=3, S=1, executable/readable; G=1, L=1, D=0.
    segment_descriptor(0xfb, 0x0a)
}

/// Encodes a 64-bit available TSS descriptor into its two consecutive GDT slots.
pub const fn tss_descriptor(base: u64, limit: u32) -> [u64; 2] {
    let limit = limit as u64;
    let low = (limit & 0xffff)
        | ((base & 0xffff) << 16)
        | (((base >> 16) & 0xff) << 32)
        | (0x9 << 40) // Available 64-bit TSS.
        | PRESENT
        | (((limit >> 16) & 0x0f) << 48)
        | (((base >> 24) & 0xff) << 56);
    let high = (base >> 32) & 0xffff_ffff;
    [low, high]
}

/// Architectural 64-bit TSS layout. Hardware task switching is not used.
#[repr(C, packed(4))]
pub struct TaskStateSegment {
    pub reserved0: u32,
    pub privilege_stack_table: [u64; 3],
    pub reserved1: u64,
    pub interrupt_stack_table: [u64; 7],
    pub reserved2: u64,
    pub reserved3: u16,
    pub iomap_base: u16,
}

impl TaskStateSegment {
    pub const fn new() -> Self {
        Self {
            reserved0: 0,
            privilege_stack_table: [0; 3],
            reserved1: 0,
            interrupt_stack_table: [0; 7],
            reserved2: 0,
            reserved3: 0,
            iomap_base: size_of::<Self>() as u16,
        }
    }
}

impl Default for TaskStateSegment {
    fn default() -> Self {
        Self::new()
    }
}

/// 10-byte pseudo-descriptor consumed by LGDT in 64-bit mode.
#[repr(C, packed)]
pub struct DescriptorTablePointer {
    pub limit: u16,
    pub base: u64,
}

pub const GDT_ENTRY_COUNT: usize = 7;
pub const GDT_LIMIT: u16 = (GDT_ENTRY_COUNT * size_of::<u64>() - 1) as u16;

pub const fn initial_gdt() -> [u64; GDT_ENTRY_COUNT] {
    [
        0,
        kernel_code_descriptor(),
        kernel_data_descriptor(),
        user_data_descriptor(),
        user_code_descriptor(),
        0,
        0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn selector_layout_is_stable_and_sysret_compatible() {
        assert_eq!(NULL_SELECTOR, 0x00);
        assert_eq!(KERNEL_CODE_SELECTOR, 0x08);
        assert_eq!(KERNEL_DATA_SELECTOR, 0x10);
        assert_eq!(USER_DATA_SELECTOR, 0x18);
        assert_eq!(USER_CODE_SELECTOR, 0x20);
        assert_eq!(TSS_SELECTOR, 0x28);
        assert_eq!(USER_DATA_SELECTOR | 3, 0x1b);
        assert_eq!(USER_CODE_SELECTOR | 3, 0x23);
    }

    #[test]
    fn code_and_data_segment_bits_are_exact() {
        let kernel_code = kernel_code_descriptor();
        assert_ne!(kernel_code & PRESENT, 0);
        assert_ne!(kernel_code & CODE_OR_DATA, 0);
        assert_eq!((kernel_code >> 45) & 3, 0);
        assert_eq!((kernel_code >> 53) & 1, 1);
        assert_eq!((kernel_code >> 54) & 1, 0);
        assert_eq!((kernel_code >> 55) & 1, 1);
        assert_eq!((kernel_code >> 40) & 0x0f, 0x0b);

        let user_code = user_code_descriptor();
        assert_eq!((user_code >> 45) & 3, 3);
        assert_eq!((user_code >> 53) & 1, 1);
        assert_eq!((user_code >> 54) & 1, 0);

        for data in [kernel_data_descriptor(), user_data_descriptor()] {
            assert_ne!(data & PRESENT, 0);
            assert_ne!(data & CODE_OR_DATA, 0);
            assert_eq!((data >> 53) & 1, 0);
            assert_eq!((data >> 54) & 1, 0);
        }
        assert_eq!((user_data_descriptor() >> 45) & 3, 3);
    }

    #[test]
    fn tss_descriptor_round_trips_all_base_address_fields() {
        let base = 0xffff_8000_1234_5678;
        let [low, high] = tss_descriptor(base, 103);

        let decoded = ((low >> 16) & 0xffff)
            | (((low >> 32) & 0xff) << 16)
            | (((low >> 56) & 0xff) << 24)
            | ((high & 0xffff_ffff) << 32);
        assert_eq!(decoded, base);
        assert_eq!(low & 0xffff, 103);
        assert_eq!((low >> 40) & 0x0f, 0x9);
        assert_eq!((low >> 44) & 1, 0); // S=0: system descriptor.
        assert_eq!((low >> 45) & 3, 0); // DPL=0.
        assert_ne!(low & PRESENT, 0);
        assert_eq!(high >> 32, 0);
    }

    #[test]
    fn tss_layout_matches_amd64_architecture() {
        assert_eq!(size_of::<TaskStateSegment>(), 104);
        assert_eq!(align_of::<TaskStateSegment>(), 4);
        assert_eq!(offset_of!(TaskStateSegment, reserved0), 0);
        assert_eq!(offset_of!(TaskStateSegment, privilege_stack_table), 4);
        assert_eq!(offset_of!(TaskStateSegment, reserved1), 28);
        assert_eq!(offset_of!(TaskStateSegment, interrupt_stack_table), 36);
        assert_eq!(offset_of!(TaskStateSegment, reserved2), 92);
        assert_eq!(offset_of!(TaskStateSegment, reserved3), 100);
        assert_eq!(offset_of!(TaskStateSegment, iomap_base), 102);
        let tss = TaskStateSegment::new();
        let iomap_base = unsafe { core::ptr::addr_of!(tss.iomap_base).read_unaligned() };
        assert_eq!(iomap_base, 104);
    }

    #[test]
    fn descriptor_table_pointer_and_gdt_limits_are_exact() {
        assert_eq!(size_of::<DescriptorTablePointer>(), 10);
        assert_eq!(GDT_ENTRY_COUNT, 7);
        assert_eq!(GDT_LIMIT, 55);
        let gdt = initial_gdt();
        assert_eq!(gdt[0], 0);
        assert_eq!(gdt[1], kernel_code_descriptor());
        assert_eq!(gdt[2], kernel_data_descriptor());
        assert_eq!(gdt[3], user_data_descriptor());
        assert_eq!(gdt[4], user_code_descriptor());
        assert_eq!(gdt[5], 0);
        assert_eq!(gdt[6], 0);
    }
}
