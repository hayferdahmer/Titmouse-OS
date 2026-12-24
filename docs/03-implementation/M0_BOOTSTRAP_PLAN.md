# M0 — Engineering Baseline и план первого запуска

Статус: **M0, M1.1a–M1.1c, M1.2, M1.3a–M1.3c и M1.4a объединены в main через PR #1–#10 и #12.** Runtime exception foundation и M1.4a allocator прошли exact-head M0/M1 UEFI/QEMU; bootloader/ACPI reclaim, own page tables и CR3 handoff пока не реализованы.
История веток: **work/m0-bootstrap → work/m1-limine-abi → work/m1-entry-uart → work/m1-uefi-qemu → work/m1-memory-validation → work/m1-gdt-idt-exceptions → work/m1-idt-foundation**; PR #1–#7 объединены в main. Текущая дальнейшая работа ведётся от актуального main, а не от устаревших stacked bases.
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

### M1.2 — Memory Map/HHDM Validation (initial acceptance PASS в PR #5)
- Limine Paging Mode Request revision 1 явно фиксирует x86-64 four-level paging; unsupported mode отвергается.
- PhysAddr/VirtAddr и Hhdm API проверяют checked arithmetic, 48-bit canonicality, round-trip и полные диапазоны.
- Response structures, pointer array и каждый MemoryMapEntry проверяются до использования; entry_count ограничен 4096.
- Limine Base Revision 6 guarantees проверяются: sorted base; page alignment и отсутствие пересечений для USABLE и BOOTLOADER_RECLAIMABLE. Non-usable overlaps допустимы.
- Unknown types treated as reserved; только USABLE входит в immediate candidate summary; первые 1 MiB исключены.
- 24 kernel tests и 3 xtask tests прошли; включая overflow, zero length, сортировку, выравнивание, пересечения, duplicate usable, non-usable overlaps, holes, unknown types, lower-MiB exclusion и HHDM boundaries.
- UEFI/QEMU run 51584269894 на code HEAD fa939509f5eb901a02710a179eb761650cefa8e4 подтвердил все пять markers: ENTRY, HHDM, PAGING_MODE_4LVL, MEMMAP и BOOT_OK. Limine signature/checksum, ISO build, ELF checks и evidence upload PASS.
- Наблюдаемая QEMU memory map: 32 entries, 8 USABLE entries, 216801280 allocatable candidate bytes после исключения первого MiB. Это результат конкретной виртуальной конфигурации, не универсальная характеристика оборудования.
- M1.2 не создаёт allocator, не освобождает Bootloader/ACPI Reclaimable и не строит page tables. Эти действия требуют отдельного reservation/ownership design и последующих этапов.

### M1.3 — GDT, TSS/IST, IDT и exception handling (integration status)
- Детальная спецификация и acceptance matrix: [M1_3_GDT_IDT_EXCEPTION_FOUNDATION.md](M1_3_GDT_IDT_EXCEPTION_FOUNDATION.md).
- M1.3a GDT/TSS/IST и M1.3b.1 host-testable IDT foundation merged in main through PR #6–#7.
- Runtime IDT/stubs, Rust #BP/#PF handlers, CR2 capture and genuine hardware #DF test are merged in main through PR #8–#10; each rebased exact head passed M0 and M1 UEFI/QEMU.
- IF=0 remains mandatory; no PIC/APIC, scheduler, heap, own page tables or user mode in this foundation.
- M1.4b page-table/permission fault tests can now rely on the merged runtime #PF handler; own page tables/NXE/WP/CR3 are still not implemented.
- Framebuffer output remains an independent optional task.

## 8. GDT/IDT, allocator и isa-debug-exit: последовательность

- **M1.3:** сначала собственные GDT/TSS/IST/IDT и минимальная exception foundation по отдельной acceptance matrix. SMEP/SMAP и SYSCALL/SYSRET остаются отложенными до появления VM и user-memory ABI.
- **M1.4a:** physical frame allocator по DEC-006 merged in PR #12. Final exact HEAD `457c05ca92b41ee9c95d24b13f109c4e0c88c460`; M0 #51615281765 PASS (50 kernel + 6 xtask tests), M1 #51615281805 PASS (default, #BP, #PF, genuine #DF QEMU profiles). Подробный контракт и ограничения: [M1_4_MEMORY_MANAGEMENT_FOUNDATION.md](M1_4_MEMORY_MANAGEMENT_FOUNDATION.md).
- **M1.4b:** собственные 4-level page tables по DEC-007, NXE/W^X и безопасный CR3 handoff. Предпосылки выполнены: M1.3 runtime exceptions и M1.4a allocator объединены в main; реализация M1.4b ещё не начата.
- **После M1.4:** ранний bump allocator/heap по DEC-008 — отдельный этап; не смешивать его с physical frame allocator и page-table bootstrap.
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
- Historical note: after M1.2, GDT/IDT and exception handling were integrated through PR #6–#10; the next physical-memory slice M1.4a was subsequently integrated through PR #12. M1.4b remains the next unimplemented kernel-memory milestone.
- Historical implementation branch was work/m1-memory-validation, stacked on work/m1-uefi-qemu. Code head fa939509f5eb901a02710a179eb761650cefa8e4 passed M0 run 51584269924 and M1/QEMU run 51584269894. This work was later merged to main via PR #5.
- PR #1–#10 and PR #12 are merged into main. Original PR #11 was closed as superseded by the rebased integration PR #12; PR #13 was a duplicate verification branch and is closed. No release/tag/production action was taken.


## 14. CI workflow governance

- GitHub Actions is the selected implementation platform for CI. The policy and authority boundaries are documented in [CI_WORKFLOW_GOVERNANCE.md](CI_WORKFLOW_GOVERNANCE.md).
- M0 CI remains a fast formatting, host-test and ELF build gate.
- M1.1c adds verified Limine inputs, UEFI image creation, bounded QEMU boot and retained serial evidence.
- No formatter auto-commit, bot merge, auto-release or signing key in ordinary CI.
- M1.1c was implemented in PR #4 (now merged); M0 and M1 workflows passed on its final HEAD. M1.2 extends the QEMU smoke assertions to require HHDM, explicit paging mode, memory map and boot-success markers; its final implementation HEAD fa939509f5eb901a02710a179eb761650cefa8e4 passed both workflows and was merged via PR #5.
