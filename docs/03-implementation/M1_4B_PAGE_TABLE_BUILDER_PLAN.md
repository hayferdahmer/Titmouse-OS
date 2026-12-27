# M1.4b — PageTableBuilder и контролируемый CR3 handoff

Статус: **M1.4b.1 реализован и объединён в main через PR #16. M1.4b.2–M1.4b.4 не начаты.** План синхронизирован с baseline main перед документационным PR (PR #1–#10, #12, #14–#19 объединены). Последний подтверждённый M0 CI на baseline SHA `9e413684143178569a26c338f03ba0c6f630b638` — run #529 PASS; M1 evidence остаётся exact PR HEAD #51837142948. Проверки PR HEAD и итогового merge commit документационного PR фиксируются отдельно.

Связанные документы: [VIRTUAL_MEMORY.md](../02-architecture/VIRTUAL_MEMORY.md), [PHYSICAL_MEMORY.md](../02-architecture/PHYSICAL_MEMORY.md), [BOOT_PROTOCOL.md](../02-architecture/BOOT_PROTOCOL.md), [M1_4_MEMORY_MANAGEMENT_FOUNDATION.md](M1_4_MEMORY_MANAGEMENT_FOUNDATION.md).

## Текущее состояние реализации

M1.4b.1 реализован в PR #16: добавлены Limine Executable Address/Stack Size ABI requests и layout tests, assembly entry trampoline, kernel-owned boot state с исходным RSP и запрошенным размером стека, DLAB-safe early COM1 error path, linker section symbols, CPU feature/control-register primitives и typed 4-KiB page-table entries с W^X permissions.

M1.4b.1 не строит таблицы страниц и не меняет CR3. PageTableBuilder, HHDM/kernel mappings, software audit, stack mapping validation и CR3 handoff остаются следующими отдельными срезами.

## 1. Цель и границы

M1.4b должен построить собственный четырёхуровневый x86-64 page-table root, полностью проверить его до активации и выполнить контролируемый переход на новый CR3 без потери исполняемого кода, стека, GDT/TSS/IDT и диагностического пути.

Это **bootstrap paging**, а не полноценная VM-подсистема.

Входит:
- CPUID-проверка NX и физической ширины адреса;
- получение физической базы загруженного ядра через Limine Executable Address Response;
- page-aligned linker symbols для сегментов ядра;
- typed PML4/PDPT/PD/PT primitives и PageTableBuilder;
- 4-KiB mappings, supervisor-only, W^X и permission-aware HHDM;
- page-table frames только из M1.4a FrameAllocator; текущий Limine stack отображается как bootloader-owned BOOTLOADER_RECLAIMABLE range;
- предварительная software-проверка таблиц;
- контролируемый переход на новый CR3 с сохранением текущего Limine stack без смены RSP;
- fault-профили для RO, NX и non-present mappings.

Не входит:
- 2-MiB/1-GiB huge pages;
- 5-level paging;
- user address spaces/Ring 3;
- heap, scheduler, IPC, KPTI;
- SMP, TLB shootdown, PCID/INVPCID;
- reclaim bootloader/ACPI memory;
- MMIO/framebuffer mappings и выбор PAT/MTRR для устройств;
- guard-page stack allocator и динамический map/unmap API.

## 2. Решения по спорным пунктам рецензии

### 2.1. Гранулярность: только 4 KiB во всём M1.4b

Первая реализация использует исключительно 4-KiB leaf PTE для kernel mappings и HHDM. PS остаётся 0 во всех промежуточных PDPT/PD entries; bit 7 PTE также не используется как PAT.

Почему не включаем 2 MiB/1 GiB сразу:
- одинаковая гранулярность упрощает аудит границ секций и физических диапазонов;
- не требуется CPUID PDPE1GB, CR4.PSE или алгоритм split/merge huge pages;
- HHDM aliases kernel .text/.rodata можно сделать read-only+NX без особых случаев;
- стоимость таблиц приемлема для текущего раннего этапа. Для порядка 52 тысяч mapped 4-KiB frames ожидается около сотни leaf PT frames плюс промежуточные таблицы; фактическое число зависит от фрагментации и виртуальных диапазонов и не становится CI-константой.

Huge pages можно добавить позднее отдельным оптимизационным решением после измерений и тестов split/permission transitions.

