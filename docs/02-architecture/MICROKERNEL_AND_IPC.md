# Микроядро, IPC и границы доверия

Статус: начальная архитектурная гипотеза, не спецификация ABI и не готовая реализация.

## Уровень ядра
Предполагаемые обязанности: изоляция адресных пространств и отображение страниц; планирование потоков; обработка исключений и прерываний; минимальный syscall ABI; IPC endpoints/channels; выдача, ограничение, делегирование и отзыв capabilities. Ядро не реализует прикладную политику Tor, фильтрацию рекламы, антивирусную проверку, UI или Windows API.

Физический менеджер памяти первой версии использует Bitmap Allocator. Подробные требования к учёту физических фреймов, zero-on-allocation, API, тестам и будущему DMA-пулу вынесены в [PHYSICAL_MEMORY.md](PHYSICAL_MEMORY.md). Потребители не должны зависеть от внутренней реализации bitmap.

## Системные службы user-space
Кандидаты: supervisor/process manager; драйверные серверы; сетевой стек и policy/firewall service; DNS resolver; Tor service на базе Arti; файловые системы; графический сервер/композитор; Windows Compatibility Subsystem; службы безопасности и обновлений. Службы получают только минимально необходимые capabilities.

## IPC
Нужно определить синхронные/асинхронные сообщения, короткие сообщения, передачу страниц памяти через copy/lend/remap, проверку структур и размеров, backpressure, таймауты, отмену, смерть сторон, deadlock prevention, ABI versioning и аудит полномочий. Не передавать приложениям произвольные физические адреса. Права на память выдаются через проверяемые объекты/handles и отображаются с явными правами.

## Сеть и Tor: fail-closed

### DEC-021 — сетевые службы и Network Broker
Сеть строится как user-space подсистема с обязательным Network Broker. Драйверы адаптеров, пакетный I/O, TCP/IP/DNS и Tor/VPN могут быть разделены на отдельные службы; их число определяется угрозами, отказными доменами и измерениями, а не правилом «один протокол — один процесс». Broker выдаёт capabilities на сетевые операции и задаёт профиль маршрута. Прямой доступ приложения к нижележащему стеку/устройству запрещён по умолчанию.

Tor-only — системная политика, а не настройка приложения: direct egress и обходной DNS блокируются независимо от поведения клиента; при отказе Tor или policy enforcement соединение закрывается без fallback. Arti остаётся кандидатом. Stream isolation не гарантирует отдельный exit node для каждого приложения. Shared-memory ring buffers допустимы после формализации ownership, quotas, backpressure и revocation; zero-copy не является требованием первой версии. Raw sockets, ICMP, IPv6, локальная сеть, DNS и WebRTC-пути требуют явной политики и тестов. Подробности — [NETWORK_ARCHITECTURE.md](NETWORK_ARCHITECTURE.md).

Arti — кандидат на отдельный Tor user-space service. Само наличие Tor-клиента не гарантирует, что приложения не смогут открыть прямое соединение. Для режима «только через Tor» нужны маршрутизация через сетевой broker, запрет прямого исходящего трафика для выбранной группы процессов на уровне сетевой политики, DNS без обходного канала, блокировка неподдерживаемых путей, fail-closed при падении Tor-службы, тесты DNS/IPv6/reconnect/crash/race conditions и понятная индикация фактического состояния.

Tor, VPN и WARP-подобный туннель не взаимозаменяемы. WARP защищает маршрут до выбранного провайдера туннеля, но не равен Tor и не гарантирует анонимность.

## Графика и shared memory
Композитор может принимать графические буферы приложений через контролируемую shared memory и IPC. Приложения не получают произвольные физические адреса VRAM. GPU/DMA доступ проходит через GPU service/драйвер и, если поддерживается, IOMMU. Формат, размер, stride, pixel format и lifetime буфера проверяются.

Цветная рамка окна по уровню доверия — UX-референс Qubes OS, но не механизм безопасности. Уровень доверия определяется системной политикой; цвет не должен быть единственным индикатором.

