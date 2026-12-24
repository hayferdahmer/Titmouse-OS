# M1.2 — Memory Map and HHDM Validation

Статус: **initial validation slice merged in main via PR #5; exact-head M0 and M1/QEMU CI passed.** This document defines the M1.2 slice; it does not authorize reclaim of reserved memory or replace the PHYS-01 reservation/ownership pass.

## 1. Цель

До любого allocator или записи в произвольную физическую память ядро должно проверить:
- Limine Paging Mode и HHDM responses;
- HHDM offset и преобразования физических/виртуальных адресов;
- полные диапазоны Limine response structures и pointer array;
- каждую запись Memory Map и гарантии закреплённого протокола;
- консервативный объём USABLE memory, который может стать кандидатом для будущего allocator.

M1.2 только проверяет и считает диапазоны. Он не выделяет физические фреймы, не освобождает bootloader/ACPI memory, не строит page tables и не включает heap.

## 2. Нормативный контракт Limine

Используется Limine v12.12.0, protocol Base Revision 6, pinned protocol source commit:

`877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157`

Спецификация: https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md

Для Memory Map она гарантирует:
1. Entries отсортированы по `base` по возрастанию.
2. `USABLE` и `BOOTLOADER_RECLAIMABLE` имеют page-aligned `base` и `length` (4096 bytes).
3. `USABLE` и `BOOTLOADER_RECLAIMABLE` не пересекаются ни с одной другой записью.
4. Non-usable entries могут быть невыровненными и могут пересекаться друг с другом.
5. `USABLE` — RAM без данных executable, bootloader information и других ценных объектов.
6. `BOOTLOADER_RECLAIMABLE` и `ACPI_RECLAIMABLE` не становятся свободными, пока не доказано, что их содержимое больше не требуется.

Поэтому M1.2 не сортирует вход, не сливает произвольные пересечения и не пытается угадывать «правильный» тип. Нарушение гарантии для sorted order/alignment/exclusive regions — protocol validation failure. Пересечение двух обычных non-usable записей само по себе допустимо.

Unknown type трактуется как reserved/non-allocatable. Это обеспечивает forward-compatible fail-closed поведение.

## 3. Paging mode и canonical addresses

Kernel явно отправляет Limine Paging Mode Request revision 1:
- preferred mode = 0 (x86-64 4-level);
- max mode = 0;
- min mode = 0.

Kernel принимает только response mode 0. 5-level paging не поддерживается текущим address validation и должен быть отвергнут, а не случайно обработан как 4-level.

`VirtAddr` проверяет 48-bit canonical form для выбранного режима. `PhysAddr` и `VirtAddr` — разные `repr(transparent)` newtypes. Преобразования доступны через `Hhdm`:
- `phys_to_virt`: checked addition + canonicality;
- `virt_to_phys`: checked subtraction + round-trip;
- `phys_range_to_virt`: проверка всего диапазона и exclusive end.

Эти операции доказывают арифметическую корректность и форму адреса, но не доказывают, что диапазон относится к RAM или разрешён к чтению/записи. Для этого нужны validated Memory Map и reservation/ownership map. HHDM не является разрешением на произвольный доступ.

## 4. Runtime validation

Проверки выполняются до выдачи `TITMOUSE_BOOT_OK`:
- HHDM/Paging Mode response pointers: non-null, canonical, aligned;
- HHDM offset: high-half canonical, 4 KiB aligned;
- response revisions: только поддерживаемая revision 0;
- pointer array: count от 1 до 4096, checked multiplication/addition, aligned, полный HHDM range;
- каждый entry pointer: non-null, aligned, полный HHDM object range;
- каждый entry: non-zero length, checked `base + length`, sorted base;
- `USABLE` и `BOOTLOADER_RECLAIMABLE`: 4 KiB alignment и отсутствие overlap с любой другой записью;
- unknown/non-usable types никогда не включаются в allocatable summary.

4096 — локальный защитный предел количества записей M1.2, а не лимит, заявленный Limine. Превышение приводит к безопасному отказу загрузки.

