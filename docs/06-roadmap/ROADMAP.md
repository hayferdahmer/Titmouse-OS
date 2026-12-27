# Дорожная карта Синицы

Статус: предварительная архитектурная дорожная карта. Этапы задают последовательность и цели работ, а не гарантированные календарные сроки; даты не назначаются без подтверждённых оценок.

## Этап 0 — проектная основа

**Состояние baseline main перед документационным PR: PR #1–#10, #12, #14–#19 объединены; PR #11 и #13 закрыты без merge. M1.4b.1 (PR #16) реализован: entry ABI, BootState, CPU/control-register helpers и typed paging primitives. Он прошёл M1 UEFI/QEMU на exact PR HEAD #51837142948. Последний подтверждённый M0 CI на baseline main SHA `9e413684143178569a26c338f03ba0c6f630b638` — run [#529](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/52001791497), PASS. Проверки PR HEAD и итогового merge commit документационного PR фиксируются отдельно. Следующий срез — M1.4b.2: inactive PageTableBuilder и независимый аудит дерева; CR3 handoff отделён в M1.4b.3.**

**Границы подтверждённого boot evidence:** проверены UEFI boot image в QEMU/OVMF и kernel COM1 serial output. Это не подтверждает Secure Boot, TPM measured boot/attestation или hardware-backed trust chain. Framebuffer response пока не валидируется и framebuffer output не реализован; module-list request/response и ACPI discovery/validation также не реализованы. Эти пункты остаются открытыми и не должны отмечаться завершёнными из-за успешного UEFI/QEMU boot.
Подробный исполняемый план: [M0_BOOTSTRAP_PLAN.md](../03-implementation/M0_BOOTSTRAP_PLAN.md). Проектный план следующего среза: [M1_4B_PAGE_TABLE_BUILDER_PLAN.md](../03-implementation/M1_4B_PAGE_TABLE_BUILDER_PLAN.md).

Историческая трассируемость: PR #8–#10 вошли в main консолидированными коммитами, поэтому промежуточные состояния этих PR не восстанавливаются через `git bisect` по main. Исходные SHA, обсуждения и CI evidence сохранены в [PR #8](https://github.com/hayferdahmer/Titmouse-OS/pull/8), [PR #9](https://github.com/hayferdahmer/Titmouse-OS/pull/9) и [PR #10](https://github.com/hayferdahmer/Titmouse-OS/pull/10).

### M0 — Engineering Baseline
- [x] Создать Cargo workspace и минимальные kernel/xtask crates.
- [x] Проверить Stable Rust и официальный target x86_64-unknown-none; закрепить точную версию toolchain (Rust 1.100.1).
- [x] Закрепить Limine v12.12.0, protocol base revision 6, verified protocol source commit и минимальный in-tree 0BSD Rust ABI binding; сторонний limine crate не принят из-за nightly feature.
- [x] Закрепить Limine host tool release, checksum, signing fingerprint и license notices; QEMU/OVMF/xorriso pins перенесены в M1 до первого QEMU boot.
- [x] Добавить Cargo.lock, форматирование, базовые host tests и CI build checks (M0 CI PASS).
- [x] Описать локальный build path и подтвердить pinned CI workspace/target checks (M0_VERIFY_OK).

### M1 — Bootable Rust Skeleton
- [x] Собрать и проверить минимальный no_std kernel ELF для x86_64-unknown-none (Rust 1.100.1; entry в higher-half; PT_LOAD RW/RX/R/RW; без W+X).
- [x] Создать UEFI boot image с закреплённым Limine и загрузить его в QEMU UEFI x86-64 (Actions run 51580491918).
- [x] Наблюдать TITMOUSE_ENTRY и TITMOUSE_BOOT_OK через COM1 serial log в реальном QEMU run.
- [x] M1.2 initial validation slice: Limine Paging Mode, HHDM и Memory Map проверяются до BOOT_OK; host negative tests и QEMU markers PASS; код объединён в main через PR #5. Allocator/reclaim остаются отдельными этапами.
- [x] Добавить timeout-protected QEMU smoke test с serial markers и сохранением evidence; isa-debug-exit намеренно не используется в первом smoke path, потому что kernel завершает работу через cli/hlt.
- [ ] Добавить framebuffer output отдельным необязательным этапом после UART и проверки framebuffer metadata.

- [x] x86-64 и принцип HAL.
- [x] Гибридная совместимость с Windows-приложениями.
- [x] Микроядерная архитектура.
- [x] Каталог референсов и правила лицензионной проверки.
- [x] Завершить опрос архитектурных требований 30/30; решения DEC-001…DEC-031 зафиксированы.
- [x] Завершить дополнительную серию из 30 вопросов по OOM, anti-rollback, Root/Recovery/Time trust, offline catch-up и TPM re-binding; решения DEC-032…DEC-055 зафиксированы и документально cross-reviewed.
- [x] Утвердить базовую модель угроз и security invariants (DEC-031); дальнейшие изменения — через threat-model review.
- [ ] Завершить отдельную редакционную проверку Vision, security principles и общего словаря терминов.
- [ ] Утвердить лицензию репозитория и политику сторонних компонентов.

