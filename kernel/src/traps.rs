//! Normalized x86-64 exception frame and architectural error-code policy.
//!
//! The assembly entry stubs must push GPRs in the exact order represented by
//! TrapFrame. This module is deliberately allocation-free and host-testable.

use core::mem::{offset_of, size_of};

/// GPRs and the normalized architectural frame as observed at the common entry.
///
/// Assembly pushes rax..r15 in ascending register order. Since the stack grows
/// down, the resulting memory order is r15..rax, followed by vector,
/// error_code and the five-qword long-mode hardware frame.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TrapFrame {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rbp: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    pub vector: u64,
    pub error_code: u64,
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

pub const TRAP_FRAME_SIZE: usize = size_of::<TrapFrame>();

/// How the architectural vector obtains an error-code qword on hardware entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorCodePolicy {
    /// The vector does not push an error code.
    Never,
    /// Hardware exception delivery always pushes an error code.
    Always,
    /// #CP exists only when CET is active; its error-code path is CET-dependent.
    CetEnabled,
    /// The architecture leaves the details model-dependent (#MC).
    ModelSpecific,
    /// AMD-specific exception; support depends on an explicitly enabled platform contract.
    VendorSpecific,
}

/// Whether a vector's hardware entry frame contains an error-code qword.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorCodePresence {
    Absent,
    Present,
    Indeterminate,
}

/// The mechanism that caused entry. Software INT n is not hardware exception delivery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntrySource {
    HardwareException,
    SoftwareInterrupt,
    ExternalInterrupt,
}

/// Feature state relevant to the exception-entry ABI.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TrapFeatures {
    pub cet_enabled: bool,
}

pub const fn error_code_policy(vector: u8) -> ErrorCodePolicy {
    match vector {
        8 | 10 | 11 | 12 | 13 | 14 | 17 => ErrorCodePolicy::Always,
        18 => ErrorCodePolicy::ModelSpecific,
        21 => ErrorCodePolicy::CetEnabled,
        29 | 30 => ErrorCodePolicy::VendorSpecific,
        _ => ErrorCodePolicy::Never,
    }
}

pub const fn error_code_presence(vector: u8, features: TrapFeatures) -> ErrorCodePresence {
    match error_code_policy(vector) {
        ErrorCodePolicy::Never => ErrorCodePresence::Absent,
        ErrorCodePolicy::Always => ErrorCodePresence::Present,
        ErrorCodePolicy::CetEnabled => {
            if features.cet_enabled {
                ErrorCodePresence::Present
            } else {
                ErrorCodePresence::Absent
            }
        }
        ErrorCodePolicy::ModelSpecific => ErrorCodePresence::Indeterminate,
        // AMD #VC/#SX hardware delivery includes an error-code qword. The
        // vectors are vendor-specific, but their entry-frame shape is known.
        ErrorCodePolicy::VendorSpecific => ErrorCodePresence::Present,
    }
}

/// Returns whether the stub must synthesize a zero error-code slot.
///
/// None means the vector must use a dedicated path until the platform-specific
/// policy is resolved. Software INT n and external interrupts never receive a
/// hardware exception error code, even when their vector normally has one.
pub const fn requires_synthetic_error_code(
    vector: u8,
    source: EntrySource,
    features: TrapFeatures,
) -> Option<bool> {
    match source {
        EntrySource::SoftwareInterrupt | EntrySource::ExternalInterrupt => Some(true),
        EntrySource::HardwareException => match error_code_presence(vector, features) {
            ErrorCodePresence::Absent => Some(true),
            ErrorCodePresence::Present => Some(false),
            ErrorCodePresence::Indeterminate => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trap_frame_layout_matches_the_assembly_push_order() {
        assert_eq!(size_of::<TrapFrame>(), 22 * 8);
        assert_eq!(TRAP_FRAME_SIZE, 176);
        assert_eq!(offset_of!(TrapFrame, r15), 0);
        assert_eq!(offset_of!(TrapFrame, r8), 7 * 8);
        assert_eq!(offset_of!(TrapFrame, rdi), 8 * 8);
        assert_eq!(offset_of!(TrapFrame, rax), 14 * 8);
        assert_eq!(offset_of!(TrapFrame, vector), 15 * 8);
        assert_eq!(offset_of!(TrapFrame, error_code), 16 * 8);
        assert_eq!(offset_of!(TrapFrame, rip), 17 * 8);
        assert_eq!(offset_of!(TrapFrame, cs), 18 * 8);
        assert_eq!(offset_of!(TrapFrame, rflags), 19 * 8);
        assert_eq!(offset_of!(TrapFrame, rsp), 20 * 8);
        assert_eq!(offset_of!(TrapFrame, ss), 21 * 8);
    }

    #[test]
    fn intel_baseline_error_code_vectors_are_explicit() {
        for vector in [8, 10, 11, 12, 13, 14, 17] {
            assert_eq!(error_code_policy(vector), ErrorCodePolicy::Always);
            assert_eq!(
                error_code_presence(vector, TrapFeatures::default()),
                ErrorCodePresence::Present
            );
        }
        assert_eq!(error_code_policy(20), ErrorCodePolicy::Never); // #VE
        assert_eq!(error_code_policy(3), ErrorCodePolicy::Never); // #BP
        assert_eq!(error_code_policy(6), ErrorCodePolicy::Never); // #UD
    }

    #[test]
    fn control_protection_error_code_is_cet_dependent() {
        assert_eq!(error_code_policy(21), ErrorCodePolicy::CetEnabled);
        assert_eq!(
            error_code_presence(21, TrapFeatures { cet_enabled: false }),
            ErrorCodePresence::Absent
        );
        assert_eq!(
            error_code_presence(21, TrapFeatures { cet_enabled: true }),
            ErrorCodePresence::Present
        );
    }

    #[test]
    fn machine_check_and_amd_specific_vectors_are_not_guessed() {
        assert_eq!(error_code_policy(18), ErrorCodePolicy::ModelSpecific);
        assert_eq!(error_code_policy(29), ErrorCodePolicy::VendorSpecific);
        assert_eq!(error_code_policy(30), ErrorCodePolicy::VendorSpecific);
        assert_eq!(
            error_code_presence(18, TrapFeatures::default()),
            ErrorCodePresence::Indeterminate
        );
        for vector in [29, 30] {
            assert_eq!(
                error_code_presence(vector, TrapFeatures::default()),
                ErrorCodePresence::Present
            );
        }
    }

    #[test]
    fn delivery_mechanism_controls_error_code_normalization() {
        let baseline = TrapFeatures::default();
        assert_eq!(
            requires_synthetic_error_code(14, EntrySource::HardwareException, baseline),
            Some(false)
        );
        assert_eq!(
            requires_synthetic_error_code(14, EntrySource::SoftwareInterrupt, baseline),
            Some(true)
        );
        assert_eq!(
            requires_synthetic_error_code(8, EntrySource::SoftwareInterrupt, baseline),
            Some(true)
        );
        assert_eq!(
            requires_synthetic_error_code(3, EntrySource::HardwareException, baseline),
            Some(true)
        );
        assert_eq!(
            requires_synthetic_error_code(18, EntrySource::HardwareException, baseline),
            None
        );
    }
}