### 2.2. CPU features и порядок активации

До построения/активации проверяются:
- максимальный extended CPUID leaf;
- `CPUID.80000001H:EDX[20]` — NX support;
- `CPUID.80000008H:EAX[7:0]` — MAXPHYADDR; отсутствие leaf `0x80000008` на выбранном CPU baseline означает fail-closed;
- Limine Paging Mode = 4-level и `CR4.LA57=0`;
- `CR4.PAE=1`, `CR4.PCIDE=0`.

Отсутствие NX, несовместимая paging mode, неизвестная физическая ширина или неподдерживаемое состояние control registers означают fail-closed. Нельзя молча отключить NX или перейти на более слабую политику.

Limine Base Revision 6 в закреплённом протоколе уже гарантирует `CR0.WP=1` и `IA32_EFER.NXE=1`, если CPU поддерживает NX; Base Revision 5+ также очищает остальные неоговорённые биты CR0/CR4/EFER. Следовательно, ожидаемы `CR4.PGE=0`, `PCIDE=0` и `LA57=0`. M1.4b всё равно читает фактические регистры и проверяет эти предпосылки, чтобы обнаружить несовместимый handoff.

Непосредственно перед CR3 handoff:
1. Убедиться, что `CR4.PGE=0`; если неожиданно установлен — очистить его read-modify-write, сохранив остальные биты. PGE отключается как осознанное упрощение bootstrap: в M1.4b global mappings не используются и выгоды от PGE нет. Это не означает, что `INVLPG` не способен инвалидировать global translation для указанной страницы. Обычный CR3 reload при `PGE=1` может сохранять global entries, поэтому на первом handoff проще иметь `PGE=0`.
2. Убедиться, что `IA32_EFER.NXE=1`. Только после успешной CPUID-проверки установить его при необходимости через RDMSR/WRMSR с сохранением остальных EFER bits.
3. Убедиться, что `CR0.WP=1`. Установить при необходимости read-modify-write, сохранив остальные CR0 bits.
4. Повторно проверить register state и физическую выровненность/ширину адреса PML4.
5. Текущий stack range уже отображён по тому же HHDM virtual address; RSP не меняется.

NXE никогда не устанавливается до успешной CPUID-проверки. Для Limine Base Revision 6 WP/NXE — проверяемые гарантии protocol handoff, а не предположения приложения.

`CR4.PSE` не требуется, поскольку huge pages в этом этапе запрещены. `CR4.PAE` сохраняется включённым. PCID не используется.

### 2.3. Физическая база ядра: обязательный Limine request

M1.4b.1 добавляет к существующим Paging Mode, HHDM, Memory Map и Framebuffer requests in-tree ABI определения и retained requests для:
- `ExecutableAddressRequest`;
- `ExecutableAddressResponse { revision, physical_base, virtual_base }`;
- request ID `{ COMMON_MAGIC, 0x71ba76863cc55f63, 0xb2644a48c516a487 }`;
- layout/offset/size tests и проверку revision/response pointer.

Проверено непосредственно по pinned protocol commit `877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157`: точное имя feature — **Executable Address**, не Kernel Address. В этом же pinned `include/limine.h` присутствует Stack Size request; M1.4b использует его для фиксации размера текущего bootloader stack.

Для каждого linker VMA вычисляется физический адрес checked arithmetic:

`phys = physical_base + (virt - virtual_base)`

Проверить, что `virtual_base` согласуется с linker image base, все вычисления не переполняются, а физические страницы kernel image принадлежат ожидаемому Limine `EXECUTABLE_AND_MODULES` диапазону. Не выводить физическую базу из предположения, что VMA равно физическому адресу.

Официальные источники, закреплённые проектом: [pinned Limine protocol](https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md) и [pinned include/limine.h](https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/include/limine.h). Реализация обязана сверить ABI с этой версией проекта, а не копировать случайный сторонний binding.

### 2.4. Текущий Limine stack сохраняется в новом root

Нельзя терять текущий stack при CR3 handoff. В M1.4b он отображается в новом root по тому же virtual address; стек не переносится и не освобождается.

