# M1.4 — Memory Management Foundation

Статус: **M1.4a allocator объединён через PR #12; M1.4b.1 entry ABI и paging primitives объединены через PR #16.** M1.4a exact-head M0/M1: #51615281765 / #51615281805 PASS. M1.4b.1 exact PR-head M1 UEFI/QEMU: #51837142948 PASS; последний подтверждённый M0 CI на baseline main SHA `9e413684143178569a26c338f03ba0c6f630b638`: run #529 PASS. M0 на PR HEAD и итоговом merge commit документационного PR фиксируется отдельно. Собственный PageTableBuilder и CR3 handoff ещё не реализованы.

Связанные нормативные документы: [PHYSICAL_MEMORY.md](../02-architecture/PHYSICAL_MEMORY.md), [VIRTUAL_MEMORY.md](../02-architecture/VIRTUAL_MEMORY.md), [M1_2_MEMORY_MAP_VALIDATION.md](M1_2_MEMORY_MAP_VALIDATION.md), [M1_3_GDT_IDT_EXCEPTION_FOUNDATION.md](M1_3_GDT_IDT_EXCEPTION_FOUNDATION.md). Проектный план M1.4b: [M1_4B_PAGE_TABLE_BUILDER_PLAN.md](M1_4B_PAGE_TABLE_BUILDER_PLAN.md).

## 1. Цель и декомпозиция

M1.4 разделён на последовательные вертикальные срезы. M1.4a создаёт начальный источник физических фреймов, не меняя активные page tables. M1.4b.1 добавил entry ABI и типизированные paging primitives, но не строит таблицы. M1.4b.2 строит и независимо проверяет неактивное дерево; M1.4b.3 отдельно выполняет CR3 handoff; M1.4b.4 добавляет permission fault matrix.

- **M1.4a — PHYS-01/02/03 initial slice:** compact bitmap frame allocator, typed PhysFrame handles, lower-1-MiB exclusion, metadata-prefix reservation and zero-on-allocation через validated HHDM. Merged in PR #12. The one-bit state is not an owner/generation token.
- **M1.4b.1 — ABI и primitives:** Limine Executable Address и Stack Size ABI, assembly `titmouse_entry`, BootState, CPU feature/control-register helpers и typed page-table entries; объединено в main через PR #16. Не строит таблицы страниц и не меняет CR3.
- **M1.4b.2 — inactive builder:** mapping plan, построение 4-KiB page tables, HHDM/kernel mappings, software walker/audit и rollback. Работает на Limine CR3; переключение CR3 запрещено.
- **M1.4b.3 — controlled handoff:** сохранённый Limine stack, assembly entry/CR3 trampoline, NXE/WP/PGE checks, активация нового CR3 и baseline QEMU profile.
- **M1.4b.4 — permission fault matrix:** RO/NX/null profiles, xtask CPU flags, точные error-code и CR2 assertions, итоговая M0+M1 exact-head verification.

Текущий статус: M1.4b.1 — **в main**; M1.4b.2–M1.4b.4 — **не начаты**. Каноническое разбиение и подробные границы каждого среза: [M1_4B_PAGE_TABLE_BUILDER_PLAN.md](M1_4B_PAGE_TABLE_BUILDER_PLAN.md).

M1.4 не создаёт heap, user address spaces, Ring 3, scheduler, SMP, IPC, DMA pool, KPTI или bootloader/ACPI reclaim. Эти функции остаются отдельными этапами.

## 2. Предпосылки и текущие ограничения

