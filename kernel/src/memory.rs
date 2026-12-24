//! Checked physical/virtual address types and Limine memory-map validation.
//!
//! This module does not allocate memory and is usable from both the no_std
//! kernel and host-side unit tests. Only Limine USABLE entries are exposed as
//! immediately allocatable candidates. Reclaimable regions remain reserved.

use crate::limine::MemoryMapEntry;

pub const PAGE_SIZE: u64 = 4096;
pub const LOWER_MEMORY_LIMIT: u64 = 0x10_0000;
pub const MAX_MEMORY_MAP_ENTRIES: usize = 4096;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PhysAddr(u64);

impl PhysAddr {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }

    pub const fn checked_add(self, offset: u64) -> Option<Self> {
        match self.0.checked_add(offset) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct VirtAddr(u64);

impl VirtAddr {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }

    /// The current boot contract uses four-level x86-64 paging (48-bit VA).
    /// LA57 support requires an explicit paging-mode handoff and is not inferred.
    pub const fn is_canonical(self) -> bool {
        let upper = self.0 >> 48;
        let sign = (self.0 >> 47) & 1;
        if sign == 0 {
            upper == 0
        } else {
            upper == 0xffff
        }
    }
}

/// A checked view of the Limine higher-half direct map.
///
/// Conversion proves arithmetic and canonical-address validity. It does not,
/// by itself, prove that a physical range is RAM or safe to access; callers
/// must also consult a validated memory map and the ownership/reservation map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hhdm {
    offset: VirtAddr,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressError {
    NonCanonicalOffset,
    UnalignedOffset,
    Overflow,
    NonCanonicalResult,
    AddressBelowHhdm,
    ZeroLength,
}

impl Hhdm {
    pub fn new(offset: VirtAddr) -> Result<Self, AddressError> {
        if !offset.is_canonical() || offset.get() < 0xffff_8000_0000_0000 {
            return Err(AddressError::NonCanonicalOffset);
        }
        if offset.get() & (PAGE_SIZE - 1) != 0 {
            return Err(AddressError::UnalignedOffset);
        }
        Ok(Self { offset })
    }

    pub const fn offset(self) -> VirtAddr {
        self.offset
    }

    pub fn phys_to_virt(self, physical: PhysAddr) -> Result<VirtAddr, AddressError> {
        let value = self
            .offset
            .get()
            .checked_add(physical.get())
            .ok_or(AddressError::Overflow)?;
        let virtual_address = VirtAddr::new(value);
        if !virtual_address.is_canonical() {
            return Err(AddressError::NonCanonicalResult);
        }
        Ok(virtual_address)
    }

    pub fn virt_to_phys(self, virtual_address: VirtAddr) -> Result<PhysAddr, AddressError> {
        if !virtual_address.is_canonical() {
            return Err(AddressError::NonCanonicalResult);
        }
        let physical = virtual_address
            .get()
            .checked_sub(self.offset.get())
            .ok_or(AddressError::AddressBelowHhdm)?;
        let physical = PhysAddr::new(physical);
        if self.phys_to_virt(physical)? != virtual_address {
            return Err(AddressError::NonCanonicalResult);
        }
        Ok(physical)
    }

