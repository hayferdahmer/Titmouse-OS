#![no_std]
#![no_main]

#[cfg(target_os = "none")]
core::arch::global_asm!(
    include_str!("entry.S"),
    force_bad_stack = const cfg!(feature = "test-entry-bad-stack") as usize
);

#[cfg(any(
    all(feature = "fault-test-bp", feature = "fault-test-pf"),
    all(feature = "fault-test-bp", feature = "fault-test-df"),
    all(feature = "fault-test-pf", feature = "fault-test-df")
))]
compile_error!("fault-test-bp, fault-test-pf and fault-test-df must be built as separate images");
#[cfg(all(
    feature = "test-entry-bad-stack",
    any(
        feature = "fault-test-bp",
        feature = "fault-test-pf",
        feature = "fault-test-df"
    )
))]
compile_error!("test-entry-bad-stack must be built as an isolated image");

use core::mem::align_of;
use core::panic::PanicInfo;
use core::ptr::{self, NonNull};
use core::slice;

use kernel::boot_state::BOOT_STATE;
use kernel::frame::{FrameAllocator, FrameRegion, PhysFrame};
use kernel::limine;
use kernel::memory::{
    Hhdm, LOWER_MEMORY_LIMIT, MAX_MEMORY_MAP_ENTRIES, MemoryMapValidator, MemoryType, PAGE_SIZE,
    PhysAddr, PhysRange, VirtAddr,
};
mod gdt_init;
mod serial;

static mut FRAME_REGIONS: [FrameRegion; MAX_MEMORY_MAP_ENTRIES] =
    [FrameRegion::EMPTY; MAX_MEMORY_MAP_ENTRIES];

/// Read a Limine response pointer after checking its HHDM provenance and alignment.
/// The field itself is in the kernel image; the pointer value must refer to HHDM.
unsafe fn read_hhdm_pointer<T>(field: *const *mut T, hhdm: Hhdm) -> Option<NonNull<T>> {
    // SAFETY: Caller passes a field in a live request/response structure.
    let raw = unsafe { ptr::read_volatile(field) };
    let pointer = NonNull::new(raw)?;
    let address = pointer.as_ptr() as usize;

    if address % align_of::<T>() != 0 {
        return None;
    }
    let physical = hhdm.virt_to_phys(VirtAddr::new(address as u64)).ok()?;
    let (checked_start, _) = hhdm
        .phys_range_to_virt(physical, core::mem::size_of::<T>() as u64)
        .ok()?;
    if checked_start.get() != address as u64 {
        return None;
    }

    Some(pointer)
}

/// The first HHDM response cannot be checked against its offset until the
/// response itself has been read. Check its address shape first, then verify
/// that it is inside the resulting HHDM.
unsafe fn read_initial_response<T>(field: *const *mut T) -> Option<NonNull<T>> {
    // SAFETY: Limine populates this request field before transferring control.
    let raw = unsafe { ptr::read_volatile(field) };
    let pointer = NonNull::new(raw)?;
    let address = pointer.as_ptr() as usize;
    let virtual_address = VirtAddr::new(address as u64);
    let object_size = core::mem::size_of::<T>();
    let end = address.checked_add(object_size)?;
    let last_byte = end.checked_sub(1)?;

    if !virtual_address.is_canonical()
        || address < 0xffff_8000_0000_0000
        || address % align_of::<T>() != 0
        || !VirtAddr::new(last_byte as u64).is_canonical()
        || last_byte < 0xffff_8000_0000_0000
    {
        return None;
    }

    Some(pointer)
}

/// Read a scalar field from a validated response using a volatile load.
unsafe fn read_u64_field(field: *const u64) -> u64 {
    // SAFETY: Caller forms this field pointer from a validated response pointer.
    unsafe { ptr::read_volatile(field) }
}

fn validate_base_revision() -> bool {
    // SAFETY: addr_of! forms a raw field pointer without creating a reference
    // to the mutable static; Limine may have changed this value before handoff.
    let revision_field = unsafe { ptr::addr_of!(limine::BASE_REVISION_REQUEST.revision) };
    unsafe { ptr::read_volatile(revision_field) == 0 }
}