## Capabilities и модель угроз
Полномочия должны быть неподлежаще угадыванию/подделке, выдаваться явно и минимально, поддерживать ограничение и отзыв. Сервис не может делегировать больше прав, чем имеет. IPC проверяет полномочия на каждой границе. Отдельно исследовать DMA/IOMMU, firmware, SMM, микрокод, CPU side channels, boot chain и физический доступ. Микроядро само по себе эти угрозы не устраняет.

## Критерии готовности спецификации
Определены syscall ABI и IPC protocol; lifecycle capabilities; memory ownership и shared-memory semantics; crash/restart/recovery; security invariants и threat model; unit/integration/fuzz/fault-injection тесты; IPC latency/throughput; отсутствие прямого сетевого обхода в Tor-only режиме; проверяемые полномочия для графических буферов и DMA.


## Виртуальная память и адресные пространства

Модель адресных пространств, явная shared memory, W^X и архитектурный задел под KPTI определены в [VIRTUAL_MEMORY.md](VIRTUAL_MEMORY.md) (DEC-007). Каждому процессу соответствует отдельное address space; общие страницы отображаются только через IPC и ограниченные capabilities. HHDM остаётся внутренним отображением ядра и не предоставляется user-space.


## Динамическая память ядра

Гибридная стратегия DEC-008 и этапы HEAP-01…HEAP-05 описаны в [HEAP_ALLOCATOR.md](HEAP_ALLOCATOR.md). Ранняя загрузка может использовать временный bump allocator; общая куча подключается через внутренний контракт и проверенный `no_std` allocator; специализированные Slab-пулы добавляются только после профилирования. Крупные выделения идут через VM и FrameAllocator. Heap allocator не заменяет zero-on-allocation, права отображений, ownership или SMP synchronization.


## Планирование потоков и бюджет IPC

Базовая модель — приоритетный вытесняющий планировщик с Round Robin среди потоков одинакового приоритета (DEC-009). Ядро планирует потоки, а не абстрактные процессы; управление приоритетами и защита от starvation принадлежат системной политике и scheduler contract.

Для синхронного IPC можно исследовать ограниченную передачу scheduling context/остатка кванта серверу (time-slice donation). Она должна быть явной, ограниченной и проверяемой; сервер не получает дополнительный бесконечный CPU-бюджет. Direct handoff не является обязательным для каждого сообщения и не отменяет решение планировщика. См. [SCHEDULER.md](SCHEDULER.md).



## Синхронизация и ожидание

Ядро использует гибридную модель синхронизации согласно DEC-010: короткие критические участки защищаются spinlock, ожидание — блокирующими примитивами только в допустимом thread context, а для структур, общих с обработчиками прерываний, предусматривается IRQ-safe вариант с сохранением исходного состояния локальных прерываний. Все SMP-блокировки остаются атомарными и корректно упорядоченными по памяти; отключение локальных IRQ не останавливает другие CPU.

IPC и системные службы должны избегать длительного удержания spinlock во время копирования данных, ожидания ответа, выделения памяти с неопределённой задержкой или выполнения внешней работы. Ожидание реализуется через kernel wait/wakeup primitives и IPC lifecycle. Futex-подобная модель и IPC events/ports исследуются как возможные API, но пока не выбраны. Подробности: [SYNCHRONIZATION.md](SYNCHRONIZATION.md).



## Гибридная модель IPC (DEC-011)

Синица использует три взаимодополняющих механизма: синхронный Call/Reply для управляющих запросов, асинхронные уведомления/события для сигнализации и контролируемую shared memory для крупных буферов. Подробный контракт, ограничения ресурсов и план тестирования описаны в [IPC_DESIGN.md](IPC_DESIGN.md).

Синхронный вызов не означает обязательного прямого переключения на сервер: планировщик сохраняет контроль, а ограниченная time-slice donation остаётся опцией для отдельных сценариев (DEC-009). Короткое сообщение может передаваться через регистры, если это поддерживает выбранный ABI; конкретный размер и механизм ещё предстоит определить.

Асинхронный путь не должен создавать неограниченные kernel queues. Для уведомлений предпочтительны ограниченные объекты сигнализации/битовые состояния, а для потоков данных — bounded ring buffers с backpressure и квотами. Shared memory выдаётся только через capabilities и конкретные memory objects; приложения не получают произвольные физические адреса.

