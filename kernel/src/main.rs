#![no_std]
#![no_main]

#[cfg(any(
    all(feature = "fault-test-bp", feature = "fault-test-pf"),
    all(feature = "fault-test-bp", feature = "fault-test-df"),
    all(feature = "fault-test-pf", feature = "fault-test-df")
))]
compile_error!("fault-test-bp, fault-test-pf and fault-test-df must be built as separate images");

use core::mem::align_of;
use core::panic::PanicInfo;
use core::ptr::{self, NonNull};

use kernel::limine;
use kernel::memory::{Hhdm, MAX_MEMORY_MAP_ENTRIES, MemoryMapValidator, VirtAddr};
mod gdt_init;
mod serial;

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

fn validate_memory_map(hhdm: Hhdm) -> bool {
    // SAFETY: Limine populated this response pointer before transferring control.
    let response =
        unsafe { read_hhdm_pointer(ptr::addr_of!(limine::MEMORY_MAP_REQUEST.response), hhdm) };
    let Some(response) = response else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_RESPONSE\n");
        return false;
    };

    // SAFETY: response passed HHDM provenance and full-range validation.
    let response_revision = unsafe { read_u64_field(ptr::addr_of!((*response.as_ptr()).revision)) };
    if response_revision != 0 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_REVISION\n");
        return false;
    }
    let entry_count = unsafe { read_u64_field(ptr::addr_of!((*response.as_ptr()).entry_count)) };
    if entry_count == 0 || entry_count > MAX_MEMORY_MAP_ENTRIES as u64 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_COUNT\n");
        return false;
    }

    // SAFETY: Form a raw field pointer from the validated response object.
    let entries_field = unsafe { ptr::addr_of!((*response.as_ptr()).entries) };
    // SAFETY: Read the loader-populated pointer without assuming its null initializer.
    let entries_raw = unsafe { ptr::read_volatile(entries_field) };
    let Some(entries) = NonNull::new(entries_raw) else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ENTRIES\n");
        return false;
    };

    let entries_address = entries.as_ptr() as usize;
    let Some(entries_bytes) =
        (entry_count as usize).checked_mul(core::mem::size_of::<*mut limine::MemoryMapEntry>())
    else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_OVERFLOW\n");
        return false;
    };
    let Some(entries_end) = entries_address.checked_add(entries_bytes) else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_OVERFLOW\n");
        return false;
    };
    if entries_address % align_of::<*mut limine::MemoryMapEntry>() != 0 || entries_bytes == 0 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_ALIGNMENT\n");
        return false;
    }

    let physical_start = match hhdm.virt_to_phys(VirtAddr::new(entries_address as u64)) {
        Ok(address) => address,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_HHDM\n");
            return false;
        }
    };
    let Ok((expected_start, expected_end)) =
        hhdm.phys_range_to_virt(physical_start, entries_bytes as u64)
    else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_RANGE\n");
        return false;
    };
    if expected_start.get() != entries_address as u64 || expected_end.get() != entries_end as u64 {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_ARRAY_RANGE\n");
        return false;
    }

    let mut validator = MemoryMapValidator::new();
    for index in 0..entry_count as usize {
        let Some(slot_offset) =
            index.checked_mul(core::mem::size_of::<*mut limine::MemoryMapEntry>())
        else {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_SLOT_OVERFLOW\n");
            return false;
        };
        let Some(slot_address) = entries_address.checked_add(slot_offset) else {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_SLOT_OVERFLOW\n");
            return false;
        };
        let slot = slot_address as *const *mut limine::MemoryMapEntry;

        // SAFETY: The entire pointer array range was checked for overflow,
        // alignment and HHDM linearity; index is bounded by entry_count.
        let raw_entry = unsafe { ptr::read_volatile(slot) };
        let Some(entry_pointer) = NonNull::new(raw_entry) else {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_NULL_ENTRY\n");
            return false;
        };
        let entry_address = entry_pointer.as_ptr() as usize;
        if entry_address % align_of::<limine::MemoryMapEntry>() != 0
            || !hhdm_range_is_valid(entry_pointer.as_ptr(), hhdm)
        {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_ENTRY_POINTER\n");
            return false;
        }

        // SAFETY: Limine guarantees non-null response pointers refer to mapped
        // HHDM data. The pointer was checked for canonicality and alignment.
        let entry = unsafe { ptr::read_volatile(entry_pointer.as_ptr()) };
        if validator.push(entry).is_err() {
            serial::write_str("TITMOUSE_ERROR:MEMMAP_INVALID_ENTRY\n");
            return false;
        }
    }

    let Ok(summary) = validator.finish() else {
        serial::write_str("TITMOUSE_ERROR:MEMMAP_EMPTY\n");
        return false;
    };

    serial::write_str("TITMOUSE_MEMMAP_OK entries=");
    serial::write_u64(summary.entries as u64);
    serial::write_str(" usable=");
    serial::write_u64(summary.usable_entries as u64);
    serial::write_str(" allocatable_bytes=");
    serial::write_u64(summary.allocatable_bytes);
    serial::write_str("\n");
    true
}

