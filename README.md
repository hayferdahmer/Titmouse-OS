# Синица (Titmouse OS)

Самостоятельная операционная система для персональных компьютеров, разрабатываемая с нуля на Rust. Первый целевой ISA — x86-64; архитектурное направление ядра — микроядро. Проект не является дистрибутивом Linux или Windows.

> Архитектурный цикл DEC-001…DEC-055 завершён. В main объединены M0, M1.1a–M1.1c, M1.2, M1.3a и M1.3b.1. Контрольный code-integration commit после PR #7: `e9f9961c02e6a256ae1449b7ea9ded7301fdbfa0`; последующие изменения main — документационные. M1.3b.1 добавляет проверяемую IDT foundation, но runtime IDT/exception stubs пока не входят в main. M1.4a реализован в Draft PR #11 и прошёл exact-head M0/QEMU CI, но ещё не объединён. M1.3b.2–M1.3c остаются отдельными PR #8–#10; их интеграция обязательна до M1.4b VM fault-testing.

## Принципы
- Собственное ядро и системная основа; Rust — основной язык реализации.
- Микроядро, изоляция компонентов и минимальные полномочия.
- HAL для отделения аппаратно-зависимого кода.
- Безопасность и приватность по умолчанию во всех редакциях.
- Русский — основной язык интерфейса и документации.
- Бесплатные инструменты разработки; отсутствие обязательных платных зависимостей.
- Сторонние проекты — исследовательские референсы, а не автоматически одобренные зависимости.
- Репозиторий остаётся публичным по решению владельца.

## Документация
- [Архитектурный контекст и решения](docs/00-project/ARCHITECTURE_CONTEXT.md)
- [Каталог референсов](docs/01-research/REFERENCE_CATALOG.md)
- [Микроядро и IPC](docs/02-architecture/MICROKERNEL_AND_IPC.md)
- [Дорожная карта](docs/06-roadmap/ROADMAP.md)

## Текущий этап
- **M0 — Engineering Baseline:** COMPLETE; GitHub Actions main CI PASS.
- **M1.1a — Limine ABI:** merged in [PR #2](https://github.com/hayferdahmer/Titmouse-OS/pull/2).
- **M1.1b — higher-half ELF, kmain, UART COM1:** merged in [PR #3](https://github.com/hayferdahmer/Titmouse-OS/pull/3).
- **M1.1c — UEFI + Limine + QEMU/OVMF boot:** merged in [PR #4](https://github.com/hayferdahmer/Titmouse-OS/pull/4); exact-head M0 and M1 workflows passed.
- **M1.2 — Memory Map/HHDM initial validation:** merged in [PR #5](https://github.com/hayferdahmer/Titmouse-OS/pull/5); allocator, reclaim and own page tables are not part of this slice.
- **M1.3a — GDT/TSS/IST:** merged in [PR #6](https://github.com/hayferdahmer/Titmouse-OS/pull/6); QEMU/OVMF evidence only.
- **M1.3b.1 — IDT descriptor/table foundation:** merged in [PR #7](https://github.com/hayferdahmer/Titmouse-OS/pull/7). This is not yet runtime IDT activation.
- **M1.3b.2–M1.3c:** implementation exists in [PR #8](https://github.com/hayferdahmer/Titmouse-OS/pull/8), [PR #9](https://github.com/hayferdahmer/Titmouse-OS/pull/9) and [PR #10](https://github.com/hayferdahmer/Titmouse-OS/pull/10), but is not yet merged into main.
- **M1.4a — bitmap physical frame allocator:** exact-head PASS in Draft [PR #11](https://github.com/hayferdahmer/Titmouse-OS/pull/11) (M0 CI #378, M1 UEFI/QEMU #111); not yet merged into main. QEMU verified 52,840 managed frames, metadata reservation at 1 MiB and zero-on-reuse. See [M1.4 implementation plan](docs/03-implementation/M1_4_MEMORY_MANAGEMENT_FOUNDATION.md).
- Plans and contracts: [M0 Bootstrap Plan](docs/03-implementation/M0_BOOTSTRAP_PLAN.md), [M1.2 Memory Map/HHDM](docs/03-implementation/M1_2_MEMORY_MAP_VALIDATION.md), [Physical Memory](docs/02-architecture/PHYSICAL_MEMORY.md), [Virtual Memory](docs/02-architecture/VIRTUAL_MEMORY.md).


Архитектурные решения остаются нормативной основой; реализация будет добавляться поэтапно с тестами и проверяемыми артефактами.
- [Модель угроз и безопасности](docs/02-architecture/THREAT_MODEL.md)
- [Сборка, тестирование и выпуск](docs/02-architecture/BUILD_AND_RELEASE.md)
- [Итоговый аудит согласованности 30 решений](docs/00-project/ARCHITECTURE_CONSISTENCY_AUDIT.md)
