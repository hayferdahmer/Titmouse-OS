//! Kernel-owned boot handoff state captured before paging construction.

use core::sync::atomic::{AtomicU64, Ordering};

use crate::limine::REQUESTED_BOOT_STACK_SIZE;

#[repr(C)]
pub struct BootState {
    initial_rsp: AtomicU64,
    requested_stack_size: AtomicU64,
}

impl BootState {
    pub const fn new() -> Self {
        Self {
            initial_rsp: AtomicU64::new(0),
            requested_stack_size: AtomicU64::new(0),
        }
    }

    /// Record the exact Limine entry RSP and the project's requested stack minimum.
    pub fn record_entry(&self, initial_rsp: u64) {
        self.initial_rsp.store(initial_rsp, Ordering::Relaxed);
        self.requested_stack_size
            .store(REQUESTED_BOOT_STACK_SIZE, Ordering::Relaxed);
    }

    pub fn initial_rsp(&self) -> u64 {
        self.initial_rsp.load(Ordering::Relaxed)
    }

    pub fn requested_stack_size(&self) -> u64 {
        self.requested_stack_size.load(Ordering::Relaxed)
    }
}

pub static BOOT_STATE: BootState = BootState::new();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_exact_entry_stack_and_project_requested_size() {
        let state = BootState::new();
        let initial_rsp = 0xffff_ffff_8123_4008;

        state.record_entry(initial_rsp);

        assert_eq!(state.initial_rsp(), initial_rsp);
        assert_eq!(state.requested_stack_size(), 128 * 1024);
    }
}
