//! Typed x86-64 4-KiB page-table entry primitives.
//! Page-table construction and CR3 activation are deliberately implemented
//! in later M1.4b slices.

use crate::memory::{PAGE_SIZE, PhysAddr};

pub const MIN_PHYSICAL_ADDRESS_BITS: u8 = 36;
pub const MAX_PHYSICAL_ADDRESS_BITS: u8 = 52;

const PRESENT: u64 = 1 << 0;
const WRITABLE: u64 = 1 << 1;
const USER: u64 = 1 << 2;
const WRITE_THROUGH: u64 = 1 << 3;
const CACHE_DISABLE: u64 = 1 << 4;
const ACCESSED: u64 = 1 << 5;
const DIRTY: u64 = 1 << 6;
const GLOBAL: u64 = 1 << 8;
const NO_EXECUTE: u64 = 1 << 63;
const SUPPORTED_FLAG_MASK: u64 = PRESENT
    | WRITABLE
    | USER
    | WRITE_THROUGH
    | CACHE_DISABLE
    | ACCESSED
    | DIRTY
    | GLOBAL
    | NO_EXECUTE;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PagingPrimitiveError {
    InvalidPhysicalAddressWidth,
    UnalignedPhysicalAddress,
    PhysicalAddressOutOfRange,
    ReservedBitsSet,
    WritableExecutable,
    ReadDisableUnsupported,
    NotPresent,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EntryFlags(u64);

impl EntryFlags {
    pub const PRESENT: Self = Self(PRESENT);
    pub const WRITABLE: Self = Self(WRITABLE);
    pub const USER: Self = Self(USER);
    pub const WRITE_THROUGH: Self = Self(WRITE_THROUGH);
    pub const CACHE_DISABLE: Self = Self(CACHE_DISABLE);
    pub const ACCESSED: Self = Self(ACCESSED);
    pub const DIRTY: Self = Self(DIRTY);
    pub const GLOBAL: Self = Self(GLOBAL);
    pub const NO_EXECUTE: Self = Self(NO_EXECUTE);
    pub const EMPTY: Self = Self(0);

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn from_bits(bits: u64) -> Result<Self, PagingPrimitiveError> {
        if bits & !SUPPORTED_FLAG_MASK != 0 {
            return Err(PagingPrimitiveError::ReservedBitsSet);
        }
        Ok(Self(bits))
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl core::ops::BitOr for EntryFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PagePermissions {
    readable: bool,
    writable: bool,
    executable: bool,
    supervisor: bool,
}

impl PagePermissions {
    pub const fn new(
        readable: bool,
        writable: bool,
        executable: bool,
        supervisor: bool,
    ) -> Result<Self, PagingPrimitiveError> {
        if !readable {
            return Err(PagingPrimitiveError::ReadDisableUnsupported);
        }
        if writable && executable {
            return Err(PagingPrimitiveError::WritableExecutable);
        }
        Ok(Self {
            readable,
            writable,
            executable,
            supervisor,
        })
    }

    pub const fn read_only_nx() -> Self {
        Self {
            readable: true,
            writable: false,
            executable: false,
            supervisor: true,
        }
    }

    pub const fn read_execute() -> Self {
        Self {
            readable: true,
            writable: false,
            executable: true,
            supervisor: true,
        }
    }

    pub const fn read_write_nx() -> Self {
        Self {
            readable: true,
            writable: true,
            executable: false,
            supervisor: true,
        }
    }

    pub const fn is_readable(self) -> bool {
        self.readable
    }

    pub const fn is_supervisor(self) -> bool {
        self.supervisor
    }

    const fn leaf_flags(self) -> EntryFlags {
        let mut bits = PRESENT;
        if self.writable {
            bits |= WRITABLE;
        }
        if !self.supervisor {
            bits |= USER;
        }
        if !self.executable {
            bits |= NO_EXECUTE;
        }
        EntryFlags(bits)
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PageTableEntry(u64);

impl PageTableEntry {
    pub const EMPTY: Self = Self(0);

    pub fn new_leaf(
        physical: PhysAddr,
        permissions: PagePermissions,
        max_physical_address_bits: u8,
    ) -> Result<Self, PagingPrimitiveError> {
        validate_physical_address(physical, max_physical_address_bits)?;
        Ok(Self(physical.get() | permissions.leaf_flags().bits()))
    }

    /// Build a supervisor-only intermediate entry. PS is always clear.
    pub fn new_table(
        physical: PhysAddr,
        writable: bool,
        no_execute: bool,
        max_physical_address_bits: u8,
    ) -> Result<Self, PagingPrimitiveError> {
        validate_physical_address(physical, max_physical_address_bits)?;
        let flags =
            PRESENT | if writable { WRITABLE } else { 0 } | if no_execute { NO_EXECUTE } else { 0 };
        Ok(Self(physical.get() | flags))
    }

    pub fn from_raw(raw: u64, max_physical_address_bits: u8) -> Result<Self, PagingPrimitiveError> {
        validate_physical_address_width(max_physical_address_bits)?;
        let address_mask = physical_address_mask(max_physical_address_bits);
        let allowed = address_mask | SUPPORTED_FLAG_MASK;
        if raw & !allowed != 0 {
            return Err(PagingPrimitiveError::ReservedBitsSet);
        }
        if raw & PRESENT == 0 && raw != 0 {
            return Err(PagingPrimitiveError::NotPresent);
        }
        Ok(Self(raw))
    }

    pub const fn raw(self) -> u64 {
        self.0
    }

    pub const fn is_present(self) -> bool {
        self.0 & PRESENT != 0
    }

    /// Present x86-64 mappings are readable; ordinary PTEs have no read-disable bit.
    pub const fn is_readable(self) -> bool {
        self.is_present()
    }

    pub const fn is_writable(self) -> bool {
        self.0 & WRITABLE != 0
    }

    pub const fn is_user(self) -> bool {
        self.0 & USER != 0
    }

    pub const fn is_supervisor(self) -> bool {
        self.is_present() && !self.is_user()
    }

    pub const fn is_executable(self) -> bool {
        self.is_present() && self.0 & NO_EXECUTE == 0
    }

    pub const fn flags(self) -> EntryFlags {
        EntryFlags(self.0 & SUPPORTED_FLAG_MASK)
    }

    pub fn physical_address(
        self,
        max_physical_address_bits: u8,
    ) -> Result<PhysAddr, PagingPrimitiveError> {
        validate_physical_address_width(max_physical_address_bits)?;
        if !self.is_present() {
            return Err(PagingPrimitiveError::NotPresent);
        }
        Ok(PhysAddr::new(
            self.0 & physical_address_mask(max_physical_address_bits),
        ))
    }
}

const fn validate_physical_address_width(bits: u8) -> Result<(), PagingPrimitiveError> {
    if bits < MIN_PHYSICAL_ADDRESS_BITS || bits > MAX_PHYSICAL_ADDRESS_BITS {
        return Err(PagingPrimitiveError::InvalidPhysicalAddressWidth);
    }
    Ok(())
}

const fn physical_address_mask(bits: u8) -> u64 {
    ((1u64 << bits) - 1) & !(PAGE_SIZE - 1)
}

fn validate_physical_address(
    physical: PhysAddr,
    max_physical_address_bits: u8,
) -> Result<(), PagingPrimitiveError> {
    validate_physical_address_width(max_physical_address_bits)?;
    if physical.get() & (PAGE_SIZE - 1) != 0 {
        return Err(PagingPrimitiveError::UnalignedPhysicalAddress);
    }
    if physical.get() >= (1u64 << max_physical_address_bits) {
        return Err(PagingPrimitiveError::PhysicalAddressOutOfRange);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_entries_encode_read_execute_and_read_only_nx() {
        let physical = PhysAddr::new(0x1234_5000);
        let rx = PageTableEntry::new_leaf(physical, PagePermissions::read_execute(), 48)
            .expect("RX leaf");
        assert_eq!(rx.physical_address(48), Ok(physical));
        assert!(rx.is_present());
        assert!(rx.is_readable());
        assert!(rx.is_supervisor());
        assert!(rx.is_executable());
        assert!(!rx.is_writable());
        assert!(!rx.is_user());

        let ro_nx = PageTableEntry::new_leaf(physical, PagePermissions::read_only_nx(), 48)
            .expect("RO+NX leaf");
        assert!(!ro_nx.is_executable());
        assert!(!ro_nx.is_writable());
        assert!(ro_nx.flags().contains(EntryFlags::NO_EXECUTE));
    }

    #[test]
    fn writable_leaf_is_non_executable() {
        let entry =
            PageTableEntry::new_leaf(PhysAddr::new(0x2000), PagePermissions::read_write_nx(), 48)
                .expect("RW+NX leaf");
        assert!(entry.is_writable());
        assert!(!entry.is_executable());
    }

    #[test]
    fn rejects_writable_executable_permissions() {
        assert_eq!(
            PagePermissions::new(true, true, true, true),
            Err(PagingPrimitiveError::WritableExecutable)
        );
    }

    #[test]
    fn x86_page_entries_cannot_disable_read_access() {
        assert_eq!(
            PagePermissions::new(false, false, false, true),
            Err(PagingPrimitiveError::ReadDisableUnsupported)
        );
    }

    #[test]
    fn intermediate_entries_are_supervisor_and_non_huge() {
        let entry = PageTableEntry::new_table(PhysAddr::new(0x4000), true, false, 48)
            .expect("intermediate entry");
        assert!(entry.is_present());
        assert!(entry.is_writable());
        assert!(!entry.is_user());
        assert_eq!(entry.raw() & (1 << 7), 0);
    }

    #[test]
    fn intermediate_entries_can_restrict_entire_subtrees_to_nx() {
        let entry = PageTableEntry::new_table(PhysAddr::new(0x8000), true, true, 48)
            .expect("NX intermediate entry");
        assert!(entry.is_writable());
        assert!(!entry.is_executable());
        assert!(entry.flags().contains(EntryFlags::NO_EXECUTE));
    }

    #[test]
    fn rejects_unaligned_and_out_of_range_physical_addresses() {
        assert_eq!(
            PageTableEntry::new_table(PhysAddr::new(0x1234), true, false, 48),
            Err(PagingPrimitiveError::UnalignedPhysicalAddress)
        );
        assert_eq!(
            PageTableEntry::new_table(PhysAddr::new(1u64 << 48), true, false, 48),
            Err(PagingPrimitiveError::PhysicalAddressOutOfRange)
        );
    }

    #[test]
    fn rejects_invalid_width_and_reserved_bits() {
        assert_eq!(
            PageTableEntry::new_table(PhysAddr::new(0x1000), true, false, 53),
            Err(PagingPrimitiveError::InvalidPhysicalAddressWidth)
        );
        assert_eq!(
            PageTableEntry::from_raw(1 << 55, 48),
            Err(PagingPrimitiveError::ReservedBitsSet)
        );
        assert_eq!(
            EntryFlags::from_bits(1 << 7),
            Err(PagingPrimitiveError::ReservedBitsSet)
        );
    }

    #[test]
    fn empty_entry_is_not_present() {
        assert_eq!(PageTableEntry::EMPTY.raw(), 0);
        assert!(!PageTableEntry::EMPTY.is_present());
    }
}
