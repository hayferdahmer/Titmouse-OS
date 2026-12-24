# Виртуальная память и адресные пространства

Статус: архитектурное решение и проектные требования; не готовая реализация и не окончательный paging ABI. M1.4b — будущий bootstrap собственного 4-level page-table root после M1.4a FrameAllocator и интеграции runtime exception handlers.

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
