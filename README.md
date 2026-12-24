# Синица (Titmouse OS)

Самостоятельная операционная система для персональных компьютеров, разрабатываемая с нуля на Rust. Первый целевой ISA — x86-64; архитектурное направление ядра — микроядро. Проект не является дистрибутивом Linux или Windows.

> Архитектурный цикл DEC-001…DEC-055 завершён. M0 и M1.1a–M1.1c реализованы; первый UEFI/QEMU boot подтверждён маркерами TITMOUSE_ENTRY и TITMOUSE_BOOT_OK. Текущая работа — M1.2: строгая проверка Limine Paging Mode, HHDM и Memory Map; allocator пока не реализуется.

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
- **M0 — Engineering Baseline:** COMPLETE (GitHub Actions CI PASS).
- **M1.1a — Limine ABI:** implementation and tests PASS in [Draft PR #2](https://github.com/hayferdahmer/Titmouse-OS/pull/2).
- **M1.1b — higher-half ELF, kmain, UART COM1:** implementation and ELF layout checks PASS in [Draft PR #3](https://github.com/hayferdahmer/Titmouse-OS/pull/3).
- M1.1c — первый UEFI boot в QEMU подтверждён; актуальный HEAD PR #4 прошёл M0 и M1 CI ([Draft PR #4](https://github.com/hayferdahmer/Titmouse-OS/pull/4), [M1 Actions run](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51580831595)).
- **M1.2 — Memory Map/HHDM Validation:** initial validation slice PASS — 24 kernel tests + 3 xtask tests, UEFI/QEMU boot с пятью обязательными markers ([Draft PR #5](https://github.com/hayferdahmer/Titmouse-OS/pull/5), [M0 CI](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51584269924), [M1/QEMU CI](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51584269894)).
- План работ: [M0 Bootstrap Plan](docs/03-implementation/M0_BOOTSTRAP_PLAN.md).
- Спецификация M1.2: [Memory Map and HHDM Validation](docs/03-implementation/M1_2_MEMORY_MAP_VALIDATION.md).

Архитектурные решения остаются нормативной основой; реализация будет добавляться поэтапно с тестами и проверяемыми артефактами.
- [Модель угроз и безопасности](docs/02-architecture/THREAT_MODEL.md)
- [Сборка, тестирование и выпуск](docs/02-architecture/BUILD_AND_RELEASE.md)
- [Итоговый аудит согласованности 30 решений](docs/00-project/ARCHITECTURE_CONSISTENCY_AUDIT.md)
