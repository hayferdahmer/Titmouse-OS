use crate::limine::{
    EXECUTABLE_ADDRESS_REQUEST_ID, ExecutableAddressRequest, ExecutableAddressResponse,
    REQUESTED_BOOT_STACK_SIZE, STACK_SIZE_REQUEST_ID, StackSizeRequest, StackSizeResponse,
};
use core::mem::{align_of, offset_of, size_of};

#[test]
fn executable_address_response_and_request_match_limine_abi() {
    assert_eq!(
        (
            size_of::<ExecutableAddressResponse>(),
            align_of::<ExecutableAddressResponse>()
        ),
        (24, 8)
    );
    assert_eq!(offset_of!(ExecutableAddressResponse, revision), 0);
    assert_eq!(offset_of!(ExecutableAddressResponse, physical_base), 8);
    assert_eq!(offset_of!(ExecutableAddressResponse, virtual_base), 16);

    assert_eq!(
        (
            size_of::<ExecutableAddressRequest>(),
            align_of::<ExecutableAddressRequest>()
        ),
        (48, 8)
    );
    assert_eq!(offset_of!(ExecutableAddressRequest, id), 0);
    assert_eq!(offset_of!(ExecutableAddressRequest, revision), 32);
    assert_eq!(offset_of!(ExecutableAddressRequest, response), 40);
}

#[test]
fn stack_size_response_and_request_match_limine_abi() {
    assert_eq!(REQUESTED_BOOT_STACK_SIZE, 128 * 1024);
    assert_eq!(
        (
            size_of::<StackSizeResponse>(),
            align_of::<StackSizeResponse>()
        ),
        (8, 8)
    );
    assert_eq!(offset_of!(StackSizeResponse, revision), 0);

    assert_eq!(
        (
            size_of::<StackSizeRequest>(),
            align_of::<StackSizeRequest>()
        ),
        (56, 8)
    );
    assert_eq!(offset_of!(StackSizeRequest, id), 0);
    assert_eq!(offset_of!(StackSizeRequest, revision), 32);
    assert_eq!(offset_of!(StackSizeRequest, response), 40);
    assert_eq!(offset_of!(StackSizeRequest, stack_size), 48);
}

#[test]
fn limine_request_ids_match_the_pinned_protocol() {
    assert_eq!(
        EXECUTABLE_ADDRESS_REQUEST_ID,
        [
            0xc7b1_dd30_df4c_8b88,
            0x0a82_e883_a194_f07b,
            0x71ba_7686_3cc5_5f63,
            0xb264_4a48_c516_a487,
        ]
    );
    assert_eq!(
        STACK_SIZE_REQUEST_ID,
        [
            0xc7b1_dd30_df4c_8b88,
            0x0a82_e883_a194_f07b,
            0x224e_f046_0a8e_8926,
            0xe1cb_0fc2_5f46_ea3d,
        ]
    );
}
