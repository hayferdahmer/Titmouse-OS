# M0 — Engineering Baseline и план первого запуска

Статус: **M0 и M1.1a–M1.1c реализованы; первый UEFI/QEMU boot и повторный CI на HEAD PR #4 PASS. M1.2 Memory Map/HHDM Validation — в разработке в Draft PR #5.**
Ветки работ: **work/m0-bootstrap → work/m1-limine-abi → work/m1-entry-uart → work/m1-uefi-qemu → work/m1-memory-validation**.
Базовая архитектура: DEC-001…DEC-055. Этот документ не создаёт новые архитектурные решения и не меняет их.

## 1. Цель

Перевести репозиторий из документационного состояния в воспроизводимую инженерную среду. M0 создаёт workspace, закрепляет toolchain/инструменты, build path и базовые CI checks. Первый загружаемый Rust kernel через Limine в QEMU с UART marker — цель следующего milestone M1.

M0 не является готовым ядром и не реализует kernel runtime. M1 также не включает изоляцию процессов, полноценную обработку исключений, allocator, криптографию, TPM, сеть или пользовательскую среду.

## 2. Проверенное исходное состояние репозитория

На момент начала M0:
- в корне присутствуют README.md и каталог docs;
- Cargo workspace, Cargo.lock, rust-toolchain.toml, исходники Rust, linker script, Limine configuration, QEMU scripts и GitHub Actions workflows отсутствуют;
- README всё ещё описывает проект как находящийся только на этапе архитектурного проектирования; это описание обновляется вместе с началом M0;
- ROADMAP уже содержит требования к Limine boot, memory map validation, HHDM, framebuffer, boot handoff и QEMU testing. M0/M1 должны реализовать их поэтапно, а не переопределять.

Следовательно, пока нет существующего кода, который можно безопасно расширить. Первый workspace создаётся с нуля в отдельной рабочей ветке.

## 3. Принципы реализации

1. **Stable-first.** Сначала проверить официальный target x86_64-unknown-none на закреплённом Stable Rust. Этот target официально поддерживается Rust, не содержит std, не имеет встроенного allocator и генерирует ELF. Nightly не вводится только потому, что проект — ядро. Nightly допустим лишь при документированной необходимости.
2. **Точный pin.** После проверки окружения закрепить конкретный Rust toolchain, target, Limine release/tag и commit, protocol base revision, crate versions, host tools и QEMU version. Нельзя оставлять nightly без даты или плавающие latest/branch refs.
3. **Зависимости по лицензии и provenance.** Не добавлять crate только по названию. Проверить исходный репозиторий, release, license, unsafe surface, поддерживаемую protocol revision, транзитивные зависимости и lockfile.
4. **No_std boundary.** Kernel — no_std + no_main; xtask — обычная host-side программа со std. Не смешивать host tooling и kernel target.
5. **Small vertical slice.** Сначала получить загрузку и serial marker. Не включать heap, scheduler, GDT/IDT, paging replacement или framebuffer drawing в первый проход, пока их prerequisites не проверены.
6. **Fail visibly.** Ошибки отсутствующих/неподдерживаемых Limine responses и malformed boot data приводят к диагностике и контролируемой остановке, а не к неявному продолжению.
7. **No security overclaims.** Limine boot в QEMU не означает Secure Boot, подписанную цепочку, anti-rollback или production security.
8. **No secret material.** В M0 нет ключей подписи релизов, приватных ключей или TPM provisioning.

## 4. Начальная структура workspace

Предлагаемая структура, подлежащая проверке на этапе реализации:

- Cargo.toml — workspace root;
- Cargo.lock — committed lockfile;
- rust-toolchain.toml — exact pinned toolchain after validation;
- .cargo/config.toml — target and xtask alias, if useful;
- kernel/Cargo.toml, kernel/linker.ld, kernel/src/main.rs;
- xtask/Cargo.toml, xtask/src/main.rs;
- boot/limine.conf;
- tools/README.md — pinned tool versions and checksums;
- .github/workflows/kernel-ci.yml;
- docs/.

Не создавать shared crate до появления реально общих типов/контрактов. Если он понадобится, он должен быть no_std, без host-only dependencies и с независимыми unit tests. Это сознательно более узкий старт, чем предложение сразу создавать три crate.

