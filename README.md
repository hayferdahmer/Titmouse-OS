# Синица (Titmouse OS)

Самостоятельная операционная система для персональных компьютеров, разрабатываемая с нуля на Rust. Первый целевой ISA — x86-64; архитектурное направление ядра — микроядро. Проект не является дистрибутивом Linux или Windows.

> Архитектурный цикл DEC-001…DEC-055 завершён; продуктово-графическая модель сезонов и подсистем дополнена DEC-056. В main объединены M0, M1.1a–M1.1c, M1.2, M1.3a–M1.3c и M1.4a. Runtime IDT/exception foundation объединён через PR #8–#10; bitmap physical frame allocator — через PR #12. M1.4b (собственные 4-level page tables, NXE/WP, W^X и CR3 handoff) остаётся следующим отдельным этапом; он ещё не реализован.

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
- [Архитектурный контекст и решения DEC-001…DEC-056](docs/00-project/ARCHITECTURE_CONTEXT.md)
- [Сезоны и продуктовые профили](docs/03-product/SEASONS_AND_EDITIONS.md)
- [Лицензирование](docs/03-product/LICENSING.md)
- [TIPS — целостность и защита](docs/02-architecture/TIPS_ARCHITECTURE.md)
- [Windows Compatibility Subsystem](docs/02-architecture/WINDOWS_COMPATIBILITY.md)
- [Eagle Vision — графическая платформа](docs/02-architecture/EAGLE_VISION_ARCHITECTURE.md)
- [Модель доверия GPU-драйверов](docs/02-architecture/GPU_DRIVER_TRUST_MODEL.md)
- [Восстановление графической подсистемы](docs/02-architecture/GRAPHICS_RECOVERY.md)
- [Каталог референсов](docs/01-research/REFERENCE_CATALOG.md)
- [Микроядро и IPC](docs/02-architecture/MICROKERNEL_AND_IPC.md)
- [Дорожная карта](docs/06-roadmap/ROADMAP.md)

## Текущий этап
- **M0 — Engineering Baseline:** COMPLETE; GitHub Actions M0 CI PASS on the post-documentation main HEAD (`7c9feec`), run [#51616485943](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51616485943).
- **M1.1a — Limine ABI:** merged in [PR #2](https://github.com/hayferdahmer/Titmouse-OS/pull/2).
- **M1.1b — higher-half ELF, kmain, UART COM1:** merged in [PR #3](https://github.com/hayferdahmer/Titmouse-OS/pull/3).
- **M1.1c — UEFI + Limine + QEMU/OVMF boot:** merged in [PR #4](https://github.com/hayferdahmer/Titmouse-OS/pull/4); exact-head M0 and M1 workflows passed.
- **M1.2 — Memory Map/HHDM initial validation:** merged in [PR #5](https://github.com/hayferdahmer/Titmouse-OS/pull/5); allocator, reclaim and own page tables are not part of this slice.
- **M1.3a — GDT/TSS/IST:** merged in [PR #6](https://github.com/hayferdahmer/Titmouse-OS/pull/6); QEMU/OVMF evidence only.
- **M1.3b.1 — IDT descriptor/table foundation:** merged in [PR #7](https://github.com/hayferdahmer/Titmouse-OS/pull/7); runtime IDT activation and exception entry were added in the following substeps.
- **M1.3b.2–M1.3c — runtime exception foundation:** merged in [PR #8](https://github.com/hayferdahmer/Titmouse-OS/pull/8), [PR #9](https://github.com/hayferdahmer/Titmouse-OS/pull/9) and [PR #10](https://github.com/hayferdahmer/Titmouse-OS/pull/10): runtime IDT, normalized assembly stubs, Rust handlers, #BP recovery, #PF CR2 capture and genuine hardware #DF on IST1. Exact-head M0 and M1/QEMU checks passed.
- **M1.4a — bitmap physical frame allocator:** merged in [PR #12](https://github.com/hayferdahmer/Titmouse-OS/pull/12). Final exact-head M0 #51615281765 and M1 UEFI/QEMU #51615281805 passed; 50 kernel tests + 6 xtask tests. The later documentation-only main HEAD also passed M0 #51616485943. Default, #BP, #PF and #DF QEMU profiles emitted the allocator marker; metadata base was 1 MiB and zero-on-reuse was verified. Frame counts vary by QEMU profile and are not hardware constants. See [M1.4 implementation plan](docs/03-implementation/M1_4_MEMORY_MANAGEMENT_FOUNDATION.md).
- Plans and contracts: [M0 Bootstrap Plan](docs/03-implementation/M0_BOOTSTRAP_PLAN.md), [M1.2 Memory Map/HHDM](docs/03-implementation/M1_2_MEMORY_MAP_VALIDATION.md), [Physical Memory](docs/02-architecture/PHYSICAL_MEMORY.md), [Virtual Memory](docs/02-architecture/VIRTUAL_MEMORY.md).


Архитектурные решения остаются нормативной основой; реализация будет добавляться поэтапно с тестами и проверяемыми артефактами.
- [Модель угроз и безопасности](docs/02-architecture/THREAT_MODEL.md)
- [Сборка, тестирование и выпуск](docs/02-architecture/BUILD_AND_RELEASE.md)
- [Итоговый аудит согласованности 30 решений](docs/00-project/ARCHITECTURE_CONSISTENCY_AUDIT.md)