Обязательные изменения:
- добавить in-tree `StackSizeRequest/Response` ABI по pinned Limine header (ID `{ COMMON_MAGIC, 0x224ef0460a8e8926, 0xe1cb0fc25f46ea3d }`) и запросить 128 KiB;
- добавить assembly entry stub `titmouse_entry` и сделать его фактической linker entry point: в `kernel/linker.ld` заменить `ENTRY(kmain)` на `ENTRY(titmouse_entry)`. Иначе Limine войдёт непосредственно в Rust `kmain`, минуя захват исходного RSP;
- первая инструкция `titmouse_entry` должна сохранить исходный RSP до любого `push`, изменения RSP или Rust prologue: `mov rdi, rsp`. Это значение передаётся как первый аргумент SysV AMD64 ABI в `kmain(initial_rsp)` и не должно изменяться последующими операциями;
- контракт Rust entry фиксируется явно: `#[unsafe(no_mangle)] pub extern "C" fn kmain(initial_rsp: u64) -> !`. Текущий workspace `Cargo.toml` задаёт `edition = "2024"`, поэтому применяется форма `#[unsafe(no_mangle)]`; если Edition когда-либо меняется, атрибут сверяется с фактической Edition до изменения кода. `no_mangle` обязателен, поскольку assembly trampoline вызывает символ `kmain` по имени. `-> !` фиксирует, что kernel entry не возвращается;
- до любого изменения рабочего RSP проверить фактическое выравнивание захваченного входного значения. Ожидаемое для текущего Limine/QEMU baseline состояние — `initial_rsp % 16 == 8`, но текст протокола не используется как доказательство 16-byte alignment самого stack top. Проверка является runtime precondition; при любом другом остатке вызов Rust запрещён, выполняется отдельный fail-closed диагностический путь;
- нормативная последовательность для ожидаемого входа (GNU assembler, `.intel_syntax noprefix`):
  ```asm
  mov rdi, rsp
  cli
  mov rax, rsp
  and rax, 0xF
  cmp rax, 8
  jne .Lbad_stack
  sub rsp, 8
  call kmain
  ```
  Проверка выполняется по исходному RSP и **до** `sub rsp, 8`. Не использовать `test rsp, 0xF; jnz .Lbad_stack`: при корректном остатке 8 результат TEST ненулевой и JNZ ошибочно отвергнет валидный стек. После проверки `sub rsp, 8` обеспечивает `RSP % 16 == 0` непосредственно перед `call`; поэтому на входе в `kmain` будет `RSP % 16 == 8` по SysV AMD64 ABI;
