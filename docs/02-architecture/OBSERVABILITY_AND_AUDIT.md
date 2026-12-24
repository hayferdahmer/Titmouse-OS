# Архитектура наблюдаемости, аудита и журналирования

Статус: архитектурное решение DEC-028; детали формата и реализации открыты. Вопрос 27/30.

## 1. Цель и разделение каналов

Система должна поддерживать расследование отказов и нарушений безопасности, не превращая журналирование в канал наблюдения за пользователем. Security audit, diagnostics, application logs, metrics, tracing и crash dumps — разные классы данных с разными источниками доверия, доступом, сроком жизни и правилами экспорта.

Выбрана гибридная модель:
- **Kernel diagnostic buffer** — ограниченный volatile канал для критических событий раннего boot, аппаратных ошибок и минимальных kernel faults. Не общий sink для сообщений приложений.
- **Security Audit Service** — логическая служба, принимающая аутентифицированные security events от ядра, Supervisor и доверенных security-critical служб.
- **Log Manager** — сбор и поиск диагностических сообщений user-space служб и приложений, управление volatile buffers, настройками диагностики и пользовательским экспортом.

Это логические роли и границы полномочий, а не требование запускать три отдельных процесса в первом прототипе. Реальные process boundaries выбираются после threat model и измерений. Нельзя объединять доверие к источнику, политику хранения и UI доступа только потому, что реализации временно размещены в одном процессе.

## 2. Security Audit Service

К событиям аудита относятся, например:
- отказ capability/authorization checks;
- отказ проверки целостности компонентов, блоков или metadata;
- изменение trust roots, ключей, security policy и update state;
- авторизация/отказ нового устройства и критические device lifecycle transitions;
- нарушение сетевой политики (например, попытка запрещённого direct egress в Tor-only режиме);
- запуск, остановка, crash и recovery критических служб, если это влияет на security posture.

Событие должно содержать тип, результат, доверенный источник, boot identity, sequence/generation и минимальный контекст, достаточный для расследования. Нельзя включать credential, key material, plaintext или полное содержимое пользовательской операции.

Источник аутентифицируется IPC endpoint/capability и идентичностью службы. Клиент не может сам присвоить записи статус «kernel event» или «supervisor event». Обычные приложения не имеют права читать/удалять защищённый audit stream и не могут отправлять произвольные записи в доверенный канал. Служба может сообщать собственные события через ограниченный, schema-validated интерфейс с quotas и проверкой происхождения.

Append-only — свойство интерфейса и политики записи, а не доказательство неизменяемости storage. Должны быть определены кто может читать, экспортировать, ротировать, удалять и инициировать retention cleanup; эти полномочия не должны принадлежать обычным приложениям.

## 3. Log Manager и диагностика

Диагностические события от приложений и user-space служб принимаются в ограниченные per-source/per-domain buffers. Предпочтительный режим — volatile storage. Постоянная запись диагностики отключена по умолчанию и включается пользователем явно для конкретного периода/цели.

Log Manager не получает ambient permission читать app memory, произвольные файлы, clipboard, network flows или пользовательские каталоги ради обогащения записей. Он обрабатывает только поля, которые источник передал через объявленный event schema. Недоверенные строки нормализуются и очищаются от управляющих символов; защита от log injection обязательна.

Диагностика может агрегироваться, sample-иться или отбрасываться при перегрузке. Система показывает, что часть событий была потеряна/свернута; нельзя выдавать неполный журнал за полный.

## 4. Zero-Telemetry и privacy policy

**Автоматическая внешняя телеметрия запрещена по умолчанию.** ОС не отправляет logs, metrics, traces, crash reports, diagnostics snapshots или audit records по сети, в том числе через Tor. Сетевой транспорт не заменяет согласие пользователя. Экспорт выполняется только по явному действию пользователя с показом состава данных и предупреждением о чувствительной информации.

По умолчанию запрещено логировать:
- пароли, PIN, recovery keys, cryptographic keys, tokens и другие credentials;
- plaintext, содержимое файлов и пользовательских документов;
- содержимое clipboard и нажатия клавиш;
- посещённые домены, onion-адреса, IP-адреса и историю соединений;
- полные пользовательские пути и имена файлов, если они не необходимы для конкретного локального security event;
- содержимое IPC/shared-memory buffers, audio/video, screen capture и иные пользовательские payloads.

Для диагностики сети допустимы только минимальные технические коды/счётчики без адресов и идентификаторов назначения по умолчанию. Исключения требуют отдельного решения, ограниченного scope, явного включения и видимого срока действия. Редакции продукта не могут включать скрытую телеметрию.

## 5. Quotas, flooding и отказоустойчивость

Каждому источнику/домену назначаются bounded buffers, rate/size quotas и политика приоритета. Диагностический поток одного драйвера или приложения не должен вытеснять критические security audit records. Ввести:
- per-source queue/buffer limits;
- rate limiting и aggregation/coalescing;
- backpressure для обычных диагностических сообщений;
- counters для dropped, rejected, throttled и coalesced events;
- общий disk quota, rotation и safe behavior при disk-full;
- зарезервированную ёмкость для критических событий, без обещания неограниченного хранения.