Каждый сервер считает клиентские данные недоверенными, проверяет границы и состояние буфера, защищается от TOCTOU и не принимает полномочия из пользовательских заголовков. Доступ к endpoint/channel определяется выданной capability, а не угадываемым PID или глобальным идентификатором.


## Syscall ABI и пользовательские системные API
DEC-012 утверждает минимальный syscall ABI и реализацию высокоуровневых API в user-space. Ядро не предоставляет встроенные POSIX файловые/сетевые/графические подсистемы; библиотеки переводят запросы в IPC к соответствующим службам.

Низкоуровневые вызовы должны оперировать capabilities и kernel objects, а не глобальными PID или незащищёнными указателями. Полная схема x86-64 entry/exit, регистров, UserPtr/copyin/copyout, ошибок и версионирования описывается в [SYSCALL_ABI.md](SYSCALL_ABI.md). Пользовательские библиотеки и системные службы используют гибридный IPC из [IPC_DESIGN.md](IPC_DESIGN.md).


## Модель драйверов устройств — DEC-013
Обычные драйверы периферии работают в отдельных user-space службах, а не внутри микроядра. Это относится к накопителям, сетевым адаптерам, USB, GPU, аудио и другим периферийным устройствам. Ядро сохраняет только минимальные механизмы привилегированного управления ресурсами: ограниченные MMIO mappings, IRQ objects/notifications, DMA buffer mappings и IOMMU domains при наличии аппаратной поддержки, а также capabilities и безопасный lifecycle устройств.

Каждое полномочие выдаётся конкретной службе и конкретному устройству. Запрещены произвольное отображение физической памяти, неограниченный MMIO, произвольный DMA и глобальный доступ к IRQ. IRQ forwarding должен учитывать маскирование источника, подтверждение прерывания, level-triggered линии и MSI/MSI-X; notification не является заменой корректного interrupt-controller protocol. DMA допускается только в зарегистрированные буферы с ограниченным доступом; при отсутствии эффективной IOMMU-изоляции политика должна запрещать небезопасное назначение устройства.

При падении службы ядро отзывает связанные capabilities и mappings, прекращает DMA, очищает привязки IRQ и инициирует поддерживаемую устройством процедуру reset/recovery до повторной выдачи ресурсов. IPC между драйвером и системными службами остаётся bounded и проверяет размеры, ownership и состояние буферов. Подробная модель приведена в [DRIVER_MODEL.md](DRIVER_MODEL.md); общие правила IPC — в [IPC_DESIGN.md](IPC_DESIGN.md).

## Модульная файловая архитектура — DEC-014
Файловые системы работают как изолированные user-space службы, включая службу корневого тома. Приложения обращаются к общему VFS-контракту через capabilities и namespace/handles; ядро не содержит парсеров файловых систем. VFS — контракт и маршрутизация, а не обязательно единый привилегированный сервер. Доступ к пути разрешается относительно выданного namespace capability; строковый путь или PID не является полномочием.

Файловая служба обращается к накопителю через user-space storage driver по DEC-013. Между ними могут располагаться отдельные блочные службы (например, шифрование или проверка целостности), но их протоколы, ключи и порядок композиции требуют отдельных спецификаций. Недоверенные съёмные тома по возможности обслуживаются отдельными процессами; IPC bounded, буферы имеют явное владение, а аварийный restart включает отзыв capabilities и проверку состояния тома.

Подробная спецификация: [FILESYSTEM_ARCHITECTURE.md](FILESYSTEM_ARCHITECTURE.md).

## Блочное шифрование как user-space service (DEC-015)
Шифрование размещается вне ядра: логическая цепочка I/O проходит через encrypted block service (рабочее имя cryptod) между filesystem service и storage driver. Сервис получает только capabilities на конкретное блочное устройство и ограниченные буферы/каналы; он не получает произвольный физический доступ. Key-management отделяется от обычного I/O и выдаёт секреты только по минимально необходимому протоколу. Сбой сервиса должен fail-closed: I/O прекращается, обход шифрования не допускается. Конкретный ABI, формат, integrity scheme и key lifecycle описаны отдельно.

