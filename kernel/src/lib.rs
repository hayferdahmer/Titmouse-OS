#![no_std]

//! Minimal no_std kernel workspace boundary.
//!
//! The executable entry point and Limine protocol integration are introduced
//! in M1 after the toolchain and boot artifacts are pinned and tested.

pub const KERNEL_NAME: &str = "Titmouse OS";
pub const KERNEL_ARCH: &str = "x86_64";