    pub fn phys_range_to_virt(
        self,
        start: PhysAddr,
        length: u64,
    ) -> Result<(VirtAddr, VirtAddr), AddressError> {
        if length == 0 {
            return Err(AddressError::ZeroLength);
        }
        let end = start.checked_add(length).ok_or(AddressError::Overflow)?;
        let virtual_start = self.phys_to_virt(start)?;
        let virtual_end = self.phys_to_virt(end)?;
        Ok((virtual_start, virtual_end))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryType {
    Usable,
    Reserved,
    AcpiReclaimable,
    AcpiNvs,
    BadMemory,
    BootloaderReclaimable,
    ExecutableAndModules,
    Framebuffer,
    ReservedMapped,
    Unknown(u64),
}

impl MemoryType {
    pub const fn from_raw(value: u64) -> Self {
        match value {
            0 => Self::Usable,
            1 => Self::Reserved,
            2 => Self::AcpiReclaimable,
            3 => Self::AcpiNvs,
            4 => Self::BadMemory,
            5 => Self::BootloaderReclaimable,
            6 => Self::ExecutableAndModules,
            7 => Self::Framebuffer,
            8 => Self::ReservedMapped,
            other => Self::Unknown(other),
        }
    }

    pub const fn is_immediately_usable(self) -> bool {
        matches!(self, Self::Usable)
    }

    const fn requires_page_alignment(self) -> bool {
        matches!(self, Self::Usable | Self::BootloaderReclaimable)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhysRange {
    pub start: PhysAddr,
    pub end_exclusive: PhysAddr,
}

impl PhysRange {
    pub const fn len(self) -> u64 {
        self.end_exclusive.get() - self.start.get()
    }

    pub const fn is_empty(self) -> bool {
        self.start.get() >= self.end_exclusive.get()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryMapError {
    Empty,
    TooManyEntries,
    ZeroLength,
    AddressOverflow,
    Unsorted,
    MisalignedUsable,
    MisalignedBootloaderReclaimable,
    ExclusiveRegionOverlap,
    CountOverflow,
    UsableBytesOverflow,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MemoryMapSummary {
    pub entries: usize,
    pub usable_entries: usize,
    pub allocatable_regions: usize,
    pub allocatable_bytes: u64,
}

/// Incremental validator: bounded state, no heap, suitable for early boot.
///
/// Limine Base Revision 6 guarantees entries sorted by base, and guarantees
/// USABLE and BOOTLOADER_RECLAIMABLE entries are page-aligned and do not
/// overlap any other entry. We verify those guarantees rather than trying to
/// repair malformed protocol data. Non-usable entries may overlap each other.
#[derive(Clone, Copy, Debug, Default)]
pub struct MemoryMapValidator {
    summary: MemoryMapSummary,
    previous_base: Option<u64>,
    maximum_previous_end: u64,
    previous_exclusive_end: u64,
}

impl MemoryMapValidator {
    pub const fn new() -> Self {
        Self {
            summary: MemoryMapSummary {
                entries: 0,
                usable_entries: 0,
                allocatable_regions: 0,
                allocatable_bytes: 0,
            },
            previous_base: None,
            maximum_previous_end: 0,
            previous_exclusive_end: 0,
        }
    }

    pub fn push(&mut self, entry: MemoryMapEntry) -> Result<(), MemoryMapError> {
        if self.summary.entries >= MAX_MEMORY_MAP_ENTRIES {
            return Err(MemoryMapError::TooManyEntries);
        }
        if entry.length == 0 {
            return Err(MemoryMapError::ZeroLength);
        }
        let end = entry
            .base
            .checked_add(entry.length)
            .ok_or(MemoryMapError::AddressOverflow)?;

        if let Some(previous_base) = self.previous_base {
            if entry.base < previous_base {
                return Err(MemoryMapError::Unsorted);
            }
        }

        let memory_type = MemoryType::from_raw(entry.entry_type);
        if memory_type.requires_page_alignment()
            && (entry.base & (PAGE_SIZE - 1) != 0 || entry.length & (PAGE_SIZE - 1) != 0)
        {
            return Err(match memory_type {
                MemoryType::Usable => MemoryMapError::MisalignedUsable,
                _ => MemoryMapError::MisalignedBootloaderReclaimable,
            });
        }

        let is_exclusive = memory_type.requires_page_alignment();
        if is_exclusive && self.maximum_previous_end > entry.base {
            return Err(MemoryMapError::ExclusiveRegionOverlap);
        }
        if self.previous_exclusive_end > entry.base {
            return Err(MemoryMapError::ExclusiveRegionOverlap);
        }

        self.summary.entries = self
            .summary
            .entries
            .checked_add(1)
            .ok_or(MemoryMapError::CountOverflow)?;

        if memory_type.is_immediately_usable() {
            self.summary.usable_entries += 1;
            let start = entry.base.max(LOWER_MEMORY_LIMIT);
            let aligned_start = align_up(start).ok_or(MemoryMapError::AddressOverflow)?;
            let aligned_end = align_down(end);
            if aligned_start < aligned_end {
                self.summary.allocatable_regions += 1;
                self.summary.allocatable_bytes = self
                    .summary
                    .allocatable_bytes
                    .checked_add(aligned_end - aligned_start)
                    .ok_or(MemoryMapError::UsableBytesOverflow)?;
            }
        }

        self.previous_base = Some(entry.base);
        self.maximum_previous_end = self.maximum_previous_end.max(end);
        if is_exclusive {
            self.previous_exclusive_end = end;
        }
        Ok(())
    }

    pub fn finish(self) -> Result<MemoryMapSummary, MemoryMapError> {
        if self.summary.entries == 0 {
            return Err(MemoryMapError::Empty);
        }
        Ok(self.summary)
    }
}

/// Validate a complete host-side slice using the same incremental rules as boot.
pub fn validate_memory_map(entries: &[MemoryMapEntry]) -> Result<MemoryMapSummary, MemoryMapError> {
    let mut validator = MemoryMapValidator::new();
    for entry in entries {
        validator.push(*entry)?;
    }
    validator.finish()
}

/// Visit page-aligned allocatable candidates after validation. This deliberately
/// excludes the first MiB and never reclaims ACPI or bootloader-owned memory.
pub fn for_each_allocatable_range(
    entries: &[MemoryMapEntry],
    mut visit: impl FnMut(PhysRange),
) -> Result<MemoryMapSummary, MemoryMapError> {
    let summary = validate_memory_map(entries)?;
    for entry in entries {
        if !MemoryType::from_raw(entry.entry_type).is_immediately_usable() {
            continue;
        }
        let end = entry
            .base
            .checked_add(entry.length)
            .ok_or(MemoryMapError::AddressOverflow)?;
        let start =
            align_up(entry.base.max(LOWER_MEMORY_LIMIT)).ok_or(MemoryMapError::AddressOverflow)?;
        let end = align_down(end);
        if start < end {
            visit(PhysRange {
                start: PhysAddr::new(start),
                end_exclusive: PhysAddr::new(end),
            });
        }
    }
    Ok(summary)
}

const fn align_down(value: u64) -> u64 {
    value & !(PAGE_SIZE - 1)
}

const fn align_up(value: u64) -> Option<u64> {
    match value.checked_add(PAGE_SIZE - 1) {
        Some(aligned) => Some(aligned & !(PAGE_SIZE - 1)),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(base: u64, length: u64, entry_type: u64) -> MemoryMapEntry {
        MemoryMapEntry {
            base,
            length,
            entry_type,
        }
    }

    #[test]
    fn address_types_round_trip_through_hhdm() {
        let hhdm = Hhdm::new(VirtAddr::new(0xffff_8000_0000_0000)).unwrap();
        let physical = PhysAddr::new(0x1234_5000);
        let virtual_address = hhdm.phys_to_virt(physical).unwrap();
        assert_eq!(hhdm.virt_to_phys(virtual_address), Ok(physical));
    }

    #[test]
    fn hhdm_rejects_noncanonical_or_unaligned_offset() {
        assert_eq!(
            Hhdm::new(VirtAddr::new(0x0000_8000_0000_0000)),
            Err(AddressError::NonCanonicalOffset)
        );
        assert_eq!(
            Hhdm::new(VirtAddr::new(0xffff_8000_0000_0001)),
            Err(AddressError::UnalignedOffset)
        );
    }

    #[test]
    fn hhdm_rejects_addition_overflow_and_noncanonical_result() {
        let hhdm = Hhdm::new(VirtAddr::new(0xffff_8000_0000_0000)).unwrap();
        assert_eq!(
            hhdm.phys_to_virt(PhysAddr::new(u64::MAX)),
            Err(AddressError::Overflow)
        );
        assert_eq!(
            hhdm.phys_to_virt(PhysAddr::new(0x0000_8000_0000_0000)),
            Err(AddressError::Overflow)
        );
    }

    #[test]
    fn hhdm_rejects_empty_or_overflowing_physical_ranges() {
        let hhdm = Hhdm::new(VirtAddr::new(0xffff_8000_0000_0000)).unwrap();
        assert_eq!(
            hhdm.phys_range_to_virt(PhysAddr::new(0x1000), 0),
            Err(AddressError::ZeroLength)
        );
        assert_eq!(
            hhdm.phys_range_to_virt(PhysAddr::new(u64::MAX - 0xfff), 0x2000),
            Err(AddressError::Overflow)
        );
    }

    #[test]
    fn hhdm_rejects_virtual_address_below_offset() {
        let hhdm = Hhdm::new(VirtAddr::new(0xffff_8000_0000_0000)).unwrap();
        assert_eq!(
            hhdm.virt_to_phys(VirtAddr::new(0x0000_7fff_ffff_f000)),
            Err(AddressError::AddressBelowHhdm)
        );
    }

    #[test]
    fn rejects_empty_map_and_zero_length() {
        assert_eq!(validate_memory_map(&[]), Err(MemoryMapError::Empty));
        assert_eq!(
            validate_memory_map(&[entry(0x100000, 0, 0)]),
            Err(MemoryMapError::ZeroLength)
        );
    }

    #[test]
    fn rejects_base_plus_length_overflow() {
        assert_eq!(
            validate_memory_map(&[entry(u64::MAX - 0xfff, 0x2000, 0)]),
            Err(MemoryMapError::AddressOverflow)
        );
    }

    #[test]
    fn rejects_unsorted_entries() {
        assert_eq!(
            validate_memory_map(&[entry(0x200000, 0x1000, 1), entry(0x100000, 0x1000, 1)]),
            Err(MemoryMapError::Unsorted)
        );
    }

    #[test]
    fn rejects_unaligned_usable_and_bootloader_reclaimable_entries() {
        assert_eq!(
            validate_memory_map(&[entry(0x100001, 0x2000, 0)]),
            Err(MemoryMapError::MisalignedUsable)
        );
        assert_eq!(
            validate_memory_map(&[entry(0x200000, 0x1001, 5)]),
            Err(MemoryMapError::MisalignedBootloaderReclaimable)
        );
    }

    #[test]
    fn rejects_usable_overlap_with_reserved_region() {
        assert_eq!(
            validate_memory_map(&[entry(0x100000, 0x3000, 1), entry(0x102000, 0x2000, 0)]),
            Err(MemoryMapError::ExclusiveRegionOverlap)
        );
    }

    #[test]
    fn rejects_reserved_region_overlapping_previous_usable_region() {
        assert_eq!(
            validate_memory_map(&[entry(0x100000, 0x3000, 0), entry(0x102000, 0x2000, 1)]),
            Err(MemoryMapError::ExclusiveRegionOverlap)
        );
    }

    #[test]
    fn rejects_bootloader_reclaimable_overlap_with_reserved_region() {
        assert_eq!(
            validate_memory_map(&[entry(0x100000, 0x3000, 5), entry(0x102000, 0x2000, 1)]),
            Err(MemoryMapError::ExclusiveRegionOverlap)
        );
    }

    #[test]
    fn rejects_duplicate_usable_entries() {
        assert_eq!(
            validate_memory_map(&[entry(0x100000, 0x2000, 0), entry(0x100000, 0x2000, 0)]),
            Err(MemoryMapError::ExclusiveRegionOverlap)
        );
    }

    #[test]
    fn permits_overlapping_nonusable_entries_but_never_allocates_them() {
        let entries = [
            entry(0x100000, 0x4000, 1),
            entry(0x102000, 0x4000, 3),
            entry(0x104000, 0x2000, 99),
        ];
        let summary = validate_memory_map(&entries).unwrap();
        assert_eq!(summary.allocatable_bytes, 0);
    }

    #[test]
    fn excludes_lower_megabyte_from_allocatable_ranges() {
        let entries = [entry(0, 0x20_0000, 0)];
        let mut observed = None;
        let summary = for_each_allocatable_range(&entries, |range| observed = Some(range)).unwrap();
        let range = observed.unwrap();
        assert_eq!(range.start.get(), LOWER_MEMORY_LIMIT);
        assert_eq!(range.end_exclusive.get(), 0x20_0000);
        assert_eq!(summary.allocatable_bytes, 0x10_0000);
    }

    #[test]
    fn keeps_disjoint_usable_ranges_separate_across_reserved_holes() {
        let entries = [
            entry(0x100000, 0x2000, 0),
            entry(0x102000, 0x2000, 1),
            entry(0x104000, 0x3000, 0),
        ];
        let mut ranges = [None, None];
        let mut count = 0usize;
        let summary = for_each_allocatable_range(&entries, |range| {
            ranges[count] = Some(range);
            count += 1;
        })
        .unwrap();

        assert_eq!(count, 2);
        assert_eq!(ranges[0].unwrap().start.get(), 0x100000);
        assert_eq!(ranges[0].unwrap().end_exclusive.get(), 0x102000);
        assert_eq!(ranges[1].unwrap().start.get(), 0x104000);
        assert_eq!(ranges[1].unwrap().end_exclusive.get(), 0x107000);
        assert_eq!(summary.allocatable_regions, 2);
        assert_eq!(summary.allocatable_bytes, 0x5000);
    }

    #[test]
    fn nonusable_types_are_never_allocatable() {
        let entries = [
            entry(0x100000, 0x1000, 2),
            entry(0x101000, 0x1000, 3),
            entry(0x102000, 0x1000, 4),
            entry(0x103000, 0x1000, 5),
            entry(0x104000, 0x1000, 6),
            entry(0x105000, 0x1000, 7),
            entry(0x106000, 0x1000, 8),
            entry(0x107000, 0x1000, 0xffff),
        ];
        let summary = validate_memory_map(&entries).unwrap();
        assert_eq!(summary.usable_entries, 0);
        assert_eq!(summary.allocatable_bytes, 0);
    }

    #[test]
    fn caps_untrusted_entry_count() {
        let mut validator = MemoryMapValidator::new();
        for index in 0..MAX_MEMORY_MAP_ENTRIES {
            validator
                .push(entry(0x100000 + (index as u64 * PAGE_SIZE), PAGE_SIZE, 1))
                .unwrap();
        }
        assert_eq!(
            validator.push(entry(
                0x100000 + (MAX_MEMORY_MAP_ENTRIES as u64 * PAGE_SIZE),
                PAGE_SIZE,
                1
            )),
            Err(MemoryMapError::TooManyEntries)
        );
    }
}