- ветка `.Lbad_stack` не вызывает Rust, не использует `push`, `call`, стек, форматирование или память через RSP. В начале ветки повторно выполнить `cli`, затем самостоятельно настроить COM1 и вывести точный маркер `TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT\r\n`. Порядок инициализации: `cli` → `LCR = 0x03` (сначала принудительно закрыть DLAB и выбрать регистр IER) → `IER = 0x00` (отключить UART interrupt sources) → `LCR = 0x80` (разрешить divisor latch) → `DLL = 0x01` → `DLM = 0x00` (115200 baud при 1.8432 MHz) → `LCR = 0x03` (8N1, закрыть divisor latch) → `FCR = 0xC7` → `MCR = 0x0B`. Начальная запись `LCR = 0x03` обязательна: состояние DLAB при входе не гарантировано, и без неё запись `IER = 0x00` при уже установленном DLAB попадёт в DLM, а не в IER. Реализация этого же UART-init contract в `kernel/src/serial.rs::init` должна использовать тот же безопасный порядок; изменения UART settings/polling в Rust и assembly должны оставаться синхронизированными. `MCR = 0x0B` сохраняет согласованность с `kernel/src/serial.rs::init` (DTR, RTS и OUT2). OUT2 оставляется включённым намеренно: UART interrupt sources отключены через IER=0, а CPU maskable interrupts отключены через IF=0; не заменять MCR на `0x03` только ради отключения OUT2. До первого UART port-I/O обязательно выполнить `cli`, чтобы не зависеть от неизвестного состояния UART при входе;
- для каждого байта использовать bounded polling LSR bit 5 (THR empty) с именованной константой `UART_TIMEOUT_ITERATIONS = 1_000_000`. Это верхний предел числа итераций, а не временной интервал в миллисекундах. При исчерпании лимита прекратить попытку диагностики и перейти к fail-closed halt; неисправный UART не должен удерживать CPU в бесконечном polling loop. Константа и последовательность регистров должны быть сверены с `kernel/src/serial.rs`;
- терминальный путь обязан использовать явный цикл GNU assembler в Intel syntax: `.Lhalt:`, затем `cli`, `hlt`, `jmp .Lhalt`. Не использовать `jmp $`. `cli` не блокирует NMI/SMI. Если NMI возникает во время `hlt`, его обработка определяется активной на тот момент IDT (на раннем `.Lbad_stack` это IDT, оставленная Limine); если обработчик возвращает управление, выполнение продолжается с `jmp .Lhalt` и цикл повторяется. Протокол не гарантирует, что обработчик Limine обязательно вернётся;
- ранняя assembly UART initialization является зеркалом настроек `kernel/src/serial.rs::init`. Любое изменение COM1 base/baud/divisor/line/FIFO/modem settings, IER policy или transmit polling в `serial.rs` требует одновременной проверки и синхронизации assembly path в `titmouse_entry`; это обязательный пункт review для изменений UART. В репозитории нет отдельного `CONTRIBUTING.md` или `CI_WORKFLOW_GOVERNANCE.md`, поэтому этот maintenance contract фиксируется в данном нормативном плане, а не в отдельном governance-файле;
- `serial: yes` в `limine.conf` относится к serial I/O самого Limine и не считается гарантией настроенного состояния COM1 после handoff. Ранняя assembly-диагностика должна самостоятельно выставить divisor/line/FIFO/modem registers и использовать ограниченное ожидание THR-empty, чтобы неисправный UART не создавал бесконечный цикл. Никакая диагностика не должна зависеть от `serial::init()` внутри `kmain`, поскольку эта функция недоступна до успешного вызова `kmain`.
- обязательный QEMU negative-path test для `.Lbad_stack`: отдельная compile-time test build (например, feature `test-entry-bad-stack`) должна после штатной успешной проверки `initial_rsp % 16 == 8` безусловно перейти в `.Lbad_stack`. Тестовый режим не меняет саму проверку, не инвертирует условие, не пропускает alignment check и не меняет ABI stack adjustment в штатном пути. Конкретный способ передачи feature/define в assembly выбирается при реализации с учётом фактического способа включения `.S` (например, условная сборка отдельного entry assembly variant); нельзя предполагать, что Rust `#[cfg]` автоматически работает внутри текста `.S`. QEMU harness требует маркер `TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT`, подтверждает отсутствие маркеров `TITMOUSE_ENTRY`/`TITMOUSE_BOOT_OK` и подтверждает, что `kmain` не был вызван. Тестовый профиль должен завершаться по внешнему QEMU timeout/контролируемому останову, поскольку `.Lhalt` намеренно не возвращается.
- сохранить запрошенный размер стека (константа проекта 128 KiB, не значение из response) и captured initial RSP в kernel-owned boot state;
- вычислить `stack_top = initial_rsp + 8`: это прямое следствие контракта Limine x86-64 entry, который помещает invalid return address `0` на стек до передачи управления; это не эвристика. Все операции — checked arithmetic;
- запросить 128 KiB через Stack Size request. Протокол гарантирует стек размером не менее 64 KiB либо запрошенного размера, то есть при принятом запросе — не менее 128 KiB. Поле `stack_size` находится в request; `limine_stack_size_response` содержит только `revision` и **не сообщает фактически выделенный размер**. Нельзя читать или подразумевать в response поле фактического размера;
- отобразить page-aligned диапазон, покрывающий гарантированный используемый интервал `[stack_top - 128 KiB, stack_top)`; после округления границ проверить, что весь отображаемый физический диапазон остаётся внутри validated `BOOTLOADER_RECLAIMABLE` memory. Response pointer и revision валидируются, но не используются для получения размера.
- проверить, что RSP — canonical upper-half HHDM address: `Hhdm::virt_to_phys(initial_rsp)` должен успешно вернуть физический адрес, а преобразование диапазона должно быть линейным;
- проверить, что весь соответствующий physical range лежит в validated `BOOTLOADER_RECLAIMABLE` memory-map entry и не пересекается с USABLE/другими типами;
- отобразить **только эти страницы текущего stack** в HHDM как RW+NX. Остальные BOOTLOADER_RECLAIMABLE ranges не отображать;
- не менять RSP во время CR3 handoff: тот же virtual stack address остаётся доступным в новом root.

