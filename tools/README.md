# Pinned boot/toolchain inputs

This file records selected inputs for M0/M1. Build scripts must use exact versions and verify downloaded bytes; never use latest or a moving branch as a build input.

## Rust

- Toolchain: Rust 1.100.1 Stable.
- Target: x86_64-unknown-none.
- rustfmt and clippy components are pinned by rust-toolchain.toml.
- The target is provided by rustup; no nightly/build-std is currently required.

## Limine bootloader

- Project: https://github.com/limine-bootloader/limine
- Release: v12.12.0 (2026-12-16).
- Release tag commit: 6fc3a95 (verified signature shown by official GitHub release page).
- Binary asset: limine-binary.tar.gz.
- SHA-256: c79f417dbda8f431c6907f1306da83205fe4200130d7d5011786d290e860ff40
- Detached signature asset: limine-binary.tar.gz.sig.
- Signing key fingerprint: 05D29860D0A0668AAEFB9D691F3C021BECA23821.
- Official release: https://github.com/limine-bootloader/limine/releases/tag/v12.12.0

The binary archive contains bootloader binaries and the Limine host tool. Its bundled 3RDPARTY.md notices must be retained alongside any redistributed Limine binary/tool; do not strip these notices.

## Limine protocol and Rust ABI binding

- Protocol repository: https://github.com/limine-bootloader/limine-protocol
- Pinned protocol commit: 877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157 (verified commit).
- Header: include/limine.h at that commit.
- Header license: 0BSD; full notice is retained in LIMINE-PROTOCOL-0BSD.txt.
- Requested base revision: 6. Base revisions 0–5 are deprecated in the current protocol specification.
- Rust binding strategy: maintain a minimal in-tree, repr(C) binding for only the requests used by Titmouse OS. Add ABI layout tests against the pinned header. Do not copy a broad third-party runtime into the kernel.

### Crate evaluation (not selected)

- crates.io package limine 0.6.5 advertises base revision 6 and MIT OR Apache-2.0, but its source currently contains #![feature(ptr_metadata)], introducing a nightly dependency. We keep Stable Rust and therefore do not adopt it without a future stable-compatible release or a justified toolchain change.
- limine-protocol-for-rust 0.2.1 is GPL-3.0-or-later; not selected pending an explicit project license decision.
- limine-rs 0.1.2 is an old deprecated package name that was renamed; do not confuse it with the current limine package.

## Deferred to M1 QEMU boot tests

Exact QEMU, OVMF/UEFI firmware, xorriso and host package versions are not yet selected. They must be pinned in the M1 build/test workflow before a QEMU smoke-test result is considered reproducible.