fn validate_memory_map(hhdm: Hhdm) -> Option<usize> {
    let mut usable_range_count = 0usize;
    // SAFETY: Limine populated this response pointer before transferring control.
    let response =
        unsafe { read_hhdm_pointer(ptr::addr_of!(limine::MEMORY_MAP_REQUEST.response), hhdm) };
    let Some(response) = response else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_RESPONSE\n");
        return None;
    };

    // SAFETY: response passed HHDM provenance and full-range validation.
    let response_revision = unsafe { read_u64_field(ptr::addr_of!((*response.as_ptr()).revision)) };
    if response_revision != 0 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_REVISION\n");
        return None;
    }
    let entry_count = unsafe { read_u64_field(ptr::addr_of!((*response.as_ptr()).entry_count)) };
    if entry_count == 0 || entry_count > MAX_MEMORY_MAP_ENTRIES as u64 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_COUNT\n");
        return None;
    }

    // SAFETY: Form a raw field pointer from the validated response object.
    let entries_field = unsafe { ptr::addr_of!((*response.as_ptr()).entries) };
    // SAFETY: Read the loader-populated pointer without assuming its null initializer.
    let entries_raw = unsafe { ptr::read_volatile(entries_field) };
    let Some(entries) = NonNull::new(entries_raw) else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ENTRIES\n");
        return None;
    };

    let entries_address = entries.as_ptr() as usize;
    let Some(entries_bytes) =
        (entry_count as usize).checked_mul(core::mem::size_of::<*mut limine::MemoryMapEntry>())
    else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_OVERFLOW\n");
        return None;
    };
    let Some(entries_end) = entries_address.checked_add(entries_bytes) else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_OVERFLOW\n");
        return None;
    };
    if entries_address % align_of::<*mut limine::MemoryMapEntry>() != 0 || entries_bytes == 0 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_ALIGNMENT\n");
        return None;
    }

    let physical_start = match hhdm.virt_to_phys(VirtAddr::new(entries_address as u64)) {
        Ok(address) => address,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_HHDM\n");
            return None;
        }
    };
    let Ok((expected_start, expected_end)) =
        hhdm.phys_range_to_virt(physical_start, entries_bytes as u64)
    else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_RANGE\n");
        return None;
    };
    if expected_start.get() != entries_address as u64 || expected_end.get() != entries_end as u64 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_RANGE\n");
        return None;
    }

    let mut validator = MemoryMapValidator::new();
    for index in 0..entry_count as usize {
        let Some(slot_offset) =
            index.checked_mul(core::mem::size_of::<*mut limine::MemoryMapEntry>())
        else {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_SLOT_OVERFLOW\n");
            return None;
        };
        let Some(slot_address) = entries_address.checked_add(slot_offset) else {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_SLOT_OVERFLOW\n");
            return None;
        };
        let slot = slot_address as *const *mut limine::MemoryMapEntry;

        // SAFETY: The entire pointer array range was checked for overflow,
        // alignment and HHDM linearity; index is bounded by entry_count.
        let raw_entry = unsafe { ptr::read_volatile(slot) };
        let Some(entry_pointer) = NonNull::new(raw_entry) else {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_NULL_ENTRY\n");
            return None;
        };
        let entry_address = entry_pointer.as_ptr() as usize;
        if entry_address % align_of::<limine::MemoryMapEntry>() != 0
            || !hhdm_range_is_valid(entry_pointer.as_ptr(), hhdm)
        {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_ENTRY_POINTER\n");
            return None;
        }

        // SAFETY: Limine guarantees non-null response pointers refer to mapped
        // HHDM data. The pointer was checked for canonicality and alignment.
        let entry = unsafe { ptr::read_volatile(entry_pointer.as_ptr()) };
        if validator.push(entry).is_err() {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_INVALID_ENTRY\n");
            return None;
        }
        if MemoryType::from_raw(entry.entry_type).is_immediately_usable() {
            let Some(entry_end) = entry.base.checked_add(entry.length) else {
                serial::write_str("TITMOUSE_ERROR:MEMMAP_RANGE_OVERFLOW\n");
                return None;
            };
            let range_start = entry.base.max(LOWER_MEMORY_LIMIT);
            if range_start < entry_end {
                let frame_count = match usize::try_from((entry_end - range_start) / PAGE_SIZE) {
                    Ok(count) if count > 0 => count,
                    _ => {
                        serial::write_str("TITMOUSE_ERROR:MEMMAP_FRAME_COUNT\n");
                        return None;
                    }
                };
                if usable_range_count >= MAX_MEMORY_MAP_ENTRIES {
                    serial::write_str("TITMOUSE_ERROR:FRAME_REGION_LIMIT\n");
                    return None;
                }
                let descriptor = FrameRegion::new(PhysAddr::new(range_start), frame_count);
                // SAFETY: index is bounded by the validated Limine entry count;
                // this static scratch array is only used during single-core boot.
                unsafe {
                    ptr::addr_of_mut!(FRAME_REGIONS[usable_range_count]).write(descriptor);
                }
                usable_range_count += 1;
            }
        }
    }

    let Ok(summary) = validator.finish() else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_EMPTY\n");
        return None;
    };

    serial::write_str("TITMOUSE_MEMMAP_OK entries=");
    serial::write_u64(summary.entries as u64);
    serial::write_str(" usable=");
    serial::write_u64(summary.usable_entries as u64);
    serial::write_str(" allocatable_bytes=");
    serial::write_u64(summary.allocatable_bytes);
    serial::write_str("\n");
    Some(usable_range_count)
}

