# M1.3 — GDT, TSS/IST и обработка исключений x86-64

Статус main: **M1.3a–M1.3c объединены (PR #6–#10).** PR #7 добавил host-testable IDT descriptor/table foundation; PR #8–#10 добавили runtime LIDT/IDTR activation, normalized assembly entry stubs, Rust handlers, #BP recovery, #PF CR2 capture и genuine hardware #DF на IST1. Все три PR прошли exact-head M0 и M1 UEFI/QEMU до merge; объединённая цепочка повторно проверена в M1 QEMU run #51615281805 вместе с M1.4a allocator.
База M1.3a: M1.2 merged main. Историческая реализация — PR #6; IDT foundation — PR #7.
Архитектурная основа: DEC-001…DEC-055. Этот этап не меняет утверждённые решения.

## 1. Цель и границы

Создать собственную таблицу GDT, 64-битный TSS с отдельными IST-стеками, IDT и минимальный набор корректных exception entry stubs для x86-64. Получить ограниченную UART-диагностику и отдельные QEMU fault scenarios.

M1.3 — инфраструктура CPU exceptions, а не полноценная interrupt subsystem:
- IF остаётся выключенным; STI/PIC/APIC и обработка внешних IRQ не входят в этап.
- Не включать scheduler, SMP, allocator, heap, собственные page tables или user mode.
- Не включать SYSCALL/SYSRET и не программировать IA32_STAR/LSTAR.
- Не включать SMEP/SMAP/UMIP: добавить отдельный CPU-hardening этап после M1.4 VM/user-memory access contract и до первого перехода в Ring 3. SMEP/SMAP требуют feature detection и тестов user mappings; SMAP также требует контролируемых STAC/CLAC wrappers для разрешённого kernel access.
- Не использовать framebuffer как зависимость exception path; UART остаётся единственным ранним каналом диагностики.
- Не считать наличие IDT/TSS гарантией защиты от Triple Fault при повреждении самих таблиц или IST.

## 2. GDT и селекторы

Создать собственную GDT с фиксированной раскладкой:
| Selector | Назначение |
|---|---|
| 0x00 | Null |
| 0x08 | Kernel Code, 64-bit, DPL 0 |
| 0x10 | Kernel Data, DPL 0 |
| 0x18 | User Data, DPL 3 (резерв) |
| 0x20 | User Code, 64-bit, DPL 3 (резерв) |
| 0x28–0x37 | 64-bit TSS descriptor (16 bytes) |

Порядок User Data перед User Code выбран для совместимости с будущим SYSRETQ: IA32_STAR[63:48]+8 задаёт SS, +16 задаёт CS; RPL устанавливается в 3. Сами syscall MSR и переходы привилегий в M1.3 не настраиваются.

Переход на собственную GDT должен:
1. Сформировать корректный 10-байтовый GDTR с точным limit.
2. Выполнить LGDT.
3. Перезагрузить CS через безопасный far control transfer.
4. Перезагрузить DS/ES/SS на Kernel Data; не предполагать, что загрузка GDTR автоматически меняет сегментные регистры.
5. Загрузить TSS selector через LTR после установки корректного TSS descriptor.
6. Проверить selector constants, descriptor bytes, TSS descriptor base/limit/type/present и границы GDT host-side тестами.

Descriptor encoding: Kernel Code access=0x9B, flags=0xA (P=1, DPL=0, S=1, accessed, G=1, L=1, D=0); Kernel Data access=0x92, flags=0x8; User Data access=0xF2, flags=0x8; User Code access=0xFB, flags=0xA. TSS descriptor: S=0, type=0x9 (available 64-bit TSS), P=1, DPL=0, G=0, limit=103; LTR changes its type to busy (0xB).

GDT — static array of 7 qword slots; TSS occupies slots 5 and 6. GDTR limit=55. Runtime sequence: LGDT → far reload CS → reload DS/ES/SS → LTR → SGDT/STR readback. FS/GS selectors and FS_BASE/KERNEL_GS_BASE are deliberately left untouched. GDT and TSS have static lifetime in kernel image BSS/data and are not in bootloader-reclaimable memory.

## 3. TSS и IST

Использовать 64-bit TSS только для RSP0/IST. Hardware task switching не используется. Архитектурная структура TSS имеет repr(C, packed(4)): точные offsets — RSP0=4, IST1=36, iomap_base=102; размер 104 bytes, alignment 4. Packed qword fields читаются/записываются только unaligned-safe операциями.

Минимальная политика:
- IST1 — Double Fault (#DF, vector 8), отдельный статический стек.
- IST2 — NMI (vector 2), отдельный стек.
- IST3 — Machine Check (#MC, vector 18), отдельный стек.
- Page Fault (#PF) на данном этапе использует текущий kernel stack; IST для #PF не назначается до отдельного решения после появления VM/guard pages.

Стеки — отдельные статические массивы в BSS с 16-byte alignment и независимыми диапазонами. M1.3a использует 16 KiB на каждый IST как начальную инженерную конфигурацию, а не как доказанную верхнюю границу потребления. TSS хранит адрес верхней границы каждого буфера (стек растёт вниз). Код проверяет alignment, overflow и взаимное непересечение трёх IST-диапазонов. Отдельная статическая область kernel BSS отделяет их от Limine-provided bootstrap stack; аппаратные guard pages пока отсутствуют.

Пока нет page-table manager, нельзя обещать аппаратные guard pages вокруг этих стеков. Запретить их использование как обычных kernel stacks. Общий IST для NMI и Machine Check не использовать: повторный/вложенный вход способен перезаписать диагностический контекст.

## 4. IDT и exception entry ABI

- Создать IDT с 256 слотами; все записи должны быть инициализированы до LIDT. Для 0–31 установить специализированные exception stubs; для остальных — безопасный unexpected-vector stub без включения внешних IRQ.
- Все gates — 64-bit interrupt gates, DPL 0, present; DPL 3 для software INT не выставлять.
- В 64-bit mode аппаратный кадр **всегда** содержит пять qword: RIP, CS, RFLAGS, старый RSP и старый SS — даже при Ring 0 → Ring 0. Это отличается от legacy mode. `IRETQ` в 64-bit mode также безусловно восстанавливает SS:RSP. Не вводить два варианта аппаратного кадра и не добавлять синтетические SS/RSP.
- Error-code и no-error-code vectors должны иметь разные входные stubs либо эквивалентную проверенную нормализацию: в общий кадр добавляется vector и ровно один error_code (аппаратный либо синтетический ноль).
- **Software INT n caveat:** Intel SDM §7.4.2 specifies that software `INT n` to an architecturally defined exception vector does not push that vector's hardware error code. Therefore normal exception stubs assume architectural hardware exception delivery, not arbitrary software INT emulation. A vector-8 `int $8` routing test must use a separate test build whose vector-8 gate points to a no-error-code test stub; the genuine hardware #DF build uses the architectural #DF error-code path. Never use the same error-code assumption for both tests.
- На входе сохранить все GPR, выполнить CLD до Rust и обеспечить ABI alignment перед вызовом обработчика. Сохранить исходный указатель на нормализованный TrapFrame в callee-saved регистре/слоте, переживающем вызов; восстановить исходный RSP из него перед эпилогом и IRETQ. Не применять `and rsp, -16` без сохранения исходного frame pointer.
- В IA-32e процессор выравнивает RSP до 16 байт перед построением кадра; однако при stack switch/IST ОС обязана предоставить suitably aligned RSP в TSS. Выравнивание TSS IST top и ABI alignment непосредственно перед `call` — разные проверки.
- Структура нормализованного trap frame должна быть документирована и покрыта layout tests; порядок полей обязан совпадать с assembly.
- Возврат через IRETQ разрешён только для обработчиков, которым явно разрешено продолжение. Fatal exceptions завершаются диагностикой и halt, не возвращаются.
- Не использовать форматирование с heap/alloc и не разыменовывать потенциально недоверенные указатели при диагностике.
- Для #PF прочитать CR2 немедленно в assembly/раннем обработчике до потенциальных вложенных fault paths; вывести error code и CR2 как числа.
- #DF handler должен быть минимальным, использовать только выделенный IST и bounded UART writes, после чего halt.

Error-code vector set должен быть сверён с выбранным x86-64 CPU baseline и спецификациями Intel/AMD; не считать один список универсальным для всех будущих расширений. Для Intel baseline использовать нормативную таблицу исключений Intel SDM, а AMD-specific #VC/#SX включать только в явно заявленный AMD-compatible baseline. #VE (20) не имеет error code; #CP (21) имеет error code. #MC (18) требует отдельного учёта model-dependent поведения и не должен автоматически классифицироваться по чужому списку. Таблица vector → has_error_code должна быть кодом и host-test.

## 5. Порядок инициализации

M1.3a: сохранить UART; создать статические GDT/TSS/IST; выполнить LGDT → far reload CS → reload DS/ES/SS → LTR; выполнить SGDT/STR readback; вывести TITMOUSE_GDT_OK и TITMOUSE_TSS_OK только после проверки.

M1.3b.1 строит и проверяет все IDT entries; M1.3b.2 загружает IDT через LIDT после успешной загрузки TSS, проверяет IDTR и выводит TITMOUSE_IDT_OK. Runtime IDT activation теперь входит в main через PR #8.

M1.3a не выполняет LIDT: IDT ещё не существует. IF остаётся 0. TITMOUSE_BOOT_OK для завершения M1.3 будет означать успешное завершение M1.2 validations и всей exception foundation.

До LIDT/GDT switch любая ошибка должна оставаться в существующем fail-visible path. После загрузки IDT неожиданные exceptions должны попадать в диагностируемый stub, насколько позволяет целостность CPU state.

## 6. QEMU acceptance matrix

Обычный smoke boot для M1.3a:
- Проверить TITMOUSE_GDT_OK и TITMOUSE_TSS_OK вместе с прежними M1.2 markers.
- SGDT readback должен совпасть с адресом статической GDT и limit=55; STR должен вернуть selector 0x28.
- TITMOUSE_IDT_OK не ожидается до M1.3b.
- Проверить отсутствие `TITMOUSE_ERROR:`, `TITMOUSE_PANIC:`, QEMU timeout и reboot.
- Сохранить serial log как artifact.

Изолированные тестовые образы/режимы:
- **#BP:** выполнить INT3, обработчик выводит `TITMOUSE_EXCEPTION_BP`, корректно возвращается, затем kernel выводит `TITMOUSE_FAULT_TEST_BP_OK`.
- **#UD:** отдельный controlled test profile остаётся возможным расширением; текущая обязательная QEMU acceptance matrix проверяет #BP, #PF и genuine #DF.
- **#PF:** вызвать гарантированно unmapped access только после проверки тестового адреса/карты; обработчик фиксирует CR2 и error code, затем controlled halt/test exit. Не предполагать, что произвольный адрес unmapped.
- **#DF:** отдельный тестовый образ должен детерминированно вызвать аппаратный double fault во время доставки/обработки другого исключения при сохранённом корректном #DF gate/IST. INT 8 может проверить software delivery через vector-8 gate и выбор IST, но не доказывает аппаратную генерацию #DF; эти результаты нельзя смешивать. Не использовать случайное переполнение стека как единственное доказательство. Проверить маркер `TITMOUSE_EXCEPTION_DF` и отсутствие Triple Fault/reset/timeout.
- Тестовые сценарии включать compile-time features или отдельными xtask build profiles; стандартный boot не должен намеренно fault-ить.
- Для тестов с halt/exit определить точный QEMU exit contract; не считать любой ненулевой exit code успехом.

## 7. Host tests и статическая проверка

Обязательны:
- GDT descriptor encoding, selector offsets, TSS descriptor size/base/limit.
- TSS size/alignment/offsets и IST index mapping.
- IDT gate layout, selector, type, DPL, present, IST.
- Trap-frame layout и нормализация error/no-error code.
- Таблица соответствия exception vector → error-code policy.
- Проверка, что все IDT slots инициализированы до LIDT.
- Проверка границ и непересечения статических стеков на уровне linker symbols/адресов там, где это возможно.

## 8. M1.3a implementation snapshot

В main находятся pure descriptor constructors и host tests в kernel/src/gdt.rs, статические GDT/TSS/три IST-стека по 16 KiB, установка GDT через LGDT/far return, загрузка TSS через LTR и SGDT/STR readback. Runtime IDT и exception entry реализованы в idt_init.rs, trap_entry.S и traps.rs: 256 gates загружаются через LIDT; assembly нормализует vector/error-code frame, сохраняет GPR, выполняет CLD и соблюдает Rust ABI alignment; #PF захватывает CR2 до Rust diagnostics. QEMU profiles проверяют #BP/IRETQ recovery, #PF diagnostics и genuine #DF escalation on IST1.

Host tests покрывают selector arithmetic, L/D/G/P/DPL/type bits, TSS descriptor address round-trip на 0xffff_8000_1234_5678, TSS size/offsets/alignment, iomap_base=104, GDTR size и GDT limit.

## 9. Не входит и последующие этапы

- PHYS-01: полная reservation/ownership map.
- M1.4a: initial bitmap frame allocator is merged separately (PR #12); full reservation/ownership map, stale-handle generation tracking and SMP allocator remain future work.
- Собственные page tables, VM, guard pages, heap.
- SMEP/SMAP activation и user-pointer access wrappers.
- SYSCALL/SYSRET ABI и Ring 3.
- PIC/APIC, внешние IRQ, timer, SMP и scheduler.
- Framebuffer output остаётся отдельной необязательной задачей после UART; не должен блокировать M1.3.

## 10. Источники и provenance

- Limine protocol source (pinned): https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md
- Intel SDM (Combined Volumes, February 2026; Vol. 3A §§7.14.2–7.14.5 and §7.15): https://cdrdv2-public.intel.com/874240/325462-090-sdm-vol-1-2abcd-3abcd-4.pdf
- Intel machine-readable exception vector definitions: https://intel.github.io/SDM/definition/Exception%20Vector%20Numbers.html
- AMD64 APM Vol. 2, current revision 3.44 (official AMD document viewer): https://docs.amd.com/v/u/en-US/24593_3.44_APM_Vol2
- AMD64 APM Vol. 2, Rev. 3.41 PDF mirror (use only as a directly readable fallback if AMD viewer is unavailable): https://www.cs.wm.edu/~smherwig/readings/manuals/amd/sdm/amd64_arch_programmers_manual-vol2_system_programming.pdf
- Rust x86_64 IDT IST safety reference: https://docs.rs/x86_64/latest/x86_64/structures/idt/struct.EntryOptions.html
- Rust x86_64 STAR selector arithmetic: https://docs.rs/x86_64/latest/x86_64/registers/model_specific/struct.Star.html

Внешние учебные проекты и PR используются только как сравнительные примеры, не как нормативные источники. Все API, версии и лицензии перепроверяются перед добавлением зависимости.


## 10. Implementation clarifications before M1.3a

The following details are binding implementation constraints, not evidence that hardware activation is already implemented:

- **Segment descriptors:** Kernel Code is a present ring-0 executable/readable code segment with access byte 0x9A and flags G=1, L=1, D=0. Kernel Data uses access 0x92 and G=1, L=0, D/B=0. User Data uses access 0xF2; User Code uses access 0xFA and L=1, D=0. The S bit is set for code/data descriptors. The TSS descriptor is a present ring-0 system descriptor, type 0x9 (available 64-bit TSS), S=0, G=0, L=0, D=0, with a 16-byte footprint. LTR changes its type to busy (0xB); reloading the same descriptor with LTR is not a valid reset strategy.
- **CS reload:** LGDT does not reload CS. Use an audited far control transfer to the new kernel code selector, then reload DS/ES/SS with Kernel Data. A far return sequence is acceptable only if its stack operands, operand sizes, clobbers and assembler syntax are verified in the final disassembly. Do not treat an inline-assembly snippet copied from a tutorial as proof.
- **FS/GS:** Do not write FS_BASE or KERNEL_GS_BASE as part of this step. Clearing FS/GS selectors is not a substitute for defining the later per-CPU MSR contract; preserve the boot state unless a specific architectural requirement and test justify changing it.
- **TSS layout:** The 64-bit TSS is exactly 104 bytes. iomap_base is 104 (the structure size), placing the I/O bitmap beyond the TSS limit and therefore denying bitmap-authorized port access. The TSS descriptor limit is 103. Host tests must check offsets as well as total size.
- **IST top:** Each IST pointer is the exclusive upper address of its own downward-growing stack buffer. Each buffer is separately declared, statically allocated, and aligned so its top is at least 16-byte aligned. IST1/2/3 map to #DF/NMI/#MC respectively. Do not assume that hardware automatically aligns RSP before pushing an exception frame.
- **Rust ABI alignment:** For an IST switch, the CPU loads the configured IST top and then pushes the architectural exception frame. The resulting RSP alignment depends on the frame shape; assembly stubs must explicitly normalize stack alignment before calling Rust. M1.3a only establishes aligned stack storage and pointers; the complete entry/call ABI belongs to M1.3b.
- **Storage separation:** GDT, TSS and IST storage must be static kernel-owned memory, not local stack variables and not Limine reclaimable memory. IST buffers must be distinct from each other and from the boot stack. Until own page tables exist, no hardware guard-page guarantee is claimed.
- **Load order:** Populate and validate GDT/TSS/IST first; LGDT; far reload CS; reload data selectors; LTR; only then LIDT when IDT gates using IST are fully initialized. Do not load an IDT with an active IST gate before LTR.
- **Verification:** In QEMU, SGDT and STR readback should be checked and logged (base/limit and selector). Readback confirms the register state, not the semantic correctness of every descriptor; host bit tests and successful controlled use are also required.
- **Double-fault test semantics:** INT 8 is a software interrupt to vector 8 and can test gate/IST routing when the gate permits it, but it does not create an architecturally generated double-fault exception. The merged M1.3c test uses a separate deterministic fault-escalation profile, verifies genuine hardware #DF delivery on IST1, and rejects missing-#DF, mismatch, triple-fault/reset or timeout outcomes.

### SMEP/SMAP hardening dependency

Plan a distinct hardening stage after M1.4 virtual-memory foundations and before the first transition to Ring 3. That stage must include CPU feature detection, page permission policy, and a reviewed user-memory access contract (for example typed UserPtr plus copyin/copyout and narrowly scoped STAC/CLAC wrappers for SMAP). This is a scheduling dependency, not authorization to enable either feature in M1.3.


## 11. x86-64 interrupt-stack alignment and frame clarification

Intel SDM Vol. 3A §§7.14.2–7.14.5 and AMD64 APM Vol. 2 §8.9.3 define the long-mode rules:

- In 64-bit mode, SS:RSP is pushed unconditionally, including same-CPL Ring 0 → Ring 0 delivery. IRETQ unconditionally restores SS:RSP. This is not the legacy-mode rule.
- IA-32e aligns RSP to 16 bytes before constructing the interrupt frame. The saved pre-interrupt RSP is retained so IRETQ can restore the original (possibly unaligned) value.
- For a stack switch or IST, the OS must provide a suitably aligned RSP in the TSS. Each IST top is therefore explicitly 16-byte aligned; do not rely on hardware to repair a misaligned TSS IST pointer.
- The five-qword hardware frame is RIP, CS, RFLAGS, old RSP, old SS, with an optional hardware error code at the top. Assembly stubs add a vector number and synthesize error_code=0 only for vectors that do not receive a hardware error code.
- Hardware frame alignment and the System V call-site alignment for Rust are separate contracts. The stub must preserve the frame pointer, align the call stack, and restore the original frame pointer before IRETQ.
- M1.3b must test both error-code and no-error-code paths, and must verify the exact stack alignment at the Rust call boundary. The ABI contract is the call-site alignment, not an assumption based only on the number of hardware pushes.

Normative reference: Intel SDM Vol. 3A, section “64-Bit Mode Stack Frame” (current manual, see the IA-32e alignment paragraph and its explicit IST/stack-switch qualification): https://cdrdv2-public.intel.com/874240/325462-090-sdm-vol-1-2abcd-3abcd-4.pdf


## 12. M1.3a acceptance and M1.3b.1 implementation snapshot

M1.3a acceptance evidence on commit `cfc1daa0e657cd5ee9e536333ace5eeaed9f9e1f`:
- M0 CI run #210: PASS — 29 kernel library tests + 3 xtask tests, formatting and workspace checks.
- M1 UEFI/QEMU run #54: PASS — ELF build/layout, UEFI ISO, QEMU/OVMF boot.
- UART markers: `TITMOUSE_ENTRY`, `TITMOUSE_HHDM_OK`, `TITMOUSE_PAGING_MODE_4LVL`, `TITMOUSE_MEMMAP_OK`, `TITMOUSE_GDT_OK`, `TITMOUSE_TSS_OK`, `TITMOUSE_BOOT_OK`.
- Runtime readback checks compare SGDT base/limit, STR selector and TSS descriptor busy type. The current UART line logs GDTR base/limit and TR selector; explicit busy-bit value logging remains a diagnostic improvement.
- Evidence artifact digest: `sha256:3e72d00872e9e15bee73d39bccba912615ca0fbb49caf1c2a37999070a490639`.
- This is QEMU/OVMF evidence only, not physical hardware validation.

M1.3b.1 adds pure, host-testable IDT descriptor construction in `kernel/src/idt.rs`:
- 16-byte, 16-byte-aligned gate entries; 256-entry table; IDTR limit 4095.
- Present ring-0 64-bit Interrupt Gate (type 0xE), selector 0x08, DPL 0.
- Validates nonzero canonical 48-bit handler addresses and IST index 0..=7.
- Table builder rejects the entire table if any vector has an invalid handler or IST assignment; no partially initialized table is accepted.
- Host tests cover layout, descriptor fields, reserved bits, handler round-trip, IST assignments, complete population and IDTR pointer.
- **Historical scope of M1.3b.1 only:** this descriptor/table substep does not execute LIDT or install runtime stubs. The subsequent M1.3b.2–M1.3c steps do so and are now merged in main.
- The Rust `x86_64-unknown-none` target already specifies no red zone and, by default, emits no vector/FPU registers. Do not add blanket `-soft-float` or ABI-changing target flags without separate review. CI must later inspect generated exception-path machine code and retain this target baseline.


## 13. Historical main integration status after PR #1–#7

- M1.3a GDT/TSS/IST is in main through PR #6. Its acceptance evidence remains M0 CI #210 and M1 QEMU #54 on implementation commit `cfc1daa0e657cd5ee9e536333ace5eeaed9f9e1f`; this is QEMU/OVMF evidence, not physical hardware.
- M1.3b.1 descriptor construction/table validation is in main through PR #7. The IDT has 256 host-validated 16-byte entries, canonical handler checks, DPL0 Interrupt Gate encoding, IST validation and IDTR descriptor construction. This slice deliberately does not execute LIDT.
- PR #7 exact-head checks: M0 CI run [#227](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51590336088) PASS; M1 UEFI/QEMU run [#60](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51590336004) PASS. The main merge commit is `e9f9961c02e6a256ae1449b7ea9ded7301fdbfa0`; main M0 push CI #335 also passed.
- This section records the historical state immediately after PR #1–#7; it is superseded by the current integration snapshot below.


## 14. Runtime exception integration in main (2026-12-24)

- PR #8 (`b5468bd5652e7fb9efb63eab5be5545ffb141e17`) integrates runtime IDT activation, IDTR readback and audited normalized entry stubs.
- PR #9 (`3585b324f4495292aa26aea494c774e9fd5468d9`) integrates Rust exception handlers, safe #BP return and early CR2 capture for #PF.
- PR #10 (`4e0697b84ef48fea767f0f2ff84a38151366059f`) integrates a deterministic genuine hardware #DF escalation test using IST1; software INT 8 is not treated as proof of hardware #DF.
- Exact-head CI before merge: PR #8 — M0 [#51613034395](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51613034395), M1 [#51613034369](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51613034369), both PASS; PR #9 — M0 [#51613199716](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51613199716), M1 [#51613199993](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51613199993), both PASS; PR #10 — M0 [#51613306741](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51613306741), M1 [#51613306720](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51613306720), both PASS. The merged runtime exception foundation was re-exercised in M1 run [#51615281805](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51615281805): #BP, #PF and #DF profiles all passed with their required success markers.
- The current implementation remains IF=0 and does not enable external IRQs, APIC/PIC, scheduler, Ring 3, SYSCALL/SYSRET, SMEP/SMAP or user-space memory access.
- Main integration commits: PR #8 `521611d2ad5a02dd30461e7339cbb48d78d8a2e9`; PR #9 `31c8d5214d68c9b7b3e77bdf95796a7ad3fc2043`; PR #10 `516d0ba581c122b675f776f536be6bc90867a7ae`.