- M1.2 проверяет Limine Base Revision 6, 4-level paging request, HHDM arithmetic и memory map structure. Это не доказывает, что произвольный HHDM pointer mapped или что каждый физический диапазон пригоден к записи.
- По Limine contract только полностью проверенные `USABLE` ranges могут быть кандидатами allocator. `BOOTLOADER_RECLAIMABLE` и `ACPI_RECLAIMABLE` остаются занятыми; никаких reclaim в M1.4a.
- Нижние 1 MiB физической памяти исключены политикой проекта.
- M1.3a–M1.3c runtime exception foundation уже в main (PR #6–#10), включая #PF/CR2 diagnostics и genuine #DF/IST1. M1.4a allocator также в main (PR #12). Поэтому prerequisites для M1.4b fault tests закрыты; сами page tables, NXE/WP и CR3 handoff пока не реализованы.
- QEMU/OVMF не является доказательством работы на физическом железе.

## 3. M1.4a — Bitmap Frame Allocator

### 3.1. Единицы и представление

- Размер фрейма: 4096 bytes; поддержка huge pages не входит.
- Все публичные операции используют typed `PhysAddr`/`PhysFrame`, checked arithmetic и явные ошибки. Сырые `u64` не становятся публичным allocator API.
- Для избежания огромной bitmap из-за sparse physical address space используется одна компактная bitmap, индексирующая только concatenated 4-KiB frames из проверенных USABLE ranges. Descriptor каждого range хранит physical base, frame count и bit offset. Holes и высокие MMIO addresses не увеличивают bitmap.
- Число ranges ограничено уже существующим лимитом M1.2 (4096 entries); превышение, арифметическое переполнение или невозможность разместить метаданные приводит к fail-closed init error.
- Bitmap хранит свободно/занято только для managed USABLE frames. Фреймы вне managed segments, включая lower 1 MiB и metadata prefix, не представлены в bitmap и не могут быть выделены/освобождены через allocator. В M1.4a нет общего runtime reservation-set API; его нельзя подразумевать.

### 3.2. Инициализация и размещение metadata

1. Повторно использовать только уже validated M1.2 Memory Map; allocator не принимает сырой Limine pointer.
2. Для каждого USABLE range вычислить inward-aligned полные 4-KiB frames через checked half-open intervals. Нарушение исходного Limine alignment contract — fatal init error, не silent repair.
3. Исключить `[0, 0x100000)`. По Limine contract kernel image/static kernel storage, boot response structures, modules, framebuffer/MMIO, firmware reservations и прочие reserved objects должны находиться вне USABLE; M1.2 validator проверяет отсутствие overlap между USABLE и другими типами. M1.4a дополнительно резервирует собственный bitmap metadata prefix. Если будущая платформа/boot object может находиться внутри USABLE, его точный physical range должен быть добавлен в reservation pass до allocator init; guessed addresses запрещены.
4. Суммировать число managed frames с overflow checks и вычислить bitmap bytes с checked ceil division.
5. Найти один полностью USABLE interval, в котором можно разместить page-aligned bitmap storage. Проверить HHDM conversion и range arithmetic до записи. Если ни один interval не вмещает metadata, allocator initialization fails; нельзя размещать bitmap в RESERVED или BOOTLOADER_RECLAIMABLE памяти.
6. Bitmap индексирует только managed USABLE frames после lower-1-MiB и metadata exclusion; поэтому все валидные bits изначально свободны. Padding bits за пределом total frame count выставляются в occupied. Non-USABLE ranges и holes вообще не представлены в bitmap; metadata prefix удалён из managed region descriptors.
7. Перед первой выдачей проверить invariants: каждый free bit соответствует целому frame в одном validated USABLE range после lower-1-MiB и metadata-prefix exclusion; свободные/занятые счётчики согласованы.

USABLE по Limine Base Revision 6 уже исключает данные ядра, bootloader, modules, framebuffer/MMIO и другие non-usable objects. M1.4a дополнительно исключает собственный bitmap metadata prefix. Полная runtime reservation/ownership map остаётся отдельной задачей; пул никогда не расширяется за пределы validated USABLE.

### 3.3. API и ownership

- `alloc_zeroed_frame()` резервирует один свободный bit до очистки и возвращает типизированный frame только после успешного zeroing.
- `free_frame(frame)` проверяет page alignment, принадлежность managed segment и текущее allocated bit; metadata и другие исключённые ranges отсутствуют в managed descriptors.
- Повторный free уже свободного бита возвращает typed error; metadata/unknown/out-of-range frame не входит в managed descriptors и также отклоняется. Однобитное состояние не отличает никогда не выделявшийся frame от уже освобождённого и не защищает от stale handle после повторной выдачи; ownership/generation tokens не входят в M1.4a.
- Exhaustion возвращает `OutOfMemory`; wraparound cursor не должен повторно выдать frame или пропустить последний bit.
- Начальный runtime режим single-core, IF=0. Синхронизация не маскируется как SMP-safe; контракт вызова и будущая точка locking документируются отдельно.

### 3.4. Zero-on-allocation

- Каждый выдаваемый frame полностью очищается: 4096 bytes через проверенный HHDM mapping до передачи вызывающему коду.
- Проверяется весь виртуальный диапазон `[hhdm_base + phys, +4096)`: checked add, canonicality, alignment и отсутствие overflow. Arithmetic validity сама по себе не доказывает page-table presence; M1.4a опирается на validated Limine HHDM contract и подтверждает фактическую доступность в QEMU.
- Если адрес нельзя безопасно преобразовать или проверить, frame остаётся allocated/unavailable и не возвращается. Безопасная утечка одного frame предпочтительнее выдачи неочищенной памяти.
- Не использовать обычный Rust slice до доказательства alignment, lifetime и mapped range. Runtime zeroing — узкий audited unsafe boundary; host tests используют обычный slice.

### 3.5. M1.4a тесты и acceptance

Host tests:
- пустой/полный allocator, исчерпание и повторное выделение;
- один frame, последний bit, неполный хвост, range boundaries, arithmetic overflow;
- несколько sparse USABLE ranges с большими физическими holes;
- исключение нижнего 1 MiB, metadata и reservation intervals;
- double allocation, double-free, freeing reserved/unknown/misaligned frame;
- cursor wraparound, consistency counters и exhaustive state transitions на маленьких bitmap.

QEMU/OVMF:
- после normal M1 boot и memory validation выделить несколько фреймов;
- проверить, что физические адреса page-aligned и каждый frame целиком лежит внутри USABLE range;
- проверить zero-on-allocation; затем записать pattern, освободить, повторно выделить и подтвердить, что все 4096 bytes снова равны нулю;
- проверить deterministic exhaustion на изолированном тестовом пуле, не исчерпывая системную память;
- вывести bounded serial summary: managed/free/allocated frames, metadata range и PASS marker; не считать marker доказательством физического железа.



### 3.6. M1.4a exact-head integration evidence (main, PR #12)

- M0 run [#51615281765](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51615281765): PASS — 50 kernel tests + 6 xtask tests, formatting, ELF layout and trap-entry disassembly checks.
- M1 run [#51615281805](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51615281805): PASS — default boot plus isolated #BP, #PF and genuine #DF profiles. Each profile emitted `TITMOUSE_FRAME_ALLOCATOR_OK`; #BP/#PF/#DF emitted their expected success markers.
- QEMU observed 7 managed regions. Frame counts varied by profile (52,831 default; 52,845 #BP; 52,829 #PF; 52,830 #DF). `metadata=1048576` is the metadata physical base at 1 MiB, not its size. These are QEMU fixture observations, not fixed hardware constants.
- The QEMU acceptance path verifies allocation from managed USABLE frames and zero-on-reuse after writing a pattern, freeing and reallocating a frame. Limine's active page tables remain in use; M1.4a does not switch CR3.

## 4. M1.4b — собственные 4-level page tables

### 4.1. CPU features и control registers

- Проверить CPUID extended maximum leaf и `0x80000001:EDX.NX` (bit 20) до любого использования NX PTE bit.
- Если NX не поддерживается, M1.4b profile завершает инициализацию явной ошибкой; не отключать W^X молча.
- Установить `IA32_EFER.NXE` (MSR `0xC0000080`, bit 11) read-modify-write, сохранив все остальные биты.
- Установить `CR0.WP` (bit 16), чтобы supervisor-mode writes obey read-only PTE permissions.
- Сохранить 4-level paging invariant; 5-level mode и LA57 не включаются.

### 4.2. Page-table construction

- Использовать M1.4a allocator для всех новых page-table frames; page-table frame обнуляется до заполнения.
- Реализовать checked PML4/PDPT/PD/PT indices, canonical virtual addresses, 4-KiB alignment, CPUID MAXPHYADDR validation и reserved-bit checks.
- На первом этапе поддерживать 4-KiB leaf pages; 2-MiB/1-GiB huge pages отложить.
- Создавать supervisor-only mappings; проверять U/S на каждом уровне hierarchy, а не только в leaf.
- Все mapping operations имеют typed permission set; W+X запрещён независимо от caller.

### 4.3. Mapping policy и alias safety

- Kernel `.text`: read + execute, not writable.
- Kernel `.rodata`: read-only + NX.
- Kernel `.data`/`.bss`, stacks, page tables и allocator metadata: read + write + NX.
- HHDM aliases должны быть permission-aware. Нельзя отображать весь HHDM как RW+NX, если он создаёт writable alias к physical kernel `.text`/`.rodata`: это обходит W^X через alias. HHDM alias к `.text` и `.rodata` — read-only + NX; writable RAM/data/page-table frames — RW+NX. Нормативная матрица диапазонов и aliases приведена в [VIRTUAL_MEMORY.md §7.1.1](../02-architecture/VIRTUAL_MEMORY.md).
- HHDM не должен автоматически включать holes, MMIO, framebuffer и reserved ranges как обычную cacheable RAM. Device mappings требуют отдельного memory-type/cache policy.
- До CR3 switch сохранить mappings для всех live dependencies: kernel sections, текущий stack, GDT/TSS/IST, IDT/exception stubs, UART/diagnostic data, Limine responses и массивы, HHDM ranges, page-table pages и любые pointers, используемые сразу после handoff.
- Новая root table полностью строится и проверяется до загрузки CR3. Код и стек switch trampoline должны быть корректны в старых и новых tables; переход не должен обращаться к unmapped адресам.

### 4.4. TLB and fault tests

- Для single-CPU bootstrap: `invlpg` для изменённой virtual page в активном address space; reload CR3 для активации нового root и требуемого локального flush. Global mappings не используются в первом срезе. SMP shootdown, PCID и INVPCID отложены.
- `#PF` handler из интегрированной M1.3 exception foundation проверяет CR2 и полный error code.
- Supervisor write to present read-only page при CR0.WP=1 ожидает `0x3`; supervisor instruction fetch from present NX page ожидает `0x11`.
- Non-present supervisor read/write/instruction fetch ожидают соответственно `0x0` / `0x2` / `0x10`. `0x15` означает user-mode instruction fetch violation и не ожидается до Ring 3. Полная таблица — [VIRTUAL_MEMORY.md §7.1.2](../02-architecture/VIRTUAL_MEMORY.md).
- Тесты должны подтверждать faulting VA, present/write/user/instruction bits, отсутствие triple fault и controlled fatal/recovery path.
- Failure halfway through map must rollback newly allocated intermediate tables and release only frames still owned by the failed transaction.

### 4.5. M1.4b acceptance

- Собственная PML4 активна после CR3 switch; normal kernel execution, UART, GDT/TSS/IDT и exception handlers продолжают работать.
- Page-table walker подтверждает mapping, permissions и absence of RWX/unsafe aliases.
- RO write и NX fetch вызывают ожидаемые controlled #PF; CR2 и error-code совпадают.
- Map/unmap/protect tests проверяют TLB invalidation и rollback; никакого SMP claim.

## 5. Жёсткие исключения из M1.4

Не включать: reclaim bootloader/ACPI memory, heap/GlobalAlloc, user mappings/Ring 3, process address spaces, scheduler, SMP locks/TLB shootdown, PCID/INVPCID, huge pages, KPTI, SMEP/SMAP/UMIP, DMA/IOMMU, framebuffer rendering.

## 6. Порядок выполнения

1. [x] Интегрировать runtime exception foundation PR #8–#10 и проверить #BP/#PF/#DF в M1 UEFI/QEMU.
2. [x] Реализовать и объединить M1.4a через PR #12; M0/M1 exact-head acceptance пройдены.
3. [x] Объединить M1.4b.1 — ABI и primitives — через PR #16; собственные page tables и CR3 handoff не входят в этот срез.
4. Следующий этап — M1.4b.2 — inactive builder — отдельным PR; M1.4b.3 и M1.4b.4 выполняются отдельными последующими PR.
5. Не сливать PR и не менять release/tag без отдельного подтверждения владельца.

## 7. Источники

- Limine Protocol pinned Base Revision 6: https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md
- Intel Software Developer's Manual: https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html
- AMD64 Architecture Programmer's Manual: https://docs.amd.com/
- Rust x86_64-unknown-none target: https://doc.rust-lang.org/rustc/platform-support/x86_64-unknown-none.html
- Existing project contracts: `docs/02-architecture/PHYSICAL_MEMORY.md` and `docs/02-architecture/VIRTUAL_MEMORY.md`.