fn hhdm_range_is_valid<T>(pointer: *mut T, hhdm: Hhdm) -> bool {
    let address = pointer as usize;
    let Ok(physical) = hhdm.virt_to_phys(VirtAddr::new(address as u64)) else {
        return false;
    };
    hhdm.phys_range_to_virt(physical, core::mem::size_of::<T>() as u64)
        .is_ok_and(|(start, _)| start.get() == address as u64)
}

fn validate_boot_responses() -> Option<(Hhdm, usize)> {
    // SAFETY: Limine populates these response pointers before handoff.
    let hhdm_response =
        unsafe { read_initial_response(ptr::addr_of!(limine::HHDM_REQUEST.response)) };
    let Some(hhdm_response) = hhdm_response else {
        serial::write_str("TITMOUSE_ERROR:HHDM_RESPONSE\n");
        return None;
    };
    let paging_mode_response =
        unsafe { read_initial_response(ptr::addr_of!(limine::PAGING_MODE_REQUEST.response)) };
    let Some(paging_mode_response) = paging_mode_response else {
        serial::write_str("TITMOUSE_ERROR:PAGING_MODE_RESPONSE\n");
        return None;
    };

    // SAFETY: HHDM response pointer is canonical/aligned; protocol defines it
    // as a mapped HHDM pointer. Its offset is needed to validate both objects.
    let hhdm_revision =
        unsafe { read_u64_field(ptr::addr_of!((*hhdm_response.as_ptr()).revision)) };
    let hhdm_offset = unsafe { read_u64_field(ptr::addr_of!((*hhdm_response.as_ptr()).offset)) };
    if hhdm_revision != 0 {
        serial::write_str("TITMOUSE_ERROR:HHDM_REVISION\n");
        return None;
    }
    let hhdm = match Hhdm::new(VirtAddr::new(hhdm_offset)) {
        Ok(hhdm) => hhdm,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:HHDM_OFFSET\n");
            return None;
        }
    };

    if !hhdm_range_is_valid(hhdm_response.as_ptr(), hhdm)
        || !hhdm_range_is_valid(paging_mode_response.as_ptr(), hhdm)
    {
        serial::write_str("TITMOUSE_ERROR:BOOT_RESPONSE_RANGE\n");
        return None;
    }

    // SAFETY: Paging mode response is now validated as a complete HHDM object.
    let paging_revision =
        unsafe { read_u64_field(ptr::addr_of!((*paging_mode_response.as_ptr()).revision)) };
    let paging_mode =
        unsafe { read_u64_field(ptr::addr_of!((*paging_mode_response.as_ptr()).mode)) };
    if paging_revision != 0 {
        serial::write_str("TITMOUSE_ERROR:PAGING_MODE_REVISION\n");
        return None;
    }
    if paging_mode != 0 {
        serial::write_str("TITMOUSE_ERROR:PAGING_MODE_UNSUPPORTED\n");
        return None;
    }

    serial::write_str("TITMOUSE_HHDM_OK offset=");
    serial::write_u64(hhdm.offset().get());
    serial::write_str("\n");
    serial::write_str("TITMOUSE_PAGING_MODE_4LVL\n");
    validate_memory_map(hhdm).map(|regions| (hhdm, regions))
}