Подробности: [STORAGE_ENCRYPTION.md](STORAGE_ENCRYPTION.md).


## Fault supervision при нарушении целостности (DEC-018)

Нарушение целостности в user-space service сначала обрабатывается как контролируемый fault/security event, а не как автоматический kernel panic.

- FS, storage, crypto и другие службы сообщают супервизору структурированное событие: идентификатор сервиса/тома/объекта, класс проверки, область ошибки и состояние незавершённых I/O. Сообщение не должно содержать секреты или неподтверждённый plaintext.
- Супервизор принимает решение по политике DEC-018: запретить конкретный объект, изолировать том/namespace, заблокировать службу, перейти в recovery или инициировать контролируемую остановку.
- Перед завершением/перезапуском драйвера или файловой службы супервизор прекращает новые запросы, quiesce I/O, отменяет или завершает операции по определённому контракту, останавливает DMA, отзывает device/IRQ/MMIO/DMA capabilities и mappings, затем при необходимости reset-ит устройство.
- Restart разрешён только с проверенной конфигурацией и безопасным состоянием данных. Нельзя безусловно перезапускать неисправный сервис в цикле; нужны лимиты, backoff, persistent failure state и recovery UI/режим.
- Kernel panic/halt резервируется для ситуации, когда нарушены инварианты самого ядра или продолжение работы создаёт недопустимый риск и нет безопасного пути изоляции. Повреждение user-space компонента само по себе не доказывает необходимость panic.
- Отзыв capabilities и завершение процесса не останавливают автоматически уже инициированный DMA; device quiesce/IOMMU и аппаратные ограничения должны быть частью протокола.

Конкретный fault ABI, policy engine, supervisor state machine и recovery protocol остаются отдельными задачами проектирования.


## Сетевая подсистема — DEC-021

Сеть не реализуется в ядре. Драйверы, IP/TCP stack, DNS, VPN и Tor — изолированные user-space службы; Network Broker контролирует capabilities, назначения и egress policy, но не является datapath/пакетным монолитом. Разделение IP stack, resolver, VPN и Tor на процессы применяется там, где оно улучшает границы доверия и управляемость отказов.

Для Tor-only режима Broker блокирует прямой egress по IPv4 и IPv6 и не допускает DNS/WebRTC/UDP обходов; при падении Tor доступ закрывается, а не переключается на direct. Приложения не получают raw packet, произвольный ICMP или доступ к локальным подсетям без отдельной capability. Updater следует DEC-020 и не ослабляет TUF verification в зависимости от transport.

Shared-memory ring buffers допустимы только с проверяемым ownership, границами, memory ordering, квотами и recovery. Уведомления ядра не заменяют состояние очереди. Никакой конкретный network crate или eBPF-механизм этим решением не утверждается.

Подробно: [NETWORK_ARCHITECTURE.md](NETWORK_ARCHITECTURE.md).


## Графическая подсистема — DEC-022
Графика реализуется службами user-space: display/device backend, input drivers, compositor и оконная политика. Compositor контролирует поверхности, композицию, системные декорации, focus и маршрутизацию ввода; window management может быть отдельной службой, но протоколы должны позволять разделение. Ядро предоставляет только минимальные механизмы адресной изоляции, IPC/capabilities, ограниченного отображения MMIO/framebuffer, IRQ/DMA/IOMMU и lifecycle устройств.

Первый прототип использует CPU/software rendering и framebuffer, полученный при boot handoff (Limine/QEMU). Аппаратное ускорение добавляется через backend/буферные интерфейсы без требования переписывать приложения. Shared memory/zero-copy — опция оптимизации, не обязательная архитектурная догма: определить ownership, read/write rights, format/stride/size validation, generation, fences/synchronization, lifetime, revocation, quotas и backpressure. Не выдавать приложениям произвольный доступ к VRAM, MMIO или итоговому экранному буферу.

Ввод: обычное приложение получает события только для своего разрешённого контекста и фокуса; raw input access требует отдельной capability. Compositor-mediated input не означает, что все системные службы обязаны получать ввод исключительно через один универсальный IPC канал — исключения должны быть минимальными и явно авторизованными.

