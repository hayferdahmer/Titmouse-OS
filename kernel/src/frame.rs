//! Early physical frame allocator for validated Limine USABLE ranges.
//!
//! The allocator owns only complete 4-KiB frames. The caller supplies a
//! prevalidated, sorted set of USABLE regions and reserves bitmap storage at
//! the beginning of one such region before initialization.

use crate::memory::{AddressError, Hhdm, LOWER_MEMORY_LIMIT, PAGE_SIZE, PhysAddr, PhysRange};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct PhysFrame(PhysAddr);

impl PhysFrame {
    pub const fn start_address(self) -> PhysAddr {
        self.0
    }

    pub fn from_start_address(address: PhysAddr) -> Result<Self, FrameAllocatorError> {
        if address.get() & (PAGE_SIZE - 1) != 0 {
            return Err(FrameAllocatorError::UnalignedFrame);
        }
        Ok(Self(address))
    }
}

/// A page-aligned managed region and its bit offset in the compact bitmap.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameRegion {
    base: PhysAddr,
    frame_count: usize,
    bit_start: usize,
}

impl FrameRegion {
    pub const EMPTY: Self = Self {
        base: PhysAddr::new(0),
        frame_count: 0,
        bit_start: 0,
    };

    pub const fn new(base: PhysAddr, frame_count: usize) -> Self {
        Self {
            base,
            frame_count,
            bit_start: 0,
        }
    }

    pub const fn base(self) -> PhysAddr {
        self.base
    }
    pub const fn frame_count(self) -> usize {
        self.frame_count
    }
    pub const fn bit_start(self) -> usize {
        self.bit_start
    }

    fn byte_len(self) -> Result<u64, FrameAllocatorError> {
        let frames =
            u64::try_from(self.frame_count).map_err(|_| FrameAllocatorError::ArithmeticOverflow)?;
        frames
            .checked_mul(PAGE_SIZE)
            .ok_or(FrameAllocatorError::ArithmeticOverflow)
    }