## 5. Toolchain и target

- Целевой Rust triple: x86_64-unknown-none.
- Сначала проверить официальный precompiled target через rustup Stable. Официальный Rust platform guide указывает, что target Tier 2, freestanding ELF, без std, и доступен через rustup target add x86_64-unknown-none.
- rust-src и llvm-tools-preview не добавлять автоматически: они нужны только если выбранный build/link/image workflow действительно их требует.
- nightly / build-std разрешать только при выявленной блокирующей причине и отдельном документировании.
- Зафиксирована Rust 1.100.1 Stable; CI успешно установил toolchain и проверил x86_64-unknown-none.
- Cargo.lock обязателен для workspace и host tooling; зависимости kernel — минимальные и явно разрешённые.

## 6. Limine и protocol binding

- Использовать официальный Limine bootloader release с точным tag/commit и проверяемым checksum/signature.
- **Выбран Limine v12.12.0** (release 2026-12-16), tag commit 6fc3a95; официальный release page показывает verified signature. Для binary asset limine-binary.tar.gz закреплён SHA-256 c79f417dbda8f431c6907f1306da83205fe4200130d7d5011786d290e860ff40 и signing fingerprint 05D29860D0A0668AAEFB9D691F3C021BECA23821.
- **Protocol source закреплён** на verified commit 877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157; requested base revision — 6. Base revisions 0–5 помечены текущей спецификацией deprecated.
- **Rust binding:** используем минимальные in-tree repr(C) определения из официального include/limine.h (SPDX 0BSD), только для реально используемых requests. Полный 0BSD notice сохранён в tools/licenses/LIMINE-PROTOCOL-0BSD.txt; ABI layout tests обязательны.
- Crate limine 0.6.5 не выбран: его source включает #![feature(ptr_metadata)] и тем самым создаёт nightly dependency. Crate limine-protocol-for-rust 0.2.1 не выбран из-за GPL-3.0-or-later; старый limine-rs 0.1.2 deprecated/renamed. Подробности и checksums: tools/README.md.
- В первом проходе запросить только необходимые ответы: base revision, bootloader info (диагностика), memory map и HHDM. Framebuffer request можно включить, но запись в framebuffer отложить до проверки размеров, pitch, bpp, memory model, masks и адресного диапазона.
- Base revision и response revisions выбрать после проверки совместимости bootloader release, protocol specification и binding. Не копировать старые примеры с base revision 0 без проверки актуальной спецификации.
- Лимине-ответы, указатели, счётчики, длины, арифметика диапазонов и пересечения проверяются до использования. Сами указатели не становятся доверенными только потому, что их передал bootloader.
- HHDM — kernel-only mapping; он не разрешает доступ user-space и не заменяет проверку memory map.

## 7. Первый boot slice

### M0.1 — workspace/build
- Создать workspace root, kernel и xtask.
- Настроить target, linker script, panic handler и минимальный entry path.
- Собрать ELF без std; проверить секции, entry point и linker map.
- Собрать bootable image с pinned Limine binary release.
- Не скачивать плавающие версии инструментов в CI.

### M1.1a — Limine ABI groundwork (реализовано в PR #2)
- In-tree repr(C) ABI definitions для Base Revision 6, HHDM, memory map и framebuffer.
- Request IDs и три protocol delimiters.
- Host-side layout tests: sizes, alignments, offsets и request IDs.
- GitHub Actions: 7 tests PASS; kernel target check PASS.

### M1.1b — higher-half ELF, entry и UART (реализовано в PR #3)
- x86-64 linker script с явными PHDRS: RW Limine requests, RX text, R rodata, RW data/BSS; KEEP в protocol order.
- Higher-half link address 0xffffffff80000000, code-model=kernel, static relocation, page-size и no-exec-stack linker flags.
- no_std/no_main kernel binary и kmain; Limine Base Revision 6 entry-state assumptions перепроверены по pinned protocol.
- COM1 UART 115200 8N1, bounded polling, panic marker и cli/hlt halt.
- Volatile reads для изменяемых Limine request fields и response data; ранние canonicality/alignment/count/overflow checks.
- CI собирает ELF и проверяет entry point, .limine_requests после GC и PT_LOAD permissions. Подтверждены 4 сегмента: RW, RX, R, RW; W+X отсутствует.
- Это подтверждение корректной сборки и ELF layout, не доказательство реального boot.