fn frame_is_zeroed(frame: PhysFrame, hhdm: Hhdm) -> bool {
    let Ok((start, end)) = hhdm.phys_range_to_virt(frame.start_address(), PAGE_SIZE) else {
        return false;
    };
    if end.get() - start.get() != PAGE_SIZE {
        return false;
    }
    let pointer = start.get() as *const u8;
    for offset in 0..PAGE_SIZE as usize {
        // SAFETY: This frame was returned by the allocator after HHDM range checks.
        if unsafe { ptr::read_volatile(pointer.add(offset)) } != 0 {
            return false;
        }
    }
    true
}

fn fill_frame(frame: PhysFrame, hhdm: Hhdm, value: u8) -> bool {
    let Ok((start, end)) = hhdm.phys_range_to_virt(frame.start_address(), PAGE_SIZE) else {
        return false;
    };
    if end.get() - start.get() != PAGE_SIZE {
        return false;
    }
    // SAFETY: This frame is currently owned by the single-core allocator test.
    unsafe { ptr::write_bytes(start.get() as *mut u8, value, PAGE_SIZE as usize) };
    true
}

fn initialize_frame_allocator(hhdm: Hhdm, region_count: usize) -> Option<FrameAllocator<'static>> {
    if region_count == 0 || region_count > MAX_MEMORY_MAP_ENTRIES {
        serial::write_str("TITMOUSE_ERROR:FRAME_NO_USABLE_REGIONS\n");
        return None;
    }

    // SAFETY: Descriptors were populated by the validated memory-map pass.
    // Interrupts are disabled and this is the only mutable view.
    let region_pointer = ptr::addr_of_mut!(FRAME_REGIONS).cast::<FrameRegion>();
    let regions: &'static mut [FrameRegion] =
        unsafe { slice::from_raw_parts_mut(region_pointer, region_count) };

    let mut total_candidate_frames = 0usize;
    for region in regions.iter() {
        let Some(next) = total_candidate_frames.checked_add(region.frame_count()) else {
            serial::write_str("TITMOUSE_ERROR:FRAME_COUNT_OVERFLOW\n");
            return None;
        };
        total_candidate_frames = next;
    }
    if total_candidate_frames == 0 {
        serial::write_str("TITMOUSE_ERROR:FRAME_NO_CANDIDATES\n");
        return None;
    }

    // Calculate capacity before reserving metadata. This overestimates the
    // final managed frame count, so it cannot under-size the bitmap.
    let Some(bitmap_words) = total_candidate_frames.checked_add(63).map(|n| n / 64) else {
        serial::write_str("TITMOUSE_ERROR:FRAME_BITMAP_SIZE\n");
        return None;
    };
    let Some(bitmap_bytes) = bitmap_words.checked_mul(core::mem::size_of::<u64>()) else {
        serial::write_str("TITMOUSE_ERROR:FRAME_BITMAP_SIZE\n");
        return None;
    };
    let Some(bitmap_bytes_u64) = u64::try_from(bitmap_bytes).ok() else {
        serial::write_str("TITMOUSE_ERROR:FRAME_BITMAP_SIZE\n");
        return None;
    };
    let Some(metadata_bytes) = bitmap_bytes_u64
        .checked_add(PAGE_SIZE - 1)
        .map(|bytes| bytes & !(PAGE_SIZE - 1))
    else {
        serial::write_str("TITMOUSE_ERROR:FRAME_METADATA_SIZE\n");
        return None;
    };
    if metadata_bytes == 0 {
        serial::write_str("TITMOUSE_ERROR:FRAME_METADATA_SIZE\n");
        return None;
    }

    let mut metadata_start = None;
    for region in regions.iter() {
        let Some(region_bytes) = u64::try_from(region.frame_count())
            .ok()
            .and_then(|frames| frames.checked_mul(PAGE_SIZE))
        else {
            serial::write_str("TITMOUSE_ERROR:FRAME_REGION_SIZE\n");
            return None;
        };
        if region_bytes >= metadata_bytes {
            metadata_start = Some(region.base());
            break;
        }
    }
    let Some(metadata_base) = metadata_start else {
        serial::write_str("TITMOUSE_ERROR:FRAME_METADATA_NO_FIT\n");
        return None;
    };
    let Some(metadata_end) = metadata_base.checked_add(metadata_bytes) else {
        serial::write_str("TITMOUSE_ERROR:FRAME_METADATA_OVERFLOW\n");
        return None;
    };
    let metadata = PhysRange {
        start: metadata_base,
        end_exclusive: metadata_end,
    };
    let Ok((metadata_virtual, metadata_virtual_end)) =
        hhdm.phys_range_to_virt(metadata.start, metadata.len())
    else {
        serial::write_str("TITMOUSE_ERROR:FRAME_METADATA_HHDM\n");
        return None;
    };
    if metadata_virtual.get() & (core::mem::align_of::<u64>() as u64 - 1) != 0
        || metadata_virtual_end.get() - metadata_virtual.get() != metadata_bytes
    {
        serial::write_str("TITMOUSE_ERROR:FRAME_METADATA_ALIGNMENT\n");
        return None;
    }

    // SAFETY: The bitmap backing range is inside validated USABLE memory,
    // removed from the managed set, and mapped by the active Limine HHDM.
    let bitmap: &'static mut [u64] =
        unsafe { slice::from_raw_parts_mut(metadata_virtual.get() as *mut u64, bitmap_words) };
    let mut allocator = match FrameAllocator::initialize(regions, bitmap, metadata) {
        Ok(allocator) => allocator,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:FRAME_ALLOCATOR_INIT\n");
            return None;
        }
    };

    let first = match allocator.alloc_zeroed_frame(hhdm) {
        Ok(frame) => frame,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:FRAME_ALLOC_FIRST\n");
            return None;
        }
    };
    let second = match allocator.alloc_zeroed_frame(hhdm) {
        Ok(frame) => frame,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:FRAME_ALLOC_SECOND\n");
            return None;
        }
    };
    let third = match allocator.alloc_zeroed_frame(hhdm) {
        Ok(frame) => frame,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:FRAME_ALLOC_THIRD\n");
            return None;
        }
    };

    if !allocator.contains_frame(first)
        || !allocator.contains_frame(second)
        || !allocator.contains_frame(third)
        || !frame_is_zeroed(first, hhdm)
        || !frame_is_zeroed(second, hhdm)
        || !frame_is_zeroed(third, hhdm)
    {
        serial::write_str("TITMOUSE_ERROR:FRAME_ZERO_OR_OWNERSHIP\n");
        return None;
    }

    if !fill_frame(first, hhdm, 0xa5) || allocator.free_frame(first).is_err() {
        serial::write_str("TITMOUSE_ERROR:FRAME_FREE_PATTERN\n");
        return None;
    }
    let reused = match allocator.alloc_zeroed_frame(hhdm) {
        Ok(frame) => frame,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:FRAME_REALLOC\n");
            return None;
        }
    };
    if reused != first || !frame_is_zeroed(reused, hhdm) {
        serial::write_str("TITMOUSE_ERROR:FRAME_REZERO\n");
        return None;
    }

    if allocator.free_frame(reused).is_err()
        || allocator.free_frame(second).is_err()
        || allocator.free_frame(third).is_err()
    {
        serial::write_str("TITMOUSE_ERROR:FRAME_CLEANUP\n");
        return None;
    }

    let stats = allocator.stats();
    if stats.allocated_frames != 0 || stats.free_frames != stats.managed_frames {
        serial::write_str("TITMOUSE_ERROR:FRAME_STATS\n");
        return None;
    }

    serial::write_str("TITMOUSE_FRAME_ALLOCATOR_OK regions=");
    serial::write_u64(stats.regions as u64);
    serial::write_str(" managed=");
    serial::write_u64(stats.managed_frames as u64);
    serial::write_str(" free=");
    serial::write_u64(stats.free_frames as u64);
    serial::write_str(" metadata=");
    serial::write_u64(metadata.start.get());
    serial::write_str("\n");
    Some(allocator)
}

