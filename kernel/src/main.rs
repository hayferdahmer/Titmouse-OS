#![no_std]
#![no_main]

use core::mem::align_of;
use core::panic::PanicInfo;
use core::ptr::{self, NonNull};

use kernel::gdt::{
    self, DescriptorTablePointer, TaskStateSegment, GDT_LIMIT, GDT_ENTRY_COUNT,
    KERNEL_CODE_SELECTOR, KERNEL_DATA_SELECTOR, TSS_SELECTOR,
};
use kernel::limine;
use kernel::memory::{Hhdm, MAX_MEMORY_MAP_ENTRIES, MemoryMapValidator, VirtAddr};
mod gdt_init;
mod serial;

const IST_STACK_SIZE: usize = 16 * 1024;

#[repr(C, align(16))]
struct IstStack([u8; IST_STACK_SIZE]);

static mut GDT: [u64; GDT_ENTRY_COUNT] = gdt::initial_gdt();
static mut TSS: TaskStateSegment = TaskStateSegment::new();
static mut DOUBLE_FAULT_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);
static mut NMI_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);
static mut MACHINE_CHECK_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);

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

fn initialize_gdt_tss() -> bool {
    // All backing objects have static storage in the kernel image, not on the
    // Limine-provided bootstrap stack or in bootloader-reclaimable memory.
    let df_base = ptr::addr_of_mut!(DOUBLE_FAULT_STACK.0) as *mut u8 as u64;
    let nmi_base = ptr::addr_of_mut!(NMI_STACK.0) as *mut u8 as u64;
    let mc_base = ptr::addr_of_mut!(MACHINE_CHECK_STACK.0) as *mut u8 as u64;
    let Some(df_top) = df_base.checked_add(IST_STACK_SIZE as u64) else {
        serial::write_str("TITMOUSE_ERROR:IST_ADDRESS_OVERFLOW\n");
        return false;
    };
    let Some(nmi_top) = nmi_base.checked_add(IST_STACK_SIZE as u64) else {
        serial::write_str("TITMOUSE_ERROR:IST_ADDRESS_OVERFLOW\n");
        return false;
    };
    let Some(mc_top) = mc_base.checked_add(IST_STACK_SIZE as u64) else {
        serial::write_str("TITMOUSE_ERROR:IST_ADDRESS_OVERFLOW\n");
        return false;
    };

    if df_top & 0xf != 0 || nmi_top & 0xf != 0 || mc_top & 0xf != 0
        || ranges_overlap(df_base, df_top, nmi_base, nmi_top)
        || ranges_overlap(df_base, df_top, mc_base, mc_top)
        || ranges_overlap(nmi_base, nmi_top, mc_base, mc_top)
    {
        serial::write_str("TITMOUSE_ERROR:IST_LAYOUT\n");
        return false;
    }

    // TSS uses the architectural packed(4) layout: the first IST entry is at
    // byte offset 36 and is not naturally 8-byte aligned. Use unaligned writes.
    let ist = ptr::addr_of_mut!(TSS).cast::<u8>().add(36).cast::<u64>();
    ist.write_unaligned(df_top);
    ist.add(1).write_unaligned(nmi_top);
    ist.add(2).write_unaligned(mc_top);

    let tss_base = ptr::addr_of_mut!(TSS) as u64;
    let [tss_low, tss_high] = gdt::tss_descriptor(
        tss_base,
        core::mem::size_of::<TaskStateSegment>() as u32 - 1,
    );
    let gdt_pointer = ptr::addr_of_mut!(GDT).cast::<u64>();
    gdt_pointer.add(5).write_volatile(tss_low);
    gdt_pointer.add(6).write_volatile(tss_high);

    let gdtr = DescriptorTablePointer {
        limit: GDT_LIMIT,
        base: gdt_pointer as u64,
    };
    let gdtr_address = &gdtr as *const DescriptorTablePointer;
    // SAFETY: GDT and TSS are static, correctly sized kernel objects. The far
    // return reloads CS after LGDT; data selectors are then reloaded explicitly.
    unsafe {
        core::arch::asm!(
            "lgdt [{gdtr}]",
            "push {code_selector}",
            "lea rax, [rip + 2f]",
            "push rax",
            "retfq",
            "2:",
            "mov ax, {data_selector}",
            "mov ds, ax",
            "mov es, ax",
            "mov ss, ax",
            gdtr = in(reg) gdtr_address,
            code_selector = const KERNEL_CODE_SELECTOR,
            data_selector = const KERNEL_DATA_SELECTOR,
            out("rax") _,
        );
    }

    // SAFETY: TSS descriptor at selector 0x28 now points to the static,
    // initialized 104-byte TSS and has the available 64-bit TSS type.
    unsafe {
        core::arch::asm!(
            "mov ax, {selector}",
            "ltr ax",
            selector = const TSS_SELECTOR,
            out("rax") _,
        );
    }

    // Read back GDTR and TR so serial evidence confirms actual CPU state.
    let mut observed_gdtr = DescriptorTablePointer { limit: 0, base: 0 };
    let mut observed_tr: u16 = 0;
    // SAFETY: SGDT/STR store into writable local objects in the current stack.
    unsafe {
        core::arch::asm!(
            "sgdt [{gdtr}]",
            "str ax",
            "mov {tr_out:x}, ax",
            gdtr = in(reg) &mut observed_gdtr,
            tr_out = out(reg) observed_tr,
            out("rax") _,
        );
    }
    let observed_limit = unsafe { ptr::addr_of!(observed_gdtr.limit).read_unaligned() };
    let observed_base = unsafe { ptr::addr_of!(observed_gdtr.base).read_unaligned() };
    if observed_limit != GDT_LIMIT || observed_base != gdt_pointer as u64 {
        serial::write_str("TITMOUSE_ERROR:GDTR_READBACK\n");
        return false;
    }
    if observed_tr != TSS_SELECTOR {
        serial::write_str("TITMOUSE_ERROR:TR_READBACK\n");
        return false;
    }

    serial::write_str("TITMOUSE_GDT_OK base=");
    serial::write_u64(observed_base);
    serial::write_str(" limit=");
    serial::write_u64(observed_limit as u64);
    serial::write_str("\n");
    serial::write_str("TITMOUSE_TSS_OK selector=");
    serial::write_u64(observed_tr as u64);
    serial::write_str(" ist1=");
    serial::write_u64(df_top);
    serial::write_str(" ist2=");
    serial::write_u64(nmi_top);
    serial::write_str(" ist3=");
    serial::write_u64(mc_top);
    serial::write_str("\n");
    true
}

fn ranges_overlap(a_start: u64, a_end: u64, b_start: u64, b_end: u64) -> bool {
    a_start < b_end && b_start < a_end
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
    serial::write_str("TITMOUSE_GDT_OK\n");
    serial::write_str("TITMOUSE_TSS_OK ist=df,nmi,mc\n");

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
