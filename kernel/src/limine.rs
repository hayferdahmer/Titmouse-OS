//! Minimal Limine v12.12.0 / protocol base revision 6 ABI definitions.
//! Field order and widths follow the pinned official 0BSD include/limine.h.

#![allow(dead_code)]

use core::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BaseRevision {
    pub magic: [u64; 2],
    pub revision: u64,
}

pub const REQUESTS_START_MARKER: [u64; 4] = [
    0xf6b8_f4b3_9de7_d1ae,
    0xfab9_1a69_40fc_b9cf,
    0x785c_6ed0_15d3_e316,
    0x181e_920a_7852_b9d9,
];
pub const REQUESTS_END_MARKER: [u64; 2] = [0xadc0_e053_1bb1_0d03, 0x9572_709f_3176_4c62];
pub const BASE_REVISION_6: BaseRevision = BaseRevision {
    magic: [0xf956_2b2d_5c95_a6c8, 0x6a7b_3849_4453_6bdc],
    revision: 6,
};
const COMMON_MAGIC: [u64; 2] = [0xc7b1_dd30_df4c_8b88, 0x0a82_e883_a194_f07b];

#[repr(C)]
#[derive(Debug)]
pub struct PagingModeResponse {
    pub revision: u64,
    pub mode: u64,
}
#[repr(C)]
#[derive(Debug)]
pub struct PagingModeRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut PagingModeResponse,
    pub mode: u64,
    pub max_mode: u64,
    pub min_mode: u64,
}

#[repr(C)]
#[derive(Debug)]
pub struct HhdmResponse {
    pub revision: u64,
    pub offset: u64,
}
#[repr(C)]
#[derive(Debug)]
pub struct HhdmRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut HhdmResponse,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryMapEntry {
    pub base: u64,
    pub length: u64,
    pub entry_type: u64,
}
#[repr(C)]
#[derive(Debug)]
pub struct MemoryMapResponse {
    pub revision: u64,
    pub entry_count: u64,
    pub entries: *mut *mut MemoryMapEntry,
}
#[repr(C)]
#[derive(Debug)]
pub struct MemoryMapRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut MemoryMapResponse,
}

#[repr(C)]
#[derive(Debug)]
pub struct VideoMode {
    pub pitch: u64,
    pub width: u64,
    pub height: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
}
#[repr(C)]
#[derive(Debug)]
pub struct Framebuffer {
    pub address: *mut c_void,
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
    pub unused: [u8; 7],
    pub edid_size: u64,
    pub edid: *mut c_void,
    pub mode_count: u64,
    pub modes: *mut *mut VideoMode,
    pub upright_rotation: u64,
}
#[repr(C)]
#[derive(Debug)]
pub struct FramebufferResponse {
    pub revision: u64,
    pub framebuffer_count: u64,
    pub framebuffers: *mut *mut Framebuffer,
}
#[repr(C)]
#[derive(Debug)]
pub struct FramebufferRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut FramebufferResponse,
}

#[repr(C)]
#[derive(Debug)]
pub struct ExecutableAddressResponse {
    pub revision: u64,
    pub physical_base: u64,
    pub virtual_base: u64,
}
#[repr(C)]
#[derive(Debug)]
pub struct ExecutableAddressRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut ExecutableAddressResponse,
}

#[repr(C)]
#[derive(Debug)]
pub struct StackSizeResponse {
    pub revision: u64,
}
#[repr(C)]
#[derive(Debug)]
pub struct StackSizeRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *mut StackSizeResponse,
    pub stack_size: u64,
}


const fn request_id(feature: u64, tail: u64) -> [u64; 4] {
    [COMMON_MAGIC[0], COMMON_MAGIC[1], feature, tail]
}
pub const PAGING_MODE_REQUEST_ID: [u64; 4] =
    request_id(0x95c1_a0ed_ab09_44cb, 0xa4e5_cb38_42f7_488a);
pub const HHDM_REQUEST_ID: [u64; 4] = request_id(0x48dc_f1cb_8ad2_b852, 0x6398_4e95_9a98_244b);
pub const MEMORY_MAP_REQUEST_ID: [u64; 4] =
    request_id(0x67cf_3d9d_378a_806f, 0xe304_acdf_c50c_3c62);
pub const FRAMEBUFFER_REQUEST_ID: [u64; 4] =
    request_id(0x9d58_27dc_d881_dd75, 0xa314_8604_f6fa_b11b);
pub const EXECUTABLE_ADDRESS_REQUEST_ID: [u64; 4] =
    request_id(0x71ba_7686_3cc5_5f63, 0xb264_4a48_c516_a487);
pub const STACK_SIZE_REQUEST_ID: [u64; 4] =
    request_id(0x224e_f046_0a8e_8926, 0xe1cb_0fc2_5f46_ea3d);