#[cfg(feature = "fault-test-pf")]
#[used]
#[unsafe(link_section = ".rodata")]
static mut PF_TEST_READ_ONLY: u64 = 0x5449_544d_4f55_5345;

#[cfg(feature = "fault-test-pf")]
fn trigger_page_fault_test() -> ! {
    let cr0: u64;
    // SAFETY: CPL0 may read CR0; this profile deliberately enables CR0.WP
    // so a write to the dedicated .rodata sentinel must raise #PF.
    unsafe {
        core::arch::asm!(
            "mov {}, cr0",
            out(reg) cr0,
            options(nomem, nostack, preserves_flags)
        );
        let protected_cr0 = cr0 | (1 << 16);
        core::arch::asm!(
            "mov cr0, {}",
            in(reg) protected_cr0,
            options(nomem, nostack, preserves_flags)
        );
        let target = ptr::addr_of_mut!(PF_TEST_READ_ONLY);
        core::arch::asm!(
            "invlpg [{}]",
            in(reg) target,
            options(nostack, preserves_flags)
        );
    }

    serial::write_str("TITMOUSE_FAULT_TEST_PF_BEGIN\n");
    // SAFETY: This test intentionally writes to a kernel-owned .rodata object
    // with CR0.WP=1. The #PF handler validates CR2 and the write-protection bits.
    unsafe {
        ptr::write_volatile(ptr::addr_of_mut!(PF_TEST_READ_ONLY), 0x5449_544d_4f55_5346);
    }

    serial::write_str("TITMOUSE_FAULT_TEST_PF_NO_FAULT\n");
    halt()
}

