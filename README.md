# Синица (Titmouse OS)

Самостоятельная операционная система для персональных компьютеров, разрабатываемая с нуля на Rust. Первый целевой ISA — x86-64; архитектурное направление ядра — микроядро. Проект не является дистрибутивом Linux или Windows.

> Архитектурный цикл DEC-001…DEC-055 завершён. M0 завершён. В M1 реализованы Limine ABI, higher-half ELF, linker permissions, точка входа kmain и UART COM1; GitHub Actions подтвердил сборку и структуру ELF. Реальная загрузка в QEMU ещё не проверена — работающий boot пока не заявляется.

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
- M1.1c — первый UEFI boot в QEMU подтверждён: Limine signature/checksum PASS, UEFI ISO собран, serial log содержит TITMOUSE_ENTRY и TITMOUSE_BOOT_OK ([Draft PR #4](https://github.com/hayferdahmer/Titmouse-OS/pull/4), Actions run [51580491918](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51580491918)). Последняя правка PR касается только CI triggers/concurrency; повторная проверка текущего HEAD выполняется.
- План работ: [M0 Bootstrap Plan](docs/03-implementation/M0_BOOTSTRAP_PLAN.md).

Архитектурные решения остаются нормативной основой; реализация будет добавляться поэтапно с тестами и проверяемыми артефактами.
- [Модель угроз и безопасности](docs/02-architecture/THREAT_MODEL.md)
- [Сборка, тестирование и выпуск](docs/02-architecture/BUILD_AND_RELEASE.md)
- [Итоговый аудит согласованности 30 решений](docs/00-project/ARCHITECTURE_CONSISTENCY_AUDIT.md)
