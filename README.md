# Titmouse OS — Синица

> Самостоятельная операционная система для персональных компьютеров. Собственное Rust-ядро, микроядерная архитектура, x86-64 как первая платформа.

[![M0 CI](https://github.com/hayferdahmer/Titmouse-OS/actions/workflows/m0-ci.yml/badge.svg?branch=main)](https://github.com/hayferdahmer/Titmouse-OS/actions/workflows/m0-ci.yml)
[M1 UEFI/QEMU workflow](https://github.com/hayferdahmer/Titmouse-OS/actions/workflows/m1-boot-ci.yml) · [Документация](docs/README.md) · [Дорожная карта](docs/06-roadmap/ROADMAP.md) · [Референсы](docs/01-research/REFERENCE_CATALOG.md) · [TAI — Titmouse AI](tai/README.md)

> **Стадия проекта: ранняя разработка ядра. Titmouse OS не является готовой ОС для повседневного использования.** Сейчас проверяется минимальная загрузочная и низкоуровневая основа в QEMU/OVMF. Пользовательская среда, службы, драйверы и графическая оболочка ещё не реализованы.

## О проекте

Titmouse OS («Синица») — самостоятельная ОС со своим ядром и системной базой, не построенная поверх Linux или Windows. Основной язык реализации — Rust; первая аппаратная платформа — x86-64 с UEFI. Архитектурная цель — микроядро с изоляцией компонентов и размещением драйверов и системных служб в user-space.

Проект ориентирован на безопасность, приватность и контроль пользователя, но не заявляет абсолютную защищённость, анонимность или универсальную совместимость. Архитектурное решение само по себе не означает, что функция уже реализована.

## Текущий статус реализации

Статусы разделяют наличие кода в main, подтверждение тестами и ещё не реализованные проектные этапы.

| Подсистема / этап | Статус | Доказательство |
|---|---|---|
| M0 — инженерная основа | [x] В main | Последний подтверждённый main M0 CI PASS: merge SHA `1f8c921e628e83bd5dc576142d8671215a9b4839`, [post-merge run #532](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/52103775727) |
| M1.1a–M1.1c — Limine ABI, entry, UEFI boot | [x] В main | PR #2–#4; QEMU/OVMF boot evidence |
| M1.2 — HHDM и Memory Map validation | [x] В main | PR #5; exact-head M1/QEMU |
| M1.3a–M1.3c — GDT/TSS/IST, IDT и exceptions | [x] В main | PR #6–#10; exact-head M1/QEMU, включая #BP/#PF/#DF |
| M1.4a — bitmap FrameAllocator | [x] В main | PR #12; M1/QEMU run [#51615281805](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51615281805) |
| M1.4b.1 — entry ABI и paging primitives | [x] В baseline main | PR #16; M1/QEMU exact PR-head run [#51837142948](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/51837142948); M0 baseline main evidence — run [#529](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/52001791497) |
| M1.4b.2 — inactive PageTableBuilder | [ ] Не реализовано | Архитектурный план есть; реализация не начата |
| M1.4b.3 — контролируемый CR3 handoff | [ ] Не реализовано | Запланировано после builder и независимого аудита |
| M1.4b.4 — permission fault matrix | [ ] Не реализовано | Запланировано после handoff |
| TIPS, Eagle Vision, Windows Compatibility Subsystem | [ ] Только проектирование | Архитектурные документы есть; реализация не начата |
| TAI — Titmouse AI | [ ] Проектирование | Отдельная предварительная архитектура и интервью в [tai/](tai/README.md); реализации нет |

**Как читать доказательства.** PR #16 прошёл M1 UEFI/QEMU на точном PR HEAD `51837142948`. Workflow M1 запускается для pull request и вручную (workflow_dispatch), но не на каждом push в main; отдельного M1 push-run на baseline main нет. Код M1.4b.1 в baseline main — код проверенного PR #16. Документационный PR #20 прошёл M0 на точном PR HEAD `dc58d27e850c22caa9527fe9cf2f33512d079f31` (run [#531](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/52103123561)) и post-merge M0 на итоговом main merge commit `1f8c921e628e83bd5dc576142d8671215a9b4839` (run [#532](https://github.com/hayferdahmer/Titmouse-OS/actions/runs/52103775727)); оба PASS. QEMU/OVMF не доказывает работу на физическом оборудовании, Secure Boot, TPM attestation или аппаратную квалификацию.

## Архитектура

Ниже — целевая архитектура проекта, а не схема уже реализованных компонентов.

~~~mermaid
flowchart TB
  Apps["Приложения и пользовательская среда"]
  subgraph User["User space — изолированные службы"]
    Supervisor["Service Supervisors"]
    WCS["Windows Compatibility Subsystem"]
    FS["Файловые службы / VFS"]
    Net["Network Broker и сетевые службы"]
    Graphics["Eagle Vision: GPU, compositor, display, API"]
    Drivers["Изолированные драйверы"]
    TIPS["TIPS: проверка целостности и policy"]
  end
  subgraph Kernel["Минимальное микроядро"]
    IPC["IPC и capabilities"]
    VM["Address spaces и виртуальная память"]
    Sched["Планировщик и синхронизация"]
    IRQ["Исключения, прерывания и syscall boundary"]
  end
  HAL["HAL и платформенный слой"]
  CPU["x86-64 / UEFI"]
  Apps --> Supervisor
  Apps <--> WCS
  Apps <--> FS
  Apps <--> Net
  Apps <--> Graphics
  Supervisor <--> IPC
  WCS <--> IPC
  FS <--> IPC
  Net <--> IPC
  Graphics <--> IPC
  Drivers <--> IPC
  TIPS -. "проверки и политика" .-> Kernel
  User <--> Kernel
  Kernel --> HAL --> CPU
~~~

## Сезоны и профили безопасности — разные понятия

**Сезоны** — продуктовые операционные профили одной установленной ОС:
- **Весна** — повседневная работа, бесплатный профиль.
- **Осень** — игры и производительность, бесплатный профиль.
- **Лето** — профессиональные рабочие процессы, платный профиль.
- **Зима** — усиленная конфиденциальность и изоляция, платный профиль.

**Standard / Hardened / Amnestic** — профили безопасности и политики защиты, а не альтернативные названия сезонов. Сезон описывает назначение и набор рабочих возможностей; security profile — строгость защитной политики. Это разные измерения системы. Допустимые сочетания и ограничения должны определяться системной policy, а не предполагаться по названию сезона.

Ни один сезон не должен отключать обязательные security invariants или лишать пользователя критических обновлений безопасности.

## Ключевые подсистемы

- [TIPS — Titmouse Integrity Protection System](docs/02-architecture/TIPS_ARCHITECTURE.md): целевая архитектура целостности, доверенной загрузки и восстановления; **не реализована**.
- [Eagle Vision](docs/02-architecture/EAGLE_VISION_ARCHITECTURE.md): целевая модульная графическая платформа; **не реализована**.
- [Windows Compatibility Subsystem](docs/02-architecture/WINDOWS_COMPATIBILITY.md): целевая совместимость с Windows-приложениями; **не реализована**.
- [Модель драйверов](docs/02-architecture/DRIVER_MODEL.md): user-space drivers, capabilities и DMA/IOMMU boundaries.

## TAI — Titmouse AI

TAI — отдельная AI-платформа в этом репозитории со своей архитектурой, реестром TAI-ADR, дорожной картой и каталогом исследований. AI Core работает в user-space и не встраивается в ядро Titmouse OS. Проект находится на стадии архитектурного интервью; подробности и статус — в [tai/README.md](tai/README.md).

## Навигация по документации

Начните с [центрального индекса документации](docs/README.md). Он группирует архитектурные спецификации, планы реализации, продуктовые решения, threat model и исследовательские источники.

Основные документы:
- [Архитектурный контекст и DEC-001…DEC-056](docs/00-project/ARCHITECTURE_CONTEXT.md)
- [Модель угроз](docs/02-architecture/THREAT_MODEL.md)
- [Виртуальная память](docs/02-architecture/VIRTUAL_MEMORY.md)
- [Физическая память](docs/02-architecture/PHYSICAL_MEMORY.md)
- [План M1.4b](docs/03-implementation/M1_4B_PAGE_TABLE_BUILDER_PLAN.md)
- [Дорожная карта](docs/06-roadmap/ROADMAP.md)
- [Каталог референсов](docs/01-research/REFERENCE_CATALOG.md)
- [TAI — Titmouse AI](tai/README.md)

## Сборка и тестирование

Текущая сборка предназначена для разработчиков ядра и CI, а не для установки конечными пользователями. Закреплённые версии Rust, Limine и host tools, а также локальные команды описаны в [tools/README.md](tools/README.md), [M0 Bootstrap Plan](docs/03-implementation/M0_BOOTSTRAP_PLAN.md) и [Build and Release](docs/02-architecture/BUILD_AND_RELEASE.md).

QEMU smoke tests проверяют конкретные boot/exception сценарии и serial markers. Успешный тест не следует трактовать как доказательство функций, которых ещё нет в реализации.

## Структура репозитория

- kernel/ — freestanding Rust kernel и assembly entry/exception paths.
- boot/ — конфигурация Limine.
- xtask/ — инструменты сборки, проверки ELF и запуска QEMU.
- tools/ — закреплённые инструменты и license notices.
- docs/ — архитектура, исследование, реализационные планы и roadmap ОС.
- tai/ — отдельный проект TAI (Titmouse AI), его документация и будущий самостоятельный Cargo workspace.
- .github/workflows/ — M0 и M1 GitHub Actions.

## Безопасность и лицензирование

Модель угроз и security invariants описаны в [THREAT_MODEL.md](docs/02-architecture/THREAT_MODEL.md). Документированные требования не являются сертификатом безопасности и не означают, что механизмы уже реализованы.

**Лицензия самого репозитория пока не утверждена: файл LICENSE отсутствует.** Публичность GitHub не предоставляет автоматически разрешение на повторное использование, изменение или распространение кода. Выбор лицензии — отдельное решение владельца проекта; до него не следует считать репозиторий опубликованным под MIT, Apache-2.0, GPL или иной лицензией. Лицензии сторонних компонентов и референсов независимы и фиксируются в соответствующих notices и [каталоге референсов](docs/01-research/REFERENCE_CATALOG.md).

## Состояние проекта

Проект находится в активной ранней разработке. API, форматы, пользовательский интерфейс и аппаратная совместимость могут меняться. Внешние вклады и зависимости должны проходить архитектурное, техническое и лицензионное review.
