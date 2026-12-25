# Физическая память: учёт и выделение фреймов

Статус: M1.2 Memory Map/HHDM validation (PR #5), M1.4a bitmap allocator (PR #12) и M1.4b.1 paging primitives (PR #16) объединены в main. M1.4a exact-head M0/M1: #51615281765 / #51615281805 PASS; M1.4b.1 exact PR-head M1 UEFI/QEMU: #51837142948 PASS. Наличие typed paging primitives не означает наличие PageTableBuilder, собственного активного root, CR3 handoff, полной reservation/ownership map, SMP allocator, DMA pool или reclaim implementation.

Связанные решения: DEC-003 (микроядро), DEC-005 (Limine), DEC-006 (Bitmap Allocator).

## 1. Цель и границы

Документ описывает стартовый физический frame allocator для x86-64. Он выдаёт ядру физические фреймы, которые затем могут использоваться для page tables, адресных пространств и контролируемых отображений. Это не heap allocator: выделение небольших объектов Rust из кучи — отдельный уровень, который будет построен поверх физических страниц позднее.

Начальный выбор — bitmap: один бит на один управляемый физический фрейм. Для фрейма размером 4 KiB bitmap занимает примерно 32 KiB на 1 GiB описываемой физической памяти (без учёта выравнивания и вспомогательных метаданных).

## 2. Модель учёта

Для каждого физического фрейма allocator должен различать как минимум:
- недоступен/зарезервирован;
- свободен и пригоден для выдачи;
- занят/выдан;
- временно зарезервирован под собственные метаданные или ранние структуры.

Конкретная кодировка битов и представление диапазонов выбираются при реализации. Важно, чтобы начальная инициализация была консервативной: фрейм считается свободным только если он целиком входит в пригодный диапазон memory map и не пересекается ни с одним зарезервированным объектом.

Источники карты памяти и диапазоны, которые необходимо учитывать:
- Limine memory map и его типы;
- область ядра и загруженные модули;
- память, занятая bootloader и структуры handoff, пока они ещё используются;
- сами bitmap metadata и ранние структуры ядра;
- framebuffer/MMIO и зарезервированные firmware-диапазоны;
- другие зарезервированные области, определённые спецификациями платформы.

Нельзя трактовать HHDM как список свободной памяти. HHDM лишь даёт виртуальное отображение физических адресов, если соответствующий response получен и проверен.

### 2.1. Контракт Limine v12.12.0 / Base Revision 6

Нормативный источник — [закреплённая спецификация Limine Protocol](https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md), а не общие наблюдения о поведении прошивок.

- Записи Memory Map гарантированно отсортированы по `base` по возрастанию.
- `USABLE` и `BOOTLOADER_RECLAIMABLE` гарантированно имеют выровненные по 4096 байт `base` и `length`, а также не пересекаются ни с одной другой записью.
- Для остальных типов спецификация не гарантирует выравнивание и отсутствие пересечений между собой. Их overlap допустим и не должен автоматически считаться повреждением карты.
- `USABLE` означает RAM без данных ядра, модулей, bootloader information или иных ценных данных. Только этот тип является немедленно пригодным кандидатом для будущего allocator.
- `BOOTLOADER_RECLAIMABLE` нельзя освобождать, пока не доказано, что bootloader/firmware data больше не нужны.
- `ACPI_RECLAIMABLE` нельзя освобождать, пока не завершена работа с содержащимися там ACPI-данными. `ACPI_NVS`, `BAD_MEMORY`, `RESERVED`, `FRAMEBUFFER`, `RESERVED_MAPPED` и неизвестные будущие типы не являются обычной RAM для allocator.
- Типы `EXECUTABLE_AND_MODULES` и `FRAMEBUFFER` имеют иллюстративный характер; для адресов executable/modules и framebuffer используются соответствующие отдельные Limine features.

Следствие: M1.2 **не сортирует и не «исправляет»** некорректную карту. Нарушение гарантированной сортировки, выравнивания или непересечения для двух специальных типов — ошибка boot handoff, приводящая к отказу загрузки. Это надёжнее, чем молча угадывать намерение загрузчика.

Политика Синицы дополнительно исключает `[0, 0x100000)` из будущего пула физических фреймов. Это консервативное ограничение проекта, а не утверждение, что вся эта память обязательно содержит активные BIOS/UEFI структуры.

Входные `USABLE` записи по протоколу уже выровнены. Inward alignment остаётся защитной операцией на границе формирования page ranges, но невыровненный `USABLE` не «чинится» — это нарушение Limine contract и причина fail-closed.


## 3. Поиск свободных фреймов

Минимальная операция — выделение одного свободного фрейма. Допускается курсор next_free_frame, чтобы продолжать поиск с последней позиции и не начинать каждый поиск с нуля. Курсор — оптимизация среднего случая, а не гарантия O(1): при фрагментации или почти заполненной памяти поиск может просканировать значительную часть bitmap.

Алгоритм обязан:
- проверять границы bitmap и физического диапазона;
- корректно обрабатывать конец bitmap и циклический поиск;
- не выдавать один фрейм двум владельцам;
- возвращать явную ошибку при отсутствии свободной памяти;
- безопасно обрабатывать диапазоны, не кратные размеру страницы;
- не допускать integer overflow при вычислении адресов и индексов.

Поиск нескольких подряд идущих фреймов можно добавить отдельной операцией, но он не является обязательным для первого вертикального среза. Непрерывный диапазон нельзя обещать только потому, что суммарно свободно достаточно памяти.

## 4. Граница API

Потребители не должны зависеть от внутреннего представления bitmap. Внутренний интерфейс физического менеджера уровня FrameAllocator должен предоставлять типизированные операции выделения и освобождения физических фреймов и явно описывать ошибки и владение.

Контракт должен учитывать:
- уникальность выданного фрейма;
- запрет повторного освобождения и освобождения чужого/зарезервированного фрейма;
- явную передачу ownership;
- корректность при конкурентных вызовах;
- возможность позднее заменить реализацию или добавить специализированный allocator без переписывания page-table и address-space кода.

Crate x86_64 содержит полезные типы и абстракции для архитектуры x86-64, однако его trait FrameAllocator и связанные типы не следует считать автоматически подходящим системным ABI или полным контрактом управления памятью. При использовании нужен собственный адаптационный слой и аудит конкретной версии, unsafe-границ и no_std support.

## 5. Zeroing и изоляция данных

Главный инвариант: новый владелец не должен иметь возможности прочитать данные прежнего владельца физического фрейма.

Для первой реализации предпочтителен zero-on-allocation: до отображения фрейма в адресное пространство нового процесса/сервиса allocator или доверенный memory manager очищает всю доступную область фрейма. Нулевое содержимое должно быть гарантировано до того, как новый владелец получит возможность читать память.

Zero-on-free может снизить задержку выделения, но усложняет корректность при асинхронном освобождении, повторном использовании и сбоях. Сам по себе он не заменяет проверку zero-on-allocation, если нет доказанной гарантии, что каждый путь возврата очищает фрейм до повторной выдачи.

Очистка должна происходить через корректное kernel mapping, а не через неподтверждённое преобразование физического адреса в указатель. Нужны проверки диапазона, размера, выравнивания, времени жизни mapping и синхронизации. До появления оптимизаций — простая, проверяемая реализация с тестами.

## 6. SMP, блокировки и диагностика

Первая реализация должна иметь корректную синхронизацию вокруг изменений bitmap и курсора. Выбор spinlock, mutex-like primitive, per-core caches или зон памяти откладывается до спецификации SMP и модели прерываний. Нельзя допускать deadlock, повторную выдачу или освобождение фрейма из неподходящего контекста.

Добавить счётчики: всего пригодных фреймов, свободно, выдано, зарезервировано, неудачные выделения, число просмотренных битов. Диагностика не должна раскрывать чувствительные адреса user-space без необходимости.

## 7. DMA и непрерывные диапазоны

Нельзя предполагать, что все устройства могут адресовать любую физическую память или что им всегда нужен единый непрерывный диапазон. Требования определяются устройством и драйвером: DMA mask/address width, alignment, boundary constraints, scatter-gather support, cache coherency и IOMMU mappings.

Базовый bitmap может искать последовательности свободных фреймов, но такой поиск потенциально дорог и подвержен фрагментации. Когда появится реальный DMA use case, выбрать отдельную стратегию:
- специализированный пул заранее выделенных DMA-страниц;
- buddy allocator для диапазонов степеней двойки;
- scatter-gather allocation, если устройство и драйвер это поддерживают;
- IOMMU mapping для изоляции и отображения буферов, если платформа поддерживает IOMMU.

Buddy не объявляется обязательной заменой bitmap. Выбор сделать после прототипа, тестов и измерений. IOMMU не заменяет корректное управление буферами, ограничения устройства и cache-coherency protocol.

## 8. План реализации и критерии приёмки

### PHYS-01 — разбор memory map
Начальная валидация M1.2 прошла CI и QEMU и объединена в main через PR #5; спецификация M1.4: [M1_4_MEMORY_MANAGEMENT_FOUNDATION.md](../03-implementation/M1_4_MEMORY_MANAGEMENT_FOUNDATION.md); см. [M1_2_MEMORY_MAP_VALIDATION.md](../03-implementation/M1_2_MEMORY_MAP_VALIDATION.md). Полная PHYS-01 reservation map и allocator preparation остаются открытыми.
- [x] Проверять необходимые M1.2 responses, типы, длины, pointer ranges и переполнения.
- [ ] Нормализовать пригодные и зарезервированные диапазоны.
- [ ] Консервативно исключить ядро, модули, boot structures, MMIO, framebuffer и metadata.
- [x] Host tests: holes, допустимые/запрещённые пересечения, нулевые/невалидные диапазоны и граничные значения.

### M1.4a implementation contract (initial vertical slice)

- Use 4-KiB frames and typed `PhysAddr`/`PhysFrame` values; no public raw-`u64` allocator API.
- Build a compact bitmap only over complete 4-KiB frames in validated, sorted `USABLE` regions. Each `FrameRegion` stores `(base, frame_count, bit_start)`; prefix bit offsets map compact indices back to physical addresses without allocating bitmap space for holes or high MMIO addresses. The first 1 MiB remains excluded by project policy. Represented frames start free (bit 0); unused padding bits are set allocated (bit 1). Reserved ranges and holes are not represented in the bitmap.
- Do not reclaim `BOOTLOADER_RECLAIMABLE`, `ACPI_RECLAIMABLE`, or any other non-USABLE type in this slice.
- Limine `USABLE` already excludes the kernel image, bootloader data, modules, framebuffer/MMIO, firmware reservations and other non-usable objects under the pinned Base Revision 6 contract. M1.4a relies on the validated memory map rather than guessing extra physical ranges; a general reservation/ownership map is still future work. The allocator explicitly reserves its own bitmap metadata prefix before making any frame available.
- Metadata placement is selected only inside a validated USABLE interval, page-aligned, sized with checked arithmetic, and reserved before any frame can be returned. Bitmap size is based on the sum of managed USABLE frames, with checked accumulation and a documented implementation cap; sparse physical holes and high MMIO addresses must not inflate it.
- A free operation validates frame alignment, managed-region membership and the current bitmap bit. Double-free (bit already free), freeing the metadata prefix, and freeing an unknown frame return typed errors and leave the bitmap unchanged. This is best-effort state validation, not ownership tracking: one bit cannot distinguish a never-allocated frame from a previously allocated-and-freed frame, nor detect a stale handle after the same frame has been reallocated. A generation/ownership token is future work.
- Allocation reserves the bit before zeroing. The frame is not returned to the caller until all 4096 bytes have been zeroed through a checked HHDM mapping. If mapping validation fails, allocation must fail closed and retain the frame as unavailable; it must never return a potentially uncleared frame.
- Host tests cover state transitions, sparse regions, metadata exclusion, cursor wraparound, arithmetic boundaries, invalid/double free and zero-on-allocation behavior. QEMU tests prove allocated frames lie wholly inside USABLE memory, and write-pattern → free → reallocate returns a fully zeroed frame.
- This slice is single-core with interrupts disabled. SMP concurrency, reclaim, zones, DMA/contiguous allocation and heap remain separate work.



### M1.4a — implementation accepted in main (PR #12)

- Compact bitmap indexes only validated USABLE frames through `FrameRegion { base, frame_count, bit_start }`; no `max_phys_addr`-sized bitmap is allocated.
- The metadata range is a page-aligned prefix of one suitable USABLE region. `FrameAllocator::initialize` removes that prefix from the managed region list before setting any represented frame free. The QEMU marker field `metadata=1048576` is the metadata physical base (1 MiB), not the metadata byte length.
- The allocator zeroes all 4096 bytes through the validated Limine HHDM before returning a `PhysFrame`; failed zeroing quarantines the frame by leaving its bit allocated.
- Current contract is single-core with interrupts disabled. The one-bit bitmap provides best-effort already-free detection, not stale-handle/owner-generation protection.
- QEMU M1 run #51615281805 observed 7 regions and profile-dependent managed counts (52,831 default; 52,845 #BP; 52,829 #PF; 52,830 #DF). These are virtual-machine test observations, not fixed hardware constants.

### PHYS-02 — bitmap allocator
- [x] Реализовать bounded bit operations и compact indexing по `FrameRegion` descriptors.
- [x] Реализовать allocate/free одного 4-KiB frame с typed errors.
- [x] Добавить cursor-based поиск со wraparound.
- [x] Проверить отсутствие double allocation, повторный free уже свободного бита, metadata/unknown/misaligned free.
- [x] Покрыть sparse regions, exhaustion, metadata prefix и арифметические границы host tests.
- [ ] Добавить property-based или exhaustive model-based tests для небольших bitmap и полноценный owner/generation tracking.

### PHYS-03 — очистка и отображения
- [x] Гарантировать zero-on-allocation до возврата фрейма вызывающему коду.
- [x] Проверить checked HHDM conversion, alignment, canonicality и полный 4-KiB range.
- [x] Не выдавать frame при ошибке очистки; неочищенный frame остаётся allocated/unavailable.
- [x] QEMU: записать pattern, free, reallocate и проверить нулевое содержимое всех 4096 bytes.

### PHYS-04 — конкурентность и производительность
- [ ] Определить безопасный контекст вызова и синхронизацию.
- [ ] Протестировать конкурентные allocate/free после появления SMP runtime.
- [ ] Измерить типичное и худшее число просмотренных битов.
- [ ] Сравнить bitmap с buddy только на репрезентативной нагрузке, если она появится.

### PHYS-05 — DMA pool (отложено)
- [ ] Собрать требования первого реального драйвера.
- [ ] Определить DMA mask, alignment, boundary, scatter-gather и IOMMU constraints.
- [ ] Выбрать отдельный contiguous/DMA allocator или пул и протестировать изоляцию.

## 9. Референсы

- [OSDev Wiki: Page Frame Allocation](https://wiki.osdev.org/Page_Frame_Allocation) — обзор bitmap, stack/free-list и buddy; использовать как учебную отправную точку, проверять решения по спецификациям и тестам.
- [Writing an OS in Rust: Paging Implementation](https://os.phil-opp.com/paging-implementation/) — BootInfoFrameAllocator и осторожная работа с boot memory; учебная реализация не является готовым production allocator.
- [rust-osdev/x86_64](https://github.com/rust-osdev/x86_64) — типы PhysFrame, paging и trait abstractions; использовать только после аудита версии и адаптации API.
- [Redox kernel](https://github.com/redox-os/kernel) — исследовать реальную организацию управления памятью Redox и RMM; не копировать код без проверки текущего upstream, лицензии и архитектурных отличий.

## 10. Что остаётся открытым

Размеры страниц помимо 4 KiB; NUMA/zones; конкретный алгоритм синхронизации SMP; поддержка huge pages; DMA pool; физический allocator для устройств; kernel heap allocator; виртуальный address-space allocator; reclaim и memory pressure policy.
