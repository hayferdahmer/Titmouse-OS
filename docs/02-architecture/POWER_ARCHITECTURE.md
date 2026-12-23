# Архитектура управления питанием Синицы

Статус: архитектурное решение DEC-024; проектирование. Поддержка конкретных sleep states, ACPI backend, AML crate, thermal thresholds и hibernation key protocol не утверждены.

## 1. Цели и модель

Управление питанием модульное и преимущественно user-space. Оно охватывает обнаружение платформы, ACPI, idle/performance policy, thermal management, батарею, кнопки питания/крышки, управление питанием устройств и suspend/resume.

Логические компоненты:
- **Platform/ACPI service (acpid)** — статические таблицы, ACPI namespace и AML control methods; изолированный user-space процесс.
- **Power coordinator/policy (powerd)** — пользовательские профили, политика сна, координация переходов и системных событий.
- **CPU performance/idle service** — platform-specific performance controls (например, P-states/CPPC) и запросы к idle policy; фактический idle entry тесно связан с ядром/планировщиком.
- **Thermal service** — датчики, температурные зоны, cooling policy, thermal events и запросы на снижение нагрузки.
- **Battery/power-source service** — заряд, AC adapter, состояние батареи, power button/lid events.
- **Device power services/drivers** — runtime power state конкретных устройств.

На первом этапе некоторые логические роли могут быть объединены. Процессные границы выбираются по уровню доверия, необходимым полномочиям, отказоустойчивости и измерениям.

## 2. Граница ядра и user-space

### Kernel/HAL
Ядро сохраняет только минимальные привилегированные механизмы:
- ранняя проверка и чтение ограниченного набора статических ACPI данных, необходимых до запуска user-space (например, MADT для interrupt-controller topology);
- scheduler-integrated CPU idle primitives и координация с interrupt/timer path;
- безопасный доступ к необходимым privileged CPU registers и платформенным операциям через проверенный интерфейс;
- suspend/resume primitives: остановка/парковка CPU, сохранение и восстановление архитектурного состояния, синхронизация таймеров и прерываний;
- capability-gated операции для ограниченных I/O ports/MMIO и device lifecycle;
- механизм аварийного завершения/запроса shutdown там, где он поддерживается платформой.

### User-space
AML interpreter, platform policy, battery, thermal policy и performance policy работают вне ядра. Сервис не получает произвольный доступ к портам, MSR, MMIO, Embedded Controller или SMBus. Он получает только ограниченные capabilities на конкретные ресурсы и операции; обращения проходят валидацию, quotas и timeout. Сбой acpid не должен завершать ядро, но может отключить часть platform features и привести к безопасному отказу от неподдерживаемой операции.

Не весь ACPI можно отложить до acpid: статические таблицы и topology, необходимые для раннего APIC/SMP setup, проверяются и читаются до запуска user-space. Это узкий, ограниченный bootstrap parser, а не полный AML runtime.

## 3. ACPI trust boundary

RSDP, RSDT/XSDT, FADT, MADT, DSDT, SSDT и прочие firmware-provided data считаются недоверенным входом. Проверять:
- signature/revision/checksum;
- table length, alignment, integer overflow и pointer ranges;
- memory map ownership и пересечение с запрещёнными регионами;
- количество и границы записей;
- GAS address space, access width и resource ranges;
- AML execution time, recursion, memory allocation, namespace size и control-method side effects.

AML interpreter запускается в отдельном user-space сервисе. AML control method не должен напрямую исполнять произвольный I/O: операции маршрутизируются через capability broker, который проверяет разрешённые SystemIO/MMIO/EC/SMBus ресурсы и допустимые диапазоны. Нужны fuzzing, malformed-table tests, resource exhaustion tests и crash supervision. Firmware может нарушать спецификацию; parser должен fail safely.

## 4. CPU idle и performance

Idle entry (HLT/MWAIT или platform-specific mechanism) должен быть согласован с scheduler, interrupt delivery, timer deadlines и SMP wakeup races. Ядро отвечает за корректную атомарную последовательность «проверить runnable work — подготовить idle — войти в idle» так, чтобы не потерять wakeup. Выбор доступной глубины C-state и platform methods может быть частью ACPI/platform service.

CPU performance controls отделены от idle. Intel P-states, Intel HWP, AMD CPPC и иные механизмы не сводятся к одному универсальному MSR. Политика выбирает performance/energy target, а platform backend выполняет только проверенные операции с ограниченными полномочиями. Не допускать, чтобы policy service могла отключить критические аппаратные защиты.

## 5. Thermal safety

Аппаратные thermal trip и аппаратное throttling/PROCHOT (если реализованы платформой) — последняя линия защиты и не должны зависеть от ответа user-space. ОС мониторит доступные thermal sensors, применяет throttling/performance policy, снижает нагрузку и запрашивает безопасное shutdown при критическом состоянии, если существует проверенный механизм.

Не фиксировать универсальный порог 100°C: допустимые пределы зависят от CPU, датчика, платформы и firmware. Не предполагать, что все CPU предоставляют одинаковый MSR или что чтение одного регистра гарантирует защиту. Ошибка датчика, недоступность acpid или thermal service должны вести к консервативной политике, а не к снятию ограничений.