Pinned Limine Base Revision 6 protocol гарантирует, что RSP указывает на stack в `BOOTLOADER_RECLAIMABLE` memory, но не гарантирует, что сам регистр RSP содержит HHDM-адрес. Общее правило о higher-half direct-map pointers относится к указателям в response structures и не доказывает HHDM-размещение аппаратного RSP. Поэтому HHDM-расположение стека — обязательная runtime-проверка, а не предположение.

**Предварительный барьер CR3 (обязателен):** до реализации/испытания M1.4b.3 нужно экспериментально подтвердить, что исходный RSP является canonical upper-half HHDM address и весь требуемый стековый диапазон переводится через текущий HHDM в физические страницы validated `BOOTLOADER_RECLAIMABLE`. Если любая проверка не проходит, CR3 handoff запрещён; реализация останавливается с UART diagnostic и fail-closed halt. Никакого identity mapping в нижней половине и никакого ослабления mapping policy.

Если этот барьер не проходит, альтернативный способ сохранить тот же виртуальный stack address (например, проверенный walk текущих Limine page tables через текущий CR3 для доказательства VA→PA, с последующим отображением того же VA в новом root) должен быть отдельно спроектирован, документирован и повторно reviewed **до** любого CR3 handoff. Само наличие Executable Address или Memory Map response не является VA→PA translation и не заменяет такого доказательства. Этот fallback не входит в текущую реализацию и не разрешает обходить барьер молча.

Stack Size request задаёт гарантируемый минимум 128 KiB для данного проекта; response содержит только `revision`. Фактический выделенный размер из response получить нельзя. Отдельный contiguous allocator не требуется. Stack физические страницы не принадлежат FrameAllocator и не освобождаются в M1.4b.

### 2.5. TLB

При построении неактивного root TLB invalidation не нужна: CPU продолжает использовать Limine tables. Активация нового root выполняется через CR3.

Для будущих изменений уже активной таблицы:
- `INVLPG [va]` — инвалидирует translations для указанной страницы, включая global entry этой страницы;
- CR3 reload — переключение/перезагрузка root; при PGE=1 global entries могут сохраняться;
- в M1.4b PGE принудительно выключен как временное упрощение: global mappings не нужны на bootstrap-этапе; PCID не используется, global bit не выставляется. Не трактовать это как ограничение возможностей `INVLPG`.

Не добавлять неиспользуемый динамический map/unmap API только ради обёртки. Если `tlb::invalidate_page` появится в этом этапе, он должен иметь точный контракт и host/disassembly test; фактические mutation/shootdown APIs остаются будущей задачей.

