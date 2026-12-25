# Каталог исследовательских референсов

Включение в каталог не означает одобрение зависимости, перенос кода или гарантию безопасности. Лицензии проверять на конкретном commit/tag и для всех зависимостей.

## Микроядро, ОС и низкоуровневая разработка
- [xv6-riscv](https://github.com/mit-pdos/xv6-riscv), [xv6-public](https://github.com/mit-pdos/xv6-public), [xv6 book](https://github.com/mit-pdos/xv6-riscv-book) — учебный эталон небольшого Unix-подобного ядра; изучать процессы, VM, traps, FS и syscalls. C-код, не основа ядра Синицы.
- [Writing an OS in Rust](https://github.com/phil-opp/blog_os), [сайт](https://os.phil-opp.com/) — no_std, загрузка, прерывания, paging, allocator и Rust на x86_64.
- [SerenityOS](https://github.com/serenityos/serenity) — читаемый пример цельной ОС, служб, графики и приложений; не микроядро.
- [Redox kernel](https://github.com/redox-os/kernel), [Redox OS](https://github.com/redox-os/redox), [Redox Book](https://github.com/redox-os/book) — главный референс Rust OS и микроядерного разделения.
- [seL4](https://github.com/seL4/seL4), [документация](https://docs.sel4.systems/projects/sel4/), [Microkit](https://github.com/seL4/microkit) — capabilities, минимизация ядра и формальные методы. Верификация относится к конкретным конфигурациям/свойствам, не ко всей ОС автоматически.
- [OS tutorial](https://github.com/cfenollosa/os-tutorial) — учебные основы x86, GDT/IDT и загрузки; сверять с современным UEFI.
- [OSDev Wiki](https://wiki.osdev.org/) — справочник, не замена официальным спецификациям CPU/UEFI/ACPI.
- [Xous Core](https://github.com/betrusted-io/xous-core), [Xous Book](https://betrusted.io/xous-book/) — Rust microkernel, message passing и передача/заимствование страниц.
- [Hubris](https://github.com/oxidecomputer/hubris), [документация](https://hubris.oxide.computer/) — изолированные задачи и message passing; ориентирован на embedded.
- [Tock](https://github.com/tock/tock), [Tock Book](https://book.tockos.org/) — Rust, изоляция приложений/capsules.
- [rux](https://github.com/sorpaas/rux) — компактный учебный Rust microkernel; проверять зрелость.
- [coconutOS](https://github.com/coconut-os/coconutOS) — исследовательский Rust microkernel, capabilities, W^X и IOMMU/GPU isolation; заявленные свойства не заменяют аудит.
- [Theseus](https://github.com/theseus-os/Theseus) — Rust и intralingual design.
- [Limine protocol](https://github.com/limine-bootloader/limine-protocol) — кандидат на boot protocol; проверить UEFI/ISA support, спецификацию и лицензии до выбора.

## Сеть, приватность и маршрутизация
- [Cloudflare WARP Client](https://developers.cloudflare.com/warp-client/) — UX сетевого клиента, DNS-only/full tunnel и политики. Использует WireGuard или MASQUE в зависимости от режима; это инфраструктура провайдера, не Tor и не гарантия анонимности.
- [Tor Project](https://www.torproject.org/ru/), [Tor Browser Design](https://spec.torproject.org/torbrowser-design) — приватность, fingerprinting resistance и ограничения анонимности.
- [Arti](https://arti.torproject.org/) — официальный Rust Tor client; исследовать как user-space service.
- [Qubes OS architecture](https://doc.qubes-os.org/en/latest/developer/system/architecture.html), [security design goals](https://doc.qubes-os.org/en/latest/developer/system/security-design-goals.html) — домены доверия, изоляция сетевых/USB/GUI компонентов, безопасная передача файлов и clipboard.
- [AdGuard Home](https://github.com/AdguardTeam/AdGuardHome) — DNS filtering, локальные политики и DoH/DoT/DoQ; указан GPL-3.0, нужен copyleft review.
- [V2Fly](https://github.com/v2fly/v2ray-core) — модульная прокси-архитектура; изучать поддерживаемый upstream.
- [Zapret](https://github.com/flowseal/zapret-discord-youtube) — диагностика и обработка DPI-зависимых сценариев; не обещать универсальный обход блокировок, учитывать законность и риски.

## Шифрование, хранилища и пароли
- [Picocrypt](https://github.com/picocrypt/Picocrypt) — UX файлового шифрования, XChaCha20 и Argon2id. Репозиторий архивирован 7 сентября 2025 года; только исторический референс.
- [Cryptomator](https://github.com/cryptomator/cryptomator) — encrypted vault, файловое шифрование и UX.
- [hat.sh](https://github.com/sh-dv/hat.sh) — локальное браузерное шифрование, chunked AEAD, XChaCha20-Poly1305, Argon2id и X25519; не переносить web assumptions без threat model.
- [Bitwarden clients](https://github.com/bitwarden/clients) — UX vault и клиентская архитектура. Есть GPL-3.0 и отдельные части Bitwarden License 1.0; проверить trademarks.
- Не проектировать собственные шифры. Нужны проверенные библиотеки, threat model, безопасное управление ключами и backup/recovery.

## Архивы и работа с файлами
- [PeaZip](https://github.com/PeaZip/PeaZip) — UX архиватора, форматы и безопасное извлечение; проверить лицензии зависимостей.
- [HatchZip](https://github.com/xevrion/hatchzip) — целостность архивов, crash/power-cut testing и поведение при повреждениях.

## Защита, аудит и обслуживание
- [ClamAV](https://github.com/Cisco-Talos/clamav) — антивирусный движок, сигнатуры и сканирование; не обещать полную защиту.
- [KicomAV](https://github.com/hanul93/kicomav) — референс сигнатурного/эвристического сканирования; оценить поддержку и ложные срабатывания.
- [Lynis](https://github.com/CISOfy/lynis) — security auditing, hardening checks и отчёты.
- [Win11Debloat](https://github.com/Raphire/Win11Debloat) — Windows-specific scripts; изучать UX и категории настроек, не переносить скрипты напрямую.
- [BleachBit](https://github.com/bleachbit/bleachbit) — очистка, privacy и preview перед удалением. GPL-3.0-or-later; изучать UX и безопасные правила.

## Плагины, GUI и организация разработки
- [DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness) — plugin-oriented architecture; плагины Синицы работают через ограниченные API/capabilities.
- [Linux kernel](https://github.com/torvalds/linux) — организация большого репозитория, документации, драйверов и тестов; не источник ядра Синицы.
- [Slint](https://github.com/slint-ui/slint) — кандидат на UI framework; проверить target support, renderer, accessibility, localization, GPU path и лицензию.
- [Orbital](https://github.com/redox-os/orbital) — display server/window manager/compositor для Redox.
- [Orbutils](https://github.com/redox-os/orbutils) — примеры базовых пользовательских утилит.
- [embedded-graphics](https://github.com/embedded-graphics/embedded-graphics) — no_std 2D primitives для раннего framebuffer output, не обязательно desktop compositor.

## Кандидаты в Rust crates
Исследовать, не считать утверждёнными зависимостями: x86_64 (типобезопасные x86_64 структуры), riscv (будущий порт), spin (синхронизация без std), linked_list_allocator или talc (кандидаты на heap allocator). Проверять no_std support нужной версии, MSRV/toolchain, ISA, unsafe code, audit history, лицензии и зависимости. Аллокатор выбирать после определения требований к памяти, фрагментации и SMP.

## Лицензионные и эксплуатационные замечания
GPL-3.0 компоненты, например AdGuard Home и BleachBit, требуют отдельного анализа условий распространения. Bitwarden clients имеет смешанную лицензионную модель и trademark restrictions. Picocrypt архивирован. Для проекта без очевидной лицензии нельзя предполагать право копировать или распространять код. Повторно проверять лицензии на конкретном commit/tag; вести SBOM и реестр уведомлений.

## Обновление каталога
Для каждого источника фиксировать назначение, применимые/неприменимые идеи, upstream, дату/commit проверки, лицензию, зависимости, риски, место в архитектуре и решение: изучать / прототипировать / принять / отклонить.


## Загрузка и boot protocol
- [Limine Boot Protocol — официальная спецификация](https://github.com/limine-bootloader/limine-protocol/blob/trunk/PROTOCOL.md) и [официальные определения структур](https://github.com/limine-bootloader/limine-protocol/blob/trunk/include/limine.h) — основной источник для boot handoff, memory map, HHDM, framebuffer, paging mode, SMP, ACPI RSDP и modules. В проекте закреплять конкретный commit/tag, не использовать плавающий trunk как воспроизводимую зависимость.
- [Limine](https://limine-bootloader.org/) — выбранный загрузчик для начальной x86-64 платформы (DEC-005). Возможности протокола запрашиваются и проверяются; нельзя предполагать, что любой response доступен во всех версиях/конфигурациях.
- [limine-rust-template](https://github.com/Andrej123456789/limine-rust-template) — сторонний небольшой Rust template для знакомства со структурой проекта и сборкой. Не официальный upstream; проверить актуальность, зависимости, лицензию и соответствие текущему протоколу перед заимствованием.
- [limine-rs](https://github.com/jasondyoungberg/limine-rs) — сторонний Rust crate для структур/ответов Limine. Не тот же репозиторий, что официальный limine-protocol, и не следует считать официальным binding. Сверять версии структур с официальной спецификацией, оценивать unsafe boundaries, поддержку no_std и лицензию.
- [Arch Linux Wiki: Limine](https://wiki.archlinux.org/title/Limine) — практическая справка по использованию загрузчика; не полная спецификация ABI/состояния CPU. Для точных требований при handoff использовать официальный PROTOCOL.md.
- [OSDev Wiki: Limine Bare Bones](https://wiki.osdev.org/Limine_Bare_Bones) — учебный пример загрузочного образа и запуска; проверять команды/версии по актуальному upstream.


## Управление физической памятью и frame allocation
- [OSDev Wiki: Page Frame Allocation](https://wiki.osdev.org/Page_Frame_Allocation) — обзор bitmap, stack/free-list и buddy allocator, компромиссов поиска и фрагментации. Использовать как учебную отправную точку, а не как спецификацию.
- [Writing an OS in Rust: Paging Implementation](https://os.phil-opp.com/paging-implementation/) — учебное объяснение BootInfoFrameAllocator, paging и безопасного отношения к областям памяти загрузчика; не считать пример готовым production allocator.
- [rust-osdev/x86_64](https://github.com/rust-osdev/x86_64) — типы PhysFrame, paging abstractions и trait FrameAllocator; проверить конкретную версию, no_std, unsafe boundaries и адаптировать к внутреннему контракту Синицы.
- [Redox kernel](https://github.com/redox-os/kernel) — исследовать текущую организацию физического менеджера памяти и RMM. Не считать внутренний allocator API стабильным или переносимым без аудита текущего upstream.


## Виртуальная память и изоляция процессов
- [Philipp Oppermann — Paging Introduction](https://os.phil-opp.com/paging-introduction/) — учебный разбор x86-64 paging, PML4 и page flags; сверять с официальными руководствами Intel/AMD.
- [Redox OS](https://github.com/redox-os/redox) — изучить актуальную организацию memory manager/RMM и адресных пространств; не считать API стабильным без проверки upstream.
- [OSDev Wiki — Paging](https://wiki.osdev.org/Paging) — справочный материал по page tables, PTE, TLB и page faults.
- [seL4 Virtual Memory API](https://docs.sel4.systems/projects/sel4/api-doc.html) — capability-oriented модель управления mappings и memory objects.


## Heap allocators и динамическая память ядра
- [Philipp Oppermann — Heap Allocation](https://os.phil-opp.com/heap-allocation/) и [Allocator Designs](https://os.phil-opp.com/allocator-designs/) — учебные материалы по GlobalAlloc, bump, linked-list и fixed-size block allocator; использовать для понимания инвариантов, не копировать без адаптации и тестирования.
- [talc](https://github.com/SFBdragon/talc) — кандидат на общий `no_std` heap allocator; статус зависимости не утверждён, требуется аудит текущего upstream, API, target support, лицензии, unsafe и синхронизации.
- [linked_list_allocator](https://github.com/rust-osdev/linked-list-allocator) — кандидат/учебная реализация общего heap allocator; оценить fragmentation, locking и поведение на профиле Синицы.
- [rust-slabmalloc](https://github.com/gz/rust-slabmalloc) — исследовательский Slab reference; не считать production-ready до проверки зрелости, лицензии и кода.
- [Rust GlobalAlloc](https://doc.rust-lang.org/core/alloc/trait.GlobalAlloc.html) — официальный контракт интеграции глобального allocator; не задаёт OS-level policy по страницам, SMP, OOM и security.


## Планировщик, переключение контекста и x86-64 CPU state
- [Philipp Oppermann — Hardware Interrupts](https://os.phil-opp.com/hardware-interrupts/) — учебный материал по IDT, аппаратным прерываниям и таймерным событиям на x86-64; не является полной спецификацией APIC или SMP scheduler.
- [OSDev Wiki — Scheduling Algorithms](https://wiki.osdev.org/Scheduling_Algorithms) — обзор Round Robin, приоритетов и других моделей планирования; использовать как вводный справочник, сверять детали с архитектурными руководствами и тестами.
- [OSDev Wiki — Context Switching](https://wiki.osdev.org/Context_Switching) — обзор переключения контекста; архитектурные детали, ABI и FPU state проверять по Intel SDM/AMD APM.
- [Redox kernel](https://github.com/redox-os/kernel) — исследовать текущие структуры потоков, scheduler и context switch в Rust OS. Не переносить реализацию без проверки актуального upstream, лицензии, target и модели безопасности.
- [seL4 API documentation — Threads and Scheduling](https://docs.sel4.systems/projects/sel4/api-doc.html) — референс приоритетов, scheduling contexts и бюджетов процессорного времени; модель seL4 не копировать автоматически, сопоставлять с IPC и capability design Синицы.
- [Intel 64 and IA-32 Architectures Software Developer's Manual](https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html) и [AMD64 Architecture Programmer's Manual](https://www.amd.com/en/search/documentation/hub.html) — первичные источники для interrupt delivery, APIC/CPU state, XSAVE/XRSTOR и требований к context switch. Закреплять редакции, соответствующие поддерживаемым CPU.


## Синхронизация Rust, блокировки и ожидание
- [Rust Atomics and Locks — Mara Bos](https://github.com/m-ou-se/rust-atomics-and-locks) — учебный и практический референс атомарных операций, spinlocks, mutexes и memory ordering. Использовать для понимания и тестирования, не считать код автоматически пригодным для kernel/interrupt context.
- [parking_lot](https://github.com/Amanieu/parking_lot) — референс user-space блокировок и парковки потоков; зависит от окружения и не является готовым kernel primitive для no_std ядра.
- [Philipp Oppermann — Hardware Interrupts / Deadlocks](https://os.phil-opp.com/hardware-interrupts/#deadlocks) — пример deadlock при взаимодействии прерываний и блокировок, включая временное отключение прерываний.
- [Redox kernel](https://github.com/redox-os/kernel) — исследовать актуальные sync primitives, IRQ-safe locking и wait queues; перед заимствованием проверять upstream, target, лицензии и контекст использования.


## Межпроцессное взаимодействие и capability-based IPC
- [Xous Core](https://github.com/betrusted-io/xous-core) и [Xous Book](https://betrusted.io/xous-book/) — Rust microkernel с message passing и механизмами передачи/заимствования памяти; изучать модель сообщений и владения, не считать его API готовым ABI Синицы.
- [seL4 IPC and Notifications](https://docs.sel4.systems/projects/sel4/api-doc.html) — референс синхронного rendezvous через endpoints, notifications и capability-based доступ. Сопоставлять с собственными требованиями к очередям, scheduler и ABI.
- [Fuchsia Zircon kernel concepts](https://fuchsia.dev/fuchsia-src/concepts/kernel) — референс разделения каналов, сокетов, событий и объектов виртуальной памяти; проверять актуальные API и не переносить модель целиком.
- [Redox kernel](https://github.com/redox-os/kernel) — изучать user-space service model, schemes и системное взаимодействие; не считать URL-подобные schemes заменой capability-проверок на уровне IPC.
- Все перечисленные проекты — архитектурные референсы. Перед заимствованием кода проверить текущий upstream commit, лицензию, зависимости, unsafe boundaries и применимость к x86-64/no_std Синицы.

- [seL4 IPC tutorial](https://docs.sel4.systems/Tutorials/ipc.html) — точное описание синхронных Endpoint operations, Call/Reply, bounded message registers, передачи capabilities и условий fast path. Не путать synchronous endpoints с отдельными asynchronous Notification objects.
- [seL4 FAQ: IPC and Notifications](https://docs.sel4.systems/projects/sel4/frequently-asked-questions.html) — семантика notifications как coalescing bitset/binary-semaphore-like signals и их применение для синхронизации shared buffers.
- [Fuchsia Zircon fundamentals](https://fuchsia.dev/fuchsia-src/get-started/learn/intro/zircon) — обзор Channel, Event, Socket, Stream и FIFO; полезен для сравнения разных IPC transports, но не означает, что все эти типы объектов нужно переносить в kernel Синицы.

## Syscall ABI и user-space API
- [Redox relibc](https://github.com/redox-os/relibc) — Rust-реализация libc/POSIX слоя для Redox; изучать разделение libc, системных вызовов и user-space schemes. Это референс архитектуры, не готовая libc для Синицы.
- [Rust standard library platform abstraction layer](https://github.com/rust-lang/rust/tree/master/library/std/src/sys) — официальный исходный код платформенных реализаций std. Ссылка пользователя на rustreference.org не является upstream-исходником Rust; для porting research использовать официальный rust-lang/rust.
- [OSDev Wiki: SYSCALL](https://wiki.osdev.org/SYSCALL) — учебный обзор x86-64 SYSCALL/SYSRET; сверять детали с актуальными Intel SDM и AMD APM.
- [Intel Software Developer Manuals](https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html) и [AMD64 Architecture Programmer's Manual](https://www.amd.com/en/search/documentation/hub.html) — нормативные источники по MSR, syscall entry/exit, canonical addresses, paging и исключениям.
- [Xous Core](https://github.com/betrusted-io/xous-core) — исследовать минимальный syscall surface и типизированные сообщения как пример Rust microkernel; не переносить ABI без самостоятельного threat-model и проверки.


## User-space драйверы, IRQ и DMA/IOMMU
- [Redox OS drivers](https://github.com/redox-os/drivers) — важный Rust-референс пользовательских драйверов для микроядра Redox (включая разные классы накопителей, сети, USB и ввода). Изучать структуру служб, взаимодействие с ядром, текущую зрелость и аппаратное покрытие; не считать весь набор production-ready и не переносить код без аудита лицензии, зависимостей и unsafe.
- [rcore-os/virtio-drivers](https://github.com/rcore-os/virtio-drivers) — Rust/no_std референс VirtIO устройств, полезный для раннего QEMU прототипа block/net/gpu/input. Проверить текущий API, поддерживаемые версии VirtIO, лицензирование, DMA assumptions и границы unsafe; сам crate не предоставляет готовую модель изоляции Синицы.
- [seL4 API documentation](https://docs.sel4.systems/projects/sel4/api-doc.html) — изучить IRQHandler, I/O ports, device untyped/capability model и IOMMU-related APIs. API конкретной версии seL4 не является ABI Синицы; проверять документацию и конфигурацию платформы.
- [OSDev Wiki: PCI](https://wiki.osdev.org/PCI) — вводный материал по PCI configuration space, BAR и обнаружению устройств; для нормативных деталей использовать PCI-SIG specifications и документацию CPU/chipset.
- [Redox kernel](https://github.com/redox-os/kernel) — сопоставлять kernel primitives и модель передачи ресурсов user-space драйверам.
- Общие требования: MMIO mapping должен ограничиваться BAR и корректными memory attributes; IRQ forwarding должен учитывать mask/ack, level-triggered и MSI/MSI-X; DMA требует ownership protocol и, где доступно, IOMMU domain isolation. User-space не отменяет необходимости проверять драйверы, firmware и kernel boundary.

## Файловые системы, VFS и блочное хранение
- [RedoxFS](https://github.com/redox-os/redoxfs) — референс файловой системы Redox с Copy-on-Write; исследовать архитектуру, актуальный статус, recovery, лицензирование и фактическую реализацию заявленных функций. Не считать автоматически готовой ФС Синицы или предполагать наличие шифрования без проверки кода.
- [rust-fatfs](https://github.com/rafalh/rust-fatfs) — Rust-реализация FAT, кандидат для прототипирования и чтения FAT-томов; проверить актуальные no_std возможности, лицензию, unsafe и ограничения.
- [Fuchsia filesystem architecture](https://fuchsia.dev/fuchsia-src/concepts/filesystems/filesystems) — референс файловых протоколов, namespace и взаимодействия с файловыми серверами через IPC.
- [Redox syscall](https://github.com/redox-os/syscall) — референс системных схем/интерфейсов Redox; изучать разделение API и транспортов, не копировать ABI без собственного threat model.
- [OSDev Wiki: File Systems](https://wiki.osdev.org/File_Systems) — вводный обзор форматов; нормативные и format-specific решения сверять с первичными спецификациями.
- Требование Синицы: все FS parsers в изолированных user-space службах; root FS не исключение. VFS — capability-aware контракт/namespace routing. Шифрование, crash consistency, key management и формат системного тома выбираются отдельно после аудита и тестов.

## Ethereum ecosystem — exploratory reference only
- [Ethereum GitHub organization](https://github.com/ethereum) — большая экосистема независимых репозиториев, а не единый компонент ОС. Рассматривать отдельные проекты только при наличии конкретной задачи (например, криптографические примитивы, форматы сериализации, P2P/networking или инструменты разработчика). Блокчейн, EVM, consensus clients и cryptocurrency wallet не входят в базовую архитектуру ядра или файловой системы Синицы; включение любого компонента требует отдельного обоснования, аудита лицензии, зависимостей, безопасности и стоимости сопровождения.

## Результаты первичного аудита Ethereum ecosystem
Область: публичные репозитории и официальные материалы, релевантные архитектуре/безопасности ОС. Это первичный отбор, а не построчный аудит всех репозиториев организации: каталог слишком велик и включает продукты, протоколы и приложения, не относящиеся к ОС.

### Что может быть полезно как инженерный референс
- [ethereum/EIPs](https://github.com/ethereum/EIPs) — процесс версионируемых спецификаций, review, статусов и автоматической проверки документации. Полезен как пример governance для собственных RFC/ADR и ABI спецификаций. Это не библиотека для включения в ОС; ERC уже выделены в отдельный репозиторий.
- [ethereum/consensus-specs](https://github.com/ethereum/consensus-specs) — пример подробной спецификации протокола с разнесением по версиям/обновлениям и тестовыми материалами. Использовать как референс организации спецификаций и conformance tests, не переносить Ethereum consensus в ядро.
- [ethereum/EthLib](https://github.com/ethereum/EthLib) — формально проверяемые Ethereum primitives на Lean. Интересен как пример машинно-проверяемых определений и proofs. Не является готовой Rust-криптобиблиотекой или runtime компонентом; перенос доказательств требует понимания assumptions, theorem scope и связки с исполняемым кодом.
- [paradigmxyz/reth](https://github.com/paradigmxyz/reth) и [alloy-rs](https://github.com/alloy-rs) — внешние по отношению к организации ethereum проекты Rust. Reth — полноценный execution client, Alloy — библиотеки Ethereum/EVM-интеграции. Для Синицы могут быть полезны отдельные инженерные практики modularity, testing, serialization и P2P, но не как зависимости базовой ОС.
- [RustCrypto](https://github.com/RustCrypto) — не репозиторий Ethereum, но более прямой кандидат для исследования криптографических алгоритмов в Rust. Любой crate всё равно требует аудита лицензии, no_std/target compatibility, unsafe, side-channel properties, maintenance, test vectors и независимой проверки; наличие в RustCrypto не означает автоматического одобрения для disk encryption.

### Что не следует включать в базовую ОС
- [ethereum/go-ethereum](https://github.com/ethereum/go-ethereum) — полноценный Ethereum execution client на Go, с узловыми службами и JSON-RPC gateway; это приложение/сервис, не системная библиотека.
- [ethereum/consensus-specs](https://github.com/ethereum/consensus-specs) описывает blockchain consensus, а не планировщик процессов или consensus механизм ядра.
- [ethereum/ethash](https://github.com/ethereum/ethash) относится к алгоритму Ethash/историческому Proof-of-Work и не является криптографическим примитивом общего назначения для защиты ОС.
- EVM, blockchain state, wallets, staking, smart contracts, token standards и JSON-RPC не дают необходимой функции базовой ОС сами по себе. Они могут появиться только как отдельные приложения или developer tools с отдельным threat model.

### Вывод для Синицы
На текущем этапе ничего из Ethereum не добавляется в kernel, VFS, storage format, boot chain или mandatory dependencies. Заимствуем только проверяемые инженерные идеи: версионируемые спецификации, conformance tests, независимые реализации и явные протокольные границы. Для криптографии приоритетнее исследовать специализированные криптобиблиотеки и стандарты, а не целый blockchain client. Любая будущая интеграция должна иметь конкретный use case, измеримую пользу, license/dependency audit, no_std/target assessment и security review.

## Шифрование накопителей, KDF и управление ключами — исследовательские источники
- [NIST SP 800-38E — XTS-AES](https://csrc.nist.gov/pubs/sp/800/38/e/final) — стандартный референс посекторного шифрования для конфиденциальности данных на накопителях. XTS не обеспечивает аутентификацию данных или источника, не предотвращает rollback и не заменяет integrity layer.
- [NIST SP 800-132](https://csrc.nist.gov/pubs/sp/800/132/final) — рекомендации по derivation ключей из паролей для хранения данных; использовать для анализа параметров и threat model, не считать автоматическим выбором KDF.
- [RFC 9106 — Argon2](https://www.rfc-editor.org/rfc/rfc9106) — спецификация Argon2. Параметры памяти/времени и DoS implications для разблокировки требуют отдельной оценки.
- [cryptsetup / LUKS](https://gitlab.com/cryptsetup/cryptsetup) — референс формата, keyslots, recovery и инструментов. Не является готовой зависимостью или утверждённым форматом Синицы.
- [Linux kernel dm-crypt documentation](https://docs.kernel.org/admin-guide/device-mapper/dm-crypt.html) — референс блочного слоя шифрования; архитектуру Linux kernel не переносить автоматически.
- [Linux fscrypt documentation](https://docs.kernel.org/filesystems/fscrypt.html) — референс per-file/directory encryption и управления policy/key scopes; не означает выбор такого формата для Синицы.
- [RustCrypto](https://github.com/RustCrypto) — каталог Rust криптографических реализаций для исследования. Каждая зависимость требует проверки лицензии, maintenance, no_std/target, unsafe, side-channel properties, тест-векторов и независимого аудита.

Все ссылки — исследовательские референсы, не утверждённые зависимости и не принятые форматы. Конкретные cipher, integrity construction, KDF, key hierarchy, metadata format, recovery и anti-rollback остаются открытыми до отдельных решений и тестов.


## TPM 2.0, measured boot и recovery
- [Trusted Computing Group — TPM 2.0 Library Specification](https://trustedcomputinggroup.org/resource/tpm-library-specification/) — первичный нормативный источник по TPM 2.0 commands, PCR, policies, sealing и key objects. Перед реализацией закрепить конкретную редакцию спецификации и проверить поддержку целевого firmware/виртуальных платформ.
- [UEFI Forum — UEFI Specifications](https://uefi.org/specifications) — первичный источник по UEFI Secure Boot и boot services. Secure Boot (проверка подписей) и measured boot (измерения компонентов) — связанные, но разные механизмы; нельзя считать один эквивалентом другого.
- [Linux TPM documentation](https://docs.kernel.org/security/tpm/index.html) — инженерный референс взаимодействия ОС с TPM; Linux API и архитектуру не переносить автоматически.

Эти материалы — исследовательские источники. TPM 2.0 не выбран как обязательное оборудование и не обеспечивает доверенную загрузку без корректной цепочки измерения, политики обновлений и recovery.



### Keyslots, TPM unlock и trusted boot
- [LUKS2 On-Disk Format](https://gitlab.com/cryptsetup/LUKS2-docs) и [systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html) — референсы keyslots, credential enrollment, TPM2 и recovery UX. Не копировать формат/поведение без отдельного анализа on-disk semantics и threat model.
- [Trusted Computing Group — TPM 2.0 Library Specification](https://trustedcomputinggroup.org/resource/tpm-library-specification/) — нормативный источник по PCR, policy sessions, sealing и NV storage; закрепить конкретную редакцию перед реализацией.
- [UEFI Specifications](https://uefi.org/specifications) — источник для UEFI Secure Boot; проверка подписей и измеренная загрузка — разные механизмы, которые должны быть согласованы.
- [rust-tss-esapi](https://github.com/parallaxsecond/rust-tss-esapi) — Rust API wrapper над TSS/ESAPI; это не автоматически подходящий no_std ранний boot компонент. Проверить runtime/OS dependencies, license, unsafe, versioning и hardware coverage.
- [RustCrypto AEADs](https://github.com/RustCrypto/AEADs) и [RustCrypto traits](https://github.com/RustCrypto/traits) — кандидаты для исследования аутентифицированной обёртки ключевого материала. Конкретный AEAD, crate и no_std profile не выбраны.
- google/tpm2-rs — ссылка, зрелость и статус проекта требуют независимой проверки; не включать в зависимости по одной рекомендации.
- [ArchWiki dm-crypt](https://wiki.archlinux.org/title/Dm-crypt/Encrypting_an_entire_system), [systemd TPM2 documentation](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html) и [Pulse Security TPM bus interception analysis](https://pulsesecurity.co.nz/articles/TPM-sniffing) — вторичные инженерные материалы для threat-model review, не нормативные гарантии.

Никакой из перечисленных Rust crates не утверждён как зависимость. TPM bus interception зависит от конкретной платформы и реализации; TPM+PIN может повысить стойкость в отдельных сценариях, но не является универсальной защитой. Trusted boot требует проверяемого корня доверия, корректных измерений, подписанных обновлений и recovery. Anti-rollback с TPM NV требует отдельного анализа atomicity, monotonicity, failure recovery и replacement/reset.

## Аутентифицированное хранение, Merkle trees и CoW — DEC-017
- [Linux dm-verity documentation](https://docs.kernel.org/admin-guide/device-mapper/verity.html) — референс read-only block image verification: Merkle tree, проверка блоков по требованию и доверенный root hash. Корень должен быть аутентифицирован внешней boot/signature chain; один лишь хэш не является подписью.
- [Linux fs-verity documentation](https://docs.kernel.org/filesystems/fsverity.html) — file-level Merkle-tree integrity/authenticity для read-only файлов на read-write FS; полезно для сравнения с block-level verity и подписанием digest.
- [Linux dm-integrity documentation](https://docs.kernel.org/admin-guide/device-mapper/dm-integrity.html) — референс per-sector tags, journal/bitmap/direct режимов, crash atomicity и производственных компромиссов. Не переносить Linux implementation как готовый компонент.
- [Fuchsia verified boot](https://fuchsia.dev/fuchsia-src/concepts/security/verified-boot) и [Fuchsia BlobFS](https://fuchsia.dev/fuchsia-src/concepts/filesystems/blobfs) — исследовать цепочку доверия, проверку системных образов и Merkle/content-addressed storage. Уточнить текущую документацию и конкретные гарантии перед использованием как архитектурного образца.
- [BLAKE3 specification and implementation](https://github.com/BLAKE3-team/BLAKE3) — кандидат для benchmark и изучения tree hashing. Внутренняя параллельная tree construction BLAKE3 сама по себе не предоставляет готовый persistent Merkle proof format или storage authentication protocol.
- [RustCrypto AEADs](https://github.com/RustCrypto/AEADs) — кандидатный каталог AEAD реализаций. Изучить AES-GCM-SIV отдельно как nonce-misuse-resistant конструкцию; проверить актуальный crate, API, standard conformance, no_std/target, license, unsafe, maintenance и тест-векторы. Наличие crate не является approval.
- [RFC 8452 — AES-GCM-SIV](https://www.rfc-editor.org/rfc/rfc8452) — нормативный источник по AES-GCM-SIV и его nonce-misuse resistance. Это не отменяет AAD design, лимиты использования, freshness/anti-rollback и crash-consistency требований.
- [RedoxFS](https://github.com/redox-os/redoxfs) — исследовать CoW layout и recovery; не предполагать, что проект предоставляет production-grade authenticated encryption, пока код и документация не проверены.

Все перечисленное — исследовательские референсы. Не выбраны hash, AEAD, Merkle layout, CoW filesystem, root partition layout или Rust dependencies.


## Реакция на нарушения целостности и fault supervision — DEC-018
- [Linux dm-verity error handling](https://docs.kernel.org/admin-guide/device-mapper/verity.html) — референс режимов ignore/log, restart и panic при corruption/I/O error. Важно: режимы имеют несовместимые комбинации и restart требует защиты от циклов; logging mode может пропускать повреждённые данные и не подходит как production-политика Синицы.
- [Android Verified Boot — hashtree error handling](https://android.googlesource.com/platform/external/avb/+/android17-release/README.md) — референс выбора между EIO, restart, invalidate slot, managed restart/EIO и panic. Особенно полезна state machine, которая избегает бесконечного restart loop; не переносить Android partition model как готовое решение.
- [OpenZFS zpool failmode](https://openzfs.github.io/openzfs-docs/man/7/zpoolprops.7.html) — референс wait/continue/panic при catastrophic pool failure. Это политика отказа storage pool, а не криптографическая integrity policy; не смешивать потерю устройства с доказанной подменой данных.
- [seL4 Reference Manual](https://docs.sel4.systems/Info/Docs/seL4-manual-latest.pdf) — референс доставки fault сообщения exception handler и supervisor-based fault handling. Это не готовая модель файловой целостности и не утверждение, что capability revoke автоматически останавливает DMA.
- [Linux kernel DMA API](https://docs.kernel.org/core-api/dma-api.html) — справочный материал для проектирования DMA lifecycle; конкретный IOMMU/device quiesce contract Синицы должен быть определён отдельно.

Все источники — сравнительные инженерные референсы. Их режимы не копируются буквально; политика Синицы определяется DEC-018 и собственными threat model, capability model, recovery state machine и тестами.

## A/B updates, verified boot и Recovery — DEC-019
- [Android A/B system updates](https://source.android.com/docs/core/ota/ab) — референс inactive-slot updates, bootable/successful state и fallback. Использовать для изучения state machine, не копировать Android partition layout или boot-control ABI.
- [Android A/B implementation details](https://source.android.com/docs/core/ota/ab/ab_implement) — референс slot suffix, retry count, successful/unbootable state и управления активным слотом.
- [ChromiumOS Verified Boot](https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot/) — исследовать проверяемую цепочку загрузки и rollback protection; актуальность и конкретные TPM semantics проверять по текущим источникам перед проектированием.
- [RAUC basic concepts](https://rauc.readthedocs.io/en/latest/basic.html) — референс подписанных update bundles, slot groups и безопасного обновления embedded Linux; не переносить готовую реализацию без адаптации к микроядру.
- [Limine Secure Boot usage](https://github.com/limine-bootloader/limine/blob/v12.x/USAGE.md) — текущая документация описывает подпись EFI executable, enrolled config hash и проверку хэшей загружаемых файлов при активном Secure Boot. Это не доказывает наличие полноценного A/B manager, signed OS manifest или monotonic anti-rollback; проверять конкретный release/commit.
- [UEFI specifications](https://uefi.org/specifications) — первичный источник для Secure Boot variables и firmware boot services. Secure Boot, measured boot и OS anti-rollback — разные свойства.
- [TPM 2.0 Library Specification](https://trustedcomputinggroup.org/resource/tpm-library-specification/) — нормативный источник для NV indices, authorization policy и monotonic counter semantics; выбрать конкретную редакцию и проверить hardware behavior до реализации.
- [ed25519-dalek](https://docs.rs/ed25519-dalek/latest/ed25519_dalek/) — кандидат для проверки Ed25519 в Rust; текущая документация заявляет no_std при отключённых default features. Это не approval: проверить точную версию, backend/target, зависимости, strict verification, тест-векторы, unsafe, лицензию и аудит.
- [Linux dm-verity](https://docs.kernel.org/admin-guide/device-mapper/verity.html) — дополнительный референс проверки immutable image по Merkle tree; root digest должен быть аутентифицирован подписанным manifest/boot chain.

Все источники — исследовательские референсы. Не выбраны формат partition table/slot metadata, алгоритм подписи, Rust crate, anti-rollback implementation или окончательная recovery UX.

## Update Framework, цепочка доверия и подписание артефактов — DEC-020
- [The Update Framework (TUF) — specification](https://theupdateframework.github.io/specification/latest/) — основной нормативный референс для безопасного обновления: Root, Targets, Snapshot, Timestamp, threshold signatures, version/expiry checks, delegation, rollback/freeze/mix-and-match defenses. Перед реализацией закрепить точную редакцию спецификации и пройти её conformance tests.
- [TUF metadata roles](https://theupdateframework.io/docs/metadata/) — объяснение разделения ролей и назначения часто обновляемой короткоживущей Timestamp metadata. Timestamp помогает обнаружить freeze только при корректной оценке времени на клиенте.
- [TUF FAQ](https://updateframework.com/docs/faq/) — rationale для разделения Root, Snapshot и Timestamp и снижения ущерба при компрометации онлайн-ключа.
- [awslabs/tough](https://github.com/awslabs/tough) и [tough crate](https://docs.rs/tough/latest/tough/) — Rust реализация/библиотека для исследования. Текущая документация crate указывает ограничения: delegated roles и TAP 3, TAP 4 не поддерживаются в указанной версии. Поэтому нельзя считать её полной реализацией всех требуемых возможностей TUF без feature-by-feature проверки; dependency не утверждена.
- [GrapheneOS Verified Boot](https://grapheneos.org/features#verified-boot) и [GrapheneOS AVB integration](https://github.com/GrapheneOS/platform_external_avb) — практический референс verified boot, custom AVB key и rollback protection на поддерживаемом Android hardware. Это device-specific Android/AVB model, не универсальный рецепт для UEFI PC или TUF.
- [Foxboron/sbctl](https://github.com/Foxboron/sbctl) — reference tool для создания, enrollment и управления UEFI Secure Boot PK/KEK/db, а также проверки EFI файлов. Реализация написана на Go; полезна как UX/workflow reference, не как Rust dependency. Наличие команды enrollment не доказывает одинаковую поддержку всех firmware.
- [sigstore/sigstore-rs](https://github.com/sigstore/sigstore-rs) — ссылка из первичного предложения ведёт на экспериментальный Rust crate, который сам указывает, что API не считается стабильным до 1.0. Рассматривать только как исследовательский вариант подписи/проверки артефактов, не как замену TUF repository metadata или утверждённую зависимость.
- [Sigstore Rust workspace](https://github.com/sigstore/sigstore-rust) — отдельный Rust workspace для Sigstore bundle/sign/verify; оценивать независимо от sigstore-rs, не смешивать проекты и не утверждать без проверки release maturity, API, threat model и target support.
- [UEFI specifications](https://uefi.org/specifications) — первичный источник для PK/KEK/db/dbx и Secure Boot policy. Эти ключи не являются TUF root keys и не заменяют OS manifest verification.

Все перечисленные проекты — исследовательские референсы. Не выбраны алгоритм подписи, конкретный Rust crate, threshold value, срок Timestamp, trusted-time mechanism, custom-key UX или формат repository metadata сверх требования совместимости с принятой редакцией TUF.


## Сетевая архитектура — DEC-021
- [smoltcp](https://github.com/smoltcp-rs/smoltcp) и [API documentation](https://docs.rs/smoltcp/latest/smoltcp/) — кандидат на standalone/event-driven TCP/IP stack. Upstream перечисляет реализованные и отсутствующие функции; проверить нужный feature set, IPv6, DHCP, DNS, routing, fragmentation, socket semantics, fuzzing, license, dependencies и target. no_std/standalone дизайн не делает его готовой сетевой подсистемой ОС.
- [Arti](https://arti.torproject.org/), [arti-client API](https://docs.rs/arti-client/latest/arti_client/) и [Arti crate](https://docs.rs/crate/arti/latest) — кандидат для Tor user-space service. Документация описывает async streams и базовую stream isolation через isolated clients/IsolationToken; это не гарантия уникального exit IP на каждый поток и не готовая IPC-интеграция. Проверить release, runtime, bootstrap, DNS, bridges/PT, advisories и resource limits.
- [Redox OS networking](https://github.com/redox-os/netstack) и [Redox drivers](https://github.com/redox-os/drivers) — референсы user-space служб и драйверов; проверить актуальность конкретного netstack repository и его происхождение. Не считать сторонний fork Arti официальным upstream. Код не принимать без аудита.
- [Qubes OS networking](https://www.qubes-os.org/doc/networking/) и [architecture](https://doc.qubes-os.org/en/latest/developer/system/architecture.html) — референсы compartmentalization, driver domain и сетевых Firewall/Proxy domains. Гарантии Qubes опираются на Xen/VM isolation и не переносятся автоматически на процессы микроядра.
- [Fuchsia Netstack3 roadmap](https://fuchsia.dev/fuchsia-src/contribute/roadmap/2021/netstack3) — архитектурный референс user-space networking; документ roadmap исторический, поэтому проверять актуальную реализацию и интерфейсы.
- [Aya](https://aya-rs.dev/) и [Aya docs](https://docs.rs/aya/latest/aya/) — Rust toolkit для eBPF. eBPF-программы загружаются/исполняются внутри Linux kernel; Aya не является user-space packet filter и не переносится напрямую в собственное микроядро.
- [Arti stream isolation](https://docs.rs/arti-client/latest/arti_client/) — использовать для проверки реальной семантики circuit isolation; разделение потоков снижает некоторые риски связывания, но не предотвращает timing correlation, browser fingerprinting, login correlation и другие side channels.

Все источники — исследовательские референсы. Не выбраны обязательные crates, драйверы, протоколы, DNS resolver, VPN implementation или eBPF design.


## Графика и UI security — DEC-022
- [Redox Orbital](https://github.com/redox-os/orbital) — референс display server/window manager/compositor для Redox; изучать архитектуру и IPC, но не считать production security proof или обязательной зависимостью.
- [Smithay](https://github.com/Smithay/smithay) и [документация](https://docs.rs/smithay/latest/smithay/) — Rust building blocks для Wayland compositor: surfaces, buffer handling, input focus, rendering backends. Это не готовая ОС-графика и не полный compositor; оценивать std/runtime/backend dependencies и совместимость с собственным ABI.
- [Wayland protocol](https://wayland.freedesktop.org/) — референс модели клиентских поверхностей и compositor-mediated input; не переносить Linux/Unix fd и protocol ABI автоматически.
- [Qubes GUI virtualization](https://doc.qubes-os.org/en/latest/developer/system/gui.html) и [secure copy/paste](https://www.qubes-os.org/doc/CopyPaste/) — референсы GUI domain separation, security markers и explicit cross-domain clipboard. Гарантии Qubes опираются на его Xen/GUI domain architecture и не переносятся автоматически.
- [Fuchsia Flatland / Scenic](https://fuchsia.dev/fuchsia-src/concepts/ui/scenic) — референс композиции, сцен и управления графическими ресурсами; изучать актуальные API и lifecycle.
- [tiny-skia](https://github.com/linebender/tiny-skia) — кандидат на CPU-only 2D rendering; upstream указывает, что text rendering не входит в основной набор возможностей, поэтому нужен отдельный текстовый/font stack. Не утверждён как зависимость.
- [Slint](https://github.com/slint-ui/slint) — кандидатный UI toolkit для исследования; отдельно проверить runtime, target support, лицензирование, backend, dependencies и совместимость с ОС без готового стандартного userspace.

Все ссылки — исследовательские референсы/кандидаты. Никакая библиотека, протокол, GPU API или crate не утверждены для production.


## Аудио, realtime streaming и приватность микрофона — DEC-023
- [PipeWire design](https://docs.pipewire.org/page_design.html) — референс media graph, nodes, shared ringbuffers и policy для доступа к устройствам/потокам. PipeWire допускает узлы как внутри server process, так и в отдельных процессах; полезно как аргумент против догмы «всегда два процесса» или «каждый модуль — отдельный daemon».
- [Fuchsia audio driver streaming](https://fuchsia.dev/fuchsia-src/development/audio/drivers/streaming) и [RingBuffer API](https://fuchsia.dev/reference/fidl/fuchsia.hardware.audio/) — референсы shared VMO ring buffers, Start/Stop, позиционных уведомлений, размеров буфера, clock recovery и cache coherency. Обратить внимание: общая память требует строгого producer/consumer contract и корректной обработки DMA/cache.
- [Fuchsia audio driver architecture](https://fuchsia.dev/fuchsia-src/development/audio/drivers/architecture) — референс разных вариантов декомпозиции audio drivers, controller/codec/DAI и ring buffers; интерфейсы меняются, поэтому сверять актуальную документацию, не переносить deprecated StreamConfig APIs как новый дизайн.
- [VirtIO 1.4 Sound Device](https://docs.oasis-open.org/virtio/virtio/v1.4/virtio-v1.4.pdf) — нормативный референс виртуального PCM input/output device, control/event queues и shared-memory/message-based transport. Проверить поддержку выбранной версии в QEMU перед выбором для bring-up.
- [rtrb](https://github.com/mgeier/rtrb) — кандидат на wait-free SPSC ring buffer; upstream указывает no_std при отключении std, но требуется alloc. Проверить license, exact version, memory model, shared address-space assumptions, cross-process suitability и тесты; crate не утверждён.
- [ringbuf](https://github.com/agerasev/ringbuf) — исходная ссылка на Rust ringbuf; сравнить актуальный upstream/crate и точную семантику. Наличие lock-free API не доказывает пригодность для межпроцессной shared memory или real-time safety.
- [Qubes OS audio architecture](https://doc.qubes-os.org/en/latest/developer/system/audio.html) — референс изоляции аудиоустройств и разделения доменов. Гарантии зависят от Qubes/Xen device-domain model; переносить только проверенные принципы, не предполагать эквивалентность процессной изоляции.

Все ссылки — исследовательские референсы/кандидаты. Не утверждены PipeWire, cpal, rtrb, ringbuf, VirtIO-Sound, Intel HDA, USB Audio или конкретная частота дискретизации.


## ACPI и управление питанием — DEC-024
- [ACPI Specification 6.6](https://uefi.org/specifications) — нормативный источник по static tables, AML, processor power states, thermal management, sleep/wake, FADT/MADT и HW-reduced ACPI. Сверять конкретные версии и errata; поддержка ACPI firmware часто неполная или platform-specific.
- [rust-osdev/acpi](https://github.com/rust-osdev/acpi) — Rust workspace для статических ACPI таблиц и AML. Документация прямо отмечает, что no-allocator API ограничен поиском RSDP/перечислением таблиц, а расширенные функции и AML требуют alloc; это не доказательство готовности AML interpreter к изолированному user-space ABI или production firmware diversity. Кандидат, не зависимость.
- [aml crate](https://docs.rs/aml/latest/aml/) — AML interpreter candidate; документация описывает parsing DSDT/SSDT и вызов control methods. Требуются audit completeness, fuzzing, resource limits и capability-based operation broker.
- [Linux swap suspend documentation](https://www.kernel.org/doc/html/latest/power/swsusp.html) — референс временного ключа для шифрования hibernation image/swap и его уничтожения после успешного resume. Это не готовая схема для Синицы; нужно отдельно определить atomicity, failed resume, crash and key recovery.
- [ACPI sleep/wake specification](https://uefi.org/specs/ACPI/6.6/16_Waking_and_Sleeping.html) — S3/S4 entry/wake sequencing, AML control methods и hardware sleep registers.
- [ACPI sleep states definitions](https://uefi.org/specs/ACPI/6.6/02_Definition_of_Terms.html) — различия S3/S4/S5. Не считать, что все платформы поддерживают S3; учитывать modern S0 low-power idle/S0ix и firmware configuration.

Репозитории Redox drivers/acpid, Fuchsia power management и дополнительные Rust crates должны быть отдельно изучены по конкретным версиям перед внесением в approved dependencies. Никакой crate/threshold/state support не утверждён.


## Подсистема ввода — DEC-025
- [OASIS VirtIO 1.3, Input Device](https://docs.oasis-open.org/virtio/virtio/v1.3/csd01/virtio-v1.3-csd01.pdf) — нормативный transport/event model для виртуальных клавиатур, мышей и планшетов в QEMU; спецификация транспортирует события, но не определяет всю семантику ОС.
- [Linux Input subsystem documentation](https://docs.kernel.org/input/input.html) — полезная архитектурная модель разделения device drivers и event handlers; не копировать kernel-space placement Linux.
- [Wayland protocol documentation](https://wayland.freedesktop.org/docs/html/) — reference для seat, keyboard focus и compositor-mediated delivery; Wayland не является готовым security proof и его ABI не выбран.
- [USBGuard architecture](https://usbguard.github.io/) — reference для device authorization/default policy. USBGuard — Linux-specific implementation, не переносимая готовая подсистема и не защита от физического кейлоггера или устройства, уже доверенного пользователем.
- [rust-embedded-community/pc-keyboard](https://github.com/rust-embedded-community/pc-keyboard) — PS/2 scan-code parser candidate; проверить scan-code sets, license, no_std, malformed sequences and maintenance.
- [rcore-os/virtio-drivers](https://github.com/rcore-os/virtio-drivers) — VirtIO driver reference/candidate; проверить версию, license, unsafe, queue ownership and event semantics.
- [twitchyliquid64/usbd-hid](https://github.com/twitchyliquid64/usbd-hid) — USB HID crate reference; не считать автоматически готовым host-side parser для всех HID report descriptors.
- [kbvm](https://docs.rs/kbvm/latest/kbvm/) — XKB-compatible keyboard state machine candidate/reference; license, feature and integration audit required.

Ни один crate/driver/protocol extension не утверждён как обязательная зависимость. Проверять актуальную версию, upstream, license, no_std/alloc, unsafe, parser limits, fuzzing и совместимость с собственным ABI.


## Безопасность приложений — DEC-026
- [Fuchsia Component Framework — Capabilities](https://fuchsia.dev/fuchsia-src/concepts/components/v2/capabilities) — capability routing and declarative component requirements; reference, not a dependency or drop-in design.
- [Fuchsia — Introduction to components](https://fuchsia.dev/fuchsia-src/concepts/components/v2/introduction) — least-privilege component launch and component manager roles.
- [seL4 API documentation](https://docs.sel4.systems/projects/sel4/api-doc.html) — CSpace/CNode and capability operations reference; verify exact revocation semantics and kernel version before deriving requirements.
- [Capsicum: practical capabilities for UNIX](https://www.usenix.org/legacy/event/sec10/tech/full_papers/Watson.pdf) and [FreeBSD Capsicum](https://man.freebsd.org/cgi/man.cgi?query=capsicum) — capability-mode design, rights-limited descriptors and compatibility lessons.
- [Flatpak sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html) — application sandbox defaults and portal-mediated access.
- [XDG FileChooser portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html) and [Documents portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Documents.html) — selected-file access, persistence and revocable document permissions.
- [Xous OS](https://github.com/betrusted-io/xous-core) — Rust microkernel/service identifier and IPC design reference; SID/CID is not automatically equivalent to a full object-capability security model.

References are architectural study material only. No kernel ABI, Rust crate, manifest schema or third-party sandbox runtime is approved by DEC-026.



## Запуск и супервизия служб — DEC-027
- [Fuchsia Component Manager](https://fuchsia.dev/fuchsia-src/concepts/components/v2/component_manager) — reference для component lifecycle, capability routing и управления компонентами; не готовая архитектура для прямого копирования.
- [Erlang/OTP Design Principles — Supervision Trees](https://www.erlang.org/doc/system/design_principles.html) — стратегии перезапуска, supervision trees и изоляция отказов; применять идеи с учётом того, что OS services имеют аппаратные ресурсы, DMA и capability revocation.
- [Redox OS init](https://github.com/redox-os/init) — Rust-based init reference; проверять текущую реализацию, границы полномочий, конфигурацию, license и зрелость.
- [Oxide Hubris documentation](https://hubris.oxide.computer/reference/) — reference для supervisor/task faults и восстановления в embedded environment; модель ресурсов и аппаратная платформа отличаются от desktop OS.
- [systemd socket activation](https://www.freedesktop.org/software/systemd/man/latest/systemd.socket.html) — reference для отложенного запуска службы при наличии заранее созданного socket endpoint; не переносить POSIX socket semantics автоматически на capability IPC.
- [Fuchsia component lifecycle](https://fuchsia.dev/fuchsia-src/concepts/components/v2/lifecycle) — reference для start/stop/resolve lifecycle and component manager responsibilities.

Из этих проектов заимствуются отдельные принципы: декларативные контракты и capability routing (Fuchsia), ограниченные стратегии восстановления (Erlang/OTP), минимальный Rust init (Redox), supervisor-owned task lifecycle (Hubris), on-demand activation (systemd). Их security guarantees не считаются взаимозаменяемыми. Endpoint preservation не гарантирует безопасный replay in-flight requests; process restart не прекращает DMA; PID/service name не является authority. Ни один framework, crate, IPC ABI, manifest schema или restart threshold не утверждён DEC-027.


## Наблюдаемость, аудит и приватное журналирование — DEC-028
- [Fuchsia Diagnostics: Logs, Inspect and Archivist](https://fuchsia.dev/fuchsia-src/concepts/components/diagnostics) — полезная модель разделения log streams, volatile kernel debug buffer и user-space Archivist. Документация также показывает, что FIFO stores могут вытеснять записи разных компонентов; Синице нужны отдельные quotas/priorities для critical audit.
- [systemd Journal File Format](https://github.com/systemd/systemd/blob/main/docs/JOURNAL_FILE_FORMAT.md) — reference для append-oriented indexed journal и Forward Secure Sealing; не копировать формат/реализацию как готовую security guarantee.
- [systemd journald.conf — Seal=](https://www.freedesktop.org/software/systemd/man/latest/journald.conf.html) и [journalctl FSS options](https://www.freedesktop.org/software/systemd/man/latest/journalctl) — описание FSS, sealing/verification keys и компромисса между интервалом ключевой эволюции и CPU cost. Требуется отдельный анализ threat model и trust anchor.
- [Rust tracing](https://github.com/tokio-rs/tracing) / [tracing-core no_std configuration](https://docs.rs/tracing-core/latest/tracing_core/) — structured instrumentation reference. no_std configuration of tracing-core still requires liballoc; это не означает пригодность полного tracing stack для раннего ядра без allocator.
- [Rust log crate](https://github.com/rust-lang/log) — минимальный logging facade candidate/reference; no_std/target/allocator/formatting and concurrency must be audited for the exact version and integration.
- [OpenTelemetry specification](https://opentelemetry.io/docs/specs/) — reference for metrics/traces/log data models and context propagation; not an endorsement of automatic export or network telemetry.
- [Whonix documentation](https://www.whonix.org/wiki/Advanced_Documentation) — privacy-oriented operational reference; конкретная logging policy must be checked against current docs and not treated as an OS security proof.

Ни Fuchsia Archivist, systemd journal/FSS, OpenTelemetry, tracing/log crates или Whonix policy не утверждены как зависимости/готовые компоненты. Требуется проверять версии, лицензии, allocator/no_std requirements, unsafe, concurrency, storage behavior, privacy defaults и соответствие собственным IPC/capability boundaries.


## Пакетная система и неизменяемые приложения — DEC-029
- [Fuchsia Software Delivery](https://fuchsia.dev/fuchsia-src/get-started/learn/intro/packages) и [Fuchsia Packages](https://fuchsia.dev/fuchsia-src/concepts/packages/package) — package tree, metadata FAR, content-addressed BLOBs, TUF repositories, package resolver и on-demand delivery; референс, не готовая спецификация Синицы.
- [Fuchsia BlobFS](https://fuchsia.dev/fuchsia-src/concepts/filesystems/blobfs) — immutable, content-addressable, verified blobs and GC design. Его Merkle algorithm не следует автоматически заменять BLAKE3.
- [OSTree overview](https://ostreedev.github.io/ostree/introduction/) и [atomic upgrades](https://github.com/ostreedev/ostree/blob/main/docs/atomic-upgrades.md) — content-addressed object store, immutable trees, atomic deployments and rollback; OSTree дополняет package manager.
- [Nix — How Nix Works](https://nixos.org/guides/how-nix-works/) — store paths, dependency isolation and reproducible-build reference.
- [TUF metadata roles](https://theupdateframework.io/docs/metadata/) — Root/Targets/Snapshot/Timestamp, delegated roles, target hashes/lengths and metadata expiration.
- [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) — candidate for benchmarking/content digest, not approved.
- [awslabs/tough](https://github.com/awslabs/tough) — Rust TUF candidate already noted in DEC-020; verify exact release and delegated-role profile.

Fuchsia FAR/BlobFS, OSTree, Nix, BLAKE3, Ed25519, tough and any dependency solver are references/candidates only. No package format, algorithm or dependency approved by DEC-029.


## Сборка и supply-chain security — DEC-030
- [cargo-xtask](https://github.com/matklad/cargo-xtask) — project-local Rust task orchestration pattern; optional convention, not an official Cargo feature or security boundary.
- [Reproducible Builds](https://reproducible-builds.org/docs/) and [SOURCE_DATE_EPOCH specification](https://reproducible-builds.org/specs/source-date-epoch/) — timestamp normalization, archive metadata, paths and build-environment determinism. SOURCE_DATE_EPOCH must derive reproducibly from source/packaging inputs; setting it to zero is not a universal fix.
- [SLSA Build requirements](https://slsa.dev/spec/v1.2/build-requirements) and [SLSA getting started](https://slsa.dev/how-to/get-started) — provenance completeness/authenticity/accuracy and hardened builder requirements. SLSA level is an achieved property of platform and workflow, not a label to self-assign.
- [RustSec Advisory Database](https://rustsec.org/) — advisories consumed by cargo-audit/cargo-deny; database coverage does not prove a crate is safe.
- [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) — dependency/license/source/advisory policy checks.
- [cargo-vet](https://github.com/mozilla/cargo-vet) — supply-chain audit records and trust policy for dependencies; complementary to vulnerability scanning.
- [Rust 2024 unsafe_op_in_unsafe_fn](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html) — requires explicit unsafe blocks within unsafe functions; does not eliminate unsafe or prove soundness.
- [Writing an OS in Rust — Testing](https://os.phil-opp.com/testing/) — QEMU test transport and custom test framework reference; adapt to Titmouse architecture and current implementation stage.

cargo xtask, Nix, containers, cargo-deny, cargo-vet, cargo-audit, cargo-geiger, QEMU test harness and SLSA are candidates/references. No exact toolchain, build platform, SBOM format, provenance format, SLSA level or release signing implementation is approved by DEC-030.

## Модель угроз и security engineering — DEC-031
- [Qubes OS — Security Design Goals and Non-Goals](https://doc.qubes-os.org/en/latest/developer/system/security-design-goals.html) — пример явного разделения целей, предположений и ограничений; архитектура Qubes основана на Xen/VM isolation и не эквивалентна Titmouse microkernel process isolation.
- [GrapheneOS — Features](https://grapheneos.org/features) — reference для layered hardening/privacy controls; мобильная платформа и hardware assumptions отличаются.
- [Whonix — Advanced Documentation / Threat Model](https://www.whonix.org/wiki/Documentation) — privacy threat model и принудительная Tor routing reference; не доказывает, что Titmouse Network Broker реализует те же гарантии.
- [Tails — Design and security](https://tails.net/doc/advanced_topics/cold_boot_attacks/) — amnesic/live-system operational reference; не переносить обещания forensic erasure без анализа RAM, swap, firmware, device buffers и storage.
- [OWASP Threat Modeling](https://owasp.org/www-community/Threat_Modeling) — методика выявления assets, threat actors, attack surfaces, trust boundaries и mitigations.
- [NIST SP 800-160 Vol. 1](https://csrc.nist.gov/pubs/sp/800/160/v1/r1/final) — systems security engineering lifecycle, requirements and assurance reference.

Эти проекты и документы используются как методические референсы, не как доказательство эквивалентной безопасности и не как автоматически одобренные зависимости. Модель Titmouse и остаточные риски определены в THREAT_MODEL.md.

## Доверенное время и разрешение конфликтов — DEC-049/050
- [RFC 10049 — Roughtime](https://www.rfc-editor.org/rfc/rfc10049.html) — Experimental RFC (October 2026): authenticated rough time, nonce-bound responses, multi-server causal measurement and cryptographic malfeasance reports. Experimental, not Standards Track; server-list governance and adjudication policy are outside protocol scope.
- [RFC 8915 — Network Time Security (NTS) for NTP](https://www.rfc-editor.org/rfc/rfc8915.html) — Standards Track mechanism for TLS-based key establishment and authenticated/encrypted NTP extension fields, replay prevention and request-response consistency. Does not prove server clock correctness or source independence; basic time data is not inherently confidential.
- [RFC 5905 — NTPv4](https://www.rfc-editor.org/rfc/rfc5905.html) — NTPv4 protocol and clock selection/cluster algorithms, including Marzullo-derived interval selection. Algorithmic assumptions and independent-source requirements must be evaluated; not a general BFT trust system.
- [Whonix — Time Attacks](https://www.whonix.org/wiki/Time_Attacks) and [sdwdate](https://www.whonix.org/wiki/Sdwdate) — practical time manipulation, Tor-friendly synchronization and privacy references; not normative Titmouse protocols.

These references inform DEC-049/050 only. No time protocol, server list, cryptographic algorithm, trust quorum or implementation dependency is approved by their inclusion.

 
## Управление реестром доверенных серверов времени — DEC-051
- [TUF Specification — Metadata Roles](https://theupdateframework.io/docs/metadata/) — роли Root/Targets/Snapshot/Timestamp и delegated roles; использовать как reference для ограниченного делегирования, versioning и expiry. Не считать стандартный набор ролей готовой политикой Time Authority.
- [TUF Specification](https://theupdateframework.io/specification/latest/) — нормативная модель metadata signatures, delegation, version/expiry и rollback/freeze protections. Конкретный metadata layout и threshold для Titmouse остаются открытыми.
- [RFC 9162 — Certificate Transparency Version 2.0](https://www.rfc-editor.org/rfc/rfc9162.html) — дополнительный reference по append-only transparency logs и consistency proofs; inclusion/consistency не доказывают истинность registry entry или полномочия исходного подписанта.

Эти источники дополняют DEC-051. TUF и transparency logs не заменяют Offline Root, независимую authorization identity, Witness independence analysis или локальную anti-rollback policy.


 
## Экстренная заморозка Time Authority — DEC-052
- [TUF Specification](https://theupdateframework.github.io/specification/latest/) — основной reference для делегированных ролей, threshold, version/expiry и отзыва делегирования через metadata родительской роли. TUF не задаёт автоматически emergency-freeze протокол Titmouse; terminating delegation управляет поиском target metadata, а не является механизмом экстренной блокировки ключа.
- [NIST SP 800-57 Part 1 Rev. 5, §7.3 и §8.3.5](https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-57pt1r5.pdf) — состояния ключей, временное suspension при расследовании подозрения и key revocation. При подозрении на компрометацию даже проверка старых подписей требует осторожности; NIST не предписывает конкретную модель полномочий Titmouse.
- [RFC 9019 — A Firmware Update Architecture for Internet of Things](https://www.rfc-editor.org/rfc/rfc9019.html) — архитектура firmware update и trust anchors/authorization policies в контексте обновлений IoT. Это полезный смежный reference, но не спецификация делегированного Time Authority freeze/revoke.
- [RFC 9943 — An Architecture for Trustworthy and Transparent Digital Supply Chains](https://www.rfc-editor.org/rfc/rfc9943.html) — SCITT architecture для подписанных supply-chain statements, transparency services и receipts. Поддерживает auditability/traceability, но не определяет управление жизненным циклом Time Authority или универсальный механизм отзыва statements.
- [RFC 10103 — SCITT Reference APIs](https://www.rfc-editor.org/rfc/rfc10103.html) — API взаимодействия с SCITT Transparency Services. Это интерфейсный документ; он не задаёт Root/Time Authority governance или процедуру аварийной заморозки.

Эти документы — исследовательские ориентиры с разной областью применимости. Ни один не заменяет DEC-043, DEC-047…DEC-051 и собственную policy Titmouse OS.


 
## Компрометация Emergency Root — DEC-053
- [NIST SP 800-57 Part 1 Rev. 5, §7.3 and §8.3.5](https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-57pt1r5.pdf) — key suspension при подозрении на компрометацию, ограничения на использование ключа в период suspension и emergency revocation. Это key-management guidance, а не готовая архитектура локального карантина Titmouse.
- [NIST SP 800-53 Rev. 5, AC-6 and IR-4](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-53r5.pdf) — least privilege, защита security functions, incident handling, containment, eradication, recovery и evidence handling. Это каталог организационных/системных контролей, не протокол ключевой ротации.
- [TUF Specification — Root Metadata and Key Management](https://theupdateframework.github.io/specification/latest/) — threshold signatures, offline Root role, последовательная ротация Root metadata и отзыв/замена ключей ролей. Применяется как reference к Offline Root governance; TUF не определяет Emergency Root incident policy Titmouse.
- [RFC 9943 — SCITT Architecture](https://www.rfc-editor.org/rfc/rfc9943.html) — подписанные statements, transparency receipts и аудируемость/обнаружение equivocation. Сам RFC прямо оставляет стратегии отзыва скомпрометированных ключей вне своей области.
- [RFC 10103 — SCITT Reference APIs](https://www.rfc-editor.org/rfc/rfc10103.html) — REST API регистрации signed statements и получения receipts. Это интерфейс Transparency Service, не механизм авторизации emergency commands или Root rotation.

Эти источники дополняют DEC-053, но не заменяют DEC-043, DEC-047…DEC-052 и собственную policy Titmouse OS.

 
## Offline trust catch-up — DEC-054
- [The Update Framework (TUF) Specification — Update the root role](https://theupdateframework.github.io/specification/latest/index.html#update-root) — клиент получает промежуточные Root metadata последовательно; каждый N+1 проверяется threshold ключей текущего Root и нового Root, а версия должна быть ровно следующей. После цепочки проверяются expiry/freeze и связанные metadata. TUF — ориентир для Root chaining, но не спецификация Security Epoch/TPM protocol Titmouse.
- [Uptane Standard 2.1.0](https://uptane.org/docs/latest/standard/uptane-standard) — архитектура подписанных update repositories и проверок ECU metadata. Полезен для intermittently connected устройств, но сам по себе не задаёт полный перенос Root/Recovery/Time trust state Titmouse.
- [Uptane PURE-2 — Offline Updates](https://uptane.org/enhancements/pures/pure2) — отдельная Offline-update metadata role и подписанные metadata для комплектов обновлений на переносных носителях. Референс для removable-media bundle, не готовый Trust Catch-Up protocol.
- [C2SP tlog-checkpoint](https://c2sp.org/tlog-checkpoint) — формат подписанного transparency checkpoint с log origin, tree size и root hash; запрещает журналу подписывать несовместимые checkpoints.
- [C2SP tlog-proof](https://c2sp.org/tlog-proof) — переносимый offline-verifiable proof с checkpoint, Merkle inclusion proof и опциональными Witness cosignatures. Состав и требуемый кворум Witness определяются локальной policy; inclusion proof не заменяет consistency proof между сохранённым и новым checkpoint.
- [NIST SP 800-57 Part 1 Rev. 5](https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-57pt1r5.pdf) — общий reference по жизненному циклу ключей, компрометации, приостановке и отзыву. Не определяет конкретный TUF catch-up или универсальный offline revocation protocol.

Эти источники дополняют DEC-054 и не заменяют DEC-039/040, DEC-047…DEC-053 и freshness policy DEC-049/050.


## Потеря и повторная привязка TPM — DEC-055
- [TCG TPM 2.0 Library Specification](https://trustedcomputinggroup.org/resources/documents/tpm-library-specification) — актуальная страница TCG с опубликованными частями TPM 2.0 Library; использовать применимые Part 1/2/3 и errata. TPM2_Clear затрагивает TPM hierarchies, seeds, authorization state, objects и определённые NV indices; точные последствия зависят от атрибутов и платформенного профиля.
- [TCG EK Credential Profile for TPM Family 2.0, Level 0, Version 2.7](https://trustedcomputinggroup.org/resources/documents/http-trustedcomputinggroup-org-wp-content-uploads-tcg-ek-credential-profile) — профиль EK credential/X.509 и утверждений о происхождении/свойствах TPM. EK credential не подтверждает целостность всей материнской платы, firmware или boot chain; проверка требует доверенной issuer chain и revocation policy.
- [TCG PC Client Platform TPM Profile for TPM 2.0](https://trustedcomputinggroup.org/resource/tcg-pc-client-platform-tpm-profile-for-tpm-2-0/) — platform-specific constraints и требования к TPM для PC Client; конкретная версия должна быть pinned при реализации.
- [systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html) — практический референс отдельных TPM2, passphrase и recovery key enrollments, PCR binding и slot lifecycle. Не переносить его формат/API напрямую.
- [NIST SP 800-193 — Platform Firmware Resiliency Guidelines](https://csrc.nist.gov/pubs/sp/800/193/final) — принципы Protection, Detection, Recovery и отдельные Root of Trust for Update/Detection/Recovery. Не является протоколом TPM re-binding Titmouse.

Эти источники дополняют DEC-055 и не заменяют DEC-038…040, DEC-044…047, DEC-054 и собственную platform qualification policy Titmouse OS.

- [TCG TPM 2.0 Library Part 1: Architecture, Version 185 (March 2026)](https://cdn.trustedcomputinggroup.org/production/Trusted_Platform_Module_2_0_Library_Part_1_Architecture_Version_185_pub_2a3392dc49.pdf) — раздел 34.2.6.3 описывает NV Counter Index: счётчик изменяется через TPM2_NV_Increment; при первом increment значение инициализируется с учётом наибольшего значения счётчика с тем же Name за время жизни TPM. Новый TPM поэтому не получает автоматически прежнее значение и не должен предполагаться равным нулю.
- [TCG TPM 2.0 Library Part 3: Commands, Version 185 (March 2026)](https://cdn.trustedcomputinggroup.org/production/Trusted_Platform_Module_2_0_Library_Part_3_Commands_Version_185_pub_87a5c10230.pdf) — раздел 24.6 описывает TPM2_Clear и затрагиваемые объекты/NV indices; раздел 31.8 определяет TPM2_NV_Increment. Использовать точную актуальную версию и применимые errata при реализации.

## Rust toolchain, bare-metal development и документация ядра

Эти официальные материалы Rust — нормативные справочники по языку, compiler/Cargo/tooling и библиотечным API. Они дополняют x86-64/OS-specific источники выше, но не заменяют Intel SDM, AMD APM, Limine Protocol, System V AMD64 ABI и собственные контракты Titmouse OS.

### Bare-metal Rust и `no_std`

- [The Embedded Rust Book](https://doc.rust-lang.org/stable/embedded-book/) — практические принципы bare-metal Rust: `no_std`, cross-compilation, memory-mapped peripherals, interrupts, HAL-подход, безопасные обёртки над аппаратным доступом и разделение платформенно-зависимого кода. **Ограничение применимости:** примеры книги в основном используют ARM Cortex-M/STM32F3DISCOVERY и Rust 2018; это не руководство по x86-64 long mode, UEFI/Limine, GDT/IDT, paging или PC chipset. Переносить идеи безопасной организации кода, но не копировать ARM-регистры, ABI, startup/runtime или interrupt model в Titmouse.
- [The Embedonomicon](https://docs.rust-embedded.org/embedonomicon/) — дополнительный углублённый reference по созданию `no_std` bare-metal application, linker scripts, layout и ABI boundary. Его примеры и runtime ориентированы на Cortex-M; применять как материал по общим механизмам Rust/linker, не как архитектурную спецификацию Синицы.

### Компилятор и target

- [The rustc Book](https://doc.rust-lang.org/rustc/index.html) — официальный справочник по использованию `rustc`, его аргументам, targets и codegen options. **Это руководство по интерфейсу компилятора, а не исчерпывающий учебник по внутреннему устройству/архитектуре rustc.**
- [rustc — Platform Support](https://doc.rust-lang.org/rustc/platform-support.html) — список target triples и гарантий Tier 1/2/3. В текущей upstream-таблице `x86_64-unknown-none` указан как **Tier 2 without host tools**, с поддержкой только `no_std`; статус target может изменяться. Это не гарантия корректности ядра Titmouse: каждый релиз проверяется закреплённым toolchain, реальной сборкой, ELF inspection и QEMU/железными тестами.
- [rustc — Codegen Options](https://doc.rust-lang.org/rustc/codegen-options/index.html) — справочник `-C` options, в том числе `code-model=kernel`, `relocation-model`, `linker`, `linker-flavor`, `no-redzone`, `panic`, оптимизации и debug info. Не добавлять флаги по одному факту их существования: сверять допустимость и поведение с target и закреплённым компилятором.
- [rustc — Command-line Arguments](https://doc.rust-lang.org/rustc/command-line-arguments.html) — `--target`, `--cfg`, `--check-cfg`, linker-related и другие CLI параметры.
- [rustc — Custom Targets](https://doc.rust-lang.org/rustc/targets/custom.html) — custom target JSON и его нестабильность. В Titmouse сейчас используется встроенный `x86_64-unknown-none`; custom target не вводить без отдельной необходимости и version pinning.

### Cargo, workspace и воспроизводимая сборка

- [The Cargo Book](https://doc.rust-lang.org/cargo/index.html) — официальный источник по Cargo package/workspace model, dependency resolution, manifests, profiles, configuration и командам.
- [Cargo — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html) — общие команды workspace, root manifest, единый `Cargo.lock`, общий target directory и правила размещения workspace-level settings.
- [Cargo — Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) — `dev`/`release` и custom profiles, оптимизация, debug info, overflow checks и panic strategy. `panic = "abort"` в профилях Titmouse уже задан; изменения проверять на совместимость с тестами и отдельными host tools.
- [Cargo — Dependency Resolution and Lock File](https://doc.rust-lang.org/cargo/reference/resolver.html) — как resolver выбирает версии и использует `Cargo.lock`; `--locked`/ `--frozen` предотвращают неявное обновление lockfile во время проверок.
- [Cargo — Configuration](https://doc.rust-lang.org/cargo/reference/config.html) — `.cargo/config.toml`, target-specific linker/runner/rustflags, rustdoc flags и конфигурация сборки.
- `cargo xtask` уже внесён выше в раздел «Сборка и supply-chain security — DEC-030»: это проектный паттерн orchestration, **не встроенная функция Cargo**. Не дублировать его как отдельную Cargo feature.

### Rust Editions и unsafe boundaries

- [The Rust Edition Guide](https://doc.rust-lang.org/edition-guide/index.html) — официальное описание edition changes и migration. Для Titmouse особенно важна редакция 2024, уже закреплённая в корневом `Cargo.toml`.
- [Rust 2024 — Unsafe attributes](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-attributes.html) — `no_mangle`, `export_name` и `link_section` в Edition 2024 записываются как `#[unsafe(...)]`; unsafe здесь означает обязанность автора обеспечить уникальность символов и корректность linker/section assumptions.
- [Rust 2024 — Unsafe extern blocks](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-extern.html) — `extern` blocks должны быть объявлены как `unsafe extern`; корректность signatures, ABI и safety contract остаётся ответственностью автора.
- [Rust 2024 — unsafe_op_in_unsafe_fn](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html) — explicit unsafe blocks внутри unsafe functions; ссылка уже присутствует выше в разделе DEC-030, повторно не добавляется.

### `core`, `alloc`, `std` и низкоуровневые API

- [Rust Standard Library — `std`](https://doc.rust-lang.org/std/index.html) — полный каталог стандартной библиотеки и платформенных abstractions. `std` не является библиотекой ядра: filesystem, networking, threads, process и другие возможности требуют реализации OS/platform support. Для будущего user-space это справочник по Rust API, а не готовый системный ABI Titmouse.
- [Rust Core Library — `core`](https://doc.rust-lang.org/core/) — фундаментальные типы и language/runtime primitives без зависимости от ОС, libc или heap allocator. Это базовая библиотека для kernel `#![no_std]`; сама по себе она не предоставляет heap allocation, I/O или полноценную OS concurrency abstraction.
- [Rust Allocation and Collections Library — `alloc`](https://doc.rust-lang.org/alloc/) — heap-backed коллекции и smart pointers для `no_std` crates. Фактическое выделение памяти требует корректно подключённого global allocator и определённой политики OOM; наличие `alloc` не создаёт heap и не решает вопросы page allocation, locking, SMP или memory isolation.
- [`core::ptr::read_volatile`](https://doc.rust-lang.org/core/ptr/fn.read_volatile.html) — контракт volatile MMIO/read operations. Volatile предотвращает определённые compiler elisions/reorderings для externally observable accesses, но **не является atomic operation, memory barrier или механизмом межъядерной синхронизации**. Safety и аппаратная семантика адреса/регистра должны быть доказаны отдельно.
- [`core::mem::offset_of!`](https://doc.rust-lang.org/core/mem/macro.offset_of.html) — вычисление byte offset поля. Для ABI/boot protocol structures явно задавать подходящий `repr(C)`/другой гарантированный layout и проверять size/alignment/offset; обычный Rust type layout не следует считать стабильным между компиляциями.
- [`core::sync::atomic`](https://doc.rust-lang.org/core/sync/atomic/index.html) — атомарные типы и memory ordering. Проверять доступность нужной ширины атомиков для target/CPU и выбирать ordering по доказанному протоколу; атомики не заменяют scheduler, interrupt masking или SMP locking policy.
- [`core::alloc::GlobalAlloc`](https://doc.rust-lang.org/core/alloc/trait.GlobalAlloc.html) — контракт глобального allocator. Ссылка уже есть в разделе «Heap allocators и динамическая память ядра»; здесь не дублируется. Trait не определяет физическое управление страницами, ownership, OOM policy, zeroing, quotas или синхронизацию ядра.

### Генерация документации API

- [The rustdoc Book](https://doc.rust-lang.org/rustdoc/index.html) — генерация API documentation из Rust crate и Markdown, настройка rustdoc и doctests.
- [rustdoc — Documentation Comments and `#[doc]`](https://doc.rust-lang.org/rustdoc/write-documentation/the-doc-attribute.html) — различие outer `///` и inner `//!` comments, crate-level docs и управление выводом документации.
- [rustdoc — Documentation Tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html) — выполнение Rust-примеров из документационных комментариев как тестов. Для kernel/no_std API явно отделять host-testable примеры от примеров, требующих target-specific окружения, hardware или собственного test harness.
- `cargo doc` — штатная интеграция Cargo/rustdoc для генерации документации workspace; применять к публичным и внутренним API по мере стабилизации контрактов, не считать сгенерированный HTML заменой архитектурным документам.

### Правила применения этих источников в Titmouse

1. **Toolchain pin имеет приоритет над плавающей документацией.** В текущем репозитории `rust-toolchain.toml` закрепляет Rust **1.100.1**, target `x86_64-unknown-none`, компоненты `rustfmt` и `clippy`. Проверять CLI и поведение именно этим компилятором; текущие страницы `stable` могут описывать более новую версию.
2. **Проверять доступность API по MSRV/toolchain.** Наличие API в текущей документации `core/std/alloc` не доказывает, что оно доступно в Rust 1.100.1 или для выбранного target. Использовать `rustc --version`, `rustc -C help`, `rustc --print target-list`, target-specific `cfg`, build/tests и rustdoc закреплённого toolchain.
3. **Разделять compiler contract и hardware contract.** Rust docs описывают язык, memory model, compiler options и библиотечные API; x86-64 instructions, paging, interrupt delivery, cache attributes, DMA и device registers проверять по первичным hardware specifications.
4. **Не считать `volatile` синхронизацией, `unsafe` доказательством корректности или `GlobalAlloc` полноценным memory manager.** Каждый unsafe boundary документировать с предусловиями, инвариантами, ownership и тестами.
5. **Никакой зависимости не одобряется автоматически.** Упоминание crate/API в каталоге не является решением о включении в kernel. Для каждой зависимости отдельно проверить версию, MSRV, target/no_std support, unsafe surface, лицензию, maintenance, transitive dependencies и security posture.

