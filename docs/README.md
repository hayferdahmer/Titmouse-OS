# Документация Titmouse OS

Этот индекс — отправная точка по проекту. Он не заменяет нормативные спецификации: при расхождении приоритет имеет документ, определяющий соответствующую подсистему или архитектурное решение DEC.

## С чего начать

1. [README проекта](../README.md) — назначение, честный статус реализации и краткая навигация.
2. [Архитектурный контекст](00-project/ARCHITECTURE_CONTEXT.md) — принятые DEC-решения и их история.
3. [Модель угроз](02-architecture/THREAT_MODEL.md) — security invariants, границы доверия и остаточные риски.
4. [Дорожная карта](06-roadmap/ROADMAP.md) — этапы и текущие ограничения.
5. [Каталог референсов](01-research/REFERENCE_CATALOG.md) — внешние источники; наличие ссылки не означает одобрение зависимости.

## Отдельные проекты репозитория

- [TAI — Titmouse AI](../tai/README.md) — отдельная AI-платформа с собственными архитектурой, реестром TAI-ADR, roadmap и каталогом исследований. Документы TAI не смешиваются с DEC-реестром и нормативными спецификациями ОС.

## Архитектура

### Загрузка, CPU и память
- [Boot Protocol / Limine](02-architecture/BOOT_PROTOCOL.md)
- [Физическая память](02-architecture/PHYSICAL_MEMORY.md)
- [Виртуальная память](02-architecture/VIRTUAL_MEMORY.md)
- [M1.2 Memory Map Validation](03-implementation/M1_2_MEMORY_MAP_VALIDATION.md)
- [M1.3 GDT, IDT и исключения](03-implementation/M1_3_GDT_IDT_EXCEPTION_FOUNDATION.md)
- [M1.4 Memory Management Foundation](03-implementation/M1_4_MEMORY_MANAGEMENT_FOUNDATION.md)
- [M1.4b PageTableBuilder Plan](03-implementation/M1_4B_PAGE_TABLE_BUILDER_PLAN.md)
- [Heap allocator](02-architecture/HEAP_ALLOCATOR.md)

### Ядро и системные службы
- [Микроядро и IPC](02-architecture/MICROKERNEL_AND_IPC.md)
- [IPC design](02-architecture/IPC_DESIGN.md)
- [Syscall ABI](02-architecture/SYSCALL_ABI.md)
- [Scheduler](02-architecture/SCHEDULER.md)
- [Synchronization](02-architecture/SYNCHRONIZATION.md)
- [Service supervision](02-architecture/SERVICE_SUPERVISION.md)
- [Driver model](02-architecture/DRIVER_MODEL.md)

### Данные, сеть и приложения
- [Filesystem architecture](02-architecture/FILESYSTEM_ARCHITECTURE.md)
- [Filesystem & Explorer specification](02-architecture/FILESYSTEM_AND_EXPLORER_SPEC.md)
- [Storage encryption](02-architecture/STORAGE_ENCRYPTION.md)
- [Network architecture](02-architecture/NETWORK_ARCHITECTURE.md)
- [Application security](02-architecture/APPLICATION_SECURITY.md)
- [Package system](02-architecture/PACKAGE_SYSTEM.md)
- [Memory pressure and OOM](02-architecture/MEMORY_PRESSURE_AND_OOM.md)
- [Observability and audit](02-architecture/OBSERVABILITY_AND_AUDIT.md)

### Графика, устройства и пользовательская среда
- [Eagle Vision](02-architecture/EAGLE_VISION_ARCHITECTURE.md)
- [Graphics architecture](02-architecture/GRAPHICS_ARCHITECTURE.md)
- [Graphics recovery](02-architecture/GRAPHICS_RECOVERY.md)
- [GPU driver trust model](02-architecture/GPU_DRIVER_TRUST_MODEL.md)
- [Audio architecture](02-architecture/AUDIO_ARCHITECTURE.md)
- [Input architecture](02-architecture/INPUT_ARCHITECTURE.md)
- [Power architecture](02-architecture/POWER_ARCHITECTURE.md)
- [Windows Compatibility Subsystem](02-architecture/WINDOWS_COMPATIBILITY.md)

### Защита и доверенная загрузка
- [TIPS architecture](02-architecture/TIPS_ARCHITECTURE.md)
- [Update trust model](02-architecture/UPDATE_TRUST_MODEL.md)
- [Threat model](02-architecture/THREAT_MODEL.md)
- [CI workflow governance](03-implementation/CI_WORKFLOW_GOVERNANCE.md)

## Продуктовые решения

- [Сезоны и профили](03-product/SEASONS_AND_EDITIONS.md)
- [Лицензирование](03-product/LICENSING.md)

## Планы реализации и инструменты

- [M0 Bootstrap Plan](03-implementation/M0_BOOTSTRAP_PLAN.md)
- [Build and Release](02-architecture/BUILD_AND_RELEASE.md)
- [Pinned tools](../tools/README.md)
- [Roadmap](06-roadmap/ROADMAP.md)

## Исследование и аудит

- [Reference Catalog](01-research/REFERENCE_CATALOG.md)
- [Architecture Consistency Audit](00-project/ARCHITECTURE_CONSISTENCY_AUDIT.md)
- [Architecture Context](00-project/ARCHITECTURE_CONTEXT.md)

## Правило статусов

- **В main** означает, что соответствующий код или документ объединён в основную ветку.
- **Проверено в CI/QEMU** означает только то, что указанный workflow прошёл на указанном commit/PR HEAD и в описанном сценарии.
- **Спроектировано** означает, что требования записаны в документации; реализации может не быть.
- **Запланировано** означает, что работа обозначена, но ещё не завершена и не обязательно начата.

Не считать архитектурный документ доказательством реализации, а успешную сборку — доказательством корректности на физическом оборудовании.
