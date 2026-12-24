# Pinned boot/toolchain inputs

This file records selected inputs for M0/M1. Build scripts must use exact versions and verify downloaded bytes; never use latest or a moving branch as a build input.

## Rust

- Toolchain: Rust 1.100.1 Stable.
- Target: x86_64-unknown-none.
- rustfmt and clippy components are pinned by rust-toolchain.toml.
- The target is provided by rustup; no nightly/build-std is currently required.

## Limine bootloader

- Project: https://github.com/limine-bootloader/limine
- Release: v12.12.0 (2026-12-16), immutable GitHub release.
- Release tag commit: 6fc3a95.
- Binary asset: limine-binary.tar.gz.
- SHA-256: c79f417dbda8f431c6907f1306da83205fe4200130d7d5011786d290e860ff40.
- Detached signature asset: limine-binary.tar.gz.sig.
- Signature asset SHA-256: f7328d4274103c4c86364fc7334780c3558de33b3f5b3b281aa422c9a07924de4a.
- Signing key fingerprint: 05D29860D0A0668AAEFB9D691F3C021BECA23821.
- Official release: https://github.com/limine-bootloader/limine/releases/tag/v12.12.0.
- CI verifies SHA-256 and the detached GPG signature before extracting or using any binary.
- CI extracts exactly one each of BOOTX64.EFI, limine-uefi-cd.bin and 3RDPARTY.md; the notice is copied into the generated ISO staging root.

## Limine protocol and Rust ABI binding

- Protocol repository: https://github.com/limine-bootloader/limine-protocol.
- Pinned protocol commit: 877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157.
- Header: include/limine.h at that commit.
- Header license: 0BSD; full notice is retained in LIMINE-PROTOCOL-0BSD.txt.
- Requested base revision: 6. Base revisions 0–5 are deprecated in the current protocol specification.
- Rust binding strategy: maintain a minimal in-tree, repr(C) binding for only the requests used by Titmouse OS. Add ABI layout tests against the pinned header. Do not copy a broad third-party runtime into the kernel.

### Crate evaluation (not selected)

- crates.io package limine 0.6.5 advertises base revision 6 and MIT OR Apache-2.0, but its source currently contains #![feature(ptr_metadata)], introducing a nightly dependency. We keep Stable Rust and therefore do not adopt it without a future stable-compatible release or a justified toolchain change.
- limine-protocol-for-rust 0.2.1 is GPL-3.0-or-later; not selected pending an explicit project license decision.
- limine-rs 0.1.2 is an old deprecated package name that was renamed; do not confuse it with the current limine package.

## UEFI image and QEMU test environment

- CI runner image: ubuntu-24.04 (GitHub-hosted; the runner image itself is managed by GitHub and is not immutable).
- QEMU system x86 package: 1:8.2.2+ds-0ubuntu1.20.
- OVMF package: 2024.02-2ubuntu0.10.
- xorriso package: 1:1.5.6-1.1ubuntu3.
- Rust build toolchain: 1.100.1 Stable.
- The CI job installs the exact package versions above and records their resolved versions. If Ubuntu removes a pinned package version, CI must fail visibly; do not silently install a different version.
- OVMF_CODE is opened read-only. Each QEMU run receives a fresh private copy of the OVMF_VARS template.
- The first M1 image is UEFI-only. BIOS boot support is intentionally not included.
- ISO layout: EFI/BOOT/BOOTX64.EFI, EFI/BOOT/limine.conf, boot/kernel.elf, boot/limine-uefi-cd.bin and 3RDPARTY.md.
- The xorriso invocation follows the UEFI image construction documented by the pinned Limine v12.12.0 release; it uses limine-uefi-cd.bin as the El Torito EFI boot image, not BOOTX64.EFI.
- No Secure Boot, enrolled config hash, measured boot, TPM or production trust claim is made by this smoke test.

## QEMU smoke-test contract

- Firmware: OVMF x86-64.
- Machine: q35 with TCG; no host KVM dependency.
- Serial: QEMU captures COM1 to a per-run file under target/test-artifacts/.
- Success requires both TITMOUSE_ENTRY and TITMOUSE_BOOT_OK in the serial log.
- QEMU is stopped by xtask after both markers are observed; process exit status is not treated as boot success.
- A 20-second xtask timeout kills QEMU, retains the serial log and returns failure with TIMEOUT.
- Each invocation creates a unique artifact directory and a fresh OVMF_VARS copy, avoiding shared writable NVRAM state.
- isa-debug-exit is not used in this initial smoke test because the kernel's expected terminal path is cli/hlt. A future test-mode exit protocol must define and normalize its guest/host status explicitly.