## 6. Suspend/resume state machine

Power coordinator инициирует переход, но он не может просто «заморозить все потоки и записать PM1a_CNT». Протокол должен быть транзакционным и координировать:
1. проверку поддержки конкретного sleep state и wake sources;
2. запрет новых операций и переход служб в suspend-ready;
3. flush/commit критичных persistent writes и закрытие/приостановку storage/network/audio/graphics streams;
4. остановку/quiesce устройств, прекращение DMA и отзыв/заморозку device capabilities;
5. координацию всех CPU, scheduler, timers и interrupt controllers;
6. сохранение необходимых CPU/device state и подготовку wake vector/firmware protocol;
7. вызов platform-specific ACPI sleep method/register sequence через доверенный backend;
8. resume entry, восстановление interrupt/timer/CPU state и повторную инициализацию устройств в заданном порядке;
9. возобновление служб только после проверки целостности и актуальности capabilities.

Сбой на любом этапе должен иметь определённый rollback/abort path. WBINVD не является универсальным шагом для любого suspend: cache coherency и cache flush requirements определяются архитектурой, типом памяти, DMA и платформенным протоколом.

## 7. Sleep states и безопасность секретов

Поддержка S3, S4 и S0ix определяется конкретной платформой и firmware; нельзя обещать один режим на всех устройствах.

- **S3 / Suspend-to-RAM:** RAM остаётся под питанием и сохраняет контекст. Открытые VEK, session keys, Tor state и plaintext могут оставаться в памяти. Screen lock не удаляет их. Стирание только VEK не очищает другие копии и может сделать encrypted volume недоступным после resume. Полное стирание RAM несовместимо с обычным resume из S3.
- **S4 / Hibernation:** состояние памяти сохраняется на storage. Незашифрованный hibernation image запрещён. Нужны конфиденциальность, аутентификация образа, anti-replay/rollback и протокол временного resume key. Не утверждать простое «одноразовый ключ стереть после первого чтения» без atomicity и восстановления после power loss/failed resume.
- **S5 / Soft Off:** полный boot при следующем запуске; остатки питания и firmware/device state учитываются в threat model.
- **S0ix / Modern Standby:** low-power idle в работающем состоянии; это не то же самое, что S3. Необходимо учитывать, что часть служб/устройств может продолжать работу.

Paranoid sleep policy должна уметь запретить suspend и выбрать shutdown. Более удобный защищённый sleep/hibernate режим будет определён только после threat model и проверки hardware/firmware. Нельзя обещать защиту от cold boot, DMA, firmware compromise или физического доступа только на основании zeroize/lock screen.

## 8. Поэтапная реализация

**Этап 1 — QEMU bootstrap:** RSDP validation, ограниченный MADT/FADT parser, APIC topology, timer/idle basics, ACPI soft shutdown/reset и тесты malformed tables. AML interpreter не нужен для первого запуска.

**Этап 2 — ACPI user-space:** отдельный acpid, AML interpreter candidate, brokered SystemIO/MMIO resources, time/memory quotas, fuzzing and crash recovery.

**Этап 3 — power policy:** powerd, power profiles, power button/lid, battery telemetry, CPU performance policy и thermal monitoring.

**Этап 4 — suspend/resume:** только после корректной device lifecycle/DMA quiesce, timer/APIC restoration и storage/network recovery; сначала QEMU/platforms with deterministic support, затем hardware matrix.

**Этап 5 — hibernation/security:** encrypted hibernation image, resume authentication, temporary key lifecycle, anti-replay and failure recovery. До этого hibernation отключена.

## 9. Тестирование и критерии приёмки

- fuzz RSDP/XSDT/RSDT/FADT/MADT and malformed lengths/checksums/pointers;
- fuzz AML parser and control methods; bound CPU time, memory, recursion and I/O side effects;
- verify AML service cannot access unauthorized ports/MMIO/MSRs;
- APIC/SMP bring-up and interrupt/timer wakeup races;
- CPU idle under interrupt storms and concurrent wakeups;
- thermal sensor failure, missing thermal service, throttling request failure and emergency path;
- battery/lid/power button hotplug and noisy firmware events;
- suspend abort at each stage, device crash, DMA still active and resume ordering;
- timer drift, lost interrupts, device reinitialization and storage consistency;
- hibernation image tampering, replay, interrupted write, failed resume and key destruction;
- test S3/S4/S0ix only on hardware/VM configurations that explicitly support them.

## 10. Research candidates

rust-osdev/acpi, aml, Redox acpid, Fuchsia power management, Linux suspend/hibernate implementation and ACPI Specification are research references only. No crate, driver, thermal threshold, sleep mode or hibernation-key protocol is approved as a dependency/design commitment.

## Общая модель угроз — DEC-031
Требования этой подсистемы применяются совместно с [THREAT_MODEL.md](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks подтверждаются тестами/evidence. Специализированные контракты этого документа определяют детали аудио/питания.