## Этап 1 — загрузочная система (Limine, x86-64)
Архитектурная спецификация: [BOOT_PROTOCOL.md](../02-architecture/BOOT_PROTOCOL.md).
- [x] Выбрать Limine как загрузчик и boot protocol (DEC-005).
- [x] Закрепить конкретные версии Limine, protocol и Rust bindings по commit/tag; проверить лицензии и notices (M0/M1.1a, PR #1–#2).
- [ ] Зафиксировать UEFI x86-64, CPU features и требования к QEMU.
- [x] Реализовать и проверить базовые M1.2 requests/responses: Base Revision, Paging Mode, HHDM и Memory Map; проверить pointer ranges, размеры, переполнения, выравнивание и Limine Base Revision 6 guarantees (M1.2 CI/QEMU PASS, merged PR #5).
- [ ] Framebuffer: request присутствует в in-tree Limine ABI, но response validation и framebuffer output ещё не реализованы; отдельная необязательная задача после UART.
- [ ] Module list: request/response и проверка модулей ещё не реализованы.
- [ ] ACPI: discovery/response validation ещё не реализованы; добавить при появлении соответствующего boot milestone.
- [ ] Описать boot handoff и безопасное освобождение bootloader-reclaimable memory после перехода на собственные page tables.
- [ ] Определить формат, манифест и политику проверки загружаемых модулей; модуль не считается запущенным процессом до проверки и создания изолированного address space.
- [ ] Вывести раннюю диагностику через framebuffer/serial без небезопасного доступа из user-space.
- [ ] Определить воспроизводимую сборку и тесты загрузки/ошибочных boot responses в QEMU.

## Этап 2 — микроядро x86-64
Архитектура физической памяти: [PHYSICAL_MEMORY.md](../02-architecture/PHYSICAL_MEMORY.md).
- [ ] Определить границы ядра и syscall ABI.
- [ ] Разобрать и нормализовать Limine memory map, зарезервировать занятые диапазоны.
- [x] Реализовать initial bitmap physical frame allocator с cursor-based поиском по validated USABLE ranges (M1.4a, PR #12). Bitmap отражает только текущее состояние free/allocated; invalid/double-free detection — best-effort. Owner attribution, generation counters, stale-handle detection и SMP synchronization не реализованы и остаются будущими задачами.
- [x] Обеспечить zero-on-allocation до возврата фрейма вызывающему коду (M1.4a, PR #12; QEMU zero-on-reuse PASS).
- [ ] Определить интерфейс FrameAllocator, независимый от конкретного алгоритма.
- [ ] Определить требования SMP-синхронизации, затем реализовать конкурентный доступ.
- [ ] Реализовать виртуальную память по [VIRTUAL_MEMORY.md](../02-architecture/VIRTUAL_MEMORY.md): отдельное address space на процесс.
- [ ] Обеспечить User/Supervisor separation, W^X и отсутствие HHDM в user-space.
- [ ] Реализовать явную shared memory только через IPC/capabilities; покрыть lifecycle и revoke тестами.
- [ ] Проверить page faults, map/unmap races, TLB invalidation/shootdown и SMP.
- [ ] Оценить KPTI по CPU baseline и threat model отдельным решением.
- [ ] Спроектировать IPC и capabilities.
- [ ] Отложить специализированный DMA/contiguous allocator до появления требований первого драйвера.

- [ ] Спроектировать временный bump allocator ранней загрузки и безопасную передачу учёта памяти.
- [ ] Выбрать общий `no_std` heap allocator после upstream/license/unsafe/SMP audit; скрыть его за внутренним контрактом.
- [ ] Определить OOM, alignment, locking, reentrancy и допустимые execution contexts.
- [x] Реализовать initial zero-on-allocation и best-effort invalid/double-free checks в M1.4a; интеграция с собственным VM/page-table manager остаётся будущим этапом.
- [ ] Профилировать реальные размеры/частоты объектов; добавлять Slab size classes только при подтверждённой пользе.
- [ ] Проверить крупные выделения через VM/FrameAllocator и согласовать их с DMA-контрактом.
- [ ] Добавить boundary tests, fuzzing и fault injection.
- [ ] Добиться воспроизводимой загрузки в QEMU.

## Этап 3 — базовые user-space службы
- [ ] Supervisor/process manager и IPC runtime.
- [ ] Driver service framework.
- [ ] Storage/filesystem service.
- [ ] Network stack и policy enforcement.
- [ ] Logging, diagnostics и privacy-by-design crash reporting.

## Этап 4 — пользовательская среда
- [ ] Display server/compositor и window manager.
- [ ] Shell, настройки, файловый менеджер и терминал.
- [ ] Русская локализация и accessibility.
- [ ] Безопасная модель приложений и разрешений.

## Этап 5 — безопасность и приватность
- [ ] Capability audit и sandboxing.
- [ ] Secure Boot/update chain, подпись и rollback; Secure Boot validation и TPM measured boot/attestation не реализованы и не следуют из факта UEFI/QEMU загрузки.
- [ ] Firewall, DNS и защита от утечек.
- [ ] Tor service на базе Arti с fail-closed политикой и тестами.
- [ ] Шифрование хранилищ и управление ключами.
- [ ] Security audit и incident response.

## Этап 6 — системные приложения
- [ ] Архиватор и проверка целостности.
- [ ] Менеджер паролей.
- [ ] Системная очистка с preview и allowlist.
- [ ] Центр безопасности, сканирование и отчёты.
- [ ] Сетевой центр VPN/proxy/Tor/DNS.

## Этап 7 — Windows Compatibility Subsystem
- [ ] PE loader и ABI boundaries.
- [ ] Базовые Win32 API и тестовый набор.
- [ ] Runtime/COM/.NET по отдельным профилям.
- [ ] Графические API и мультимедиа.
- [ ] Каталог подтверждённо совместимых приложений.
- [ ] VM fallback с отдельно лицензированной Windows.

## Этап 8 — редакции и выпуск
- [ ] Утвердить функциональное разделение Весна/Осень/Лето/Зима.
- [ ] Утвердить лицензирование и распространение.
- [ ] Обеспечить одинаковый уровень security updates во всех редакциях.
- [ ] Определить release engineering, rollback и поддержку.

Каждая крупная функция получает отдельный mini-roadmap, threat model, критерии приёмки, тестовую матрицу и лицензионную проверку.


### M1.3 — GDT, TSS/IST, IDT и обработка исключений
- [x] M1.3a: GDT/TSS/IST, LGDT/far CS reload/LTR, SGDT/STR readback — merged PR #6; QEMU/OVMF PASS.
- [x] M1.3b.1: host-testable IDT descriptor/table builder — merged PR #7; 256 entries, 16-byte aligned gates, DPL0 Interrupt Gate, IST policy, host tests. Runtime activation is not part of this substep.
- [x] M1.3b.2: runtime IDT activation, IDTR readback, audited assembly stubs, normalized vector/error-code frame and Rust ABI entry — merged in PR #8; exact-head M0/M1 passed.
- [x] M1.3b.3: Rust exception handlers, #BP return, #PF CR2 capture and bounded diagnostics — merged in PR #9; exact-head M0/M1 passed.
- [x] M1.3c: genuine hardware #DF escalation on IST1 — merged in PR #10; exact-head M0/M1 passed.
- [ ] Keep IF=0; no external IRQs, APIC/PIC, scheduler, allocator, heap or user mode in M1.3.
- [x] Before M1.4b VM fault testing, merge and revalidate PR #8–#10 on top of current main; combined #BP/#PF/#DF QEMU profiles passed in M1 run #51615281805.
- [ ] Schedule SMEP/SMAP/UMIP CPU hardening after VM and user-memory access contract, but before first Ring 3 transition.
- [ ] Framebuffer remains an independent optional task.


### M1.4 — Memory Management Foundation
Спецификация и acceptance matrix: [M1_4_MEMORY_MANAGEMENT_FOUNDATION.md](../03-implementation/M1_4_MEMORY_MANAGEMENT_FOUNDATION.md).
- [x] **M1.4a — PHYS-02:** merged in PR #12, exact HEAD `457c05ca92b41ee9c95d24b13f109c4e0c88c460`. Compact bitmap over validated USABLE ranges, `FrameRegion` descriptors with prefix bit offsets, page-aligned metadata-prefix reservation, lower-1-MiB exclusion, best-effort free-state checks and zero-on-allocation через checked HHDM. Это не ownership allocator: нет owner IDs, generation tracking или доказательства, что освобождает именно владелец; bitmap умеет различать только текущие free/allocated states.
- [x] **M1.4a acceptance/integration:** M0 #51615281765 PASS (50 kernel + 6 xtask tests); M1 UEFI/QEMU #51615281805 PASS. Default, #BP, #PF and #DF profiles emitted `TITMOUSE_FRAME_ALLOCATOR_OK`; QEMU verified allocation, managed membership and zero-on-reuse for all 4096 bytes. Metadata base is 1 MiB; observed frame counts vary by profile and are not hardware constants.
- [x] **M1.4b.1 — ABI и primitives:** объединено в main через PR #16; Limine entry ABI, BootState, CPU/control-register helpers и typed paging entries. Не включает PageTableBuilder или CR3 switch.
- [ ] **M1.4b.2 — inactive builder:** mapping plan, 4-KiB page-table construction, HHDM/kernel mappings, независимый software walker/audit и transactional rollback. Limine CR3 остаётся активным.
- [ ] **M1.4b.3 — controlled handoff:** сохранение Limine stack, assembly entry/CR3 trampoline, NXE/WP/PGE checks и активация нового CR3.
- [ ] **M1.4b.4 — permission fault matrix:** RO/NX/null profiles, xtask CPU flags, точные CR2/error-code assertions и итоговая M0+M1 exact-head verification.
- [ ] **M1.4b aggregate acceptance:** весь bootstrap принимается только после выполнения критериев всех четырёх срезов: audited page-table tree, отсутствие unsafe aliases, успешный CR3 handoff и точные #PF diagnostics. См. [PageTableBuilder plan](../03-implementation/M1_4B_PAGE_TABLE_BUILDER_PLAN.md) и VIRTUAL_MEMORY.md §§7.1.1–7.1.2.
- [ ] Не включать user address spaces, Ring 3, heap, scheduler, SMP TLB shootdown, PCID, huge pages, KPTI или bootloader/ACPI reclaim без отдельного milestone.

### Планирование потоков (DEC-009)
- [ ] Спроектировать scheduler contract: состояния потоков, очереди готовности, блокировка/пробуждение, отмена и завершение.
- [ ] Реализовать приоритетное вытеснение и Round Robin внутри одного приоритета; quantum и диапазон приоритетов определить измерениями.
- [ ] Добавить starvation prevention и тесты справедливости при непрерывной нагрузке высокоприоритетных потоков.
- [ ] Спроектировать priority inheritance или эквивалент для критических блокировок; покрыть тестами priority inversion.
- [ ] Определить x86-64 context switch ABI и сохранение GPR + поддерживаемого XSAVE-state; проверить отсутствие утечки состояния между потоками.
- [ ] Реализовать и проверить таймерное вытеснение, interrupt-safe rescheduling и SMP reschedule/IPI.
- [ ] Исследовать ограниченную time-slice donation для синхронного IPC; включать только после измерений, threat review и тестов бюджета/отмены/ошибок сервера.
- [ ] Проверить гонки очередей, wakeup races, блокировки, interrupt context, CPU affinity и нагрузочные сценарии.


### Синхронизация ядра и user-space (DEC-010)
- [ ] Определить контракт spinlock, mutex и IRQ-safe spinlock: допустимые контексты, preemption, IRQ state, SMP и memory ordering.
- [ ] Ввести правила lock ordering/lock nesting и статический/тестовый аудит циклических зависимостей; конкретный порядок утвердить после анализа реальных структур.
- [ ] Реализовать минимальные kernel wait/wakeup primitives с проверкой lost wakeups, cancellation, timeout и завершения ожидаемого потока.
- [ ] Определить политику блокировок при работе с IPC, scheduler, VM и frame/heap allocators; не удерживать spinlock на длительных операциях.
- [ ] Проверить priority inversion и интеграцию с DEC-009 priority inheritance.
- [ ] Исследовать user-space synchronization library и IPC events/ports; отдельно сравнить Futex-like protocol по безопасности и сложности.
- [ ] Для каждого lock-free участка требовать обоснование, memory-ordering review, ABA analysis, stress tests и benchmark.
- [ ] Добавить SMP stress tests, interrupt reentrancy tests, lock contention tests и fault injection.


### Межпроцессное взаимодействие (DEC-011)
- [ ] **IPC-01:** Определить IPC object model: endpoints/channels, notification objects, memory objects и capability lifecycle.
- [ ] **IPC-02:** Спроектировать синхронный Call/Reply: ABI короткого сообщения, reply token, timeout, cancellation, server death/restart и ограничения reentrancy.
- [ ] **IPC-03:** Спроектировать асинхронные notifications/events с ограниченными ресурсами; определить coalescing/битовые состояния, потерю/повтор событий и правила подтверждения.
- [ ] **IPC-04:** Определить bounded queues/ring buffers, quotas и backpressure; доказать, что медленный или отказавший получатель не вызывает неограниченный рост памяти ядра.
- [ ] **IPC-05:** Определить shared-memory copy/lend/share semantics, права отображения, участников, lifetime, revoke/unmap и синхронизацию.
- [ ] **IPC-06:** Проверять недоверенные данные в shared memory: integer overflow, границы, формат/версия, TOCTOU, races и повторное использование буферов.
- [ ] **IPC-07:** Связать IPC с scheduler: блокировка/пробуждение, fairness, приоритеты, ограниченная time-slice donation и отсутствие бесконечного CPU budget.
- [ ] **IPC-08:** Реализовать capability-only доступ к каналам; исключить глобальную адресацию endpoint через угадываемые PID/числовые имена.
- [ ] **IPC-09:** Подготовить IPC unit/integration/fuzz tests, SMP stress, fault injection, server crash/restart tests и измерения latency/throughput.
- [ ] **IPC-10:** Проверить графический путь (shared frame buffers + notification), сетевой путь (bounded stream buffers + policy broker) и драйверные уведомления без выдачи приложениям произвольных физических адресов.
- [ ] **IPC-11:** Зафиксировать ABI/versioning и совместимость user-space IPC libraries до объявления API стабильным.


## SYS-01 — syscall ABI и user-space системные библиотеки (DEC-012)
- **SYS-01A — kernel object inventory:** определить минимальные syscall по уже утверждённым объектам: address space, thread, endpoint, notification, memory object, capability, timer и device interface. Не задавать искусственную цель по числу вызовов.
- **SYS-01B — x86-64 entry/exit:** специфицировать SYSCALL/SYSRET MSR setup, register ABI, per-CPU state, GS handling, kernel stack transition, interrupt/preemption rules, canonical address checks и безопасный return path по Intel/AMD manuals.
- **SYS-01C — user memory access:** реализовать проверяемые UserPtr/copyin/copyout helpers, проверку диапазонов и overflow, permissions, fault recovery и tests на unmapped/read-only/malicious pointers.
- **SYS-01D — stable user ABI:** определить версионирование, error convention, handles/capabilities, syscall numbering policy и библиотечную обёртку libsynitsa; vDSO — только если есть конкретные безопасные fast-path use cases.
- **SYS-01E — user-space APIs:** файловый API через file service, sockets/network API через network broker, event/wait APIs, графический API через compositor; определить границы POSIX compatibility.
- **SYS-01F — Rust ecosystem:** исследовать target specification, core, alloc, std PAL/sys layer и runtime prerequisites; прототипировать поэтапно, не обещая совместимость Arti/Slint до выполнения их platform requirements.

Критерии приёмки:
- syscall surface документирован и не содержит файловой системы, TCP/IP или графического композитора внутри ядра;
- syscall entry/exit корректно сохраняет контекст и безопасно обрабатывает исключения, прерывания, preemption и возврат в user mode;
- пользовательские адреса проверяются по всему диапазону с overflow/canonicality/permission checks; invalid pointers дают контролируемую ошибку, а не kernel crash;
- ABI не смешивает автоматически System V function ABI с syscall register ABI;
- приложения используют библиотечные wrappers; изменение внутренних syscall numbers не ломает публичный user-space API без versioning policy;
- POSIX/Rust std compatibility заявляется только по реально реализованным и протестированным возможностям;
- тесты включают fuzzing syscall arguments, pointer faults, concurrent teardown, malicious handles и ABI compatibility.


## Драйверы устройств (DEC-013)
- **DRV-01 — инвентаризация устройств и ресурсов:** определить PCI/PCIe discovery, BAR ownership, interrupt routing, I/O ports, ACPI-described devices и политику доверия к firmware data.
- **DRV-02 — kernel device primitives:** capability-scoped MMIO mapping, IRQ objects/notifications, безопасный ack/mask protocol, device resource lifecycle и revocation.
- **DRV-03 — DMA/IOMMU:** модель DMA buffers, pin/unpin и ownership transitions; IOMMU domains и fault reporting; fail-closed политика для устройств, которые нельзя изолировать.
- **DRV-04 — user-space driver runtime:** запуск, sandbox, IPC contracts, quotas, watchdog, crash handling, restart и device reset/recovery.
- **DRV-05 — виртуальные устройства QEMU:** прототипировать VirtIO block/net/input (и другие по необходимости) в user-space; проверить корректность очередей, interrupts и DMA abstractions.
- **DRV-06 — физическое оборудование:** поэтапно добавлять USB/xHCI, NVMe, сетевые адаптеры и GPU после тестов, аудита драйвера и конкретной аппаратной матрицы.

Критерии приёмки: драйвер не может отображать чужие BAR/физические диапазоны; IRQ нельзя присвоить без capability и корректного ack lifecycle; DMA не выходит за разрешённые буферы при включённой IOMMU; без аппаратной DMA-изоляции действует безопасное ограничение функций; авария службы не оставляет активных DMA/IRQ/mappings; повторный запуск не создаёт дублирующих владельцев; IPC имеет лимиты и проверку ownership; тестируются malformed descriptors, fuzzing, timeout, device removal, reset failure и гонки завершения процесса.

## Файловые службы и VFS (DEC-014)
- **FS-01 — VFS contract и namespace:** определить handles/capabilities, namespace resolution, операции, ошибки, права, семантику sync/flush и совместимость API.
- **FS-02 — user-space filesystem runtime:** процесс файловой службы, IPC transport, quotas/backpressure, shared-buffer ownership, watchdog и безопасное завершение.
- **FS-03 — блочный storage service:** интеграция с user-space storage driver, очереди I/O, отмена, timeout, flush и device removal.
- **FS-04 — прототипные форматы:** read-only initramfs и исследовательские FAT32/ext2 реализации; аудит no_std/runtime, лицензий, unsafe и fuzzing.
- **FS-05 — root volume и recovery:** выбрать формат системного тома после сравнительного аудита; определить crash consistency, recovery, install/update и rollback.
- **FS-06 — изоляция и защита данных:** отдельные службы для недоверенных томов, fuzzing парсеров, capabilities, блочные слои целостности/шифрования и key management как отдельные спецификации.

Критерии приёмки: файловые системы не исполняются в ядре; root и removable volumes работают через user-space services; namespace/capability checks нельзя обойти; malformed images и parser crashes изолированы; IPC и shared memory ограничены и проверяют ownership; I/O cancellation и crash recovery не повторяют неоднозначные записи; format selection, encryption, durability и compatibility claims подкреплены тестами и отдельным аудитом.

Подробности: [FILESYSTEM_ARCHITECTURE.md](../02-architecture/FILESYSTEM_ARCHITECTURE.md) (DEC-014); [FILESYSTEM_AND_EXPLORER_SPEC.md](../02-architecture/FILESYSTEM_AND_EXPLORER_SPEC.md) (детализация требований Q1–Q30; NOT IMPLEMENTED). Спецификация уточняет архитектурные контракты, но не закрывает FS-01…FS-06 и не означает реализации файловых служб или Проводника.

## Storage encryption and data protection (DEC-015)
- **ENC-01 — Threat model и storage crypto requirements:** определить физического противника, потерю/кражу устройства, работающую ОС, RAM/DMA/firmware риски и границы гарантий.
- **ENC-02 — Cryptographic format research:** сравнить XTS и варианты integrity/authentication, KDF, keyslots, metadata atomicity, rollback/replay и recovery. Не фиксировать алгоритм только по популярности.
- **ENC-03 — User-space encryption service prototype:** bounded block IPC, capability-scoped device access, key separation, fail-closed crash behavior, QEMU block backend.
- **ENC-04 — FDE policy and installer:** прототипировать полное шифрование системного накопителя; отдельно определить, должно ли оно быть включено по умолчанию, какие исключения допустимы и как установщик подтверждает recovery path.
- **ENC-05 — Additional encrypted volumes:** removable volumes, user containers, key rotation и политики доступа.
- **ENC-06 — TPM/measured boot integration research:** PCR policy, Secure Boot chain, recovery after firmware/kernel updates, anti-rollback; TPM remains optional until platform support is validated.
- **ENC-07 — Ephemeral session storage:** random per-session keys, swap/dump/hibernation exclusions and documented residual risks.
- **ENC-08 — Security validation:** fuzzing, known-answer/property tests, fault injection, power-loss recovery, independent review and dependency/license audit.

Базовая защита не является платной функцией. Ни один ENC этап не считается завершённым только по факту наличия шифрования: обязательны тесты восстановления и негативные сценарии.

Подробности: [STORAGE_ENCRYPTION.md](../02-architecture/STORAGE_ENCRYPTION.md).


### KEY-01 — комбинированная разблокировка системного тома
- [ ] Парольная разблокировка без обязательного TPM.
- [ ] Исследовать TPM 2.0 sealing и PCR policy в связке с Secure Boot/measured boot.
- [ ] Спроектировать безопасное обновление доверенных измерений и защиту от downgrade.
- [ ] Специфицировать независимый recovery key, безопасное хранение, проверку и ротацию.
- [ ] Проверить отказ TPM, смену firmware/bootloader/kernel, повреждение keyslot и восстановление без потери данных.
- [ ] Зафиксировать key hierarchy и формат keyslots отдельным решением до реализации.



## ENC-09 — комбинированная разблокировка и keyslots (DEC-016)
- [ ] Специфицировать on-disk keyslot metadata: versioning, authenticated metadata, domain separation, nonce uniqueness и совместимость форматов.
- [ ] Реализовать password slot с Argon2id после измерения параметров на минимальном оборудовании.
- [ ] Реализовать независимый recovery slot; проверить создание, экспорт, ввод, ротацию, отзыв и восстановление на копии образа.
- [ ] Реализовать атомарную транзакцию добавления/замены/отзыва slot; fault-injection при потере питания на каждом шаге.
- [ ] Запретить удаление последнего проверенного рабочего способа разблокировки; никогда не перезаписывать том при ошибке credentials.
- [ ] Спроектировать Secure Boot/measured boot, PCR/event-log policy, подписанные переходы при обновлении и recovery до подключения TPM slot.
- [ ] Добавить TPM slot только после проверки hardware/firmware, provisioning, reset/replacement, dictionary-attack policy и failure recovery.
- [ ] Отдельно спроектировать anti-rollback для заголовка и keyslot revocation; TPM NV counter — только кандидат после анализа атомарности и восстановления.
- [ ] Провести тесты отсутствия TPM, изменённых PCR, обновления boot components, TPM clear/replacement, повреждённых slots и старых snapshots заголовка.
- [ ] Не включать FIDO2/PKCS#11 в первый этап без отдельного решения о pre-boot input path и драйверах.

### INT-01 — Integrity threat model and storage classes
Описать активного физического атакующего, malicious storage firmware, случайную порчу, подмену блоков/метаданных, replay и rollback. Разделить immutable system image, mutable user data, filesystem metadata, journals/keyslots и ephemeral storage. Зафиксировать production requirement DEC-017.

### INT-02 — Immutable image verification prototype
Исследовать Merkle-tree verification on-demand, signed root digest/manifest, обновление образа и recovery. Сравнить стоимость на чтение, page cache, mmap, ошибку блока и размер дерева. dm-verity — reference, не обязательная зависимость.

### INT-03 — Mutable authenticated storage prototype
Сравнить block-level AEAD и filesystem-level AEAD поверх CoW/log-structured metadata; определить AAD, nonce lifecycle, tags, authenticated metadata/root publication, flush ordering и recovery. Не принимать алгоритм или формат без review.

### INT-04 — Replay/rollback and crash consistency
Построить state machine и fault-injection harness для power loss/torn writes/reordered writes, replay старых валидных блоков и rollback snapshots. Отдельно оценить TPM NV/monotonic state и recovery при reset/replacement.

### INT-05 — Production integrity acceptance gate
Production-ready только после успешных tamper/corruption/fuzz/property tests, crash/recovery tests, independent cryptographic review, benchmark на минимальном железе и документированной реакции на authentication failure. AES-XTS-only prototype не проходит этот gate.


## INT-06 — Integrity failure policy and recovery (DEC-018)
- [ ] Определить типизированные integrity events и severity/classification model для system image, critical metadata, ordinary objects, removable volumes и service faults.
- [ ] Спроектировать supervisor policy engine: object denial, quarantine, volume read-only/offline, service isolation, recovery mode и controlled boot stop.
- [ ] Спроектировать безопасную последовательность device quiesce, I/O cancellation, DMA stop, capability/mapping revocation и service restart.
- [ ] Реализовать запрет выдачи неподтверждённого plaintext и production logging-only bypass; добавить negative tests.
- [ ] Добавить restart-loop prevention, persistent failure state, verified alternate-slot selection и recovery UX.
- [ ] Провести fault injection: повреждение data block, filesystem metadata, keyslot/header, system image, Arti/security service, removable volume; service crash во время I/O и DMA.
- [ ] Проверить, что panic/halt вызывается только по заранее определённым критическим условиям, а не по любому user-space integrity event.
- [ ] Проверить отсутствие утечки ключей/plaintext в audit logs, crash reports и recovery diagnostics.

Критерии приёмки: неподтверждённые данные никогда не передаются как достоверные; область изоляции минимальна, но достаточна; DMA и незавершённый I/O обработаны до restart; boot loops предотвращаются; восстановление не перезаписывает оригинальные данные без проверенного протокола.

## REC-01…REC-08 — A/B, локальная и внешняя Recovery (DEC-019)
- [ ] **REC-01 — Trust chain inventory:** описать и проверить цепочку UEFI Secure Boot → EFI boot manager → config/manifest → kernel → init/recovery modules → system services; зафиксировать trust anchors, key rotation/revocation и firmware assumptions.
- [ ] **REC-02 — Signed system manifest:** определить формат подписанного manifest (platform, component hashes/Merkle root, security version, compatibility, dependencies); выбрать signature algorithm только после cryptographic review.
- [ ] **REC-03 — A/B slot metadata:** спроектировать authenticated metadata, active/candidate slot, bounded retry count, successful state, atomic update и recovery after torn writes.
- [ ] **REC-04 — Inactive-slot updater:** писать только в неактивный слот; проверять пакет до записи, read-back после записи, manifest/root и slot bounds; fault-injection при потере питания.
- [ ] **REC-05 — Boot health gate and rollback:** определить критерии успешного запуска через supervisor; ограничить попытки; разрешать rollback только на проверенную версию не ниже security-version floor; исключить restart loops.
- [ ] **REC-06 — Local Recovery image:** минимальный initramfs-подобный образ без монтирования основного system slot; проверить его подпись, самостоятельную диагностику, восстановление и отсутствие автоматического TPM unlock.
- [ ] **REC-07 — External signed Recovery media:** создать проверяемый USB/live image с независимой проверкой подписи и security version; проверить восстановление при повреждении обоих слотов, ESP и local Recovery; сохранить user data по умолчанию.
- [ ] **REC-08 — Anti-rollback and recovery validation:** исследовать TPM NV monotonic state, firmware/EFI variable limitations, key rotation/revocation, TPM reset/replacement, power-loss atomicity и старые signed images; провести adversarial/fault-injection tests.

Критерии приёмки: обновление никогда не изменяет работающий слот; любой выбранный для загрузки образ проверен; старый подписанный образ не обходит security-version floor; сбой обновления оставляет проверенный recovery path; внешний Recovery способен восстановить системные слоты без неявного форматирования пользовательского тома. A/B, local Recovery и external Recovery не считаются готовыми до проверки всей цепочки доверия.

## SIGN-01…SIGN-10 — иерархия доверия обновлений и пользовательские сборки (DEC-020)
- [ ] **SIGN-01 — Threat model и trust graph:** описать root of trust, UEFI Secure Boot, boot manager, TUF repository roles, OS manifest, A/B slots, Recovery и user custom root; для каждого ребра определить, что именно проверяется.
- [ ] **SIGN-02 — TUF conformance:** закрепить используемую версию TUF specification; реализовать/подключить клиентскую проверку Root, Targets, Snapshot и Timestamp, включая threshold, delegations, consistent snapshots, version/expiry, hash/length и защиту от rollback/freeze/mix-and-match.
- [ ] **SIGN-03 — Root key ceremony:** определить threshold, независимых custodians, offline key storage, backup/recovery, аудит операций и безопасную процедуру смены/утраты root keys.
- [ ] **SIGN-04 — Delegated signing roles:** разделить root, release/targets, snapshot и timestamp полномочия; минимизировать scope и срок действия онлайн-ключей; проверить отзыв скомпрометированной роли без переустановки.
- [ ] **SIGN-05 — Trusted time and freeze resistance:** определить надёжную оценку времени, допустимую погрешность, поведение при неверных часах/длительном offline и защиту сохранённых metadata version/expiry от локального отката.
- [ ] **SIGN-06 — Signed OS manifest and boot integration:** связать TUF-verified artifact с manifest, component hashes/Merkle roots, platform compatibility и security version; проверить все boot-critical компоненты до исполнения.
- [ ] **SIGN-07 — User-controlled trust mode:** спроектировать opt-in custom root для собственных сборок, видимый trust mode, безопасное добавление/удаление ключа и гарантированное сохранение отдельного официального trust path.
- [ ] **SIGN-08 — Physical/pre-boot confirmation:** определить подтверждение критических trust changes через Recovery/pre-boot; проверить защиту от запроса из скомпрометированной обычной сессии и доступность на разных платформах.
- [ ] **SIGN-09 — Tor-aware updater:** интегрировать updater с network broker; в Tor-only режиме обеспечить отсутствие прямого egress/DNS leaks и fail-closed; отдельно проверить, что TUF validation обязательна при любом transport.
- [ ] **SIGN-10 — Adversarial validation:** тесты compromised timestamp/targets/root keys, threshold edge cases, freeze/rollback, stale clock, mirror compromise, partial metadata publication, key rotation/revocation, user-key injection, interrupted update и Recovery.

Критерии приёмки: один скомпрометированный делегированный ключ не может менять root trust; обновление принимается только после полной TUF/manifest/boot policy проверки; freeze/rollback обнаруживаются в рамках документированной модели времени и anti-rollback; пользовательский ключ не подменяет официальный trust path; в Tor-only режиме updater не обходит Tor; процедуры ротации и восстановления проверены fault-injection и независимым review.


## Сетевая подсистема — DEC-021

- [ ] **NET-01 — Network Broker contract:** определить субъект/identity, capabilities, egress policy, quotas, revocation, inheritance и audit.
- [ ] **NET-02 — User-space datapath:** прототипировать сетевой драйвер, ограниченные DMA buffers, IPC interface и IP stack; измерить границы служб.
- [ ] **NET-03 — Protocol coverage:** составить feature matrix IPv4/IPv6, ARP/ND, TCP/UDP, DHCP, routing, fragmentation, MTU, ICMP и нужных расширений.
- [ ] **NET-04 — DNS policy:** определить resolver API, bootstrap Tor, запрет обходных DNS transports и поведение при ошибках.
- [ ] **NET-05 — Tor-only enforcement:** доказать отсутствие прямого IPv4/IPv6 egress при отказе Tor, reconnect, multi-homing и service restart.
- [ ] **NET-06 — Application isolation:** capability-scoped network access, stream isolation scopes, запрет raw sockets и отдельная политика локальной сети.
- [ ] **NET-07 — VPN and transport composition:** определить допустимые Tor/VPN combinations, DNS semantics и fail-closed transitions; не допускать неявного fallback.
- [ ] **NET-08 — Shared-memory queues:** протокол ownership, memory ordering, bounded ring buffers, quotas, backpressure, cancellation и crash recovery; zero-copy только после доказательства безопасности и измерений.
- [ ] **NET-09 — Adversarial testing:** fuzzing пакетов, DNS leak, WebRTC/STUN, UDP/QUIC, IPv6, локальная сеть, malformed descriptors, DoS и fault injection.
- [ ] **NET-10 — Dependency audit:** оценить smoltcp, Arti, Redox networking/drivers и Fuchsia references по актуальному коду, лицензии, API, unsafe, target/runtime, coverage, advisories и maintenance. Не добавлять Aya/eBPF без отдельного архитектурного решения.

Критерии приёмки: приложение не получает сеть сверх capability; Tor-only не имеет direct fallback и DNS leak на IPv4/IPv6; отказ критической службы приводит к deny/fail-closed; драйвер не управляет политикой; shared memory не допускает нарушения владения/границ; зависимости проходят отдельный аудит.


### GFX — графическая подсистема (DEC-022)
- **GFX-01:** зафиксировать display/input/compositor/window-management boundaries и capability contracts.
- **GFX-02:** QEMU framebuffer prototype с CPU/software composition; корректная проверка размеров, stride, pixel format, alignment и границ памяти.
- **GFX-03:** определить surface/buffer protocol: ownership, rights, lifetime, generation, synchronization/fences, quotas, damage regions и backpressure.
- **GFX-04:** реализовать compositor-mediated focus/input routing, изоляцию приложений и защищённые системные декорации.
- **GFX-05:** clipboard policy с явным междоменным подтверждением, уведомлением и ограничениями передачи.
- **GFX-06:** screen capture/recording deny-by-default с consent UI и ограниченными отзывными capabilities.
- **GFX-07:** fault supervision/restart compositor и input/display services; определить безопасное поведение при потере display service.
- **GFX-08:** GPU/display acceleration backend только после стабильного буферного контракта; аудит MMIO, DMA/IOMMU, GPU command validation и reset lifecycle.
- **GFX-09:** security, fuzz, malformed-buffer, race, stale-handle, focus-stealing, clipboard leakage, spoofing, crash/recovery и QEMU integration tests.

Конкретные GPU, протокол, рендерер и Rust crates остаются открытыми до сравнительного аудита и прототипа.


### AUD — аудиоподсистема (DEC-023)
- **AUD-01:** определить user-space service boundaries, device lifecycle и audio stream API.
- **AUD-02:** создать virtual audio backend для QEMU/тестов и базовый software mixer без DSP-излишеств.
- **AUD-03:** специфицировать PCM formats, sample-rate negotiation, channel layouts, timestamps, clock recovery, latency и buffer sizing.
- **AUD-04:** реализовать shared-memory ring-buffer contract с ownership, indices, memory ordering, bounds, lifetime, revocation и underrun/overrun handling.
- **AUD-05:** микрофон/capture deny-by-default, consent UI, scoped temporary capability, persistent system indicator и немедленный stop/revoke.
- **AUD-06:** разделить playback/capture permissions; проверить утечки, background capture, hotplug и permission revocation.
- **AUD-07:** fault supervision, device quiesce, DMA/IOMMU/cache-coherency handling и безопасный restart.
- **AUD-08:** оценить VirtIO-Sound в QEMU; затем USB Audio Class и Intel HDA по реальным hardware requirements.
- **AUD-09:** privacy profile для форматов и доступности capture; не заявлять устранение fingerprinting без измерений.
- **AUD-10:** тесты fuzzing descriptors/format negotiation, race/overrun/underrun, clock drift, latency, crash/recovery, permission bypass и data remanence.

Конкретные crates, sample format, DSP stack и hardware driver не утверждены.


### PWR — модульное управление питанием (DEC-024)
- **PWR-01:** определить platform/power service interfaces, capability model и device power lifecycle.
- **PWR-02:** валидировать ACPI RSDP/XSDT/RSDT и статические таблицы с проверкой длины, checksum, alignment, address ranges и overflow; MADT/FADT parser покрыть fuzzing.
- **PWR-03:** реализовать минимальный ранний MADT/topology path и тесты APIC/interrupt setup; не требовать AML interpreter в ранней загрузке.
- **PWR-04:** исследовать и интегрировать AML interpreter только в изолированном user-space сервисе с ограниченными I/O/MMIO/EC capabilities, time/memory limits и crash supervision.
- **PWR-05:** определить scheduler-integrated idle path и platform C-state policy; проверить interrupt/wakeup races.
- **PWR-06:** CPU performance controls (P-states/CPPC or platform equivalent) через отдельный сервис и capability-gated backend; не фиксировать Intel-only API.
- **PWR-07:** thermal monitoring, hardware trip/throttling interaction, critical shutdown path и sensor fault handling.
- **PWR-08:** battery/AC adapter/charging telemetry, lid/power button and hotplug event services.
- **PWR-09:** suspend/resume state machine, driver quiesce, DMA stop, IRQ/timer coordination, CPU restore, device ordering and failure recovery.
- **PWR-10:** define supported sleep modes per platform (S3/S4/S0ix), secure hibernation image/key lifecycle and paranoid sleep policy.
- **PWR-11:** QEMU tests for static ACPI tables, soft shutdown, reset, power button and failure injection; real hardware matrix later.

No AML crate, ACPI backend, thermal threshold, hibernation-key design or sleep-state support is approved yet.


### INP — модульная подсистема ввода (DEC-025)
- **INP-01:** определить canonical input event model, device identity, seat model, timestamps, ordering and rate limits.
- **INP-02:** реализовать QEMU VirtIO Input backend (предпочтительно для детерминированного прототипа) и/или ограниченный PS/2 fallback; проверить keyboard, pointer, tablet events.
- **INP-03:** разработать изолированные user-space transport/device drivers и минимальный kernel capability interface для IRQ/DMA/MMIO/I/O ports.
- **INP-04:** реализовать HID descriptor/report parser с bounds checks, fuzzing, malformed-report and resource-exhaustion tests.
- **INP-05:** определить USB HID device authorization, default-deny enrollment, trusted approval path, reconnect and identity-change policy.
- **INP-06:** интегрировать Input Service с compositor-owned focus routing; проверить отсутствие событий у unfocused/background clients.
- **INP-07:** Secure Attention Key, trusted system UI/input path, lock-screen/password prompt isolation and anti-spoofing tests.
- **INP-08:** deny synthetic input by default; implement scoped/revocable capabilities for accessibility, automation and remote-control.
- **INP-09:** keyboard layouts, compose/input methods, pointer acceleration, touchpad gestures and accessibility features.
- **INP-10:** privacy review for event timestamps, raw-device access and behavioral fingerprinting; no global timing jitter by default.
- **INP-11:** hotplug, driver crash, device reset, event flood, disconnect/reconnect and multi-seat stress tests.

No input crate, HID parser, USB trust UX, SAK key combination or timing-noise algorithm is approved yet.


### APP — безопасность приложений (DEC-026)
- **APP-01:** определить kernel capability object/handle model, rights attenuation, transfer and derivation semantics.
- **APP-02:** threat-model and implement capability revocation for derived/duplicated handles, in-flight IPC and shared-memory mappings.
- **APP-03:** define signed package metadata and declarative app manifest schema; separate publisher authenticity from runtime authorization and user consent.
- **APP-04:** implement sandbox profile and least-privilege process launch; zero ambient filesystem/network/device/process authority.
- **APP-05:** define trusted portals/powerbox for file, directory, network, device, microphone, camera, screen/window and clipboard grants.
- **APP-06:** implement hierarchical enforceable quotas for memory, CPU, threads, processes, handles, IPC, storage, network and device resources.
- **APP-07:** design OOM/resource exhaustion handling, reservations for critical services, accounting and backpressure.
- **APP-08:** define disposable/ephemeral sandbox lifecycle, temporary storage, teardown and realistic data-remanence guarantees.
- **APP-09:** confused-deputy audit of VFS, network broker, compositor, audio, input, device and update services; bind requests to caller authority.
- **APP-10:** test cross-app isolation, capability transfer, revocation races, stale handles, IPC abuse, quota exhaustion and portal spoofing.
- **APP-11:** document compatibility profile for legacy applications that need broader POSIX-like APIs without weakening native app defaults.

CSpace/CNode layout, exact manifest format, signature policy details, quota defaults and revocation ABI remain open pending threat model and prototypes.



## Супервизия и запуск служб — DEC-027
- **SUP-01 — bootstrap contract:** определить минимальный capability set root Supervisor и границы kernel/bootstrap broker; проверить, что нет неограниченного доступа к physical memory, IRQ, MMIO или всем boot modules.
- **SUP-02 — service model:** определить service identity, manifest/contract, provenance, dependencies, startup mode, readiness/liveness, shutdown policy и capability delegation.
- **SUP-03 — initial hierarchy:** реализовать небольшой root Supervisor и ограниченное число Domain Supervisors; сохранить логические trust boundaries без преждевременного дробления на множество процессов.
- **SUP-04 — dependency orchestration:** определить boot-critical dependency DAG, ordering, timeout, readiness gates, degraded modes и циклические зависимости.
- **SUP-05 — crash supervision:** реализовать per-service restart budgets/windows, backoff+jitter, circuit breaker, escalation и диагностику без секретов; не применять один универсальный threshold ко всем службам.
- **SUP-06 — resource teardown:** проверить revocation capabilities/descendants, handles, mappings, IRQ/MMIO bindings, DMA quiescence/device reset и zero-on-reallocation до повторной выдачи ресурсов.
- **SUP-07 — IPC recovery:** определить endpoint ownership, generation/epoch, in-flight request policy, cancellation, queue/backpressure, idempotency and deduplication; начать с safe reconnect, handoff — только после отдельной проверки.
- **SUP-08 — on-demand activation:** добавить broker-owned activation endpoints для некритических служб с caller authorization, quotas, anti-flooding и защитой от activation storms.
- **SUP-09 — root Supervisor recovery:** спроектировать watchdog/restart/recovery path; определить controlled stop/Recovery, если безопасное управление системой не восстановимо.
- **SUP-10 — lifecycle integration:** согласовать startup/shutdown/suspend/resume, A/B boot health gate, update/recovery и critical-service policy.
- **SUP-11 — verification:** fault injection для crash-loop, зависимостей, частичных отказов, DMA/IRQ cleanup, stale capabilities, lost/duplicate IPC, power loss и supervisor failure.

Fuchsia, Erlang/OTP, systemd, Redox и Hubris остаются архитектурными референсами; никакой framework, ABI, manifest schema или crate не утверждён DEC-027.


### Наблюдаемость, аудит и журналы — DEC-028
- **OBS-01 — event taxonomy:** разделить security audit, system diagnostics, application logs, metrics, tracing и crash dumps; определить владельца, классификацию чувствительности и разрешённые поля каждого типа.
- **OBS-02 — trust boundaries:** определить Security Audit Service, Log Manager и ограниченный kernel diagnostic buffer как логические роли; зафиксировать IPC identity/capability, source authentication и права чтения/экспорта.
- **OBS-03 — privacy baseline:** реализовать Zero-Telemetry по умолчанию; запретить автоматическую сетевую отправку logs/metrics/traces/crash reports, включая передачу через Tor. Экспорт — только явным действием пользователя.
- **OBS-04 — redaction/schema:** определить structured event schema, sanitization и запрет credentials, secrets, plaintext, clipboard, keystrokes, visited domains/IP и лишних user paths; протестировать log injection.
- **OBS-05 — bounded transport:** per-source buffers, rate/size quotas, queue backpressure, priority isolation, overflow/drop/coalescing counters; доказать, что diagnostic flood не вытесняет critical audit.
- **OBS-06 — persistence policy:** volatile diagnostics by default; отдельно определить, какие security events допустимо хранить постоянно, retention, rotation, quotas, recovery access и поведение при заполнении диска.
- **OBS-07 — tamper evidence:** исследовать append-oriented format, hash chain/FSS, authenticated checkpoints, boot ID/sequence, truncation detection и anti-rollback anchoring; не считать hash chain или TPM достаточной гарантией полноты.
- **OBS-08 — time model:** monotonic timestamp + boot identity/sequence; wall clock хранить отдельно с оценкой доверия времени.
- **OBS-09 — crash data:** определить безопасную политику crash dumps, redaction, encryption/access control и пользовательского экспорта; default off/restricted.
- **OBS-10 — metrics and tracing:** вводить sampling, quotas, cardinality limits и privacy review; не собирать payload/content по умолчанию.
- **OBS-11 — failure semantics:** определить поведение при audit service/log manager crash, переполнении, потере критического события, отказе диска и недостоверных часах; logging не должен становиться бесконечной блокировкой системы.
- **OBS-12 — verification:** fuzz event parsers, тестировать spoofed source, malformed fields, log injection, flood, queue exhaustion, truncation/reorder/replay, power loss, disk full, key rotation, checkpoint recovery и отсутствие сетевой отправки без consent.


### Пакетная система — DEC-029
- **PKG-01 — threat model:** supply-chain, malicious archive, dependency confusion, rollback, compromised maintainer и local privilege escalation.
- **PKG-02 — base/app separation:** определить base OS components и границу signed OS image/A-B update и app packages.
- **PKG-03 — manifest:** identity/version, entry points, runtime ABI, dependencies, content references, resource limits и requested capabilities.
- **PKG-04 — trust:** связать TUF roles/metadata, package provenance, target hashes/lengths, revocation и security version.
- **PKG-05 — verifier/staging:** bounded parser, safe extraction, path normalization, link policy, decompression limits, atomic publication.
- **PKG-06 — immutable content store:** content-addressed objects, digest verification, read-only views, deduplication и reference accounting.
- **PKG-07 — permission diff:** сравнивать effective grants; расширение прав требует user consent; denial preserves current version.
- **PKG-08 — dependencies/runtime:** выбрать trusted shared runtimes vs app-bundled dependencies, ABI compatibility and conflict resolution.
- **PKG-09 — Tor-only access:** Network Broker, no direct egress/DNS leak/fallback; TUF verification independent of transport.
- **PKG-10 — lifecycle:** install/update/rollback/uninstall, process stop, capability revocation, mount lifecycle and user data policy.
- **PKG-11 — GC/quotas:** retain active/rollback/running/recovery references; prevent disk exhaustion.
- **PKG-12 — verification:** fuzz parsers; test malicious archives, signature failures, rollback, permission escalation, crash/power loss, GC races, disk full and Tor failure.


## Сборка, тестирование и выпуск — DEC-030
- **BLD-01 — build graph:** документировать host tools, target triples, custom targets, boot artifacts, kernel/user-space components, image assembly and QEMU invocation.
- **BLD-02 — pinned toolchain:** закрепить конкретные Rust toolchain/components/targets, linker, assembler, image tools and host dependencies; обновления toolchain проходят отдельный review/test.
- **BLD-03 — lockfiles/dependencies:** хранить lockfiles для применимых workspace/package contexts; audit licenses, sources, duplicate versions and RustSec advisories; vendor dependencies только при обоснованной необходимости.
- **BLD-04 — PR gates:** formatting, lint, compile, unit tests, docs/manifest validation and secret scanning; no auto-fix commits to protected branches.
- **BLD-05 — QEMU integration:** headless boot, serial assertions, timeout and deterministic exit status; расширять test matrix по мере готовности memory, IPC, capabilities, storage, crypto, network and drivers.
- **BLD-06 — unsafe policy:** unsafe_op_in_unsafe_fn deny where feasible, explicit safety comments/invariants, unsafe diff review and scoped exceptions; track unsafe inventory as signal, not pass/fail count.
- **BLD-07 — dependency security:** cargo-deny/cargo-audit and cargo-vet evaluation, RustSec DB refresh policy, license/source allowlists, exception expiry and review.
- **BLD-08 — SBOM:** generate per-component and assembled-image SBOM, bind to exact artifact digest; record transitive deps, versions, sources, licenses and build configuration where supported.
- **BLD-09 — provenance:** record source revision, builder identity, build definition, toolchain/dependency inputs and output digest; verify provenance independently. Define a realistic SLSA target after platform capability assessment.
- **BLD-10 — isolated release:** PR CI cannot access TUF root/release keys; separate release approval, artifact promotion, signing ceremony and TUF publication.
- **BLD-11 — reproducibility:** first stabilize inputs/environment/timestamps/paths/archive ordering; then compare independent builds and define which artifacts must be bit-for-bit reproducible.
- **BLD-12 — release acceptance:** verify tests, SBOM, provenance, artifact digest, signatures, independent approval, TUF metadata, A/B compatibility and rollback/recovery path before publication.

## Модель угроз и системная безопасность — DEC-031
- **THR-01 — asset/threat register:** вести связку asset, attacker capability, attack path, control, verification evidence и residual risk для каждого критического компонента.
- **THR-02 — trust-boundary inventory:** документировать все границы firmware/boot/kernel, kernel/user, service IPC, app/portal, driver/device/DMA, network broker, package verifier, CI/release/TUF и normal system/Recovery.
- **THR-03 — invariant enforcement:** проверить address-space isolation, W^X/NX, zero-on-allocation, capabilities, quotas, least privilege, integrity verification и отсутствие ambient authority во всех профилях.
- **THR-04 — DMA/device adversarial tests:** тестировать IOMMU enabled/disabled/misconfigured, DMA quiescence, IRQ/MMIO revocation, malicious USB/HID и driver crash; не считать process termination достаточным.
- **THR-05 — boot/update/recovery threats:** тестировать boot response validation, signed manifest, TUF expiry/rollback/freeze/mix-and-match, revoked keys, A/B state, Recovery media tampering и user-volume preservation.
- **THR-06 — storage confidentiality/integrity:** проверить FDE unlock, AEAD/Merkle integrity, metadata authentication, replay/rollback, crash consistency, keyslot recovery и запрет выдачи непроверенного plaintext после реализации формата.
- **THR-07 — network privacy:** автоматизировать Tor-only leak tests для IPv4/IPv6, DNS, DoH/DoT, direct sockets, reconnect, multihoming и broker/Tor failure.
- **THR-08 — trusted UI and portals:** adversarial tests для UI spoofing, focus/input routing, portal confused deputy, clipboard crossing, microphone/audio capture и screen capture.
- **THR-09 — amnestic profile:** проверить persistent-write inventory, swap/hibernation policy, crash dumps, volatile storage lifecycle, shutdown cleanup и остаточные риски; не заявлять forensic zeroization.
- **THR-10 — supply-chain attack simulation:** проверить CI credential isolation, compromised builder assumptions, provenance/SBOM binding, artifact substitution, independent approval и offline TUF signing.
- **THR-11 — service and IPC failures:** fuzz parsers, test capability revocation races, queue exhaustion, confused deputy, crash loops, DMA teardown and Recovery escalation.
- **THR-12 — hardware validation matrix:** отдельно проверять реальное поведение UEFI, TPM, IOMMU, DMA, USB, storage, sleep/resume и firmware; QEMU не считается полной аппаратной валидацией.
- **THR-13 — profile policy verification:** доказать, что профили только усиливают ограничения и не отключают security invariants; проверять безопасное переключение и deny-on-conflict.
- **THR-14 — residual risk review:** перед каждым релизом обновлять список out-of-scope угроз, неподтверждённых контролей, известных ограничений и пользовательских предупреждений.

THREAT_MODEL.md является нормативным cross-cutting baseline. Требования считаются выполненными только при наличии тестов/evidence; архитектурное описание само по себе не доказывает реализацию.

Итоговый документарный cross-review после завершения 30/30: [ARCHITECTURE_CONSISTENCY_AUDIT.md](../00-project/ARCHITECTURE_CONSISTENCY_AUDIT.md).

## Этап 2A — давление памяти и OOM recovery (DEC-032)
Спецификация: [MEMORY_PRESSURE_AND_OOM.md](../02-architecture/MEMORY_PRESSURE_AND_OOM.md).
- [ ] Реализовать memory pressure state machine LOW/MEDIUM/HIGH/CRITICAL с hysteresis и recovery watermark.
- [ ] Реализовать domain-aware accounting: private/shared/IPC/pinned/DMA memory и quota attribution.
- [ ] Определить резервы и классы Kernel Critical, System Essential, System Important; проверить bounded failure/recovery paths.
- [ ] Реализовать candidate filtering и dynamic OOM score с защитой от dirty-state spoofing и quota-attribution ошибок.
- [ ] Определить trusted dirty-state contract через Session Manager/Document Portal.
- [ ] Реализовать bounded Trim/EmergencySave/TerminateRequest API, preallocated save buffers и запрет неконтролируемого роста memory commitments во время save.
- [ ] Реализовать zero-allocation OOM-Reaper critical path и bounded metadata pools.
- [ ] Реализовать forced teardown: scheduler rendezvous, IPC cancellation, capability revocation, mapping/TLB teardown, device quiescence и DMA/IOMMU safety.
- [ ] Добавить fault injection: зависший процесс, allocation runaway, quota abuse, dirty-state spoofing, reaper under heap exhaustion, delayed IPI, DMA non-quiescence и storage failure.
- [ ] Подобрать пороги, quotas и deadlines только по воспроизводимым workload benchmarks; не фиксировать универсальные 100–300 мс без измерений.

### Этап 2B — деградированный режим и Recovery при OOM (DEC-033)
- [ ] Определить условия входа/выхода DEGRADED_MEMORY, hysteresis и bounded progress watchdog.
- [ ] Спроектировать Emergency Reserve Pool по измерениям; проверить изоляцию от обычных quotas и сценарии исчерпания.
- [ ] Реализовать Admission Freeze с разделением запрещённых commitments, освобождающих операций и ограниченных Recovery exceptions.
- [ ] Реализовать минимальный аварийный input/console path без обязательной зависимости от полноценного compositor.
- [ ] Реализовать bounded filesystem flush/checkpoint и тесты storage hang/failure; явно маркировать partial flush.
- [ ] Реализовать audit emergency marker/checkpoint с bounded deadline и явным статусом неполной цепочки.
- [ ] Проверить fail-closed Network Broker при OOM/отказе Tor и сетевых служб.
- [ ] Проверить device/DMA quiescence перед Recovery/reboot; неподтверждённые DMA pages остаются pinned/quarantined.
- [ ] Fault injection: exhaustion аварийного резерва, отказ input/compositor, disk full/hang, audit service crash, watchdog без прогресса, Tor crash и DMA non-quiescence.

### Этап 2C — гибридный Emergency Reserve Pool (DEC-034)
- [ ] Инвентаризировать критические OOM/Recovery операции и определить, какие требуют физических страниц, а какие могут использовать статические структуры или заранее выделенные bounded buffers.
- [ ] Определить состав Tier 1 protected minima и доказать, что обычные allocations и Tier 2 не могут их расходовать.
- [ ] Спроектировать Tier 2 shared emergency pool с per-consumer quotas, purpose allowlist и ограничением заимствования Tier 1 → Tier 2.
- [ ] Реализовать capability-gated allocation с дополнительной проверкой identity, tier, purpose, system state и quota.
- [ ] Реализовать accounting: consumer/domain, generation/lease, purpose, bytes/pages, references, allocation lifecycle и double-free/stale-handle detection.
- [ ] Определить безопасный возврат после завершения операции и quiescence CPU/IPC/mappings/DMA; выход из DEGRADED_MEMORY не считать достаточным условием.
- [ ] Добавить fault injection: исчерпание Tier 1, исчерпание Tier 2, quota abuse, allocation leak, stale lease, counter overflow, повторное освобождение и DMA non-quiescence.
- [ ] Подобрать размеры резервов и квоты по измерениям и воспроизводимым workload tests; не фиксировать универсальные размеры заранее.
- [ ] Проверить, что audit/recovery accounting не создаёт рекурсивное потребление исчерпанного резерва.

### Этап 2D — последний рубеж при исчерпании аварийных резервов (DEC-035)
- [ ] Определить bounded zero-heap-allocation critical path и заранее выделенную capacity для teardown/quarantine metadata.
- [ ] Оценить intrusive links для подходящих объектов; проверить ownership, lifetime, pinning, aliasing и concurrency; не применять как универсальную структуру без доказательства.
- [ ] Реализовать Serial Reclaim с повторной оценкой memory pressure после каждой цели и безопасным сохранением неосвобождённых ресурсов в quarantine.
- [ ] Реализовать DMA quarantine: запрет новых mappings/submissions, capability revocation, IOMMU invalidation completion и device reset policy.
- [ ] Проверить поведение при отсутствии/неисправности IOMMU, незавершённых DMA транзакциях и неподдерживаемом/неуспешном FLR.
- [ ] Определить измеряемый Recovery threshold, bounded handoff path и platform-specific last-resort stop/reset semantics.
- [ ] Определить проверенный заранее выделенный аварийный marker sink; не предполагать универсальную доступность NVRAM/ACPI persistent storage.
- [ ] Fault injection: exhaustion Tier 1+Tier 2, exhaustion quarantine metadata, concurrent OOM victims, stalled CPU rendezvous, delayed DMA, IOMMU invalidation failure, device reset failure, Recovery handoff failure.
- [ ] Подтвердить, что ни одна страница не возвращается allocator до подтверждённого прекращения CPU/device access и снятия всех references.

### Этап 2E — гибридный Recovery handoff (DEC-036)
- [ ] Спроектировать bounded In-Place Quiesce & Record без ремонта системных слотов/образов в аварийном окружении.
- [ ] Определить минимальную versioned RecoveryReason capsule, schema validation, integrity/authentication и anti-replay semantics; исключить секреты и неограниченные логи.
- [ ] Исследовать platform-specific persistent backends (UEFI variable, reserved RAM, ACPI ERST/pstore или boot-control storage); проверить reset persistence, atomicity, endurance, permissions и совместимость с Limine.
- [ ] Реализовать Recovery boot request только через поддерживаемый и проверенный boot-control interface.
- [ ] Спроектировать Cold Recovery: verified Recovery image, проверка A/B, rollback/repair и независимость от volatile state предыдущего ядра.
- [ ] Спроектировать bounded boot-loop breaker и диагностику при недоступном/повреждённом monotonic counter.
- [ ] Определить Trust Downgrade policy: после подтверждённого integrity/security failure запретить автоматическую TPM-assisted unlock в затронутом flow; не трактовать PCR как NVRAM flag.
- [ ] Проверить best-effort zeroization/flush с bounded timeout; не блокировать handoff и не обещать очистку неподконтрольных копий.
- [ ] Fault injection: повреждённая capsule, persistent sink failure, torn write, replay, reset variations, boot-loop, Recovery signature failure, TPM policy downgrade, Limine handoff interoperability и interrupted A/B recovery.

### Этап 2F — гибридное хранение Boot Handoff Capsule (DEC-037)
- [ ] Определить platform capability discovery и контракт backend qualification отдельно для каждого reset type.
- [ ] Исследовать выделенную Boot Control metadata region как основной постоянный backend-кандидат; определить layout, ownership, block I/O, write ordering, flush/barrier и readback semantics.
- [ ] Реализовать отдельный проверенный reader/writer для Boot Control; не предполагать, что Limine читает произвольный BCB/раздел без специальной реализации.
- [ ] Проверить Reserved RAM persistence на целевых платформах и reset paths; исключить диапазон из allocator и определить владельца/жизненный цикл.
- [ ] Оценить UEFI NVRAM и ACPI ERST как альтернативные backend с проверкой endurance, atomicity, permissions, availability и recovery interoperability.
- [ ] Спроектировать ping-pong/two-slot record protocol с generation, version, length, bounded payload и commit/readback semantics.
- [ ] Определить криптографическую аутентификацию и lifecycle ключей; не считать ephemeral session key доступным после reboot и не считать CRC криптографической защитой.
- [ ] Определить anti-rollback anchor; если доверенного monotonic storage нет, явно ограничить replay/boot-loop guarantees.
- [ ] Утвердить portable byte-level schema, endian rules, versioning и strict validation; не фиксировать ABI layout через `#[repr(C)]`.
- [ ] Реализовать `UNVERIFIED_CRASH` fallback без автоматического blanket full scan или необоснованного требования ручной аутентификации.
- [ ] Fault injection: torn/reordered writes, interrupted flush, stale replay, counter rollback, TPM absent, key unavailable, warm/cold reset, power loss, disk hang, RAM clobber, both backends unavailable и Limine/Recovery interoperability.

### Этап 2G — квалификация monotonic anchor и anti-rollback (DEC-038)
- [ ] Определить threat boundary: какие capsule, boot-loop и A/B security epochs должны быть связаны с monotonic anchor; описать replay, rollback и firmware compromise residual risks.
- [ ] Исследовать TPM 2.0 NV Counter для конкретных платформ: TPMA_NV_COUNTER, доступные hierarchy/authorization policies, NV limits, write endurance, TPM clear/lockout и firmware-update behavior.
- [ ] Спроектировать узкий boot/recovery authority для increment/read; исключить прямой доступ user-space, добавить rate limiting, quotas, audit и защиту от NV-wear-out DoS.
- [ ] Определить редкие security-event triggers и идемпотентный протокол; не увеличивать счётчик на каждое штатное выключение или запись capsule.
- [ ] Спроектировать TPM policy с учётом PCR evolution, легитимных bootloader updates, Recovery и key lifecycle; проверить отсутствие recovery deadlock.
- [ ] Оценить RPMB и иные platform backends только на конкретных устройствах/controller paths; проверить key provisioning, trusted access path, counter/replay semantics и сбои.
- [ ] Определить AntiRollbackLevel: HardwareBackedQualified, SoftwareOnlyDegraded, UnavailableOrFaulted; привязать значение к фактической qualification/health и RecoveryReason/audit.
- [ ] Определить atomic ordering между monotonic increment, capsule commit, A/B boot state и Recovery completion; fault-inject power loss на каждом переходе.
- [ ] Проверить TPM absent/clear/lockout/NV exhaustion, PCR change after legitimate update, stale capsule replay, A/B rollback, RPMB failure/key mismatch и QEMU/software-only behavior.
- [ ] Зафиксировать пользовательские и profile-specific ограничения: Hardened/Amnestic не должны получать ложную гарантию при degraded level; базовая загрузка старого железа не блокируется автоматически.
### Этап 2H — Security Epoch и Boot-Attempt State (DEC-039)
- [ ] Определить versioned Security Epoch policy: события, которые увеличивают эпоху, и запрет инкремента на обычный boot/shutdown/capsule write.
- [ ] Разделить аппаратный monotonic anchor и локальный Boot-Attempt State; задокументировать, что локальные tries могут быть replayed при восстановлении старого disk snapshot.
- [ ] Квалифицировать TPM hybrid counter (TPMA_NV_ORDERLY) на конкретных TPM: TPM_PT_ORDERLY_COUNT, non-orderly startup monotonicity, power loss, reset/clear, rate limiting и vendor behavior.
- [ ] Определить signed/authenticated bound_security_epoch для Boot Control, A/B metadata и Recovery capsule; различать stale diagnostic capsule и недопустимое управляющее состояние.
- [ ] Спроектировать PENDING_EPOCH_TRANSITION / probationary boot / COMMITTED protocol с идемпотентным Recovery completion и без downgrade anchor.
- [ ] Сохранить предыдущий подтверждённый слот до подтверждения нового; после commit исключать fallback ниже rollback floor, не блокируя Recovery.
- [ ] Реализовать per-component rollback constraints там, где одной глобальной эпохи недостаточно.
- [ ] Fault injection на каждом disk/TPM durable boundary: torn write, reorder, readback mismatch, power loss до/после increment, commit interruption, TPM absent/clear/lockout/NV_RATE и stale snapshot replay.
- [ ] Проверить, что отсутствие qualified hardware anchor явно снижает AntiRollbackLevel по DEC-038, но не приводит к ложным заявлениям о защите или ненужной блокировке старого оборудования.
### Этап 2I — rollback domains и матрица совместимости (DEC-040)
- [ ] Формально разделить Security Epoch, per-domain Rollback Index и Compatibility Constraint; определить события и authority для каждого.
- [ ] Определить bounded logical rollback vector для Boot/Recovery Chain, Microkernel/HAL и Base System Security Services; не фиксировать количество физических TPM NV indices до platform qualification.
- [ ] Квалифицировать TPM NV capacity, index count, endurance, authorization, atomicity, reset/clear и возможность хранения нескольких логических индексов.
- [ ] Спроектировать versioned signed release BOM: component digests, rollback floors, ABI/API compatibility, dependency constraints, keyset version, Recovery compatibility и transaction identity.
- [ ] Проверить mix-and-match, downgrade и inconsistent vector scenarios до update commit.
- [ ] Определить Recovery staged update protocol, гарантирующий доступность хотя бы одной verified Recovery, совместимой с активным trust state и rollback floors.
- [ ] На M1–M3 использовать Security Epoch + единый system rollback index для цельного base image; подготовить миграцию к bounded vector.
- [ ] Использовать TUF/package metadata для user-space components без отдельного TPM counter на каждый пакет; проверить snapshot replay и persistent freshness assumptions.
- [ ] Fault injection: power loss при обновлении OS/Recovery, частичный vector update, stale BOM, dependency downgrade, несовместимый Recovery, TPM capacity/rate failure и старый disk snapshot.
### Этап 2J — двухсторонняя авторизация Rollback Index (DEC-041)
- [ ] Определить Release Authority signing roles и формат signed manifest: domain, target index, image digests, Security Epoch, keyset version, compatibility matrix и transaction identity.
- [ ] Спроектировать минимальную Boot/Recovery Authority с единственным правом commit monotonic rollback state; проверить отсутствие прямых write capabilities у updater, package manager, приложений и user-space drivers.
- [ ] Определить probationary boot state machine и независимые health criteria для kernel, critical services, storage и Recovery; не полагаться на app-controlled boot-success flag.
- [ ] Реализовать pending/commit/reconcile протокол с readback и idempotency для отказа питания на каждом durable boundary.
- [ ] Квалифицировать NV Counter increment semantics, rate limits, endurance, index jump policy, TPM errors, lockout и NV exhaustion; не допускать неограниченного цикла инкрементов.
- [ ] Определить user-owned trust namespace/slot и процедуру физически подтверждённого переключения без изменения vendor trust floor или vendor Recovery.
- [ ] Fault injection: valid signature + bad digest, stale manifest, target below/equal/above floor, probation failure, compromised updater, repeated commit, TPM rate/lockout, power loss до/после increment и переключение user/vendor trust.

### Этап 2K — компрометация Release Authority (DEC-042)
- [ ] Определить incident states и переходы UPDATE_FROZEN; описать критерии достоверного отзыва/подозрения, область затронутых roles/domains и безопасное возобновление обновлений.
- [ ] Спроектировать независимую доставку Root/Recovery metadata, TUF freshness/expiry и защиту от freeze attacks при недоступности основного update channel.
- [ ] Реализовать key/role revocation и threshold offline Root rotation с проверкой последовательности Root metadata и тестами потери части Root custodians.
- [ ] Разделить signing delegations для boot/base OS и app/package repositories; проверить blast-radius при компрометации каждой роли.
- [ ] Определить policy для подозрительного неактивного A/B-слота: исключение из boot/probation/commit, изоляция, сохранение forensic evidence и отдельное разрешение на очистку.
- [ ] Реализовать post-compromise audit активного/предыдущего слотов по digest, signer role/key, manifest/BOM, rollback index, Security Epoch, install evidence и compromise window.
- [ ] Определить восстановление только к образу, удовлетворяющему текущим trust/rollback floors; запретить автоматическое снижение committed floor.
- [ ] Определить условную TPM-assisted unlock suspension на основании затронутой measured-boot/PCR/unlock policy, не применять безусловное отключение при каждом отзыве ключа.
- [ ] Определить, когда инцидент требует повышения Security Epoch, а когда достаточно отзыва delegated role; проверить согласованность с DEC-039…DEC-041.
- [ ] Fault injection: задержанный/подменённый revocation, freeze attack, offline device, Root threshold unavailable, compromised app key, compromised base release key, suspicious inactive slot, already-active compromised image, TPM unlock policy mismatch и power loss во время recovery.


### Этап 2L — компрометация Offline Root и re-anchoring (DEC-043)
- [ ] Формализовать основной Root threshold, критерии сохранения кворума и штатную последовательную Root rotation; тестировать отзыв отдельных ключей и потерю custodians.
- [ ] Спроектировать независимый Emergency Root threshold: отдельные custodians/storage/ceremony, ограничение BREAK_GLASS_REVOKE, domain/incident binding, replay protection и аудит.
- [ ] Реализовать UPDATE_FROZEN и DISPUTED_ROOT; запретить автоматический выбор по максимальному Root version или времени доставки и автоматический commit при конфликте.
- [ ] Проверить корректную TUF-подобную цепочку каждой Root версии и пороговые подписи предыдущего и нового Root; различать валидную ротацию и неразрешимый конфликт.
- [ ] Спроектировать owner-confirmed physical Recovery ceremony для утраты основного и Emergency Root: независимая проверка внешнего Recovery, boot chain, аутентификация владельца, transaction identity и anti-replay.
- [ ] Согласовать trust re-anchoring с DEC-038…DEC-041: Security Epoch, monotonic anchor qualification, rollback floors, A/B state и crash-consistent/idempotent commit.
- [ ] Определить безопасный отказ при недоступном/скомпрометированном Emergency Root, недоверенном Recovery media, отмене владельцем и отсутствии аппаратного monotonic anchor.
- [ ] Проверить изоляцию User-Owned Root от vendor Root compromise и обратное отсутствие полномочий пользовательского Root над vendor floor/Recovery.
- [ ] Fault injection: compromised primary Root threshold, compromised Emergency Root, обе цепочки недоступны, conflicting/replayed/delayed metadata, freeze attack, offline/stale clients, power loss на каждом durable boundary, TPM clear/lockout/absent, owner cancellation и восстановление после частичного re-anchoring.



### Этап 2M — первоначальное доверие внешней Recovery (DEC-044)
- [ ] Определить platform capability matrix для UEFI Secure Boot: PK/KEK/db/dbx, User/Setup Mode, owner key enrollment, revocation, firmware reset и проверка полной цепочки EFI/Recovery; MOK не считать универсальным требованием.
- [ ] Спроектировать отдельный Recovery Root threshold: custodians, offline storage, ceremony, rotation/revocation, manifest scope и анализ общих инфраструктурных зависимостей.
- [ ] Реализовать Recovery manifest с platform/product compatibility, ABI, image/module digests, security version, keyset, freshness/revocation и допустимыми recovery actions.
- [ ] Согласовать Recovery anti-rollback с DEC-038…DEC-041, сохраняя хотя бы один проверенный совместимый Recovery path при обновлении ключей/образов.
- [ ] Спроектировать owner OOB ceremony: fingerprint Recovery image + new Root, заранее аутентифицированный независимый эталон, явное подтверждение и безопасная отмена; проверить общие зависимости цифровых зеркал.
- [ ] Реализовать Pre-Trust Isolation: запрет cryptod keys, password/recovery-key prompt, TPM-assisted unlock и plaintext user-volume access до полной проверки Recovery и authorization.
- [ ] Включить Recovery images в reproducible/hermetic builds: pinned inputs/toolchain, provenance, SBOM, independent builders, digest comparison и документирование nondeterminism; не заявлять reproducibility до независимой проверки.
- [ ] Recovery UI должен показывать фактические уровни firmware verification, Recovery Root, OOB confirmation и AntiRollbackLevel; недоступные механизмы не обозначаются как PASS.
- [ ] Fault injection: Secure Boot disabled/Setup Mode/firmware reset, unknown/revoked signer, modified config/module, compromised Recovery Root, stale signed Recovery, compromised mirror, wrong fingerprint, owner cancellation, TPM absent/clear/lockout, pre-trust data access attempt и power loss на каждом шаге ceremony.



### Этап 2N — восстановление доверия при компрометации Recovery Root (DEC-045)
- [ ] Обновить Emergency Root policy: единый keyset DEC-043 может domain/incident-bound BREAK_GLASS_REVOKE/FREEZE для Offline Root и Recovery Root; не может подписывать Recovery images, назначать новый Recovery Root или завершать re-anchoring.
- [ ] Спроектировать штатную Recovery Root rotation через доверенный Offline Root threshold с revocation, freshness, keyset/version и compatibility checks.
- [ ] Спроектировать DISPUTED_RECOVERY и UPDATE_FROZEN; определить переходы, replay protection, domain scope и безопасный конфликт metadata.
- [ ] Помечать локальный Recovery image QUARANTINED/UNTRUSTED при отзыве/споре; запретить автоматический запуск и тихое обновление до независимой проверки и замены.
- [ ] Связать Recovery rollback index с DEC-038…DEC-041, отделив его от Security Epoch; определить pending/commit/reconciliation и degraded behavior без qualified monotonic anchor.
- [ ] Реализовать owner OOB re-anchoring по DEC-044 с fingerprint образа и нового Recovery Root, локальной аутентификацией, явным подтверждением и безопасной отменой.
- [ ] Fault injection: compromised Recovery Root, Offline/Emergency Root trusted/disputed/compromised, scoped revoke, cross-domain isolation, stale/replayed signed image, local Recovery quarantine, OOB mismatch/cancel, power loss, TPM absent/clear/lockout/NV exhaustion и anchor failure.



### Этап 2O — Zero Prior Trust Anchor и Read-Only Data Rescue (DEC-046)
- [ ] Определить threat model и критерии независимости каналов: ключи, custodians, CI, source/build, DNS/hosting, accounts, networks и control plane; не задавать quorum count без анализа общих отказов.
- [ ] Спроектировать подписанные project statements и transparency workflow (SCITT/Rekor candidates), persisted checkpoints, consistency proofs, independent witnesses/gossip и split-view detection; CT применять только в его TLS certificate scope.
- [ ] Определить digest/encoding profile с algorithm agility, canonical representation и domain separation; SHA-256/BLAKE3 остаются кандидатами до crypto review.
- [ ] Разработать platform qualification для UEFI Secure Boot/TPM measured boot; не трактовать firmware/TPM availability как подтверждение нового project Root.
- [ ] Исследовать hermetic/reproducible Recovery build, независимые builders и DDC feasibility для toolchain bootstrap; документировать assumptions и limits.
- [ ] Спроектировать отдельный минимальный Read-Only Data Rescue image с независимым trust/provenance, explicit owner authorization, cryptod read capability только после verification, block/FS read-only enforcement, no journal replay/repair и explicit export destination.
- [ ] Проверить, что Data Rescue не меняет исходный том, boot partitions, Root, Security Epoch или rollback floors; fault injection на write attempts, malicious image, target confusion, cancellation и power loss.
- [ ] Реализовать TRUST_UNESTABLISHED/RECOVERY_LOCKED: никаких автоматических Root install, key release, TPM-assisted unlock, plaintext mount, format или wipe при неразрешимом конфликте.
- [ ] Fault injection: common-mode channel compromise, split view, stale checkpoint, witness disagreement, missing log, malicious reproducible source, compromised compiler, TPM/firmware reset, read-only bypass и pre-trust key access.




### Этап 2P — категориальный кворум Recovery Root (DEC-047)
- [ ] Специфицировать обязательную Authorization/identity-continuity категорию и независимые corroboration categories: Platform, Transparency/Witness, Independent Build.
- [ ] Определить допустимые комбинации для обычного восстановления и целевые усиленные комбинации Hardened/Amnestic без скрытой деградации.
- [ ] Разработать реестр authorities/witnesses/builders: identity, key custody, operator, CI/source/hosting/control-plane dependencies, scope, freshness и revocation.
- [ ] Определить доказательства независимости категорий и common-mode failure analysis; не использовать простое число URL/подписей как proxy.
- [ ] Специфицировать witness checkpoint/cosignature validation, persisted checkpoints, consistency proofs, stale state, split-view и доказательство equivocation.
- [ ] Разделить доказанное противоречие доверенного authority и неизвестное/неавторизованное мнение; определить scoped veto и incident transition DISPUTED_ROOT/RECOVERY_LOCKED.
- [ ] Определить отдельную owner-defined quorum policy для User-Owned Root без изменения vendor trust namespace или rollback floors.
- [ ] Fault injection: shared operator/CI, compromised upstream, fake independent rebuilders, unknown witness veto, stale checkpoint, conflicting valid checkpoints, witness timeout, owner anchor loss и silent quorum downgrade.
### Этап 2Q — локализация equivocation доверенного Witness (DEC-048)
- [ ] Определить canonical Evidence format: witness key/role, log origin, subject, tree size/root hash, timestamp, epoch/security version, policy context, signatures и ссылки на consistency proofs.
- [ ] Реализовать строгую проверку checkpoint lineage: same-size/different-root rejection; consistency proof для разных размеров; различать допустимый ancestor checkpoint и доказанную несовместимость.
- [ ] Спроектировать защищённое bounded-хранилище Witness Equivocation Evidence, retention/overflow policy, audit access и privacy-preserving export.
- [ ] Определить authenticated, versioned, scope-bound Witness revocation records и registry lifecycle; не использовать неограниченный глобальный blacklist.
- [ ] Реализовать TAINTED/FROZEN для конкретного log origin и затронутой истории; описать независимую процедуру release из quarantine.
- [ ] Реализовать DEC-047 quorum recalculation с common-mode dependency graph и явными состояниями достаточного/недостаточного/неизвестного evidence; запретить silent downgrade Hardened/Amnestic.
- [ ] Определить scoped operation blocking и критерии эскалации UPDATE_FROZEN, DISPUTED_ROOT, DISPUTED_RECOVERY; не считать число конфликтующих witnesses автоматическим доказательством Root compromise.
- [ ] Исследовать gossip как best-effort канал: authenticated evidence exchange, replay protection, privacy, rate limits, offline behavior и отсутствие зависимости безопасности от доставки.
- [ ] Fault injection: same-size/different-root, valid ancestor/descendant, invalid/missing proof, same key cross-scope, unknown/revoked/stale witness, split-view, shared operator/CI, timeout, offline clients, audit storage exhaustion, quorum boundary, privacy leakage, cancellation и power loss.

### Этап 2R — freshness policy и доверенное время (DEC-049)
- [ ] Определить operation-specific freshness matrix для boot, local data access, local rollback/repair, online update, Root/Recovery Root rotation, re-anchoring и offline media.
- [ ] Специфицировать состояния FRESH, SOFT_STALE, HARD_STALE, TIME_UNCERTAIN, ANCHOR_DEGRADED, переходы и запрет silent downgrade security profiles.
- [ ] Определить trusted-time architecture: источники, независимость, authentication, uncertainty bounds, rollback detection, privacy, Tor-compatible transport и поведение без сети.
- [ ] Квалифицировать TPM 2.0 TPMS_CLOCK_INFO/TPMS_TIME_INFO: Clock, resetCount, restartCount, safe, TPM2_Clear, power loss, ClockSet, NV update interval, firmware differences и отсутствие TPM.
- [ ] Разделить календарное время, monotonic runtime clock, Security Epoch, Boot-Attempt State и per-domain rollback indices; не использовать один счётчик для всех задач.
- [ ] Определить offline update bundle authorization, expiry, anti-replay, revocation and owner ceremony; до этого не считать корректную подпись пакета доказательством актуальности.
- [ ] Реализовать UI disclosure: last verified checkpoint/version, вычислимый возраст/uncertainty, time source confidence, anchor status и список ограниченных операций.
- [ ] Fault injection: RTC rollback/forward, TPM reset/clear/restart/absent, safe=NO, clock discontinuity, long power-off, stale/replayed/expired TUF metadata, compromised time source, witness quorum loss, offline boot/data access, rollback floor violation, offline media replay, profile downgrade и power loss.

### Этап 2S — разрешение конфликтов доверенного времени (DEC-050)
- [ ] Специфицировать registry time authorities: identity/key pinning, lifecycle, key rotation/revocation, server-list provenance and bootstrap trust.
- [ ] Построить fault-domain graph: operator, key custody, upstream clock, hosting/ASN, DNS/CA, control plane, mirror and Tor route; не считать circuits/URLs независимыми голосами.
- [ ] Сравнить Roughtime RFC 10049 (Experimental), NTS RFC 8915 и другие candidates: implementation maturity, Tor/Arti compatibility, bootstrap with wrong wall clock, nonce/replay, key distribution, privacy, failure modes and licenses.
- [ ] Специфицировать correctness intervals, uncertainty/radius accounting, RTT/delay bounds, interval intersection and selection; определить minimum independent quorum, maximum tolerated correlated faults and uncertainty threshold.
- [ ] Проверить Marzullo/NTP-style selection against Sybil, common-mode compromise, colluding servers, asymmetric delay, stale/replayed replies, missing sources and split views; не заявлять universal BFT guarantee.
- [ ] Реализовать/специфицировать Roughtime causal measurement chain, nonce generation, response validation, malfeasance evidence, scoped quarantine/review and key-list update process.
- [ ] Специфицировать monotonic lower-bound persistence and continuity across boot/power loss; explicitly distinguish monotonic runtime, TPM Clock, Security Epoch and calendar time.
- [ ] Определить TrustedTimeState API and separation of wall clock, monotonic clock, trusted-time interval/uncertainty and security freshness state.
- [ ] Спроектировать bounded/slew-based wall-clock correction and application behavior; test TLS certificate validation, Arti bootstrap, scheduler timeouts and audit timestamps.
- [ ] Fault injection: invalid signatures, nonce replay, malformed Merkle proofs, causal-order violation, interval split, Sybil endpoints, common upstream, malicious server list, key rotation/revocation, RTC rollback, TPM reset, power-off gap, asymmetric network delay, Tor-only no-fallback, audit exhaustion, privacy leakage and recovery from TIME_UNCERTAIN.

 
### Этап 2T — управление реестром time authorities (DEC-051)
- [ ] Спроектировать делегированную Time Authority: key/threshold, scope, срок действия, lifecycle, revocation и ограничения на массовую замену trust set.
- [ ] Классифицировать registry changes на обычные и критические; связать критические операции с независимой corroboration по DEC-047.
- [ ] Определить Witness attestation format: registry digest/version/scope, identity, freshness, independence evidence и anti-replay.
- [ ] Выбрать TUF delegation profile/metadata layout и проверить expiry, version, parent lineage, freeze/rollback и key transition.
- [ ] Специфицировать registry generation/checkpoint отдельно от Security Epoch; квалифицировать hardware-backed anti-rollback и software-degraded fallback.
- [ ] Определить bootstrap/rotation/revocation/emergency freeze, включая компрометацию Time Authority и восстановление trust domain.
- [ ] Fault injection: malicious valid signer, stolen delegated key, mass replacement, witness collusion/common-mode, stale/replayed registry, missing anchor, power loss during commit, downgrade, revoked role and frozen-registry recovery.


 
### Этап 2U — экстренная заморозка Time Authority (DEC-052)
- [ ] Определить локальные quarantine triggers и различить malformed/noisy input, transient network failure, protocol anomaly и подтверждённое нарушение scope.
- [ ] Специфицировать bounded quarantine TTL, повторную оценку, renewal и условия снятия; TTL не должен автоматически реактивировать ключ.
- [ ] Спроектировать BREAK_GLASS_FREEZE/REVOKE: trust domain, target role/key ID, scope, Security Epoch, monotonic sequence, parent checkpoint/delegation generation, expiry semantics и anti-replay.
- [ ] Определить защищённое хранение freeze state/sequence и поведение при отсутствии qualified hardware anti-rollback anchor.
- [ ] Специфицировать last_good_registry continuity: integrity, lineage, expiry/freshness, revoke awareness и ограничения при TIME_UNCERTAIN.
- [ ] Определить асимметричное восстановление: local quarantine review отдельно от Emergency freeze; активный Emergency freeze снимается только через Offline Root metadata/delegation transition.
- [ ] Fault injection: false-positive DoS, scope violation, stolen delegated key, validly signed malicious mass replacement, stale/replayed freeze order, sequence rollback, epoch mismatch, uncertain-time expiry, Emergency Root compromise, offline operation, missing anchor, audit exhaustion, power loss and recovery.


 
### Этап 2V — компрометация Emergency Root (DEC-053)
- [ ] Формализовать forbidden actions Emergency Root и точную проверку scope/mode/domain.
- [ ] Специфицировать EMERGENCY_ROOT_QUARANTINED, локальные доказуемые триггеры, review и невозможность снять ранее применённые freezes.
- [ ] Определить command ID, epoch/sequence/checkpoint binding, idempotent delivery и equivocation proof.
- [ ] Выбрать per-key/per-domain/per-target rate limits, deduplication, cooldown и blast-radius caps; протестировать legitimate parallel freezes.
- [ ] Определить роль Witness/SCITT receipts: evidence for transparency/equivocation, но не самостоятельное доказательство истинности incident или issuer authority.
- [ ] Специфицировать Offline Root rotation, Emergency Root key-set replacement и Security Epoch pending/commit/probation flow.
- [ ] Fault injection: scope abuse, conflicting same-sequence commands, replay, burst/DoS, false positive, missing receipt, witness equivocation, prior-freeze preservation, offline clients, TPM failure, audit exhaustion and interrupted root rotation.

 
### Этап 2W — offline trust catch-up (DEC-054)
- [ ] Формализовать разрешённые локальные операции при SOFT_STALE, HARD_STALE, TIME_UNCERTAIN и ANCHOR_DEGRADED.
- [ ] Реализовать/специфицировать последовательную Root metadata rotation N+1 с threshold old/new Root и точной version lineage.
- [ ] Определить проверку delegation/revocation statements, expiry и timestamp по DEC-049/050.
- [ ] Специфицировать signed transparency checkpoint, inclusion/consistency proofs и Witness policy.
- [ ] Определить Trust Catch-Up Bundle schema для air-gapped носителей, offline freshness, anti-replay, resource limits и payload separation.
- [ ] Связать catch-up с Security Epoch pending/commit/probation DEC-039/040 и qualified hardware anchor DEC-038.
- [ ] Fault injection: skipped/intermediate Root versions, stale Emergency Root USB command, root threshold mismatch, rollback/snapshot restore, conflicting checkpoints, missing proof, partial/replayed bundle, uncertain time, TPM loss, power failure during epoch commit and audit exhaustion.


### Этап 2X — потеря и повторная привязка TPM anchor (DEC-055)
- [ ] Определить признаки TPM2_Clear/reset/replacement, EK mismatch, Clock continuity loss и NV index/counter loss для поддерживаемых платформ.
- [ ] Специфицировать ANCHOR_DEGRADED transitions, audit evidence и запрещённые операции; сохранить интерактивные password/Recovery Key slots.
- [ ] Определить TCG EK/Platform credential trust roots, revocation/freshness, TPM firmware/platform qualification и альтернативный путь при отсутствии EK credential.
- [ ] Спроектировать signed re-anchor record: old/new anchor identity, Security Epoch, component rollback floors, checkpoint generation, owner authorization, Offline Root threshold, nonce и anti-replay.
- [ ] Спроектировать новый TPM NV counter baseline/mapping без предположения, что новый monotonic counter можно произвольно установить на старое значение.
- [ ] Определить PCR policy и measured-boot conditions для нового TPM slot; старый slot отзывать только после проверки password/recovery и нового TPM unlock paths.
- [ ] Связать re-binding с DEC-038…040 pending/commit/reconciliation; не допускать снижения committed rollback floor и обеспечить crash recovery.
- [ ] Проверить Read-Only Data Rescue при повреждении локальной trust history и запрет записи/format/wipe исходного тома.
- [ ] Fault injection: TPM2_Clear, TPM replacement, EK mismatch/missing/revoked credential, NV loss, snapshot rollback, stale catch-up bundle, unknown rollback floor, interrupted re-binding, PCR change, damaged keyslot/header, failed recovery credential, TPM auto-unlock regression and audit exhaustion.