    fn end_exclusive(self) -> Result<PhysAddr, FrameAllocatorError> {
        self.base
            .checked_add(self.byte_len()?)
            .ok_or(FrameAllocatorError::ArithmeticOverflow)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameAllocatorError {
    NoRegions,
    EmptyRegion,
    UnalignedRegion,
    BelowLowerMemoryLimit,
    UnsortedOrOverlappingRegions,
    InvalidMetadataRange,
    MetadataNotAtRegionStart,
    MetadataOutsideRegion,
    MetadataConsumesAllMemory,
    BitmapTooSmall,
    ArithmeticOverflow,
    UnalignedFrame,
    FrameNotManaged,
    DoubleFree,
    OutOfMemory,
    Address(AddressError),
    CorruptState,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FrameAllocatorStats {
    pub managed_frames: usize,
    pub free_frames: usize,
    pub allocated_frames: usize,
    pub regions: usize,
}

/// Single-core early allocator. Interrupts must remain disabled while used.
/// This type does not claim SMP safety.
pub struct FrameAllocator<'a> {
    regions: &'a [FrameRegion],
    bitmap: &'a mut [u64],
    total_frames: usize,
    free_frames: usize,
    cursor: usize,
}

impl<'a> FrameAllocator<'a> {
    /// Initialize a bitmap over sorted USABLE regions.
    ///
    /// The metadata range must be a page-aligned prefix of exactly one region.
    /// That prefix is removed from the managed set before any frame is free.
    /// Bitmap capacity may exceed the final number of managed frames because
    /// its size is normally calculated before the metadata prefix is removed.
    pub fn initialize(
        regions: &'a mut [FrameRegion],
        bitmap: &'a mut [u64],
        metadata: PhysRange,
    ) -> Result<Self, FrameAllocatorError> {
        if regions.is_empty() {
            return Err(FrameAllocatorError::NoRegions);
        }
        if metadata.is_empty()
            || metadata.start.get() & (PAGE_SIZE - 1) != 0
            || metadata.end_exclusive.get() & (PAGE_SIZE - 1) != 0
        {
            return Err(FrameAllocatorError::InvalidMetadataRange);
        }

        let mut previous_end = None;
        let mut metadata_index = None;
        for (index, region) in regions.iter().copied().enumerate() {
            if region.frame_count == 0 {
                return Err(FrameAllocatorError::EmptyRegion);
            }
            if region.base.get() < LOWER_MEMORY_LIMIT {
                return Err(FrameAllocatorError::BelowLowerMemoryLimit);
            }
            if region.base.get() & (PAGE_SIZE - 1) != 0 {
                return Err(FrameAllocatorError::UnalignedRegion);
            }
            if previous_end.is_some_and(|end| end > region.base.get()) {
                return Err(FrameAllocatorError::UnsortedOrOverlappingRegions);
            }
            let end = region.end_exclusive()?;
            previous_end = Some(end.get());

            if metadata.start == region.base {
                if metadata.end_exclusive.get() > end.get() {
                    return Err(FrameAllocatorError::MetadataOutsideRegion);
                }
                metadata_index = Some(index);
            } else if metadata.start.get() > region.base.get() && metadata.start.get() < end.get() {
                return Err(FrameAllocatorError::MetadataNotAtRegionStart);
            }
        }

        let index = metadata_index.ok_or(FrameAllocatorError::MetadataNotAtRegionStart)?;
        let metadata_frames = usize::try_from(metadata.len() / PAGE_SIZE)
            .map_err(|_| FrameAllocatorError::ArithmeticOverflow)?;
        if metadata.len() % PAGE_SIZE != 0 || metadata_frames == 0 {
            return Err(FrameAllocatorError::InvalidMetadataRange);
        }
        if metadata_frames > regions[index].frame_count {
            return Err(FrameAllocatorError::MetadataOutsideRegion);
        }

        let mut active_regions = regions.len();
        if metadata_frames == regions[index].frame_count {
            for move_index in index..regions.len() - 1 {
                regions[move_index] = regions[move_index + 1];
            }
            let last_index = regions.len() - 1;
            regions[last_index] = FrameRegion::EMPTY;
            active_regions -= 1;
        } else {
            regions[index].base = metadata.end_exclusive;
            regions[index].frame_count -= metadata_frames;
        }

        if active_regions == 0 {
            return Err(FrameAllocatorError::MetadataConsumesAllMemory);
        }

        let mut total_frames = 0usize;
        for region in regions.iter_mut().take(active_regions) {
            region.bit_start = total_frames;
            total_frames = total_frames
                .checked_add(region.frame_count)
                .ok_or(FrameAllocatorError::ArithmeticOverflow)?;
        }
        if total_frames == 0 {
            return Err(FrameAllocatorError::MetadataConsumesAllMemory);
        }

        let bitmap_words = total_frames
            .checked_add(63)
            .ok_or(FrameAllocatorError::ArithmeticOverflow)?
            / 64;
        if bitmap.len() < bitmap_words {
            return Err(FrameAllocatorError::BitmapTooSmall);
        }

        let bitmap_capacity_bytes = u64::try_from(bitmap.len())
            .map_err(|_| FrameAllocatorError::ArithmeticOverflow)?
            .checked_mul(core::mem::size_of::<u64>() as u64)
            .ok_or(FrameAllocatorError::ArithmeticOverflow)?;
        if metadata.len() < bitmap_capacity_bytes {
            return Err(FrameAllocatorError::InvalidMetadataRange);
        }

        bitmap.fill(0);
        let remainder = total_frames % 64;
        if remainder != 0 {
            bitmap[bitmap_words - 1] |= !((1u64 << remainder) - 1);
        }

        Ok(Self {
            regions: &regions[..active_regions],
            bitmap,
            total_frames,
            free_frames: total_frames,
            cursor: 0,
        })
    }

    pub fn stats(&self) -> FrameAllocatorStats {
        FrameAllocatorStats {
            managed_frames: self.total_frames,
            free_frames: self.free_frames,
            allocated_frames: self.total_frames - self.free_frames,
            regions: self.regions.len(),
        }
    }

    pub fn contains_frame(&self, frame: PhysFrame) -> bool {
        self.index_of(frame).is_ok()
    }

    /// Reserve a frame, zero all 4096 bytes through HHDM, then return ownership.
    pub fn alloc_zeroed_frame(&mut self, hhdm: Hhdm) -> Result<PhysFrame, FrameAllocatorError> {
        self.allocate_with_zeroer(|frame| zero_frame(frame, hhdm))
    }

    /// Free a frame whose bitmap bit is currently allocated in the managed USABLE set.
    ///
    /// The one-bit state detects an already-free bit, but it is not an owner or generation
    /// token: a stale handle cannot be distinguished from the current allocation of that frame.
    pub fn free_frame(&mut self, frame: PhysFrame) -> Result<(), FrameAllocatorError> {
        let index = self.index_of(frame)?;
        let word = index / 64;
        let mask = 1u64 << (index % 64);
        if self.bitmap[word] & mask == 0 {
            return Err(FrameAllocatorError::DoubleFree);
        }
        if self.free_frames >= self.total_frames {
            return Err(FrameAllocatorError::CorruptState);
        }
        self.bitmap[word] &= !mask;
        self.free_frames = self
            .free_frames
            .checked_add(1)
            .ok_or(FrameAllocatorError::CorruptState)?;
        // Revisit a just-freed frame first. This makes reuse deterministic.
        self.cursor = index;
        Ok(())
    }

    fn allocate_with_zeroer(
        &mut self,
        mut zeroer: impl FnMut(PhysFrame) -> Result<(), AddressError>,
    ) -> Result<PhysFrame, FrameAllocatorError> {
        let frame = self.reserve_next()?;
        // If zeroing fails, the frame remains allocated and is never exposed.
        zeroer(frame).map_err(FrameAllocatorError::Address)?;
        Ok(frame)
    }

    fn reserve_next(&mut self) -> Result<PhysFrame, FrameAllocatorError> {
        if self.free_frames == 0 {
            return Err(FrameAllocatorError::OutOfMemory);
        }

        let until_wrap = self.total_frames - self.cursor;
        for scanned in 0..self.total_frames {
            let index = if scanned >= until_wrap {
                scanned - until_wrap
            } else {
                self.cursor + scanned
            };
            let word = index / 64;
            let mask = 1u64 << (index % 64);
            if self.bitmap[word] & mask == 0 {
                let frame = self.frame_at(index)?;
                self.bitmap[word] |= mask;
                self.free_frames -= 1;
                self.cursor = if index + 1 == self.total_frames {
                    0
                } else {
                    index + 1
                };
                return Ok(frame);
            }
        }
        Err(FrameAllocatorError::CorruptState)
    }

    fn frame_at(&self, index: usize) -> Result<PhysFrame, FrameAllocatorError> {
        if index >= self.total_frames {
            return Err(FrameAllocatorError::CorruptState);
        }
        for region in self.regions {
            let end_index = region
                .bit_start
                .checked_add(region.frame_count)
                .ok_or(FrameAllocatorError::ArithmeticOverflow)?;
            if index >= region.bit_start && index < end_index {
                let local = index - region.bit_start;
                let local_bytes = u64::try_from(local)
                    .map_err(|_| FrameAllocatorError::ArithmeticOverflow)?
                    .checked_mul(PAGE_SIZE)
                    .ok_or(FrameAllocatorError::ArithmeticOverflow)?;
                let address = region
                    .base
                    .checked_add(local_bytes)
                    .ok_or(FrameAllocatorError::ArithmeticOverflow)?;
                return Ok(PhysFrame(address));
            }
        }
        Err(FrameAllocatorError::CorruptState)
    }

    fn index_of(&self, frame: PhysFrame) -> Result<usize, FrameAllocatorError> {
        let address = frame.start_address().get();
        if address & (PAGE_SIZE - 1) != 0 {
            return Err(FrameAllocatorError::UnalignedFrame);
        }
        for region in self.regions {
            let end = region.end_exclusive()?.get();
            if address >= region.base.get() && address < end {
                let offset = address - region.base.get();
                let local = usize::try_from(offset / PAGE_SIZE)
                    .map_err(|_| FrameAllocatorError::ArithmeticOverflow)?;
                return region
                    .bit_start
                    .checked_add(local)
                    .ok_or(FrameAllocatorError::ArithmeticOverflow);
            }
        }
        Err(FrameAllocatorError::FrameNotManaged)
    }
}

fn zero_frame(frame: PhysFrame, hhdm: Hhdm) -> Result<(), AddressError> {
    let (start, end) = hhdm.phys_range_to_virt(frame.start_address(), PAGE_SIZE)?;
    if start.get() & (PAGE_SIZE - 1) != 0 || end.get() - start.get() != PAGE_SIZE {
        return Err(AddressError::NonCanonicalResult);
    }
    // SAFETY: The caller supplies a frame from validated USABLE memory.
    // HHDM arithmetic and the full 4-KiB range were checked above. Limine's
    // HHDM mapping remains active until M1.4b replaces it.
    unsafe {
        core::ptr::write_bytes(start.get() as *mut u8, 0, PAGE_SIZE as usize);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(base: u64, frames: usize) -> FrameRegion {
        FrameRegion::new(PhysAddr::new(base), frames)
    }

    fn metadata(base: u64, frames: u64) -> PhysRange {
        PhysRange {
            start: PhysAddr::new(base),
            end_exclusive: PhysAddr::new(base + frames * PAGE_SIZE),
        }
    }

    #[test]
    fn metadata_prefix_is_removed_and_regions_get_compact_bit_offsets() {
        let mut regions = [region(0x10_0000, 4), region(0x20_0000, 3)];
        let mut bitmap = [u64::MAX; 1];
        let allocator =
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).unwrap();

        assert_eq!(
            allocator.stats(),
            FrameAllocatorStats {
                managed_frames: 6,
                free_frames: 6,
                allocated_frames: 0,
                regions: 2,
            }
        );
        assert_eq!(allocator.regions[0].base.get(), 0x10_1000);
        assert_eq!(allocator.regions[0].bit_start, 0);
        assert_eq!(allocator.regions[1].base.get(), 0x20_0000);
        assert_eq!(allocator.regions[1].bit_start, 3);
    }

    #[test]
    fn allocator_allocates_each_frame_once_then_reports_exhaustion() {
        let mut regions = [region(0x10_0000, 4)];
        let mut bitmap = [0u64; 1];
        let mut allocator =
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).unwrap();

        let mut observed = [0u64; 3];
        for slot in &mut observed {
            *slot = allocator
                .allocate_with_zeroer(|_| Ok(()))
                .unwrap()
                .start_address()
                .get();
        }
        assert_eq!(observed, [0x10_1000, 0x10_2000, 0x10_3000]);
        assert_eq!(
            allocator.allocate_with_zeroer(|_| Ok(())),
            Err(FrameAllocatorError::OutOfMemory)
        );
    }

    #[test]
    fn rejects_double_free_and_frames_outside_managed_regions() {
        let mut regions = [region(0x10_0000, 3)];
        let mut bitmap = [0u64; 1];
        let mut allocator =
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).unwrap();

        let allocated = allocator.allocate_with_zeroer(|_| Ok(())).unwrap();
        allocator.free_frame(allocated).unwrap();
        assert_eq!(
            allocator.free_frame(allocated),
            Err(FrameAllocatorError::DoubleFree)
        );
        let metadata_frame = PhysFrame::from_start_address(PhysAddr::new(0x10_0000)).unwrap();
        assert_eq!(
            allocator.free_frame(metadata_frame),
            Err(FrameAllocatorError::FrameNotManaged)
        );
        let unknown_frame = PhysFrame::from_start_address(PhysAddr::new(0x50_0000)).unwrap();
        assert_eq!(
            allocator.free_frame(unknown_frame),
            Err(FrameAllocatorError::FrameNotManaged)
        );
        let unaligned_frame = PhysFrame(PhysAddr::new(0x10_1001));
        assert_eq!(
            allocator.free_frame(unaligned_frame),
            Err(FrameAllocatorError::UnalignedFrame)
        );
    }