Защита UI: trusted compositor draws domain markers/decorations; приложения не могут подделать системную рамку поверх неё. Цвет — лишь визуальная подсказка, а не криптографическое доказательство. Критические диалоги/ввод секретов требуют trusted UI path. Clipboard между доменами требует явного пользовательского действия и системного посредника. Screen capture/recording deny-by-default; выдавать ограниченные, отзывные capabilities на конкретную поверхность/цель/срок после системного согласия.

Compositor — сложная и чувствительная user-space служба, поэтому нужны минимальные полномочия, bounded IPC, проверка клиентских метаданных/буферов, fault supervision и безопасный режим при сбое. Нельзя обещать, что user-space или Rust автоматически исключают уязвимости. Подробности и критерии — [GRAPHICS_ARCHITECTURE.md](GRAPHICS_ARCHITECTURE.md).


## Аудиоподсистема — DEC-023
Аудио реализуется модульными user-space службами: device driver/backend, audio server/mixer и permission policy/UI integration. Ядро предоставляет только базовые механизмы изоляции, IPC/capabilities, ограниченный MMIO/IRQ/DMA/IOMMU и device lifecycle; аудиоформаты, микширование, DSP и USB Audio descriptors остаются вне ядра.

Микрофон и другие capture endpoints — deny-by-default. Захват требует явного системного согласия и ограниченной, временной, отзывной capability; системный UI показывает непрерывный индикатор активного захвата. Приложения не получают прямого доступа к устройству или глобальному capture stream. Отзыв должен остановить поток и отозвать соответствующие handles/buffers.

Для realtime PCM допускаются заранее выделенные shared-memory ring buffers с bounded IPC для control plane. Lock-free не является обязательной догмой: выбрать SPSC/MPSC и синхронизацию по topology, доказать корректность memory ordering и ownership. Realtime path не блокируется, не аллоцирует память и не выполняет медленный I/O. Форматы, sample rates, clock/timestamp recovery, latency, underrun/overrun, cache coherency и DMA lifecycle входят в контракт. Privacy profile может ограничивать доступные форматы/микрофон и нормализовать некоторые API-visible параметры, но не обещает устранить fingerprinting.

Начальный прототип — software mixer и виртуальный audio backend в QEMU; VirtIO-Sound, Intel HDA и USB Audio — кандидаты для последующих этапов. Подробности: [AUDIO_ARCHITECTURE.md](AUDIO_ARCHITECTURE.md).


## Управление питанием — DEC-024
Power management — модульная user-space система с ACPI/platform, power coordinator/policy, CPU performance/idle, thermal, battery и device power services. Разделение на процессы зависит от доверительных границ и измерений. AML interpreter работает в изолированном user-space процессе; доступ к SystemIO/MMIO/EC/SMBus/firmware operations только через ограниченные capabilities и проверяемые операции. Ядро не предоставляет произвольный I/O доступ.

Kernel/HAL сохраняет раннюю валидацию и обработку минимально необходимых статических ACPI структур, включая данные для interrupt-controller topology, CPU idle primitives, scheduler/interrupt coordination, suspend/resume primitives и безопасный интерфейс критических аппаратных операций. Boot-critical таблицы нельзя отложить до запуска acpid. Firmware tables и AML считаются недоверенным входом; bounds/checksum/length/address validation, AML resource/time limits, fuzzing и crash containment обязательны.

Thermal safety не строится на фиксированном пороге температуры или предположении об одном MSR. Hardware/firmware thermal trip и throttling должны оставаться последней линией защиты; ОС использует проверенные датчики и platform-specific controls. Suspend координирует остановку служб/устройств, DMA quiesce, таймеры, interrupts, CPU state и resume ordering. WBINVD не является универсальным обязательным шагом.

S3/S4/S0ix и hibernation не предполагаются доступными на каждом устройстве. Suspend-to-RAM сохраняет секреты в RAM; lock screen не стирает их. Hibernation image должен быть зашифрован и защищён от подмены/replay; незашифрованный image запрещён. Конкретная политика ключей, resume authentication и поддерживаемые состояния остаются открытыми.

