# Безопасность приложений и модель capabilities

Статус: DEC-026, архитектурное решение. Точная kernel ABI, manifest schema, quotas и revocation implementation не выбраны.

## 1. Цель и базовый принцип
«Синица» использует гибридную модель: object-capability security и zero ambient authority — фундамент; sandbox profiles, декларативные manifests, portals, пользовательские разрешения и enforceable resource quotas — дополнительные уровни. Каждый процесс стартует с минимальными полномочиями. Отсутствие capability означает отсутствие доступа к объекту, даже если процесс знает его путь, имя службы или сетевой адрес.

Capability — неподделываемая ссылка/handle на конкретный объект или сервис с определёнными rights. Это не строка, которую можно угадать, не pathname и не обычный bearer token в приложенческом протоколе. Kernel/runtime должны контролировать создание, передачу, ограничение прав, использование и отзыв capabilities.

## 2. Kernel capability model
У каждого процесса есть изолированное пространство handles/capabilities. CSpace/CNode и derivation tree — возможные модели, изучаемые по seL4, но конкретные структуры и ABI не утверждены. Минимальные свойства:
- capabilities нельзя подделать из пользовательских чисел/строк;
- права можно только сохранять или сужать при делегировании, но не повышать;
- объект имеет тип, identity, rights и lifecycle;
- передача capability происходит только через контролируемый IPC/handle transfer;
- закрытие handle и отзыв полномочия имеют определённые, тестируемые semantics;
- kernel проверяет права при каждой операции, а не доверяет ранее проверенному имени объекта.

## 3. Revocation и гонки
Revocation не сводится к удалению одного handle. Нужно определить поведение derived/duplicated handles, переданных потомкам, in-flight IPC, уже открытых объектов, shared-memory mappings, DMA buffers и очередей. Отзыв должен прекращать новые операции и инвалидировать зависимые полномочия согласно определённой модели. Уже начатые операции могут потребовать отмены или безопасного завершения; это зависит от типа объекта и должно быть явно описано.

Для shared memory и DMA требуется отдельная последовательность: stop new submissions, quiesce users/device, revoke mappings, invalidate translations/cache state as required, then release backing pages. Нельзя обещать «мгновенное стирание всех копий» без синхронизации, TLB shootdown, IPC cancellation и device quiescence. Revocation races и stale-handle use — обязательные тесты.

## 4. App manifests и runtime policy
Приложение может поставляться с декларативным manifest: идентификатор, версия ABI, publisher/signature metadata, запрашиваемые capabilities, sandbox profile, resource ceilings, portal intents и ограничения запуска. Manifest — запрос/описание, а не самовыдача полномочий.

Подпись пакета подтверждает целостность и происхождение в рамках update trust chain DEC-020; она не означает, что пользователь согласился на доступ к микрофону, документам или сети. Runtime authorization строится из системной базовой политики, происхождения пакета, sandbox profile, пользовательского consent и контекста. При конфликте действует deny. Приложение не может расширить права редактированием собственного manifest.

Супервизор/launcher создаёт процесс и передаёт только capabilities, одобренные runtime policy. Не выдаются ambient filesystem root, глобальная сеть, raw device access, доступ к другим процессам или глобальный input/screen capture. Native apps получают минимальный набор по умолчанию; compatibility profile для старых приложений может предоставлять адаптеры, но не ослабляет native defaults.

## 5. Portals / Powerbox
Чувствительные ресурсы предоставляются через trusted system brokers:
- File/Directory Picker: выбранный объект, минимальные read/write rights, scope и срок;
- Network Portal: scoped network policy, включая Tor-only constraints из DEC-021;
- Audio/Camera/Microphone: consent, активный индикатор и revocation;
- Screen/Window Capture: выбранная поверхность, цель, срок и отзыв согласно DEC-022;
- Device/USB: конкретное устройство и разрешённые операции;
- Clipboard/Drag-and-drop: ограниченная передача данных между приложениями/доменами.

Portal должен показывать доверенную системную UI, проверять вызывающее приложение и parent surface, связывать ответ с конкретным запросом и выдавать ограниченную capability. Одноразовый grant может быть session-scoped; persistent grants — отдельное явное решение пользователя. Выбранный файл не должен автоматически открывать весь родительский каталог. Если операция требует каталога, scope запрашивается отдельно.