    #[test]
    fn reallocation_zeroes_the_previous_owners_pattern() {
        let mut regions = [region(0x10_0000, 2)];
        let mut bitmap = [0u64; 1];
        let mut allocator =
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).unwrap();
        let mut backing = [0xa5u8; PAGE_SIZE as usize];

        let first = allocator
            .allocate_with_zeroer(|_| {
                backing.fill(0);
                Ok(())
            })
            .unwrap();
        assert!(backing.iter().all(|byte| *byte == 0));
        backing.fill(0x5a);
        allocator.free_frame(first).unwrap();

        let second = allocator
            .allocate_with_zeroer(|_| {
                backing.fill(0);
                Ok(())
            })
            .unwrap();
        assert_eq!(second, first);
        assert!(backing.iter().all(|byte| *byte == 0));
    }

    #[test]
    fn failed_zeroing_quarantines_the_frame_instead_of_returning_it() {
        let mut regions = [region(0x10_0000, 2)];
        let mut bitmap = [0u64; 1];
        let mut allocator =
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).unwrap();

        assert_eq!(
            allocator.allocate_with_zeroer(|_| Err(AddressError::Overflow)),
            Err(FrameAllocatorError::Address(AddressError::Overflow))
        );
        assert_eq!(allocator.stats().allocated_frames, 1);
        assert_eq!(
            allocator.allocate_with_zeroer(|_| Ok(())),
            Err(FrameAllocatorError::OutOfMemory)
        );
    }

    #[test]
    fn rejects_overlapping_regions_and_invalid_metadata() {
        let mut overlapping = [region(0x10_0000, 3), region(0x10_2000, 2)];
        let mut bitmap = [0u64; 1];
        assert_eq!(
            FrameAllocator::initialize(&mut overlapping, &mut bitmap, metadata(0x10_0000, 1)).err(),
            Some(FrameAllocatorError::UnsortedOrOverlappingRegions)
        );

        let mut regions = [region(0x10_0000, 3)];
        assert_eq!(
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_1000, 1)).err(),
            Some(FrameAllocatorError::MetadataNotAtRegionStart)
        );
    }

    #[test]
    fn rejects_any_region_below_the_project_lower_memory_limit() {
        let mut regions = [region(0, 512)];
        let mut bitmap = [0u64; 8];
        assert_eq!(
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0, 1)).err(),
            Some(FrameAllocatorError::BelowLowerMemoryLimit)
        );
    }

    #[test]
    fn allocations_walk_fragmented_regions_without_allocating_holes() {
        let mut regions = [region(0x10_0000, 2), region(0x30_0000, 2)];
        let mut bitmap = [0u64; 1];
        let mut allocator =
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).unwrap();

        let first = allocator.allocate_with_zeroer(|_| Ok(())).unwrap();
        let second = allocator.allocate_with_zeroer(|_| Ok(())).unwrap();
        let third = allocator.allocate_with_zeroer(|_| Ok(())).unwrap();
        assert_eq!(first.start_address().get(), 0x10_1000);
        assert_eq!(second.start_address().get(), 0x30_0000);
        assert_eq!(third.start_address().get(), 0x30_1000);

        let hole = PhysFrame::from_start_address(PhysAddr::new(0x20_0000)).unwrap();
        assert_eq!(
            allocator.free_frame(hole),
            Err(FrameAllocatorError::FrameNotManaged)
        );
    }

    #[test]
    fn rejects_metadata_that_cannot_back_the_supplied_bitmap_slice() {
        let mut regions = [region(0x10_0000, 4)];
        let mut bitmap = [0u64; 1024];
        assert_eq!(
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).err(),
            Some(FrameAllocatorError::InvalidMetadataRange)
        );
    }

    #[test]
    fn rejects_bitmap_capacity_smaller_than_managed_frame_count() {
        let mut regions = [region(0x10_0000, 70)];
        let mut bitmap = [0u64; 1];
        assert_eq!(
            FrameAllocator::initialize(&mut regions, &mut bitmap, metadata(0x10_0000, 1)).err(),
            Some(FrameAllocatorError::BitmapTooSmall)
        );
    }
}