### M1.1c — UEFI image и первый QEMU boot (реализовано в PR #4)
- Limine v12.12.0 binary archive проверяется по закреплённому SHA-256 и detached GPG signature/fingerprint до распаковки; upstream 3RDPARTY notices сохраняются.
- QEMU, OVMF и xorriso закреплены в CI; создаётся UEFI boot image и Limine configuration.
- QEMU UEFI запускает x86-64 kernel; COM1 serial log сохраняется как evidence.
- Успешный запуск подтверждён: TITMOUSE_ENTRY и TITMOUSE_BOOT_OK наблюдались в serial log; timeout не сработал.
- CI требует оба маркера, сохраняет serial evidence и имеет ограниченный timeout.
- Сборка ELF и реальная загрузка остаются разными acceptance gates.

### M1.2 — Memory Map/HHDM Validation (реализуется в PR #5)
- Проверить Limine HHDM и Paging Mode responses; текущая конфигурация явно закрепляет x86-64 four-level paging.
- Использовать PhysAddr/VirtAddr newtypes и проверяемые HHDM преобразования с checked arithmetic и canonicality checks.
- Проверить полные диапазоны response structures, pointer array и каждой MemoryMapEntry до чтения.
- Ограничить entry_count защитным пределом; проверять null, alignment, zero length, base + length overflow и поддерживаемые response revisions.
- Проверить гарантии Limine Base Revision 6: сортировку по base; page alignment и отсутствие пересечений для USABLE и BOOTLOADER_RECLAIMABLE.
- Не «чинить» нарушение протокола сортировкой или догадками: malformed map приводит к отказу загрузки.
- Разрешать overlap между non-usable entries: спецификация Limine допускает его. Не-usable и unknown types никогда не становятся allocatable.
- Считать только USABLE немедленно пригодной памятью; исключать диапазон ниже 1 MiB. ACPI/bootloader reclaimable не освобождать в M1.2.
- Host tests покрывают overflow, zero length, сортировку, выравнивание, пересечения, duplicate usable entries, unknown types, lower-MiB exclusion и HHDM boundaries.
- QEMU smoke gate требует HHDM, paging-mode, memory-map и boot-success markers.
- Не создавать allocator и не освобождать память в M1.2. Bitmap Frame Allocator — отдельный следующий этап после полной reservation map.

### M1.3 — framebuffer (опционально после UART)
- Проверить count, pointer, dimensions, pitch, bpp, memory model, channel masks и overflow при вычислении размера.
- Проверить, что адрес доступен в текущем mapping и диапазон относится к framebuffer memory map entry.
- Только затем вывести простой статус/пиксель. UART остаётся независимым диагностическим каналом.

## 8. GDT/IDT, allocator и isa-debug-exit: последовательность

Предложение включить всё в первый запуск слишком широкое. Разбить так:

- **После первого UART boot:** GDT/IDT и exception handlers как отдельный проверяемый этап. Double Fault handler требует корректного IST/TSS setup; Page Fault handler должен безопасно читать и печатать только валидные fault metadata.
- **Затем:** physical memory normalization и bitmap frame allocator по DEC-006; тесты границ, reserved ranges, zero-on-allocation и overflow.
- **Затем:** virtual memory ownership/mapping contract по DEC-007; только после этого ранний bump allocator и затем heap по DEC-008.
- **Не создавать GlobalAlloc на первом boot.** alloc требует корректного allocator и OOM behavior; глобальный heap до VM/frame lifecycle увеличит риск use-after-free и повреждения памяти.
- **QEMU isa-debug-exit:** добавить для автоматических тестов отдельным device и отдельным test mode. Устройство кодирует guest value в exit status процесса QEMU; успешный guest exit обычно не равен host exit code 0. Скрипт обязан проверять ожидаемый код, serial PASS marker и отсутствие timeout. Нельзя трактовать любой ненулевой exit code как провал или любой завершившийся QEMU как успех.

## 9. CI и качество

