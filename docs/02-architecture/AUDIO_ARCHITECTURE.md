# Аудиоархитектура Синицы

Статус: архитектурное решение DEC-023; проектирование. Конкретные драйверы, crates, формат и частоты не утверждены.

## 1. Цели и модель

Аудиоподсистема размещается в user-space и обеспечивает playback, capture, микширование, маршрутизацию, управление устройствами и разрешениями. Архитектура модульная, но количество процессов определяется границами доверия, возможностью независимого обновления/перезапуска и измерениями latency. Не требуется создавать отдельный daemon для каждой внутренней функции.

Логические компоненты:
- **Audio device driver/backend** — управление конкретным аудиоустройством, форматами, аппаратными буферами, IRQ/DMA и lifecycle.
- **Audio server/engine** — клиентские потоки, software mixing, routing, volume/gain, clock/timing и преобразование форматов.
- **Audio policy** — разрешения playback/capture, маршрутизация по доменам, privacy profile. На раннем этапе может быть частью audio server, но интерфейс политики отделяется.
- **System UI integration** — доверенное согласие на capture и постоянная индикация активного микрофона/записи.

## 2. Граница ядра и драйвера

Ядро не содержит PCM mixer, DSP, USB Audio Class parser, codec framework или пользовательскую audio policy. Оно предоставляет общие механизмы: address-space isolation, IPC/capabilities, IRQ routing, ограниченные MMIO mappings, DMA buffers, IOMMU domains и device lifecycle.

Драйвер получает доступ только к конкретному устройству и необходимым ресурсам. Для USB Audio сложные descriptors и control requests разбираются в user-space; USB host controller driver остаётся отдельной частью USB stack. При crash driver supervisor должен остановить/quiesce устройство и DMA, отозвать IRQ/MMIO/DMA capabilities и выполнить reset, если он поддерживается. Завершение процесса не гарантирует прекращения DMA.

## 3. Playback и capture permissions

Playback и capture — разные полномочия. Приложение может иметь право выводить звук, не имея права захватывать микрофон.

Capture endpoints по умолчанию недоступны приложениям. Доступ выдаётся после явного системного согласия:
- capability ограничивается конкретным input device/stream, приложением или security domain и назначением;
- срок действия и возможность отзыва определяются политикой; одноразовое/сессионное разрешение предпочтительнее бессрочного;
- скрытый фоновый capture запрещён;
- аудиосервер уведомляет системный UI при открытии и на всём протяжении активного захвата;
- системный индикатор рисуется доверенным compositor/system UI поверх приложений и не может быть скрыт клиентом;
- отзыв прекращает выдачу новых данных, останавливает stream, отзывает handles и очищает временные буферы в пределах возможностей системы;
- hotplug, переходы sleep/resume и crash не должны автоматически открывать capture без новой проверки policy.

Индикатор показывает факт доступа, но не доказывает, что микрофон физически отключён. Аппаратный mute switch, если он существует и имеет проверяемый статус, можно показывать отдельно; нельзя выдумывать аппаратную гарантию для устройств без неё.

## 4. Realtime data plane и control plane

Control plane (создание потока, format negotiation, start/stop, permissions, routing, volume) использует IPC. Bulk PCM data plane может использовать заранее выделенные shared-memory ring buffers, чтобы уменьшить копирование и jitter.

Ring-buffer contract обязан определить:
- producer и consumer, число участников (SPSC/MPSC/MPSC fan-in), ownership и права каждой стороны;
- размер в frames/bytes, формат samples, channels, sample rate и layout;
- monotonic read/write indices, wraparound и защиту от integer overflow;
- memory ordering и синхронизацию публикации данных;
- start position, timestamp/clock domain, hardware position notifications и clock drift recovery;
- underrun/overrun policy, silence/drop behavior, bounded buffering и backpressure;
- buffer lifetime, generation, revocation, stale handle detection и crash cleanup;
- DMA access, IOMMU mapping, cache flush/invalidate для non-coherent architectures;
- очистку capture buffers после прекращения полномочия и недопущение чтения данных предыдущего владельца.