Подробности: [POWER_ARCHITECTURE.md](POWER_ARCHITECTURE.md).


## Подсистема ввода — DEC-025
Input — модульная user-space подсистема: изолированные device/transport drivers, canonical Input Service, keyboard layout/input method, device authorization policy и compositor-owned focus/event routing. Kernel/HAL предоставляет только ограниченные MMIO/I/O-port/IRQ/DMA/IOMMU/device-lifecycle механизмы. HID descriptors/reports и события устройств являются недоверенным входом; нужны bounds checks, parser fuzzing, event-rate limits и crash isolation.

Compositor является авторитетным владельцем оконного фокуса и маршрутизирует keyboard/pointer events только активной/разрешённой поверхности. Input Service не должен становиться вторым независимым источником истины о фокусе. При этом не требуется сливать его целиком с compositor: device authorization, normalization, seat management и оконный focus routing имеют разные trust boundaries. Приложения по умолчанию не получают global raw input или возможность читать события других окон.

Secure Attention Key и Trusted Input должны использовать trusted system UI path и защищённую маршрутизацию; визуальная рамка сама по себе не доказывает подлинность диалога. Synthetic input запрещён по умолчанию; accessibility, automation и remote-control получают отдельные scoped/revocable capabilities. Новые USB HID devices по умолчанию не вводят события в системный seat до авторизации; авторизация не может зависеть от самого неподтверждённого устройства.

OS-level timing jitter для клавиатуры/мыши не утверждён: он не устраняет гарантированно поведенческий fingerprinting и может нарушить latency/accessibility. Privacy mitigation должна быть на уровне приложений/браузера. Подробности: [INPUT_ARCHITECTURE.md](INPUT_ARCHITECTURE.md).


## Безопасность приложений — DEC-026
Модель гибридная: object-capability security / zero ambient authority в ядре и IPC, плюс user-space sandbox profiles, декларативные manifests, portals, consent и enforceable resource quotas. Процесс получает только явно переданные capabilities на конкретные объекты/службы и ограниченные rights; пути, имена сервисов и сетевые адреса сами по себе не являются полномочиями.

Manifest декларирует запросы, но не выдаёт права. Package signature подтверждает происхождение/целостность согласно DEC-020, но не заменяет user consent. Runtime policy учитывает базовые системные ограничения, доверие к пакету, профиль, согласие и контекст; deny wins. Portals выдают ограниченные grants на выбранный ресурс с правами, сроком и отзывом.

Capability revocation требует определённой семантики для descendants/duplicated handles, in-flight IPC, mappings и DMA; не обещать мгновенную отмену уже начатой операции. Derivation tree/CSpace — кандидат архитектуры, не выбранный ABI. Resource quotas должны реально enforce-иться: memory, threads, CPU, handles, IPC queues, process count, storage, network and device resources. Disposable profile — отдельная ephemeral среда; завершение процесса не доказывает физическое стирание всех копий данных. Все системные brokers защищаются от confused deputy: авторизация по authority caller, не по ambient rights сервиса.

Подробности: [APPLICATION_SECURITY.md](APPLICATION_SECURITY.md).


## Запуск и супервизия служб — DEC-027
Жизненный цикл user-space служб строится по модульной модели: минимальный root Supervisor управляет критическим bootstrap/lifecycle и делегирует ограниченные полномочия профильным Domain Supervisors. Менеджеры доменов отвечают за собственные группы служб, зависимости, readiness/health, restart budgets и recovery. На раннем прототипе допустимо объединять логические роли в небольшое число процессов; authority boundaries и IPC contracts остаются раздельными.

Root Supervisor получает ограниченный bootstrap capability set, а не безусловный доступ ко всей физической памяти, IRQ, MMIO и boot modules. Ядро/boot broker сохраняет контроль над ресурсами и выдаёт их по least privilege согласно DEC-026. PID 1 — лишь возможная convention. Имя службы, PID и endpoint name не заменяют capability.

