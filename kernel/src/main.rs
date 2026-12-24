#![no_std]
#![no_main]

use core::mem::{align_of, size_of};
use core::panic::PanicInfo;
use core::ptr::{self, NonNull};

use kernel::limine;
mod serial;

const MAX_MEMORY_MAP_ENTRIES: u64 = 4096;

/// x86-64 canonical upper-half pointer check valid for both 4-level and
/// 5-level paging. Limine protocol response pointers are HHDM virtual pointers.
fn is_canonical_higher_half(address: usize) -> bool {
    (address as u64 >> 57) == 0x7f
}

/// Read a pointer field that Limine populated before control was handed over.
/// Volatile access prevents Rust from assuming the original null initializer
/// is still the value in memory.
unsafe fn read_hhdm_pointer<T>(field: *const *mut T) -> Option<NonNull<T>> {
    // SAFETY: The field address refers to a live Limine request in the image.
    let raw = unsafe { ptr::read_volatile(field) };
    let pointer = NonNull::new(raw)?;
    let address = pointer.as_ptr() as usize;

    if !is_canonical_higher_half(address) || address % align_of::<T>() != 0 {
        return None;
    }

    Some(pointer)
}

unsafe fn read_u64_field<T>(base: NonNull<T>, field: *const u64) -> u64 {
    let _ = base;
    // SAFETY: Caller forms this field pointer from the validated response.
    unsafe { ptr::read_volatile(field) }
}

fn validate_base_revision() -> bool {
    // SAFETY: addr_of! forms a raw field pointer without creating a reference
    // to the mutable static; Limine may have changed this value before handoff.
    let revision_field = ptr::addr_of!(limine::BASE_REVISION_REQUEST.revision);
    unsafe { ptr::read_volatile(revision_field) == 0 }
}

fn validate_boot_responses() -> bool {
    // HHDM response: its response pointer and payload are HHDM virtual pointers.
    // SAFETY: Limine request statics remain mapped in the loaded kernel image.
    let hhdm = unsafe {
        read_hhdm_pointer(ptr::addr_of!(limine::HHDM_REQUEST.response))
    };
    let Some(hhdm) = hhdm else {
        serial::write_str("TITMOUSE_ERROR:HHDM_RESPONSE\n");
        return false;
    };

    // SAFETY: hhdm was checked for non-null, canonical upper-half form and
    // alignment; the protocol guarantees response storage in reclaimable memory.
    let hhdm_offset = unsafe {
        read_u64_field(
            hhdm,
            ptr::addr_of!((*hhdm.as_ptr()).offset),
        )
    };
    if !is_canonical_higher_half(hhdm_offset as usize) || hhdm_offset & 0xfff != 0 {
        serial::write_str("TITMOUSE_ERROR:HHDM_OFFSET\n");
        return false;
    }

    // Memory-map response pointer is also returned as an HHDM pointer.
    // SAFETY: Limine populated this request before transferring control.
    let memory_map = unsafe {
        read_hhdm_pointer(ptr::addr_of!(limine::MEMORY_MAP_REQUEST.response))
    };
    let Some(memory_map) = memory_map else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_RESPONSE\n");
        return false;
    };

    // SAFETY: memory_map has passed pointer canonicality and alignment checks.
    let entry_count = unsafe {
        read_u64_field(
            memory_map,
            ptr::addr_of!((*memory_map.as_ptr()).entry_count),
        )
    };
    let entries_field = ptr::addr_of!((*memory_map.as_ptr()).entries);
    // SAFETY: Read the loader-populated pointer field without assuming its
    // initial null value remains unchanged.
    let entries = unsafe { ptr::read_volatile(entries_field) };

    if entry_count == 0 || entry_count > MAX_MEMORY_MAP_ENTRIES {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_COUNT\n");
        return false;
    }

    let Some(entries) = NonNull::new(entries) else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ENTRIES\n");
        return false;
    };
    let entries_address = entries.as_ptr() as usize;
    let Some(entries_end) = entries_address.checked_add(
        (entry_count as usize) * size_of::<*mut limine::MemoryMapEntry>(),
    ) else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_RANGE_OVERFLOW\n");
        return false;
    };
    if !is_canonical_higher_half(entries_address)
        || entries_address % align_of::<*mut limine::MemoryMapEntry>() != 0
        || !is_canonical_higher_half(entries_end.saturating_sub(1))
    {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_RANGE\n");
        return false;
    }

    true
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
pub extern "C" fn kmain() -> ! {
    // Limine Base Revision 6 guarantees IF=0 and DF=0, but establish both
    // explicitly before entering Rust code and serial diagnostics.
    // SAFETY: This is the first kernel entry on the bootstrap processor.
    unsafe {
        core::arch::asm!("cli", "cld", options(nomem, nostack));
    }

    serial::init();
    serial::write_str("TITMOUSE_ENTRY\n");

    if !validate_base_revision() {
        serial::write_str("TITMOUSE_ERROR:BASE_REVISION_UNSUPPORTED\n");
        halt();
    }

    if !validate_boot_responses() {
        halt();
    }

    serial::write_str("TITMOUSE_BOOT_OK\n");
    halt()
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    serial::init();
    serial::write_str("TITMOUSE_PANIC\n");
    halt()
}