Lock-free/wait-free алгоритм допустим при доказанной корректности для выбранной topology и memory model, но не обязателен во всех компонентах. Не каждый ring buffer crate безопасно использовать как межпроцессный shared-memory ABI. Realtime callback не должен блокироваться на обычном mutex, выделять память, выполнять disk/network I/O, ждать IPC reply или вызывать непредсказуемые системные операции. Планирование realtime threads и приоритеты будут уточнены в общей scheduler спецификации.

## 5. Форматы, частоты и приватность

Нельзя заранее фиксировать 48 kHz stereo как единственный аппаратный формат: устройства поддерживают разные sample rates, bit depths, channel layouts и latency. Audio server может выбрать внутренний canonical mix format и выполнять контролируемый resampling/conversion на границах устройств и приложений.

Privacy profile (в частности, для Tor-oriented browser context) может:
- запрещать capture полностью или требовать отдельного consent;
- ограничивать доступные sample rates, channel counts, device metadata и high-entropy параметры;
- выдавать стандартизированный виртуальный input/output device вместо реальных hardware details;
- отключать ненужные audio APIs и ограничивать длительность/частоту capture.

Фиксированный формат не устраняет audio fingerprinting полностью: остаются latency, clock drift, backend behavior, device characteristics, resampling, browser implementation и другие источники энтропии. Не заявлять полную защиту без измерений и browser-level policy.

## 6. Поэтапная реализация

**Этап 1 — QEMU/test backend:** виртуальное аудиоустройство или deterministic test backend, простой software mixer, playback/capture API и тесты без физического hardware. Проверить, поддерживает ли выбранная версия QEMU VirtIO-Sound и нужные направления потоков.

**Этап 2 — ring buffer и permissions:** shared-memory data plane, clock/timestamp handling, микрофон default-deny, системное согласие, индикатор, revoke и cleanup.

**Этап 3 — hardware:** VirtIO-Sound при подтверждённой поддержке, затем USB Audio Class и/или Intel HDA по выбранной hardware matrix. Не утверждать заранее все устройства.

**Этап 4 — дополнительные функции:** DSP/effects, advanced routing, spatial audio, Bluetooth audio и сложные policy profiles после базовой надёжности.

## 7. Failure handling

- Audio server crash: остановить потоки, revoke client capabilities, сбросить/очистить ring-buffer state, безопасно восстановить сервер; capture не возобновлять автоматически без policy check.
- Driver crash: quiesce device/DMA, revoke IRQ/MMIO/DMA, reset при поддержке; не отдавать hardware другому процессу, пока состояние не безопасно.
- Ring underrun: playback policy может подать тишину/объявить glitch, не читать старые/чужие данные.
- Capture overrun: явно сигнализировать потерю кадров; не переписывать ещё не потреблённую память без согласованного ownership protocol.
- Потеря часов/position notifications: перейти в безопасное состояние и восстановить clock mapping, не использовать устаревшие позиции.
- Permission revoke: немедленно прекратить выдачу новых capture frames и инвалидировать stream handles.

## 8. Тестирование и критерии приёмки

- fuzz USB Audio descriptors и format negotiation;
- проверить buffer bounds, overflow, wraparound, alignment, generation и stale handles;
- stress/race tests для producer/consumer и memory ordering;
- underrun/overrun, clock drift, timestamp wrap и notification loss;
- latency/jitter under CPU load, scheduler contention и IPC pressure;
- crash/restart audio server и driver; DMA quiesce/revoke;
- permission bypass, silent/background capture, revoke latency и hotplug;
- микрофон индикатор всегда виден во время capture и не подделывается приложением;
- проверка очистки и изоляции capture buffers;
- QEMU deterministic regression tests и hardware conformance matrix.

## 9. Кандидаты

PipeWire, Fuchsia Audio, Qubes audio isolation, VirtIO-Sound, rtrb и ringbuf — только исследовательские референсы. См. [REFERENCE_CATALOG.md](../01-research/REFERENCE_CATALOG.md), раздел «Аудио, realtime streaming и приватность микрофона — DEC-023». Ни один crate или backend не выбран в качестве обязательной зависимости.

## Общая модель угроз — DEC-031
Требования этой подсистемы применяются совместно с [THREAT_MODEL.md](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks подтверждаются тестами/evidence. Специализированные контракты этого документа определяют детали аудио/питания.