fn hhdm_range_is_valid<T>(pointer: *mut T, hhdm: Hhdm) -> bool {
    let address = pointer as usize;
    let Ok(physical) = hhdm.virt_to_phys(VirtAddr::new(address as u64)) else {
        return false;
    };
    hhdm.phys_range_to_virt(physical, core::mem::size_of::<T>() as u64)
        .is_ok_and(|(start, _)| start.get() == address as u64)
}

fn validate_boot_responses() -> bool {
    // SAFETY: Limine populates these response pointers before handoff.
    let hhdm_response =
        unsafe { read_initial_response(ptr::addr_of!(limine::HHDM_REQUEST.response)) };
    let Some(hhdm_response) = hhdm_response else {
        serial::write_str("TITMOUSE_ERROR:HHDM_RESPONSE\n");
        return false;
    };
    let paging_mode_response =
        unsafe { read_initial_response(ptr::addr_of!(limine::PAGING_MODE_REQUEST.response)) };
    let Some(paging_mode_response) = paging_mode_response else {
        serial::write_str("TITMOUSE_ERROR:PAGING_MODE_RESPONSE\n");
        return false;
    };

    // SAFETY: HHDM response pointer is canonical/aligned; protocol defines it
    // as a mapped HHDM pointer. Its offset is needed to validate both objects.
    let hhdm_revision =
        unsafe { read_u64_field(ptr::addr_of!((*hhdm_response.as_ptr()).revision)) };
    let hhdm_offset = unsafe { read_u64_field(ptr::addr_of!((*hhdm_response.as_ptr()).offset)) };
    if hhdm_revision != 0 {
        serial::write_str("TITMOUSE_ERROR:HHDM_REVISION\n");
        return false;
    }
    let hhdm = match Hhdm::new(VirtAddr::new(hhdm_offset)) {
        Ok(hhdm) => hhdm,
        Err(_) => {
            serial::write_str("TITMOUSE_ERROR:HHDM_OFFSET\n");
            return false;
        }
    };

    if !hhdm_range_is_valid(hhdm_response.as_ptr(), hhdm)
        || !hhdm_range_is_valid(paging_mode_response.as_ptr(), hhdm)
    {
        serial::write_str("TITMOUSE_ERROR:BOOT_RESPONSE_RANGE\n");
        return false;
    }

    // SAFETY: Paging mode response is now validated as a complete HHDM object.
    let paging_revision =
        unsafe { read_u64_field(ptr::addr_of!((*paging_mode_response.as_ptr()).revision)) };
    let paging_mode =
        unsafe { read_u64_field(ptr::addr_of!((*paging_mode_response.as_ptr()).mode)) };
    if paging_revision != 0 {
        serial::write_str("TITMOUSE_ERROR:PAGING_MODE_REVISION\n");
        return false;
    }
    if paging_mode != 0 {
        serial::write_str("TITMOUSE_ERROR:PAGING_MODE_UNSUPPORTED\n");
        return false;
    }

    serial::write_str("TITMOUSE_HHDM_OK offset=");
    serial::write_u64(hhdm.offset().get());
    serial::write_str("\n");
    serial::write_str("TITMOUSE_PAGING_MODE_4LVL\n");
    validate_memory_map(hhdm)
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
pub extern "C" fn kmain() -> ! {
    // Limine Base Revision 6 guarantees IF=0 and DF=0. Establish both explicitly
    // before entering Rust code and serial diagnostics.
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

    if !gdt_init::initialize() {
        serial::write_str("TITMOUSE_ERROR:GDT_TSS_INIT\n");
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