pub const REQUESTED_BOOT_STACK_SIZE: u64 = 128 * 1024;

// Limine writes response pointers before transferring control to the kernel.
// The linker script must KEEP the .limine_requests input section.
#[used]
#[unsafe(link_section = ".limine_requests")]
pub static mut BASE_REVISION_REQUEST: BaseRevision = BASE_REVISION_6;
#[used]
#[unsafe(link_section = ".limine_requests_start")]
pub static REQUESTS_START: [u64; 4] = REQUESTS_START_MARKER;
#[used]
#[unsafe(link_section = ".limine_requests")]
pub static mut PAGING_MODE_REQUEST: PagingModeRequest = PagingModeRequest {
    id: PAGING_MODE_REQUEST_ID,
    revision: 1,
    response: core::ptr::null_mut(),
    mode: 0,
    max_mode: 0,
    min_mode: 0,
};
#[used]
#[unsafe(link_section = ".limine_requests")]
pub static mut HHDM_REQUEST: HhdmRequest = HhdmRequest {
    id: HHDM_REQUEST_ID,
    revision: 0,
    response: core::ptr::null_mut(),
};
#[used]
#[unsafe(link_section = ".limine_requests")]
pub static mut MEMORY_MAP_REQUEST: MemoryMapRequest = MemoryMapRequest {
    id: MEMORY_MAP_REQUEST_ID,
    revision: 0,
    response: core::ptr::null_mut(),
};
#[used]
#[unsafe(link_section = ".limine_requests")]
pub static mut FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest {
    id: FRAMEBUFFER_REQUEST_ID,
    revision: 0,
    response: core::ptr::null_mut(),
};
#[used]
#[unsafe(link_section = ".limine_requests")]
pub static mut EXECUTABLE_ADDRESS_REQUEST: ExecutableAddressRequest = ExecutableAddressRequest {
    id: EXECUTABLE_ADDRESS_REQUEST_ID,
    revision: 0,
    response: core::ptr::null_mut(),
};
#[used]
#[unsafe(link_section = ".limine_requests")]
pub static mut STACK_SIZE_REQUEST: StackSizeRequest = StackSizeRequest {
    id: STACK_SIZE_REQUEST_ID,
    revision: 0,
    response: core::ptr::null_mut(),
    stack_size: REQUESTED_BOOT_STACK_SIZE,
};
#[used]
#[unsafe(link_section = ".limine_requests_end")]
pub static REQUESTS_END: [u64; 2] = REQUESTS_END_MARKER;

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn base_revision_and_marker_layouts() {
        assert_eq!(
            (size_of::<BaseRevision>(), align_of::<BaseRevision>()),
            (24, 8)
        );
        assert_eq!(offset_of!(BaseRevision, magic), 0);
        assert_eq!(offset_of!(BaseRevision, revision), 16);
        assert_eq!(size_of::<[u64; 4]>(), 32);
        assert_eq!(size_of::<[u64; 2]>(), 16);
    }

    #[test]
    fn paging_mode_layout_matches_c_header() {
        assert_eq!(
            (
                size_of::<PagingModeResponse>(),
                align_of::<PagingModeResponse>()
            ),
            (16, 8)
        );
        assert_eq!(offset_of!(PagingModeResponse, revision), 0);
        assert_eq!(offset_of!(PagingModeResponse, mode), 8);
        assert_eq!(
            (
                size_of::<PagingModeRequest>(),
                align_of::<PagingModeRequest>()
            ),
            (72, 8)
        );
        assert_eq!(offset_of!(PagingModeRequest, id), 0);
        assert_eq!(offset_of!(PagingModeRequest, revision), 32);
        assert_eq!(offset_of!(PagingModeRequest, response), 40);
        assert_eq!(offset_of!(PagingModeRequest, mode), 48);
        assert_eq!(offset_of!(PagingModeRequest, max_mode), 56);
        assert_eq!(offset_of!(PagingModeRequest, min_mode), 64);
    }

    #[test]
    fn hhdm_layout_matches_c_header() {
        assert_eq!(
            (size_of::<HhdmResponse>(), align_of::<HhdmResponse>()),
            (16, 8)
        );
        assert_eq!(offset_of!(HhdmResponse, revision), 0);
        assert_eq!(offset_of!(HhdmResponse, offset), 8);
        assert_eq!(
            (size_of::<HhdmRequest>(), align_of::<HhdmRequest>()),
            (48, 8)
        );
        assert_eq!(offset_of!(HhdmRequest, id), 0);
        assert_eq!(offset_of!(HhdmRequest, revision), 32);
        assert_eq!(offset_of!(HhdmRequest, response), 40);
    }

    #[test]
    fn memory_map_layout_matches_c_header() {
        assert_eq!(
            (size_of::<MemoryMapEntry>(), align_of::<MemoryMapEntry>()),
            (24, 8)
        );
        assert_eq!(offset_of!(MemoryMapEntry, base), 0);
        assert_eq!(offset_of!(MemoryMapEntry, length), 8);
        assert_eq!(offset_of!(MemoryMapEntry, entry_type), 16);
        assert_eq!(
            (
                size_of::<MemoryMapResponse>(),
                align_of::<MemoryMapResponse>()
            ),
            (24, 8)
        );
        assert_eq!(offset_of!(MemoryMapResponse, revision), 0);
        assert_eq!(offset_of!(MemoryMapResponse, entry_count), 8);
        assert_eq!(offset_of!(MemoryMapResponse, entries), 16);
        assert_eq!(
            (
                size_of::<MemoryMapRequest>(),
                align_of::<MemoryMapRequest>()
            ),
            (48, 8)
        );
        assert_eq!(offset_of!(MemoryMapRequest, id), 0);
        assert_eq!(offset_of!(MemoryMapRequest, revision), 32);
        assert_eq!(offset_of!(MemoryMapRequest, response), 40);
    }

    #[test]
    fn framebuffer_layout_matches_c_header() {
        assert_eq!((size_of::<VideoMode>(), align_of::<VideoMode>()), (40, 8));
        assert_eq!(offset_of!(VideoMode, pitch), 0);
        assert_eq!(offset_of!(VideoMode, width), 8);
        assert_eq!(offset_of!(VideoMode, height), 16);
        assert_eq!(offset_of!(VideoMode, bpp), 24);
        assert_eq!(offset_of!(VideoMode, memory_model), 26);
        assert_eq!(offset_of!(VideoMode, blue_mask_shift), 32);

        assert_eq!(
            (size_of::<Framebuffer>(), align_of::<Framebuffer>()),
            (88, 8)
        );
        assert_eq!(offset_of!(Framebuffer, address), 0);
        assert_eq!(offset_of!(Framebuffer, width), 8);
        assert_eq!(offset_of!(Framebuffer, height), 16);
        assert_eq!(offset_of!(Framebuffer, pitch), 24);
        assert_eq!(offset_of!(Framebuffer, bpp), 32);
        assert_eq!(offset_of!(Framebuffer, memory_model), 34);
        assert_eq!(offset_of!(Framebuffer, unused), 41);
        assert_eq!(offset_of!(Framebuffer, edid_size), 48);
        assert_eq!(offset_of!(Framebuffer, edid), 56);
        assert_eq!(offset_of!(Framebuffer, mode_count), 64);
        assert_eq!(offset_of!(Framebuffer, modes), 72);
        assert_eq!(offset_of!(Framebuffer, upright_rotation), 80);

        assert_eq!(
            (
                size_of::<FramebufferResponse>(),
                align_of::<FramebufferResponse>()
            ),
            (24, 8)
        );
        assert_eq!(offset_of!(FramebufferResponse, revision), 0);
        assert_eq!(offset_of!(FramebufferResponse, framebuffer_count), 8);
        assert_eq!(offset_of!(FramebufferResponse, framebuffers), 16);
        assert_eq!(
            (
                size_of::<FramebufferRequest>(),
                align_of::<FramebufferRequest>()
            ),
            (48, 8)
        );
        assert_eq!(offset_of!(FramebufferRequest, id), 0);
        assert_eq!(offset_of!(FramebufferRequest, revision), 32);
        assert_eq!(offset_of!(FramebufferRequest, response), 40);
    }

    #[test]
    fn request_ids_match_pinned_limine_header() {
        assert_eq!(
            PAGING_MODE_REQUEST_ID,
            [
                COMMON_MAGIC[0],
                COMMON_MAGIC[1],
                0x95c1_a0ed_ab09_44cb,
                0xa4e5_cb38_42f7_488a
            ]
        );
        assert_eq!(
            HHDM_REQUEST_ID,
            [
                COMMON_MAGIC[0],
                COMMON_MAGIC[1],
                0x48dc_f1cb_8ad2_b852,
                0x6398_4e95_9a98_244b
            ]
        );
        assert_eq!(
            MEMORY_MAP_REQUEST_ID,
            [
                COMMON_MAGIC[0],
                COMMON_MAGIC[1],
                0x67cf_3d9d_378a_806f,
                0xe304_acdf_c50c_3c62
            ]
        );
        assert_eq!(
            FRAMEBUFFER_REQUEST_ID,
            [
                COMMON_MAGIC[0],
                COMMON_MAGIC[1],
                0x9d58_27dc_d881_dd75,
                0xa314_8604_f6fa_b11b
            ]
        );
    }
}