Logging не должен блокировать IRQ/real-time/kernel critical paths или становиться способом DoS. Для каждого класса события задаётся failure policy: diagnostics may drop; security-critical events должны иметь резерв/приоритет и фиксировать факт потери, если доставка невозможна. Нельзя автоматически паниковать из-за недоступности Log Manager; поведение при отказе Security Audit Service зависит от критичности события и описывается отдельной policy.

## 6. Временная модель и происхождение

Каждая запись получает boot ID, монотонную отметку времени и sequence/source identity. Wall-clock timestamp хранится отдельно и сопровождается признаком качества/доверия системного времени. Нельзя использовать только wall clock для упорядочивания, anti-replay или anti-rollback.

Событие связывается с authenticated source identity, service instance generation и event schema version. PID, имя процесса или строковое поле от клиента сами по себе не подтверждают происхождение.

## 7. Tamper evidence и постоянное хранение

Исследовать append-oriented journal с hash chaining или forward-secure sealing и периодическими authenticated checkpoints. Hash chain помогает обнаружить изменение/удаление записей внутри проверяемого диапазона, но:
- не доказывает, что все события вообще были записаны;
- не обнаруживает гарантированно truncation последнего участка без внешней доверенной контрольной точки;
- не предотвращает удаление всего журнала вместе с локальным состоянием;
- не решает rollback, если атакующий может восстановить старую копию журнала и checkpoint.

Поэтому схема требует boot ID, sequence/generation, authenticated checkpoints, определённого anchor/anti-rollback mechanism и процедуры проверки после восстановления. TPM 2.0 может защищать ключ/состояние или участвовать в sealing, но не автоматически обеспечивает полноту, свежесть и неотказуемость журнала. BLAKE3, TPM NV state и systemd FSS — исследовательские кандидаты; ни один алгоритм/формат не выбран.

Постоянное хранение security audit не означает запись всего подряд. Нужны event allowlist, минимизация полей, шифрование storage по DEC-015…017, retention, rotation, disk quotas, Recovery access policy и явная реакция на заполнение диска. zeroize/overwrite на SSD/flash не обещает физическое стирание старых NAND страниц и не является гарантией anti-forensics.

## 8. Crash dumps, metrics и tracing

Crash dumps потенциально содержат ключи, plaintext и пользовательские данные. По умолчанию они отключены или ограничены минимальными метаданными. Полный dump доступен только при явном пользовательском согласии/экспорте, с предупреждением, redaction, шифрованием и ограниченным доступом.

Metrics и tracing — отдельные opt-in/локальные каналы с sampling, cardinality limits, quotas и privacy review. Не записывать payloads и не превращать span fields в скрытую историю действий пользователя. Аномалия сама по себе не запускает разрушительное автоматическое действие: response rules требуют отдельной проверенной политики, explainability и безопасного fallback.

## 9. Проверки

До production-ready статуса необходимы:
- spoofed source, forged identity, stale capability и unauthorized read/delete tests;
- schema fuzzing, malformed UTF-8/control chars, log injection и oversized fields;
- per-source flooding, queue exhaustion, priority isolation, backpressure и drop accounting;
- crash Security Audit Service/Log Manager, boot-time events before service readiness;
- disk full, rotation, power loss, partial record, torn write и recovery;
- hash-chain mutation, interior deletion, tail truncation, whole-log replacement, replay/rollback и checkpoint loss;
- key rotation, TPM absent/reset/replacement and Recovery scenarios;
- tests proving no network egress for logs/metrics/traces/crash reports without explicit user export;
- privacy tests proving forbidden fields are absent from network, filesystem, clipboard, input and application events.

## 10. Открытые решения

Не выбраны: число процессов, kernel buffer size/algorithm, record schema, persistent audit retention, exact event allowlist, cryptographic hash/signature algorithm, forward-secure key evolution, TPM binding, trusted time, crash dump format, metrics/tracing backend и Rust crates. tracing, tracing-core, log, Fuchsia Archivist and systemd FSS are references/candidates only; exact version, license, allocator/no_std requirements, unsafe code, concurrency and integration must be audited before dependency approval.

Реализация планируется по OBS-01…OBS-12 в ROADMAP.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.

## Audit evidence для конфликтов доверенного времени — DEC-050
Time Service передаёт в локальный Audit Service bounded evidence о существенных конфликтах: source identity/key version, server-list version, protocol, request/response digest or retained packet, nonce/request binding, receive order, signature/replay validation, reported timestamp/radius, calculated interval, fault-domain classification, monotonic/boot context, TrustedTimeState transition и операции, которые были ограничены.

- Доказательства Roughtime malfeasance сохраняются в форме, достаточной для независимой повторной проверки nonce chain и signed responses; обычное расхождение источников маркируется как disagreement, а не как proven malfeasance.
- Записи ограничены по размеру/частоте; exhaustion не должен бесконечно потреблять Emergency Reserve или ломать систему. Неполная запись явно помечается. Retention, encryption, forward integrity и export policy остаются предметом OBS-спецификации.
- Никакой сетевой отчёт/telemetry не отправляется без явного пользовательского действия согласно DEC-028. Автоматическая публикация malfeasance reports может раскрывать сетевую активность и не является обязательной частью локального обнаружения.
- Scoped temporary quarantine не равен вечному глобальному blacklist; permanent key revocation требует отдельного authority/policy process.

DEC-050 не утверждает, что audit implementation или Roughtime client уже существуют.