fn halt() -> ! {
    loop {
        // SAFETY: Interrupts are disabled; HLT is the deliberate terminal state.
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain(initial_rsp: u64) -> ! {
    BOOT_STATE.record_entry(initial_rsp);

    // Limine Base Revision 6 guarantees IF=0 and DF=0. Establish both explicitly
    // before entering Rust code and serial diagnostics.
    // SAFETY: This is the first kernel entry on the bootstrap processor.
    unsafe {
        core::arch::asm!("cli", "cld", options(nomem, nostack));
    }

    serial::init();
    serial::write_str("TITMOUSE_ENTRY\n");
    serial::write_str("TITMOUSE_ENTRY_STACK_RSP=");
    serial::write_u64(initial_rsp);
    serial::write_str("\n");

    if !validate_base_revision() {
        serial::write_str("TITMOUSE_ERROR:BASE_REVISION_UNSUPPORTED\n");
        halt();
    }

    let Some((hhdm, usable_region_count)) = validate_boot_responses() else {
        halt();
    };

    if !gdt_init::initialize() {
        serial::write_str("TITMOUSE_ERROR:GDT_TSS_INIT\n");
        halt();
    }
    let Some(frame_allocator) = initialize_frame_allocator(hhdm, usable_region_count) else {
        halt();
    };
    if frame_allocator.stats().free_frames == 0 {
        serial::write_str("TITMOUSE_ERROR:FRAME_ALLOCATOR_EMPTY\n");
        halt();
    }

    #[cfg(feature = "fault-test-bp")]
    {
        serial::write_str("TITMOUSE_FAULT_TEST_BP_BEGIN\n");
        // SAFETY: IDT is active and vector 3 has a no-error-code stub.
        unsafe {
            core::arch::asm!("int3");
        }
        serial::write_str("TITMOUSE_FAULT_TEST_BP_OK\n");
    }

    #[cfg(feature = "fault-test-pf")]
    trigger_page_fault_test();

    #[cfg(feature = "fault-test-df")]
    {
        serial::write_str("TITMOUSE_FAULT_TEST_DF_BEGIN\n");
        // SAFETY: The test image has a deliberately non-present #NP gate,
        // while the #DF gate and IST1 remain valid. The CPU must escalate.
        unsafe {
            core::arch::asm!("int 11");
        }
        serial::write_str("TITMOUSE_FAULT_TEST_DF_NO_DF\n");
        halt();
    }

    serial::write_str("TITMOUSE_BOOT_OK\n");
    halt()
}

struct PanicWriter;

impl core::fmt::Write for PanicWriter {
    fn write_str(&mut self, message: &str) -> core::fmt::Result {
        serial::write_str(message);
        Ok(())
    }
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    serial::init();
    serial::write_str("TITMOUSE_PANIC: ");
    let mut writer = PanicWriter;
    let _ = core::fmt::Write::write_fmt(&mut writer, format_args!("{info}"));
    serial::write_str("\n");
    halt()
}
