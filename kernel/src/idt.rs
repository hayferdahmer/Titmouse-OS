//! x86-64 Interrupt Descriptor Table entry encoding.
//!
//! This module is deliberately limited to descriptor construction and host-side
//! validation. IDT activation and assembly entry stubs are implemented in later
//! M1.3b slices after their ABI is independently reviewed.

use crate::gdt::KERNEL_CODE_SELECTOR;

pub const IDT_ENTRY_COUNT: usize = 256;
pub const IDT_ENTRY_SIZE: usize = 16;
pub const IDT_LIMIT: u16 = (IDT_ENTRY_COUNT * IDT_ENTRY_SIZE - 1) as u16;
pub const INTERRUPT_GATE_TYPE: u8 = 0x0e;
pub const KERNEL_DPL: u8 = 0;
pub const IST_NONE: u8 = 0;
pub const IST_DOUBLE_FAULT: u8 = 1;
pub const IST_NMI: u8 = 2;
pub const IST_MACHINE_CHECK: u8 = 3;

/// A 64-bit IDT gate encoded as two machine words.
///
/// Alignment is 16 bytes so arrays of entries naturally satisfy the IDT base
/// alignment requirement. Fields are private to prevent partially valid gates.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct IdtEntry {
    low: u64,
    high: u64,
}

impl IdtEntry {
    pub const MISSING: Self = Self { low: 0, high: 0 };

    /// Construct a present ring-0 64-bit interrupt gate.
    ///
    /// The caller must provide a nonzero canonical 48-bit handler address and
    /// an IST index in the architectural range 0..=7.
    pub fn interrupt(handler: u64, ist: u8) -> Option<Self> {
        if handler == 0 || !is_canonical_48(handler) || ist > 7 {
            return None;
        }

        let low = (handler & 0xffff)
            | ((KERNEL_CODE_SELECTOR as u64) << 16)
            | ((ist as u64) << 32)
            | ((INTERRUPT_GATE_TYPE as u64) << 40)
            | (1u64 << 47)
            | (((handler >> 16) & 0xffff) << 48);
        let high = (handler >> 32) & 0xffff_ffff;

        Some(Self { low, high })
    }

    pub const fn is_present(self) -> bool {
        (self.low & (1u64 << 47)) != 0
    }

    pub const fn selector(self) -> u16 {
        ((self.low >> 16) & 0xffff) as u16
    }

    pub const fn gate_type(self) -> u8 {
        ((self.low >> 40) & 0x0f) as u8
    }

    pub const fn dpl(self) -> u8 {
        ((self.low >> 45) & 0x03) as u8
    }

    pub const fn ist(self) -> u8 {
        ((self.low >> 32) & 0x07) as u8
    }

    pub const fn handler(self) -> u64 {
        (self.low & 0xffff)
            | (((self.low >> 48) & 0xffff) << 16)
            | ((self.high & 0xffff_ffff) << 32)
    }

    pub const fn reserved_bits_are_zero(self) -> bool {
        // Bits 35..39, bit 44, and high dword 127..96 are reserved.
        (self.low & (0x1f_u64 << 35)) == 0
            && (self.low & (1u64 << 44)) == 0
            && (self.high >> 32) == 0
    }

    pub const fn is_valid_kernel_interrupt_gate(self) -> bool {
        self.is_present()
            && self.selector() == KERNEL_CODE_SELECTOR
            && self.gate_type() == INTERRUPT_GATE_TYPE
            && self.dpl() == KERNEL_DPL
            && self.reserved_bits_are_zero()
            && is_canonical_48(self.handler())
    }
}

/// A complete 256-entry IDT. Its base is aligned to 16 bytes.
#[repr(C, align(16))]
pub struct IdtTable {
    entries: [IdtEntry; IDT_ENTRY_COUNT],
}

impl IdtTable {
    pub const fn empty() -> Self {
        Self {
            entries: [IdtEntry::MISSING; IDT_ENTRY_COUNT],
        }
    }

    /// Build a fully populated table from per-vector handler addresses and IST
    /// assignments. Any invalid address/IST rejects the entire table.
    pub fn build(
        handlers: &[u64; IDT_ENTRY_COUNT],
        ist_assignments: &[u8; IDT_ENTRY_COUNT],
    ) -> Option<Self> {
        let mut table = Self::empty();
        for vector in 0..IDT_ENTRY_COUNT {
            table.entries[vector] = IdtEntry::interrupt(handlers[vector], ist_assignments[vector])?;
        }
        Some(table)
    }

    pub fn entries(&self) -> &[IdtEntry; IDT_ENTRY_COUNT] {
        &self.entries
    }

    pub fn is_fully_valid(&self) -> bool {
        self.entries
            .iter()
            .all(|entry| entry.is_valid_kernel_interrupt_gate())
    }

    pub fn descriptor_pointer(&self) -> IdtDescriptorTablePointer {
        IdtDescriptorTablePointer {
            limit: IDT_LIMIT,
            base: self.entries.as_ptr() as u64,
        }
    }
}