## 6. Resource quotas и DoS
Capability isolation не ограничивает расход ресурсов автоматически. Супервизор и соответствующие kernel/service managers enforce-ят hierarchical quotas:
- physical/virtual memory и pinned/shared pages;
- threads, processes и CPU time/scheduling budget;
- capabilities/handles и IPC endpoints/queue bytes/messages;
- storage quota, temporary data и cache;
- network connections, bandwidth и packet/queue budgets;
- device-specific resources, DMA buffers и GPU/audio/input queues.

Нужны reserved capacity для kernel, recovery, compositor, supervisor и security brokers; accounting against actual owner; backpressure; deterministic allocation failure; safe OOM policy; предотвращение fork/thread bombs и queue flooding. UI warnings и manifest values без enforcement не являются защитой. Limits должны быть профильно настраиваемыми и проверяемыми.

## 7. Disposable / ephemeral sandboxes
Disposable profile запускает приложение в отдельном ephemeral namespace и storage domain с минимальными capabilities. Временные файлы могут размещаться в RAM-backed storage, но RAM-backed не означает зашифрованное или гарантированно стираемое хранилище. При завершении supervisor прекращает процесс, отзывает capabilities, закрывает IPC, отцепляет mounts/objects и очищает временное состояние настолько, насколько это поддерживает платформа.

Нельзя заявлять мгновенное физическое zeroization всех данных: остатки могут существовать в RAM cells, CPU caches/registers, swap/hibernation, crash dumps, device buffers, firmware или внешних журналируемых сервисах. Для disposable profile запрещено экспортировать persistent user data без явного portal grant. Для особо недоверенных документов возможна отдельная disposable VM в будущем, но это не базовая модель всех приложений и не обещание Qubes-equivalent isolation.

## 8. Confused deputy
Каждый broker/service проверяет authority инициатора для конкретной операции. Собственные права сервиса не заменяют права клиента. Сервис не должен принимать путь, имя пользователя, PID или boolean «разрешено» как достаточное доказательство полномочий. IPC request связывает caller identity, capability/object identity, rights, operation parameters, cancellation/lifetime и audit context.

При делегировании сервис передаёт capability с ограниченными rights/scope, а не делает операцию от своего имени без проверки. Исключения допустимы только для явно определённых privileged brokers с отдельной политикой и подтверждением. Особое внимание: VFS/namespace, network broker, compositor, audio, input, device manager, update manager и file picker.

## 9. Угрозы и ограничения
Модель уменьшает последствия компрометации приложения и случайного избыточного доступа, но не гарантирует безопасность при компрометации ядра, supervisor, trusted compositor, portal broker, firmware или цепочки подписи. Capabilities не предотвращают side channels, resource abuse без quotas, ошибки confused deputy, логические ошибки самого разрешённого сервиса и атаки на физическое устройство.

## 10. Проверки и критерии приёмки
- приложение без capability не открывает файл по угадываемому пути и не подключается к службе по известному имени;
- передача capability не может повысить rights;
- revocation проверяется для copied/derived handles, in-flight IPC, mappings и DMA;
- manifest не может сам себе выдать разрешение; подпись пакета не заменяет consent;
- portal grant ограничен выбранным ресурсом и корректно отзывается;
- sandbox не читает данные другого приложения и не получает raw device/network access без grant;
- quotas блокируют memory/thread/process/IPC/network/storage exhaustion и сохраняют reserved system capacity;
- disposable teardown отзывает handles и удаляет временные namespace/storage; остаточные риски документированы;
- confused-deputy тесты подтверждают проверку caller authority на каждой операции;
- compatibility profile не расширяет права native apps.

## 11. Исследовательские источники
Fuchsia Component Framework, seL4 CSpace/derivation, Capsicum, Flatpak/XDG portals и Xous являются исследовательскими reference points. Их модели различаются: нельзя считать Fuchsia manifest routing, seL4 kernel capabilities, Capsicum descriptor mode и Xous server IDs взаимозаменяемыми. Перед выбором реализации провести threat model, API/version audit, license review и adversarial testing.

## Пакетные манифесты и permission diff — DEC-029
Пакетный манифест декларирует identity, content, entry points, runtime/dependencies и requested capabilities. Он не выдаёт полномочия. Effective grants вычисляются runtime policy по DEC-026; package signature подтверждает provenance/integrity, но не заменяет consent. При обновлении сравниваются effective grants старой и новой версии; любое расширение требует подтверждения до активации. При отказе текущая версия остаётся активной, если её trust/security status не отозван отдельно. Package code доступен как immutable/read-only view; изменяемые данные размещаются в отдельном app namespace. Uninstall отзывает capabilities/handles; shared blobs удаляются только после проверки всех active/rollback/runtime references. Физическое zeroization SSD/flash не гарантируется.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.
