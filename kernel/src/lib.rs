#![no_std]

//! Minimal no_std kernel workspace boundary.
//!
//! M1 introduces the pinned Limine ABI surface. Boot entry, linker layout,
//! response validation, and UART handoff remain separate implementation steps.

pub mod frame;
pub mod gdt;
pub mod idt;
pub mod limine;
pub mod memory;
pub mod traps;

pub const KERNEL_NAME: &str = "Titmouse OS";
pub const KERNEL_ARCH: &str = "x86_64";