Минимальные проверки:
- formatting (cargo fmt --check);
- workspace metadata/lockfile consistency;
- host-side unit tests для xtask и будущего shared;
- kernel build для закреплённого target;
- проверка ELF/sections/entry point;
- сборка boot image;
- QEMU smoke boot с serial marker и timeout;
- отрицательные тесты parser/helper functions на host target;
- checksum verification для скачиваемых tool artifacts;
- license/source/dependency audit.

Не делать CI release signer и не помещать секреты подписи в Actions. CI build success не является release authorization.

## 10. M0/M1 acceptance gates

**M0 complete**, когда:
- pinned Rust toolchain/target, Limine release, protocol revision, source commit, binding license и checksums задокументированы;
- workspace и lockfile существуют;
- лицензии/источники всех прямых зависимостей проверены;
- локальный build path описан; CI build path выполнен на pinned inputs и завершился PASS. Локальный запуск на Windows в этом цикле не заявляется как проверенный;
- базовые quality checks работают.

**M1 bootable skeleton complete**, когда:
- Limine boot image собирается из закреплённых inputs;
- kernel загружается в QEMU UEFI x86-64;
- UART marker наблюдаем в CI;
- memory map/HHDM responses валидируются до использования;
- timeout и отрицательные тесты работают;
- сборка не заявляет Secure Boot/anti-rollback/production security;
- все артефакты и версии инструментов можно повторно определить.

## 11. Вне M0/M1

Не реализуются: scheduler, process isolation, user-space, IPC, driver framework, storage/filesystem, disk encryption, TPM, TUF updater, trusted time, Tor/network, graphics compositor, Windows compatibility. Их архитектура уже описана и будет реализовываться по отдельным этапам после boot/memory foundations.

## 12. Проверенные внешние ориентиры

- Rust target: https://doc.rust-lang.org/rustc/platform-support/x86_64-unknown-none.html
- Limine protocol (pinned): https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md
- Limine headers (pinned): https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/include/limine.h
- Limine releases: https://github.com/limine-bootloader/limine/releases
- Rust limine crate: https://crates.io/crates/limine
- QEMU system invocation: https://www.qemu.org/docs/master/system/invocation.html

Все версии и API должны быть повторно проверены и закреплены на момент реализации. Ссылки на moving branches используются для чтения спецификации, но не как build inputs.


## 13. Implementation status (2026-12-24)

- M0 — complete; pinned Rust 1.100.1 Stable CI baseline passed.
- M1.1a — implemented and CI-verified in https://github.com/hayferdahmer/Titmouse-OS/pull/2.
- M1.1b — implemented and CI-verified in https://github.com/hayferdahmer/Titmouse-OS/pull/3: ELF entry 0xffffffff80002610; four PT_LOAD segments RW/RX/R/RW; retained Limine requests; no W+X.
- M1.1c — first UEFI boot successfully verified in GitHub Actions run 51580491918 at code head 416d335957c680d446a5cccadde5331a69405034: Limine v12.12.0 SHA-256 and GPG signature passed; UEFI ISO was created; QEMU/OVMF boot serial log contained both TITMOUSE_ENTRY and TITMOUSE_BOOT_OK; timeout was not hit; evidence artifact was uploaded.
- The PR #4 final head 5d732bbd6d4efe9af09953982bd062f04b37d1ad passed both M0 CI and M1 UEFI/QEMU CI (run 51580831595).
- M1.1c first-boot objective is demonstrated. Full M1 acceptance is pending M1.2 validation and its QEMU/negative-test evidence.
- M1.2 implementation branch is work/m1-memory-validation, stacked on work/m1-uefi-qemu. PR #5 is being prepared; no changes to main.
- PR #1–#4 remain Draft and unmerged.


## 14. CI workflow governance

- GitHub Actions is the selected implementation platform for CI. The policy and authority boundaries are documented in [CI_WORKFLOW_GOVERNANCE.md](CI_WORKFLOW_GOVERNANCE.md).
- M0 CI remains a fast formatting, host-test and ELF build gate.
- M1.1c adds verified Limine inputs, UEFI image creation, bounded QEMU boot and retained serial evidence.
- No formatter auto-commit, bot merge, auto-release or signing key in ordinary CI.
- M1.1c workflow is implemented in Draft PR #4; M0 and M1 workflows both passed on its final HEAD. M1.2 extends the QEMU smoke assertions to require HHDM and memory-map markers.