Validator incremental, bounded, no-heap. Он не копирует карту целиком в bootstrap stack.

## 5. Консервативная allocatable summary

Немедленно пригодными кандидатами считаются только `USABLE` ranges. Дополнительная политика проекта исключает `[0, 0x100000)` (первые 1 MiB) из будущего физического пула.

Для candidate ranges границы округляются inward: start вверх, end вниз. При этом невыровненный `USABLE` не ремонтируется: это нарушение закреплённого Limine contract и вызывает fail-closed.

Не освобождаются в M1.2:
- Bootloader Reclaimable;
- ACPI Reclaimable;
- ACPI NVS;
- Reserved / Reserved Mapped;
- Bad Memory;
- Framebuffer/MMIO;
- unknown future types.

Результат — только summary и кандидаты для следующего этапа. Bitmap metadata, kernel-owned reservations и реальная выдача фреймов относятся к отдельному allocator milestone.

## 6. Host test matrix

Обязательные unit tests:
- HHDM round-trip;
- non-canonical/unaligned HHDM offset;
- addition overflow, high-boundary overflow, virtual address below HHDM;
- empty map, zero length, `base + length` overflow;
- unsorted entries;
- misaligned USABLE и BOOTLOADER_RECLAIMABLE;
- USABLE overlap с предыдущим reserved entry и обратный порядок;
- BOOTLOADER_RECLAIMABLE overlap;
- duplicate USABLE entry;
- overlapping non-usable entries (допустимы);
- unknown type (не allocatable);
- lower 1 MiB exclusion;
- entry count cap.

Tests работают на host target и не требуют QEMU.

## 7. QEMU acceptance

M1 boot smoke test должен требовать все markers:
- `TITMOUSE_ENTRY`;
- `TITMOUSE_HHDM_OK`;
- `TITMOUSE_PAGING_MODE_4LVL`;
- `TITMOUSE_MEMMAP_OK`;
- `TITMOUSE_BOOT_OK`.

Любой `TITMOUSE_ERROR:` или `TITMOUSE_PANIC:` — немедленный FAIL. Timeout и serial evidence сохраняются. Успешная host unit suite без QEMU boot не закрывает runtime acceptance.

## 8. Не входит в M1.2

- Bitmap Frame Allocator и allocate/free API.
- Reclaim Bootloader/ACPI memory.
- Kernel/module/framebuffer reservation registry beyond the guarantees and summary above.
- GDT/IDT, exception handlers, interrupt controller.
- Heap allocator, paging table manager, SMP, DMA/IOMMU.
- 5-level paging support.

## 9. Критерии завершения

- ABI layout tests для Paging Mode request/response проходят.
- Host unit tests проходят на актуальном HEAD.
- Rust formatting и freestanding kernel build/link проходят.
- QEMU UEFI smoke run на актуальном HEAD содержит все пять markers.
- Negative host tests подтверждают fail-closed поведение.
- README, ROADMAP, PHYSICAL_MEMORY.md и BOOT_PROTOCOL.md отражают фактическое состояние.
- PR остаётся Draft до review; `main` не изменяется без отдельного approval.


## 10. Verified implementation evidence

Code head: `fa939509f5eb901a02710a179eb761650cefa8e4`.

- M0 CI: https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51584269924 — PASS.
- M1 UEFI/QEMU CI: https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51584269894 — PASS.
- Host tests: 24 kernel library tests + 3 xtask tests, 0 failures.
- Serial markers: `TITMOUSE_ENTRY`, `TITMOUSE_HHDM_OK`, `TITMOUSE_PAGING_MODE_4LVL`, `TITMOUSE_MEMMAP_OK`, `TITMOUSE_BOOT_OK`.
- QEMU observation: 32 memory-map entries, 8 USABLE entries, 216801280 candidate bytes after lower-MiB exclusion.
- Evidence artifact digest: `sha256:64c43fe270edfabef48e901342246cb708436f899da4ff84c94f74af542b8ffb`.

This is a QEMU/OVMF result for the pinned virtual configuration. It does not claim physical-hardware coverage or allocator correctness.