impl Default for IdtTable {
    fn default() -> Self {
        Self::empty()
    }
}

/// 10-byte IDTR pseudo-descriptor used by LIDT.
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct IdtDescriptorTablePointer {
    pub limit: u16,
    pub base: u64,
}

pub const fn is_canonical_48(address: u64) -> bool {
    let sign = (address >> 47) & 1;
    let upper = address >> 48;
    (sign == 0 && upper == 0) || (sign == 1 && upper == 0xffff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn idt_gate_layout_and_table_limits_are_architectural() {
        assert_eq!(size_of::<IdtEntry>(), 16);
        assert_eq!(align_of::<IdtEntry>(), 16);
        assert_eq!(size_of::<IdtDescriptorTablePointer>(), 10);
        assert_eq!(size_of::<IdtTable>(), 4096);
        assert_eq!(align_of::<IdtTable>(), 16);
        assert_eq!(IDT_ENTRY_COUNT, 256);
        assert_eq!(IDT_LIMIT, 4095);
        assert_eq!(offset_of!(IdtEntry, low), 0);
        assert_eq!(offset_of!(IdtEntry, high), 8);
    }

    #[test]
    fn encodes_present_ring_zero_interrupt_gate() {
        let handler = 0xffff_ffff_8000_1234;
        let gate = IdtEntry::interrupt(handler, IST_DOUBLE_FAULT).unwrap();
        assert_eq!(gate.handler(), handler);
        assert_eq!(gate.selector(), KERNEL_CODE_SELECTOR);
        assert_eq!(gate.gate_type(), INTERRUPT_GATE_TYPE);
        assert_eq!(gate.dpl(), 0);
        assert_eq!(gate.ist(), IST_DOUBLE_FAULT);
        assert!(gate.is_present());
        assert!(gate.reserved_bits_are_zero());
        assert!(gate.is_valid_kernel_interrupt_gate());
    }

    #[test]
    fn rejects_null_noncanonical_handlers_and_invalid_ist() {
        assert!(IdtEntry::interrupt(0, IST_NONE).is_none());
        assert!(IdtEntry::interrupt(0x0000_8000_0000_0000, IST_NONE).is_none());
        assert!(IdtEntry::interrupt(0xffff_0000_0000_0000, IST_NONE).is_none());
        assert!(IdtEntry::interrupt(0xffff_ffff_8000_0000, 8).is_none());
    }

    #[test]
    fn builds_only_fully_populated_tables() {
        let handlers = [0xffff_ffff_8000_1000; IDT_ENTRY_COUNT];
        let mut ist = [IST_NONE; IDT_ENTRY_COUNT];
        ist[8] = IST_DOUBLE_FAULT;
        ist[2] = IST_NMI;
        ist[18] = IST_MACHINE_CHECK;

        let table = IdtTable::build(&handlers, &ist).unwrap();
        assert!(table.is_fully_valid());
        assert_eq!(table.entries()[8].ist(), IST_DOUBLE_FAULT);
        assert_eq!(table.entries()[2].ist(), IST_NMI);
        assert_eq!(table.entries()[18].ist(), IST_MACHINE_CHECK);
        assert_eq!(table.entries().len(), IDT_ENTRY_COUNT);
        let pointer = table.descriptor_pointer();
        let limit = unsafe { core::ptr::addr_of!(pointer.limit).read_unaligned() };
        let base = unsafe { core::ptr::addr_of!(pointer.base).read_unaligned() };
        assert_eq!(limit, IDT_LIMIT);
        assert_eq!(base, table.entries().as_ptr() as u64);
        assert_eq!(base & 0xf, 0);
    }

    #[test]
    fn rejects_corrupted_gate_metadata_and_reserved_bits() {
        let valid = IdtEntry::interrupt(0xffff_ffff_8000_1000, IST_NONE).unwrap();
        let bad_type = IdtEntry {
            low: (valid.low & !(0x0f_u64 << 40)) | (0x0f_u64 << 40),
            ..valid
        };
        let bad_dpl = IdtEntry {
            low: valid.low | (3_u64 << 45),
            ..valid
        };
        let bad_reserved = IdtEntry {
            low: valid.low | (1_u64 << 44),
            ..valid
        };
        assert!(!bad_type.is_valid_kernel_interrupt_gate());
        assert!(!bad_dpl.is_valid_kernel_interrupt_gate());
        assert!(!bad_reserved.is_valid_kernel_interrupt_gate());
    }

    #[test]
    fn rejects_table_if_any_vector_is_invalid() {
        let mut handlers = [0xffff_ffff_8000_1000; IDT_ENTRY_COUNT];
        let ist = [IST_NONE; IDT_ENTRY_COUNT];
        handlers[255] = 0;
        assert!(IdtTable::build(&handlers, &ist).is_none());
    }
}