Критические службы запускаются по явному dependency DAG и проходят readiness/health checks; некритические могут стартовать по требованию через broker-owned activation endpoint. Activation проверяет caller authority, quotas и service policy, защищается от request floods и не меняет boot-critical ordering. Service manifests описывают provenance, requested/granted capabilities, dependencies, startup/restart/shutdown policy и resource limits; manifest request не является самостоятельным разрешением.

Restart policy использует ограниченные бюджеты/окна, backoff, jitter и circuit breaker. Универсальный порог падений не фиксируется. После отказа сначала прекращаются новые операции и разбираются in-flight IPC; затем отзываются capabilities/descendants, handles, mappings, IRQ/MMIO bindings и DMA access. DMA должно быть quiesced/stopped до повторной выдачи ресурса. Device reset зависит от hardware semantics. Страницы очищаются по DEC-006 до передачи новому владельцу, но crash не означает мгновенную физическую zeroization всех копий.

Broker-owned stable endpoint с заменяемым server-side accept capability возможен, однако прозрачное сохранение соединений не гарантируется автоматически. Требуются generation/epoch, определённая очередь, backpressure, политика in-flight requests, cancellation, дедупликация и идемпотентность. Начальная версия может использовать безопасный disconnect/reconnect; автоматический handoff откладывается до тестируемого протокола.

Сбой обычной службы ведёт к локальной изоляции/degraded mode, а не к kernel panic. Сбой root Supervisor требует отдельного watchdog/recovery policy; если безопасное управление критическими ресурсами восстановить нельзя, ОС переходит в Recovery или контролируемо останавливается. Подробности: [SERVICE_SUPERVISION.md](SERVICE_SUPERVISION.md).


## Аудит безопасности и диагностическое журналирование — DEC-028

Аудит и диагностика разделены по trust boundary и назначению. Security Audit Service принимает аутентифицированные события от ядра и доверенных системных служб через capability/identity-bound IPC. Log Manager собирает обычную диагностику user-space служб и приложений. Kernel может иметь ограниченный volatile buffer для критических ранних/аппаратных событий; это не общий logging server.

- Клиент не может назначить произвольной записи доверенное происхождение: источник устанавливается IPC endpoint/capability и проверяется принимающей стороной. Приложения не получают чтение/удаление защищённого audit stream и не могут подделать kernel/supervisor records.
- Службы могут передавать собственные события через schema-validated interface с per-source quotas, sanitization, rate limits и dropped-event accounting.
- IPC queues/buffers bounded; logging не должен блокировать kernel critical path, нарушать real-time path или позволять одному источнику вытеснить критические события другого. При переполнении действует class-specific policy и фиксируется факт потери/агрегации.
- Audit events не содержат credentials, key material, plaintext или полное содержимое пользовательских операций. Security event фиксирует минимум контекста, нужный для расследования.
- Log Manager не получает автоматически право читать произвольные файлы, сетевые потоки, clipboard или app memory ради «обогащения» записей. Сбор строится на явно переданных полях события.
- Никакой канал логирования не имеет права обходить Network Broker/DEC-021 или Zero-Telemetry policy; экспорт возможен только по явному действию пользователя.
- Timestamping использует monotonic clock + boot identity/sequence; wall clock — отдельное поле с уровнем доверия.
- Подробная модель, tamper evidence, retention, privacy, quotas и failure policy описаны в OBSERVABILITY_AND_AUDIT.md.


## Пакетная система и установка приложений — DEC-029
Package Manager — user-space service без произвольного storage/network/kernel доступа. Базовая ОС обновляется как signed OS manifest + TUF + A/B transaction (DEC-019/020); приложения — отдельными подписанными пакетами. Resolver получает targets через Network Broker и наследует Tor-only fail-closed policy DEC-021. До extraction/activation выполняются metadata/signature/hash/size verification, manifest validation, dependency resolution и safe staging. Manifest только заявляет requested capabilities; effective grants рассчитываются по DEC-026, а permission escalation требует user consent. Package code/content views immutable/read-only; writable app state отделён. GC учитывает active packages, running mounts, rollback generations, in-flight operations и recovery pins. Uninstall отзывает capabilities и отдельно применяет user-data retention policy. Алгоритмы, format, solver и storage backend не выбраны.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.
