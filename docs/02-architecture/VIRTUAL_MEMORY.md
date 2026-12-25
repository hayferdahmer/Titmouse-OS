# Виртуальная память и адресные пространства

Статус: архитектурная спецификация; полноценная VM ещё не реализована. M1.3 runtime exception foundation (PR #8–#10), M1.4a FrameAllocator (PR #12) и M1.4b.1 entry ABI/paging primitives (PR #16) объединены в main. M1.4b.1 не строит page tables и не меняет CR3; собственный 4-level root и handoff остаются будущими срезами.

Связанные решения: DEC-003 (микроядро), DEC-005 (Limine, x86-64), DEC-006 (bitmap physical frame allocator), DEC-007 (отдельное адресное пространство каждого процесса).

## 1. Цель и модель

Синица использует отдельное виртуальное адресное пространство для каждого процесса. На x86-64 аппаратная MMU переводит виртуальные адреса через таблицы страниц, корень которых выбирается при переключении адресного пространства (CR3). Процессы не разделяют пользовательские отображения по умолчанию.

Ядро управляет созданием/удалением address spaces, таблицами страниц и полномочиями на физические фреймы. Пользовательские процессы и службы не получают произвольный доступ к физической памяти, HHDM или таблицам страниц ядра.

## 2. Разделение адресного пространства

Предварительная схема для первой x86-64 конфигурации:
- Нижняя пользовательская область — отображения конкретного процесса с U/S=User.
- Верхняя kernel область — higher-half виртуальные отображения ядра с U/S=Supervisor в начальной схеме.
- Точные границы canonical address ranges, 4- или 5-level paging, поддерживаемые page sizes и layout должны быть зафиксированы после выбора CPU baseline и проверки Limine handoff.
- Kernel mappings не должны становиться доступными из Ring 3 только потому, что присутствуют в таблицах страниц: аппаратный бит Supervisor обязателен, а все user-accessible parent entries также проверяются.
- HHDM — внутренний инструмент ядра для доступа к выбранным физическим диапазонам; он не наследуется пользовательскими процессами и не выдаётся службам.

Начальное совместное higher-half отображение ядра упрощает переходы syscall/interrupt и не требует переключения CR3 на каждом системном вызове. Это компромисс начального дизайна, а не гарантия полной защиты от speculative-execution атак.

## 3. Явная shared memory через IPC

Общая память — контролируемое исключение из изоляции, не постоянная глобальная зона.

1. Процесс запрашивает буфер/обмен через IPC у службы, имеющей право его создать или предоставить.
2. Kernel проверяет capability, владельца, размер, выравнивание, допустимый диапазон и запрошенные права.
3. Участникам выдаются отдельные mapping capabilities/handles на конкретный объект и ограниченный диапазон.
4. Каждая сторона отображает только разрешённые страницы в собственном address space с минимальными правами.
5. Владение, синхронизация, передача, отзыв и уничтожение буфера имеют определённый протокол; нельзя освобождать физические фреймы, пока существуют активные mappings/references.
6. IPC должен поддерживать copy для коротких сообщений, а lend/share/remap — только там, где это оправдано производительностью и безопасно определено контрактом.

Примеры: графический буфер приложения, передаваемый композитору; сетевой буфер между приложением, network broker и сетевой службой. Приложение не получает прямой доступ к физической видеопамяти или DMA-буферам устройства.

## 4. Права страниц и W^X

Минимальные правила:
- User/Supervisor — строго по уровню доверия; пользовательские процессы не могут отображать supervisor-only страницы.
- Writable и executable не совмещаются в одном отображении (W^X).
- Стек, heap и обычные данные — non-executable; исполняемый код — не writable во время исполнения.
- NX применяется, если поддерживается и включён в выбранной конфигурации CPU; отсутствие требуемой аппаратной функции должно приводить к явной диагностике/ограничению режима, а не к молчаливому ослаблению политики.
- Изменение прав (например, JIT) требует отдельного контролируемого перехода, синхронизации, TLB maintenance и аудита; одновременное RWX запрещено.
- Проверяются права на всех уровнях page-table hierarchy, а не только в leaf PTE.

W^X уменьшает доступные пути для некоторых классов эксплуатации памяти, но не предотвращает все buffer overflows, memory corruption или code-reuse атаки.

## 5. KPTI и спекулятивное выполнение

Сохраняется архитектурная возможность KPTI-подобной схемы:
- User CR3 содержит пользовательские mappings и минимальные kernel entry/trampoline mappings, необходимые для перехода в ядро.
- Kernel CR3 содержит полное kernel mapping.
- Переходы между user/kernel page tables должны быть корректны для syscall, interrupt, exception, NMI и возврата в user mode.
- Нужны проверки CPU features, mitigation status, PCID/INVPCID availability и корректное управление TLB.

KPTI не включается автоматически в минимальную первую версию: его необходимость зависит от уязвимостей конкретных CPU, доступных аппаратных/микрокодных mitigations, стоимости переключений и threat model. KPTI снижает риск некоторых атак класса Meltdown, но не гарантирует устранение всех speculative-execution и side-channel угроз.

## 6. Связь с физической памятью

Page-table manager получает физические фреймы через абстрактный FrameAllocator из [PHYSICAL_MEMORY.md](PHYSICAL_MEMORY.md). Он обязан:
- резервировать и корректно освобождать страницы таблиц;
- очищать страницы до передачи новому владельцу (zero-on-allocation);
- не отображать reserved/MMIO/firmware диапазоны как обычную RAM;
- учитывать большие страницы только после явного решения и тестов;
- предотвращать double mapping с конфликтующими правами, use-after-free и освобождение активных mappings;
- синхронизировать page table mutations и TLB invalidation на всех CPU, где address space мог использоваться.

## 7. Ошибки, гонки и границы доверия

Обязательные сценарии проектирования и тестирования:
- invalid/non-canonical virtual address и page fault;
- user access к supervisor page, write в read-only page, execution из NX page;
- попытки создать RWX mapping или повысить права без capability;
- integer overflow, zero-length и чрезмерный размер диапазона;
- map/unmap race, concurrent address-space destruction, stale TLB entry;
- revoke/close capability во время активного IPC;
- процесс завершился с активными shared mappings;
- повторное использование физического фрейма без очистки;
- fault injection при частично созданных page tables — корректный rollback без утечки фреймов.

Изоляция MMU не защищает от side channels, компрометации ядра, ошибочной выдачи capabilities, DMA без IOMMU/policy, firmware/SMM и аппаратных дефектов. Нужны отдельные threat model и меры защиты.

## 7.1. M1.4b bootstrap boundary

M1.4b не создаёт полноценные per-process address spaces. Первая задача — построить собственные 4-level tables и контролируемо переключить CR3, сохранив непрерывную работу текущего Ring 0 kernel.

M1.4b разбит на четыре самостоятельных среза по каноническому плану [M1_4B_PAGE_TABLE_BUILDER_PLAN.md](../03-implementation/M1_4B_PAGE_TABLE_BUILDER_PLAN.md):
- **M1.4b.1 — ABI и primitives:** объединено в main через PR #16; таблицы не строит и CR3 не меняет.
- **M1.4b.2 — inactive builder:** строит и независимо проверяет неактивное дерево; работает на Limine CR3.
- **M1.4b.3 — controlled handoff:** отдельно активирует новый CR3 с сохранением текущего стека.
- **M1.4b.4 — permission fault matrix:** проверяет RO/NX/non-present fault paths и точные диагностические значения.

На момент этой спецификации в main находится только M1.4b.1; M1.4b.2–M1.4b.4 не начаты.

До переключения CR3 реализация обязана инвентаризировать все активные виртуальные диапазоны, необходимые сразу после handoff: kernel text/rodata/data/bss, текущий stack, GDT, TSS/IST, IDT и exception entry code, UART/diagnostic state, Limine boot responses/arrays, HHDM metadata и все physical pages, к которым обращается текущий код. Нельзя считать, что отображение только kernel image и HHDM автоматически сохраняет все используемые адреса.

- Paging mode остаётся 4-level; 5-level mode отвергается.
- CPUID NX support проверяется до установки IA32_EFER.NXE. Отсутствие NX означает явный отказ M1.4b profile, а не silent fallback к executable data.
- IA32_EFER изменяется read-modify-write с сохранением остальных bits; CR0.WP включается, чтобы supervisor writes действительно подчинялись read-only mappings.
- Каждая PTE строится из typed physical/virtual addresses, checked indices и явного permission set. Reserved bits, alignment, canonicality, overflow и physical-address width проверяются.
- W^X и Supervisor-only права проверяются на всех уровнях hierarchy. Kernel .text — R+X; .rodata — R+NX; .data/.bss — R+W+NX.
- HHDM не может иметь один общий RW+NX permission для всех физических страниц: writable HHDM alias к physical page, отображённой как executable kernel .text, нарушил бы W^X через alias. HHDM aliases для kernel .text должны быть read-only+NX; aliases для .rodata — read-only+NX; data/page-table/allocator frames — RW+NX. MMIO/framebuffer не отображаются как обычная cacheable RAM.
- HHDM coverage задаётся явной политикой физических диапазонов; holes и reserved/MMIO ranges не становятся автоматически обычной RAM.
- Новый CR3 не загружается, пока все необходимые mappings и page-table pages полностью построены и проверены. Переключение выполняется из кода и стека, гарантированно mapped и с корректными правами в обеих таблицах.
- Для single-CPU bootstrap использовать локальную TLB invalidation с documented scope; invlpg применяется к конкретной изменённой virtual page, reload CR3 — когда требуется активировать новый root/flush. SMP shootdown, PCID и INVPCID не входят в M1.4b.
- Fault tests: supervisor write в present read-only page при CR0.WP=1 даёт #PF error code 0x3; supervisor instruction fetch из present NX page даёт 0x11. 0x15 соответствует user-mode instruction fetch violation и не ожидается до Ring 3.
- Ошибка частичного map должна откатить созданные промежуточные таблицы и вернуть принадлежащие allocator фреймы без утечки.


### 7.1.1. HHDM alias permission matrix (normative for M1.4b)

The permission decision is based on the physical page's role, not only on the virtual address used to reach it. Every alias of a physical page must be included in the audit.

| Physical page class | Kernel image mapping | HHDM alias | Notes |
|---|---|---|---|
| Kernel `.text` | R+X | R+NX | No writable alias may exist. |
| Kernel `.rodata` | R+NX | R+NX | Read-only through every alias. |
| Kernel `.data` / `.bss` and kernel stacks | RW+NX | RW+NX | Never executable. |
| Allocator-managed free frames and page-table frames | Not mapped executable | RW+NX | Page-table frames remain supervisor-only; writes occur only through controlled kernel paths. |
| Live boot response objects | R+NX by default | R+NX by default | Any required mutation must be explicit and narrowly scoped. |
| MMIO / framebuffer | Dedicated device mapping | Not a generic cacheable-RAM alias | Select PAT/MTRR-compatible memory type; never feed these ranges to FrameAllocator. |
| Holes and reserved physical ranges | Unmapped unless explicitly required | Unmapped unless explicitly required | Do not map as ordinary WB RAM merely because an HHDM offset exists. |

Before CR3 activation, the page-table builder must classify every physical page that belongs to the kernel image and ensure its HHDM alias receives the matching restrictive permissions. In particular, mapping all HHDM pages RW+NX is forbidden: a writable HHDM alias to kernel `.text` would bypass the intended read-only executable mapping. Kernel `.text` and `.rodata` HHDM aliases are both R+NX.

Set `CR0.WP=1` before relying on supervisor read-only mappings. With WP enabled, supervisor-mode writes are subject to the PTE R/W permission; therefore a write through the HHDM alias to a read-only kernel text page must fault just like a write through its kernel-image virtual address. NX must be enabled only after CPUID feature detection and setting `IA32_EFER.NXE`.

If a physical page is later promoted to executable code, all writable aliases (including HHDM) must first be removed or changed to RO+NX, with the required local TLB invalidation, before the executable mapping is installed. The initial M1.4b design does not permit writable+executable aliases at any point in the completed mapping transaction.

### 7.1.2. Expected supervisor #PF error codes

All initial M1.4b permission tests execute at CPL0. In the table, P is the present/protection bit (bit 0), W is write access (bit 1), U is user access (bit 2), and I is instruction fetch (bit 4). The expected error code is determined by the access type and whether the page was present:

| Test access | P | W | U | I | Expected code |
|---|---:|---:|---:|---:|---:|
| Write to a present read-only page with `CR0.WP=1` | 1 | 1 | 0 | 0 | `0x3` |
| Instruction fetch from a present NX page | 1 | 0 | 0 | 1 | `0x11` |
| Read from a non-present page | 0 | 0 | 0 | 0 | `0x0` |
| Write to a non-present page | 0 | 1 | 0 | 0 | `0x2` |
| Instruction fetch from a non-present page | 0 | 0 | 0 | 1 | `0x10` |

The tests must check CR2 against the exact faulting virtual address and compare the complete expected error code, not merely assert that some #PF occurred. `0x15` includes the U/S bit and represents a user-mode instruction-fetch protection violation; it is not an expected code before Ring 3 exists.

### Reserved-bit diagnostic values

For page-table reserved-bit violations (diagnostic/negative tests, not normal mapping permissions), the error-code bit definitions give:
- `0x9` = P=1, RSVD=1, W=0, I=0: reserved-bit violation on a read access;
- `0xB` = P=1, W=1, RSVD=1, I=0: reserved-bit violation on a write access;
- `0x19` = P=1, RSVD=1, I=1, W=0: reserved-bit violation on an instruction fetch.

The prior interpretation of `0x9` as a write fault is incorrect; the W bit is clear. M1.4b must never create such reserved-bit entries in its production builder. These values document fault decoding and may be used only in a dedicated negative/diagnostic test with CPU conditions explicitly controlled.

## 8. План реализации и критерии приёмки

- VM-01 — определить x86-64 paging mode, canonical layout и CPU feature baseline; проверить совместимость с Limine.
- VM-02 — создать/удалить address space и управлять корнем таблиц страниц; тесты изоляции двух процессов.
- VM-03 — реализовать map/unmap/protect с проверкой прав, диапазонов и владения; W^X и User/Supervisor tests.
- VM-04 — реализовать page fault handling и диагностируемое завершение/изоляцию неисправного процесса.
- VM-05 — реализовать IPC-mediated shared memory (copy/lend/share), lifecycle, capability revoke и race tests.
- VM-06 — SMP TLB shootdown, concurrency tests и fault injection.
- VM-07 — оценить KPTI по CPU baseline/threat model и benchmark; отдельное решение до включения.

Критерии приёмки: процесс A не читает и не изменяет приватные страницы процесса B; user mode не читает/изменяет supervisor mappings; RWX mapping отклоняется; shared memory доступна только назначенным участникам и в заданных пределах; освобождённые страницы не остаются доступными через stale mappings/TLB; ошибки и гонки не приводят к утечке фреймов или прав.

## 9. Исследовательские источники

- [Philipp Oppermann — Paging Introduction](https://os.phil-opp.com/paging-introduction/) — учебное объяснение многоуровневого paging x86-64, PTE flags и адресных трансляций; сверять детали с Intel/AMD manuals.
- [Redox OS](https://github.com/redox-os/redox) — исследовать текущий memory manager/RMM и изоляцию процессов; конкретные API и реализации не считать стабильными без аудита актуального upstream.
- [OSDev Wiki — Paging](https://wiki.osdev.org/Paging) — справочный обзор page tables, page faults и TLB; не заменяет документацию производителя CPU.
- [seL4 documentation](https://docs.sel4.systems/projects/sel4/api-doc.html) — изучить capability-oriented управление mappings и объектами памяти; API seL4 не переносить буквально.

Источники являются учебными референсами. Перед переносом кода или зависимостей проверить upstream, commit/tag, лицензию, зависимости, unsafe и соответствие Rust/no_std.