Сверка с Intel SDM Vol. 3A, §4.10.4.1: [Intel SDM](https://cdrdv2-public.intel.com/843856/253668-sdm-vol-3a-dec-24.pdf).

## 3. PageTableBuilder

### 3.1. Модель и API

Рекомендуемый модуль: `kernel/src/paging.rs`.

Минимальные типы:
- `PageSize::Size4KiB` (единственный поддерживаемый размер);
- `PagePermissions` — явные read/write/execute/supervisor permissions; RWX запрещён;
- `PageTableRoot` — владеет физическим PML4 frame;
- `PageTableBuilder<'a>` — получает mutable FrameAllocator, HHDM, MAXPHYADDR и ограниченный transaction state;
- `MappingPlan` — проверенные ranges/permissions, до записи entries;
- typed ошибки: invalid/non-canonical VA, unaligned range, physical-width overflow, overlap/conflicting alias, allocator exhaustion, corrupt entry, invalid hierarchy.

Никакие внешние `x86_64` paging abstractions не добавляются автоматически: in-tree implementation остаётся минимальной и проверяемой. Зависимость можно рассмотреть только отдельным upstream/license/unsafe audit.

### 3.2. Формат entries

- P=1 для всех используемых entries.
- U/S=0 на всех уровнях — вся M1.4b адресная область supervisor-only.
- Intermediate entries: P=1, RW=1, U/S=0, PS=0; NX на parent не выставлять без необходимости, поскольку NX на ancestor запрещает исполнение всех дочерних страниц.
- Leaf entries задают фактические RW/NX permissions.
- Для обычной RAM PWT/PCD/PAT остаются в WB/default configuration; MMIO не отображается в этом этапе.
- Физический address field маскируется по MAXPHYADDR; reserved bits должны быть нулевыми.
- Checked arithmetic применяется к индексам, диапазонам, концам страниц и HHDM offset.
- Запрещены non-canonical addresses, unaligned physical frames, PS/huge entries и конфликтующие повторные mappings.

Software walker после построения проверяет effective permissions с учётом всех ancestor entries, а не только leaf PTE.

### 3.3. Linker section boundaries

Текущий `kernel/linker.ld` задаёт отдельные PT_LOAD для `.limine_requests`, `.text`, `.rodata`, `.data`, а `.bss` находится в writable segment. В M1.4b добавить экспортируемые linker symbols для начала/конца каждой секции и полного image range.

Так как Limine должен войти сначала в assembly trampoline, linker script обязан явно содержать `ENTRY(titmouse_entry)`; `ENTRY(kmain)` недопустим после добавления trampoline. Символ `titmouse_entry` должен быть экспортирован и находиться в executable kernel text.

Все границы, используемые для page mappings, должны быть приведены к page-aligned half-open ranges. Начало и конец секций с различными permissions должны быть разнесены по границе 4 KiB: ни одна физическая/виртуальная страница не может одновременно содержать байты двух секций с разными правами. Как минимум `.text`, `.rodata` и writable `.data/.bss` должны иметь независимые page-aligned границы; linker symbols должны описывать именно фактические границы, а mapping builder — применять checked align-up/align-down без расширения прав соседней секции. Проверить это по фактическому ELF program-header/section layout в xtask; не полагаться только на исходный linker script.

### 3.4. Нормативная mapping policy

| Диапазон/физический класс | Kernel VMA | HHDM alias |
|---|---|---|
| `.limine_requests` после обработки responses | R+NX | R+NX |
| Kernel `.text` | R+X | R+NX |
| Kernel `.rodata` | R+NX | R+NX |
| Kernel `.data` / `.bss`, GDT/TSS/IDT/IST | RW+NX | RW+NX |
| Validated USABLE RAM, включая allocator metadata и page-table frames | отдельный mapping не требуется | RW+NX |
| Kernel physical image pages, не являющиеся USABLE | согласно секции выше | alias согласно секции выше |
| Текущий BOOTLOADER_RECLAIMABLE stack | отдельный kernel VMA не создаётся | RW+NX в исходном HHDM VA; отображаются только страницы, проверенные по captured RSP и запрошенному размеру Stack Size. |
| Остальной BOOTLOADER_RECLAIMABLE, ACPI, reserved, holes, bad memory, MMIO/framebuffer | unmapped, если не доказана необходимость | unmapped |
| Lower physical memory below 1 MiB | unmapped | unmapped |

HHDM строится только для validated USABLE ranges после исключения нижнего 1 MiB, плюс для явно классифицированных kernel image pages. Kernel image physical range не должен пересекаться с USABLE; пересечение — fail-closed. Ни один writable HHDM alias не может указывать на physical page, отображённую как executable kernel text.

Boot responses и Memory Map pointers должны быть полностью обработаны до CR3 handoff. После перехода код не должен разыменовывать Limine response pointers или обращаться к bootloader stack. Все нужные значения копируются в kernel-owned state в `.bss`.

### 3.5. Нижняя половина

Нижняя canonical half `0x0000000000000000–0x00007fffffffffff` остаётся полностью non-present. Никаких identity mappings и user mappings в M1.4b.

Builder принимает только canonical upper-half addresses (48-bit mode) для kernel/HHDM. Software audit проверяет отсутствие present PML4 entries в индексах 0–255. Это делает null dereference non-present page fault, но само по себе ещё не создаёт user-mode isolation — Ring 3 отсутствует.

## 4. Источник и lifecycle page-table frames

Все физические страницы PML4/PDPT/PD/PT выделяются исключительно через M1.4a `FrameAllocator::alloc_zeroed_frame()`. Текущий Limine stack — отдельный bootloader-owned диапазон BOOTLOADER_RECLAIMABLE: он отображается, но не выделяется и не освобождается через FrameAllocator.

Порядок:
1. Пока активны Limine tables, получить allocator frame.
2. Zero-on-allocation уже гарантирован контрактом FrameAllocator; дополнительно проверить HHDM range/physical width.
3. Получить mutable table pointer через checked HHDM conversion.
4. Инициализировать entries и только затем опубликовать parent pointer.
5. Page-table frames остаются allocated после handoff; не возвращать их allocator. Limine stack остаётся зарезервированным bootloader-owned диапазоном.

Никаких статических массивов, объявленных как сами PML4/PDPT/PD/PT; статические данные допустимы только для ограниченного build metadata/diagnostics.

Для ошибки до CR3:
- ни один частично построенный root не активируется;
- builder выполняет rollback всех собственных table frames (обходом созданного дерева с различением уровней или эквивалентным проверяемым transaction ledger);
- освобождённые frames возвращаются через FrameAllocator;
- если rollback не может доказать целостность — UART diagnostic и fail-closed halt.

После активации неожиданный fault — fatal: диагностировать через уже отображённый serial/IST path и halt. Не вызывать Rust panic из критического paging-failure path. Автоматический rollback на Limine CR3 после аппаратного fault не входит в контракт M1.4b.

## 5. CR3 handoff trampoline

Рекомендуемый отдельный assembly entry в `kernel/src/paging_entry.S`, вызываемый как no-return function.

До вызова:
- IF=0, DF=0;
- новый root построен и software-audited;
- kernel code, rodata, data/bss, GDT/TSS/IDT/IST и UART diagnostic code доступны в новом root;
- текущий Limine stack полностью mapped в новом root по тому же HHDM VA как RW+NX;
- root physical address выровнен на 4 KiB и находится в MAXPHYADDR;
- NXE/WP/PGE/LA57/PCIDE/PAE состояния проверены.

Trampoline:
1. принимает root physical address в регистре;
2. записывает новый physical root в CR3 без изменения RSP;
3. возвращается/передаёт управление в kernel `.text`, используя текущий stack, который уже mapped в новом root.

Continuation читает CR3 обратно, проверяет root address, выполняет простые чтения/записи в заведомо mapped kernel state и печатает `TITMOUSE_CR3_SWITCH_OK`. Далее — software audit результата и fault profiles.

## 6. Fault tests и CI

QEMU CPU должен явно предоставлять NX: использовать `-cpu qemu64,+nx` (или другой явно закреплённый CPU model с NX) и проверять feature внутри kernel. Текущий xtask использует `qemu64` без явного `+nx`; это следует изменить в рамках M1.4b, чтобы NX tests не зависели от неявного набора CPU flags.

Каждый профиль собирается отдельно, как текущие BP/PF/DF profiles. Существующие M1.3 default/#BP/#PF/#DF сценарии также должны быть повторно прогнаны после нового CR3, чтобы подтвердить работоспособность exception entry, IST и handler mappings под новым root.

| Профиль | Доступ | Ожидаемый #PF | Проверка |
|---|---|---:|---|
| VM baseline | успешный CR3 handoff | нет | CR3 readback, lower-half empty, mapping audit, BOOT_OK |
| RO data | запись в HHDM alias страницы `.rodata` | `0x3` | точный CR2, полный error code |
| RO text alias | запись в HHDM alias страницы `.text` | `0x3` | доказывает отсутствие writable text alias |
| NX fetch | instruction fetch из HHDM alias present NX data/rodata page | `0x11` | точный CR2, полный error code |
| Null | чтение по VA `0` | `0x0` | lower-half mapping отсутствует |

Fault handler сравнивает полный ожидаемый error code и точный CR2, не маскирует RSVD или дополнительные биты. Ожидаемый fault profile печатает свой PASS marker и завершает QEMU штатным тестовым halt. Неожиданный fault печатает mismatch/fatal marker и не считается PASS.

**Reserved-bit diagnostic correction:** `0x9` = P=1 + RSVD=1, без W/I bits (read access); `0xB` = P=1 + W=1 + RSVD=1 (write access); `0x19` = P=1 + RSVD=1 + I=1 (instruction fetch). Это диагностические комбинации при соответствующих условиях CPU/страничной структуры, а не обычные permission tests. M1.4b не должен намеренно генерировать reserved-bit entries в production builder; такие combinations покрываются host tests/negative validation, а аппаратный reserved-bit fault можно оставить отдельному диагностическому профилю.

M0 CI:
- page-index and canonicality tests;
- PTE bit/physical-width/reserved-bit tests;
- ancestor/leaf effective permission tests;
- W^X alias audit;
- lower-half rejection;
- map overlap/overflow tests;
- transactional rollback tests;
- sparse allocator regression: два региона с дырой 1 GiB — bit_start второго равен числу frames первого, а не физическому расстоянию в страницах.

M1 UEFI/QEMU:
- отдельный `test-entry-bad-stack` профиль: штатная alignment-проверка затем принудительный переход в `.Lbad_stack`, ожидается только `TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT`, без `TITMOUSE_ENTRY`, `TITMOUSE_BOOT_OK` и вызова `kmain`;
- baseline CR3 handoff;
- RO data;
- RO text alias;
- NX fetch;
- null read;
- проверка требуемых serial markers и отказ при timeout/triple fault/reset.

Число managed frames, число page-table frames и физические адреса — диагностические значения, не жёсткие CI assertions. CI проверяет инварианты и markers.

## 7. Разбиение реализации

1. **M1.4b.1 — ABI и primitives:** Limine Executable Address и Stack Size ABI, assembly `titmouse_entry` с захватом исходного RSP до пролога, runtime alignment assertion с точной последовательностью выше, error-only early COM1 init/diagnostic без использования стека, `ENTRY(titmouse_entry)`, linker symbols, CPU feature/control-register helpers, typed entries, host tests и обязательный QEMU `test-entry-bad-stack` negative-path test. Активный CR3 не меняется; CR3 handoff не реализуется.
2. **M1.4b.2 — inactive builder:** mapping plan, 4-KiB page-table construction, HHDM/kernel mappings, software walker/audit, rollback. Всё ещё работает на Limine CR3.
3. **M1.4b.3 — controlled handoff:** сохранённый Limine stack, assembly entry/CR3 trampoline, NXE/WP/PGE checks, CR3 activation, baseline QEMU profile.
4. **M1.4b.4 — permission fault matrix:** RO/NX/null profiles, xtask CPU flags, exact error-code and CR2 assertions, final M0+M1 exact-head verification.

Каждый срез — отдельная Draft PR/ветка с проверками на точном HEAD. Никаких merge в main до M0 и M1 PASS и ревью соответствующего среза. Техническое заключение рецензента и отдельное разрешение владельца проекта не являются автоматически GitHub review approval: перед merge должны быть выполнены фактические требования branch protection/rulesets, включая независимое APPROVE, если оно настроено. Автор PR не должен обходить запрет GitHub на self-approval; отсутствие формального review нельзя заменять текстовым согласием владельца.

## 8. Приёмка M1.4b

M1.4b принимается только если одновременно выполнено:
- новый 4-level root построен только из allocator frames;
- 4-KiB-only mapping и no huge pages подтверждены audit;
- все нужные kernel sections, GDT/TSS/IDT/IST, code, diagnostics и bootstrap stack mapped;
- HHDM alias permissions соответствуют матрице; writable alias kernel .text отсутствует;
- нижняя половина полностью non-present;
- NXE и WP включены, PGE/PCIDE/LA57 соответствуют bootstrap contract;
- CR3 handoff проходит baseline QEMU;
- RO/NX/null faults имеют точные CR2 и error codes;
- ошибки builder до activation не активируют частичное дерево и корректно fail closed;
- M0 и M1 UEFI/QEMU проходят на точном HEAD каждого PR и итоговом main;
- документация и roadmap отражают только реально принятые реализации.

## 9. Историческая трассируемость M1.3

PR #8–#10 были интегрированы в main как консолидированные коммиты, а не как исходная побитовая последовательность. Поэтому `git bisect` по main не восстановит каждое промежуточное состояние этих PR. Исходные SHA, обсуждения и точные CI evidence сохранены в GitHub PR #8, [#9](https://github.com/hayferdahmer/Titmouse-OS/pull/9) и [#10](https://github.com/hayferdahmer/Titmouse-OS/pull/10); PR #8: https://github.com/hayferdahmer/Titmouse-OS/pull/8. Историческая детализация доступна через эти PR и их commits, а не через линейную историю main.

