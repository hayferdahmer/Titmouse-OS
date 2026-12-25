//! Minimal x86-64 CPU feature and control-register accessors for bootstrap paging.
//! Detection/decoding is host-testable; privileged register reads are never
//! executed by host tests and require ring 0 on the target CPU.

use core::arch::asm;

pub const IA32_EFER_MSR: u32 = 0xC000_0080;
pub const CR0_WP: u64 = 1 << 16;
pub const CR4_PAE: u64 = 1 << 5;
pub const CR4_PGE: u64 = 1 << 7;
pub const CR4_LA57: u64 = 1 << 12;
pub const CR4_PCIDE: u64 = 1 << 17;
pub const EFER_NXE: u64 = 1 << 11;
pub const CPUID_EXTENDED_FEATURES_LEAF: u32 = 0x8000_0001;
pub const CPUID_MAX_PHYSICAL_ADDRESS_LEAF: u32 = 0x8000_0008;
pub const CPUID_NX_BIT: u32 = 1 << 20;
pub const MIN_PHYSICAL_ADDRESS_BITS: u8 = 36;
pub const MAX_PHYSICAL_ADDRESS_BITS: u8 = 52;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CpuFeatures {
    pub max_extended_leaf: u32,
    pub nx_supported: bool,
    pub max_physical_address_bits: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CpuFeatureError {
    MissingExtendedLeaf,
    MissingMaxPhysicalAddressLeaf,
    NxUnsupported,
    InvalidPhysicalAddressWidth,
}

/// Decode the CPUID leaves needed by the first 4-level paging implementation.
pub const fn decode_features(
    max_extended_leaf: u32,
    extended_features_edx: u32,
    max_physical_address_eax: u32,
) -> Result<CpuFeatures, CpuFeatureError> {
    if max_extended_leaf < CPUID_EXTENDED_FEATURES_LEAF {
        return Err(CpuFeatureError::MissingExtendedLeaf);
    }
    if max_extended_leaf < CPUID_MAX_PHYSICAL_ADDRESS_LEAF {
        return Err(CpuFeatureError::MissingMaxPhysicalAddressLeaf);
    }

    let nx_supported = extended_features_edx & CPUID_NX_BIT != 0;
    if !nx_supported {
        return Err(CpuFeatureError::NxUnsupported);
    }

    let width = (max_physical_address_eax & 0xff) as u8;
    if width < MIN_PHYSICAL_ADDRESS_BITS || width > MAX_PHYSICAL_ADDRESS_BITS {
        return Err(CpuFeatureError::InvalidPhysicalAddressWidth);
    }

    Ok(CpuFeatures {
        max_extended_leaf,
        nx_supported,
        max_physical_address_bits: width,
    })
}

/// Query the CPU's extended paging features. Missing leaves fail closed.
#[cfg(target_arch = "x86_64")]
pub fn detect_features() -> Result<CpuFeatures, CpuFeatureError> {
    // SAFETY: CPUID is available on the x86-64 architectural baseline.
    let maximum = unsafe { core::arch::x86_64::__cpuid(0x8000_0000) }.eax;
    if maximum < CPUID_EXTENDED_FEATURES_LEAF {
        return Err(CpuFeatureError::MissingExtendedLeaf);
    }
    if maximum < CPUID_MAX_PHYSICAL_ADDRESS_LEAF {
        return Err(CpuFeatureError::MissingMaxPhysicalAddressLeaf);
    }

    // SAFETY: The maximum extended leaf was checked above.
    let features = unsafe { core::arch::x86_64::__cpuid(CPUID_EXTENDED_FEATURES_LEAF) };
    // SAFETY: The maximum extended leaf was checked above.
    let address = unsafe { core::arch::x86_64::__cpuid(CPUID_MAX_PHYSICAL_ADDRESS_LEAF) };
    decode_features(maximum, features.edx, address.eax)
}

/// Read CR0. Caller must execute at CPL0 on x86-64.
#[cfg(target_arch = "x86_64")]
pub unsafe fn read_cr0() -> u64 {
    let value: u64;
    // SAFETY: The caller guarantees privileged execution.
    unsafe {
        asm!("mov {}, cr0", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// Read CR3. Caller must execute at CPL0 on x86-64.
#[cfg(target_arch = "x86_64")]
pub unsafe fn read_cr3() -> u64 {
    let value: u64;
    // SAFETY: The caller guarantees privileged execution.
    unsafe {
        asm!("mov {}, cr3", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// Read CR4. Caller must execute at CPL0 on x86-64.
#[cfg(target_arch = "x86_64")]
pub unsafe fn read_cr4() -> u64 {
    let value: u64;
    // SAFETY: The caller guarantees privileged execution.
    unsafe {
        asm!("mov {}, cr4", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// Read IA32_EFER. Caller must execute at CPL0 and the MSR must be supported.
#[cfg(target_arch = "x86_64")]
pub unsafe fn read_efer() -> u64 {
    let low: u32;
    let high: u32;
    // SAFETY: The caller guarantees privileged execution and MSR availability.
    unsafe {
        asm!(
            "rdmsr",
            in("ecx") IA32_EFER_MSR,
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((high as u64) << 32) | low as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_supported_nx_and_physical_widths() {
        for width in [36, 40, 48, 52] {
            let features = decode_features(
                CPUID_MAX_PHYSICAL_ADDRESS_LEAF,
                CPUID_NX_BIT,
                width as u32,
            )
            .expect("supported CPU feature tuple");
            assert!(features.nx_supported);
            assert_eq!(features.max_physical_address_bits, width);
        }
    }

    #[test]
    fn rejects_missing_extended_feature_leaf() {
        assert_eq!(
            decode_features(0x8000_0000, CPUID_NX_BIT, 48),
            Err(CpuFeatureError::MissingExtendedLeaf)
        );
    }

    #[test]
    fn rejects_missing_max_physical_address_leaf() {
        assert_eq!(
            decode_features(0x8000_0001, CPUID_NX_BIT, 48),
            Err(CpuFeatureError::MissingMaxPhysicalAddressLeaf)
        );
    }

    #[test]
    fn rejects_cpu_without_nx() {
        assert_eq!(
            decode_features(CPUID_MAX_PHYSICAL_ADDRESS_LEAF, 0, 48),
            Err(CpuFeatureError::NxUnsupported)
        );
    }

    #[test]
    fn rejects_invalid_physical_address_width() {
        for width in [0, 31, 32, 35, 53, 64, 255] {
            assert_eq!(
                decode_features(
                    CPUID_MAX_PHYSICAL_ADDRESS_LEAF,
                    CPUID_NX_BIT,
                    width
                ),
                Err(CpuFeatureError::InvalidPhysicalAddressWidth)
            );
        }
    }
}
