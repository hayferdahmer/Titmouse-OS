# Давление памяти и OOM recovery

Статус: архитектурное решение; реализация и численные параметры не утверждены.
Связанные решения: DEC-006…DEC-012, DEC-026…DEC-028, DEC-031, DEC-032.

## 1. Цели и инварианты

При нехватке памяти система должна сохранять работоспособность минимального критического контура, не допускать бесконечного ожидания зависшего приложения, минимизировать потерю пользовательских данных и безопасно отзывать ресурсы. Никакая OOM-политика не обещает абсолютную защиту всех процессов или мгновенное возвращение всей физической памяти.

- Учёт памяти ведётся по процессам и security domains; shared, mapped, IPC и device-pinned ресурсы учитываются отдельно, чтобы не приписывать одну страницу нескольким владельцам как независимое потребление.
- Защищённые резервы конечны и измеримы; защита не равна неограниченному праву аллокации.
- Критический путь OOM не должен зависеть от обычного heap allocator или блокировки, удерживаемой потенциальной жертвой.
- Завершение процесса не считается завершением DMA, отзывом всех capabilities или освобождением всех shared pages.
- Возвращаемые страницы не могут быть повторно выданы до завершения CPU/device access и соблюдения zero-on-allocation из DEC-006.

## 2. Уровни давления памяти

- **LOW:** reclaim clean/reloadable caches и временных буферов; активные процессы не затрагиваются.
- **MEDIUM:** асинхронный MemoryPressure::Trim, сокращение необязательных leases, выгрузка восстанавливаемого состояния приложениями; новые необязательные memory overrides могут быть отклонены.
- **HIGH:** ограничение новых commitments, пауза допустимых фоновых задач, controlled eviction только в разрешённое хранилище; уведомление пользователя о риске тяжёлых приложений и несохранённой работы.
- **CRITICAL:** отмена необязательных leases, reclaim, выбор OOM-кандидата и bounded escalation. Системные гарантии и safety invariants сохраняются.

Переходы используют hysteresis/recovery watermark, чтобы избежать oscillation. Пороговые значения определяются измерениями на целевых конфигурациях; фиксированные проценты RAM не назначаются заранее.

## 3. Выбор кандидата OOM

Сначала выполняется фильтрация:

1. Kernel Critical не является обычным кандидатом.
2. System Essential защищён квотами/резервами; аварийное завершение — отдельный recovery path, если безопасное продолжение системы невозможно.
3. System Important имеет повышенную защиту, но не абсолютный иммунитет.
4. Остальные процессы группируются по роли и recoverability: disposable/background tasks раньше активных интерактивных задач с ценной работой.

Затем внутри допустимого класса рассчитывается динамический score: квотное превышение, темп роста, attributed private/reclaimable memory, стоимость teardown, recoverability, текущая активность и доверенный сигнал dirty state. Система выбирает кандидата из самого низкого допустимого класса, а не глобально сравнивает несопоставимые процессы.

Нарушение квоты/pathological growth существенно повышает score риска и обычно делает процесс предпочтительным кандидатом. Но shared memory attribution должна быть доказуемой; System Important не убивается автоматически, если его отказ нарушит security invariant. Сначала применяются throttling, отказ новых allocations, ограничение и supervised restart/recovery.

has_unsaved_data не является правом, которое приложение может выставить само. Session Manager/Document Portal предоставляет ограниченный trusted signal о состоянии документов/транзакций. Он лишь повышает цену завершения внутри класса и никогда не отменяет квоты или CRITICAL recovery.

После каждого reclaim/teardown система обновляет accounting и пересчитывает score; устаревший рейтинг не используется для массового kill.

## 4. Многоступенчатая эскалация

1. **Reclaim:** clean caches, reloadable mappings и необязательные system buffers.
2. **Trim:** MemoryPressure::Trim с bounded asynchronous notification; отмена необязательных resource leases.
3. **EmergencySave:** короткая возможность сохранить уже подготовленное состояние через заранее разрешённый portal/descriptor и preallocated buffers.
4. **TerminateRequest:** запрос контролируемого завершения с тем же общим deadline; приложение не может продлевать deadline.
5. **Forced teardown:** изоляция процесса, отзыв полномочий, остановка потоков и безопасное освобождение ресурсов.

Каждая стадия ограничена по времени и проверяет memory pressure заново. При достижении recovery watermark эскалация прекращается. Если процесс не отвечает или не демонстрирует bounded progress, система переходит дальше без бесконечных повторов.

Таймауты — policy parameters, зависящие от уровня CRITICAL, платформы и измерений. 100–300 мс допустимы как начальный benchmark диапазон для отдельных emergency notification/save budgets, но не как универсальный аппаратный deadline. Общий escalation budget и budget каждой стадии должны быть конечными.

## 5. Emergency Save и память

Во время EmergencySave процесс получает ограниченный budget. Новые memory commitments и расширение heap запрещаются либо ограничиваются заранее выделенной квотой. Уже выделенные буферы остаются доступны для записи; иначе сохранение само станет невозможным. I/O допускается только через ранее выданный, ограниченный канал/descriptor и bounded portal contract. ОС не обещает успешное сохранение зависшего процесса, не поддерживающего crash-safe save или при недоступном storage.

Нельзя позволять приложению резервировать неограниченные emergency buffers заранее: они учитываются в quota и должны быть ограничены. Save path не должен требовать больших новых allocations или блокировать reaper.

## 6. Forced teardown и DMA

1. Атомарно перевести процесс в Terminating, запретить новые IPC/handle transfers и новые потоки.
2. Скоординировать остановку потоков на всех CPU (scheduler rendezvous/IPI); дождаться ограниченного подтверждения. Не считать отправку IPI доказательством, что все ядра уже прекратили доступ.
3. Применить endpoint-specific policy к in-flight IPC: cancel, drain или fail requests; не оставлять неопределённые операции.
4. Отозвать capabilities/derived handles и закрыть доступ к mappings; выполнить необходимые TLB shootdowns до повторного использования страниц.
5. Если процесс управлял устройством или имел DMA buffers: device manager инициирует quiesce/stop/reset, отзывает IOMMU mappings и подтверждает прекращение DMA. При отсутствии подтверждения связанные страницы остаются pinned/quarantined; нельзя освобождать их ради красивого OOM-счётчика.
6. После доказанного прекращения CPU/device access освободить private resources. Shared pages освобождаются только после снятия всех ссылок.
7. Повторно учесть память и проверить достижение recovery watermark.

Если устройство невозможно безопасно остановить, приоритет — изоляция/сброс устройства или переход к Recovery, а не возврат DMA-страниц allocator преждевременно.

## 7. OOM-Reaper critical path

Reaper использует заранее зарезервированные bounded metadata и буферы; критические операции не вызывают обычный heap allocator. Не допускаются бесконечные ожидания mutex/IPC, принадлежащих жертве. Очереди, число кандидатов и объём работы ограничиваются; повторный выбор terminating process запрещён через состояние/generation.

Zero-allocation — требование к reaper и его критическому пути, а не ко всем службам и не к emergency-save write path. Не требуется массово затирать каждую страницу синхронно в момент OOM: allocator гарантирует zero-on-allocation до передачи фрейма новому владельцу. Чувствительные страницы могут иметь отдельный lifecycle очистки, не нарушающий безопасное владение и DMA quiescence.

## 8. Сценарии отказа и обязательные проверки

- зависший процесс не читает IPC и не отвечает на EmergencySave;
- процесс игнорирует Trim и продолжает аллокации;
- активное приложение нарушает квоту, но заявляет dirty state;
- shared memory и IPC buffers не должны приводить к ошибочной атрибуции;
- System Important превышает квоту; Network Broker не открывает direct egress после падения Tor;
- IPI/rendezvous задержан на одном CPU;
- stale capability, in-flight IPC и TLB shootdown race;
- DMA не прекращается после crash/kill драйвера; IOMMU отсутствует или ошибочно настроен;
- storage недоступно/заполнено во время EmergencySave;
- reaper запускается при исчерпанной heap и при повреждённых/исчерпанных metadata pools;
- повторные OOM события, конкурирующие reclaim/kill и hysteresis;
- проверка отсутствия повторной выдачи страниц до quiescence и zero-on-allocation.

QEMU/fault injection покрытие вводится по мере готовности подсистем. QEMU не заменяет проверку реального IOMMU/DMA поведения на аппаратной матрице.



## 9. Последний рубеж: DEGRADED_MEMORY и Recovery (DEC-033)

### 9.1 Условия входа
DEGRADED_MEMORY включается, когда bounded reclaim, trim, отзыв необязательных leases и допустимая OOM-эскалация не восстановили recovery watermark либо когда дальнейшее выделение ресурсов угрожает обязательным инвариантам. Пороговые условия должны учитывать доступные фреймы, pinned/DMA memory, прогресс reclaim и состояние критических служб; один процент заполнения RAM недостаточен.

### 9.2 Admission Freeze
Admission Freeze запрещает новые необязательные commitments, а не все операции памяти без разбора:
- запретить обычный spawn и создание новых необязательных служб;
- отклонять новые/увеличенные memory commitments для непривилегированных доменов;
- ограничивать создание новых IPC endpoints, очередей, shared mappings и файловых операций, которые требуют новых буферов;
- сохранять close, munmap, освобождение handles/capabilities и другие операции уменьшения ресурсного следа;
- разрешать только заранее ограниченные recovery/system operations из защищённого резерва;
- не считать write автоматически безопасным: файловая запись может потребовать allocation, metadata update, journal space или блокировку. Разрешение записи возможно только через bounded/preauthorized I/O contract.

Конкретные errno/ABI-коды, перечень исключений и переходы состояний будут определены в syscall/IPC спецификации.

### 9.3 Emergency Reserve Pool и аварийный интерфейс
Система резервирует bounded ресурсы для OOM-Reaper, Supervisor/Recovery handoff, минимального Input path, диагностического маркера и, если платформа позволяет, минимальной аварийной консоли. Резерв:
- отделён от обычных доменных quotas и недоступен приложениям/System Important;
- разбит на классы/пулы с учётом возможного отказа одной подсистемы;
- не требует полноценного compositor для аварийного сообщения;
- имеет заранее определённые верхние границы и проверяемые пути исчерпания;
- не получает численную величину до измерений и проверки memory layout.

Значение 4–8 MiB из внешнего предложения — гипотеза для benchmark, не принятое архитектурное значение и не универсальная рекомендация.

### 9.4 Safe shutdown / Recovery handoff
Последовательность best-effort с bounded deadlines:
1. Зафиксировать состояние DEGRADED_MEMORY и остановить новые необязательные commitments.
2. Отменить/приостановить необязательные задачи и leases; сохранить работоспособность критического ввода и Supervisor.
3. Выполнить разрешённый bounded flush/checkpoint файловых систем. Не ждать бесконечно; отметить частичный/неуспешный flush.
4. Записать аварийный audit marker/checkpoint, если Audit Service доступен; неполноту цепочки явно обозначить.
5. Закрыть сетевые пути fail-closed; остановить/изолировать сетевые службы в соответствии с их lifecycle.
6. Отозвать секретные capabilities и очистить временный ключевой материал по протоколам cryptod/storage/device lifecycle; не считать очистку всех ключей обязательным условием возврата памяти.
7. Выполнить Recovery handoff или controlled reboot только после необходимых device/DMA quiescence checks. При неподтверждённом DMA память остаётся pinned/quarantined до аппаратного reset/Recovery path.

### 9.5 Ограничения и гарантии
- Ни аварийный UI, ни Emergency Reserve не гарантируют сохранение пользовательских документов.
- sync/flush, audit sealing и zeroization могут завершиться частично или не завершиться; каждый имеет bounded deadline и явный статус.
- Watchdog обнаруживает отсутствие прогресса, но таймауты зависят от платформы/измерений.
- Если нельзя доказать безопасность продолжения, система выбирает Recovery/stop, а не продолжает работу с ослабленными инвариантами.
- Tor/network service failure никогда не открывает direct egress.

## 10. Открытые решения


Не утверждены: точные пороги LOW/MEDIUM/HIGH/CRITICAL и recovery watermark; численные quotas/reserves; формула score; максимальный общий escalation budget и per-stage deadlines; формат trusted dirty-state contract; emergency-save ABI; точная модель shared-page accounting; поведение при невозможности quiesce конкретного устройства; конкретные структуры/алгоритмы reaper. Их выбор требует прототипов, workload benchmarks и fault-injection tests.

## 11. Emergency Reserve Pool — гибридные защищённые резервы (DEC-034)

### 11.1 Модель пулов
Используется двухуровневая модель:
- **Tier 1 — protected minima:** ограниченные заранее выделенные ресурсы для минимального критического контура: OOM-Reaper metadata/buffers, kernel/supervisor recovery primitives, безопасная остановка устройств и DMA/IOMMU accounting, а также минимальный аварийный input/diagnostic path в объёме, подтверждённом реализацией.
- **Tier 2 — shared emergency pool:** bounded общий пул для остальных явно разрешённых recovery-операций, включая отдельные квоты supervisor/domain managers, критического VFS flush/checkpoint и восстановления служб.

Не требуется создавать отдельный физический пул для каждой функции. Заранее выделенные статические структуры или буферы предпочтительны, если они обеспечивают требуемую гарантию. Полноценный compositor, framebuffer overlay и графический стек не входят в обязательные гарантии Tier 1.

### 11.2 Изоляция и заимствование
- Обычные процессы и обычные allocations не могут расходовать Tier 1 или Tier 2.
- Tier 2 не может заимствовать, вытеснять или уменьшать защищённые минимумы Tier 1.
- Потребитель Tier 1 может получить ограниченный дополнительный ресурс из Tier 2 только по заранее определённой политике, с отдельной квотой, проверкой назначения и верхней границей.
- Неограниченное или рекурсивное заимствование запрещено.
- Capability необходима для доступа, но не заменяет проверку identity, pool/tier, purpose, quota, system state и типа ресурса.
- Все лимиты и правила должны быть проверяемыми; обычный allocation path не должен иметь скрытого доступа к резерву.

### 11.3 Учёт, жизненный цикл и возврат
Каждая выдача маркируется как минимум consumer/service identity, security domain, pool/tier, purpose, размером, generation/lease и состоянием жизненного цикла. Учёт должен обнаруживать double-free, stale lease, orphaned allocation, counter overflow, quota abuse и утечки.

Ресурс возвращается после завершения конкретной аварийной операции и подтверждения отсутствия CPU, IPC, mapping и device/DMA references. Выход из DEGRADED_MEMORY не является достаточным условием автоматического возврата всех резервов. DMA-страницы остаются pinned/quarantined, пока остановка DMA и отзыв IOMMU mappings не подтверждены.

При нарушении квоты или утечке система фиксирует ограниченный audit event, блокирует или ограничивает новые выдачи соответствующему потребителю и запускает контролируемое восстановление. Безопасный restart может быть выбран после отзыва полномочий и ресурсов; автоматический запрет всех выдач до перезапуска не является универсальной политикой. Audit не должен сам зависеть от исчерпанного обычного heap или неограниченно потреблять Tier 1.

### 11.4 Размеры и реализация
Размеры пулов, квоты, конкретные потребители, физическое размещение и admission rules остаются открытыми до memory-map analysis, workload benchmarks и fault injection. Резерв может сочетать физические страницы, заранее выделенные структуры и bounded object pools. Значения вроде 4–8 MiB не утверждены.

Linux mempool_t/watermarks, seL4 Untyped/Capabilities, Fuchsia memory objects и Hubris static allocation используются только как исследовательские ориентиры. Их API, гарантия или модель полномочий не переносятся автоматически в Titmouse OS.

## 12. Последний рубеж при исчерпании Emergency Reserve Pool (DEC-035)

### 12.1 Переход в zero-allocation fallback
Если Tier 1 и Tier 2 исчерпаны, обычные allocations запрещены. Критический путь использует только заранее выделенные структуры и bounded операции. Перемещение уже существующего объекта в teardown/quarantine не должно требовать новой heap allocation. Intrusive links допустимы только там, где object lifetime, ownership, pinning и concurrency доказаны. Это «0 heap allocations» для операции, а не «0 байт метаданных». Для остальных объектов используются заранее выделенные bounded descriptors, rings или bitmaps. Если capacity исчерпана, объект остаётся учтённым в исходном/карантинном состоянии; запрещено терять его из учёта ради продолжения.

### 12.2 Serial Reclaim
При конкуренции за последние emergency resources OOM-Reaper может сериализовать teardown: одна цель обрабатывается за раз, следующая начинается после завершения предыдущего teardown либо после явной фиксации предыдущей цели в безопасном карантине. После каждого шага выполняется повторная оценка pressure и доступного резерва. Serial Reclaim уменьшает пиковую потребность в metadata и параллельных операциях, но не гарантирует освобождение страниц: если цель не завершила CPU/DMA access, память остаётся pinned/quarantined.

### 12.3 DMA и device quarantine
Если остановка устройства не подтверждена:
- запретить новые DMA submissions/mappings для устройства и отозвать driver capabilities;
- инициировать device quiescence/reset по поддерживаемому протоколу;
- при наличии IOMMU отозвать mappings и выполнить требуемые invalidation/synchronization operations, подтвердив их завершение;
- учитывать, что уже начатые DMA-транзакции могут потребовать отдельного drain/reset/containment; изменение IOMMU tables само по себе не доказывает прекращение всех обращений;
- FLR допускается только при поддержке и после оценки side effects; успешный возврат команды reset не заменяет проверку DMA quiescence;
- при отсутствии надёжной IOMMU/device isolation страницы остаются pinned/quarantined до более сильного platform/device reset или Recovery.

Страницы не возвращаются allocator, пока CPU, device, DMA, mappings, TLB и прочие references не отозваны или не доказано их прекращение. Потеря устройства предпочтительнее повреждения памяти другого владельца.

### 12.4 Recovery threshold и последний выход
Recovery handoff начинается, если bounded fallback не восстанавливает минимальный запас Tier 1 либо критические инварианты памяти, CPU/DMA safety или изоляции нельзя гарантировать. Используется заранее подготовленный bounded handoff path. Аварийный marker может быть записан только в проверенный заранее выделенный sink; UART/persistent platform channel являются условными вариантами, а NVRAM/ACPI region не считается универсально доступным или безопасным.

Если Recovery handoff не может быть выполнен безопасно, платформа использует доступный controlled stop/reset path. Panic — последний механизм диагностики/остановки, а не разрешение продолжить работу с нарушенными инвариантами. Успешная запись маркера, flush, reset или reboot не гарантируется при отказе оборудования.

### 12.5 Ограничения и тестирование
Все emergency queues/descriptors и metadata capacity должны быть bounded. Intrusive structures не являются обязательным глобальным контейнером и требуют отдельного доказательства lifetime/aliasing/concurrency safety. Проверяются исчерпание всех резервов, одновременные OOM victims, serial reclaim, очередь quarantine capacity exhaustion, IOMMU invalidation failure, delayed/in-flight DMA, unsupported FLR, отсутствие IOMMU, Recovery handoff failure и controlled reset.

## 13. Гибридный Recovery handoff (DEC-036)

### 13.1 Phase 1 — In-Place Quiesce & Record
Текущая среда выполняет только ограниченные bounded операции подготовки безопасного выхода; она не пытается ремонтировать A/B-слоты, переписывать системный образ или выполнять сложную проверку/починку файловой системы в условиях критического OOM или подозрения на повреждение.

Разрешённый набор операций:
- запретить новые необязательные commitments и остановить/ограничить необязательную работу;
- безопасно изолировать отказавшие службы и устройства; неподтверждённые DMA-ресурсы оставить pinned/quarantined согласно DEC-035;
- сформировать минимальную версионированную RecoveryReason capsule и записать её в заранее проверенный bounded sink, если он доступен;
- выставить Recovery boot request через поддерживаемый boot-control механизм;
- выполнить best-effort zeroization только доступного текущему контуру ключевого материала и best-effort flush с bounded timeout и статусом неполноты.

Нельзя задерживать stop/handoff из-за недоступного журнала, persistent sink или flush. Zeroization не означает очистку всех копий ключа в регистрах, CPU caches, DMA buffers, firmware или неподконтрольной памяти. Нельзя считать, что все секреты можно безопасно очистить при любом отказе.

### 13.2 Phase 2 — Cold Recovery
Полноценная диагностика и восстановление выполняются только после перезагрузки в отдельно проверенный Recovery image. Загрузочная цепочка проверяет доверие к образу Recovery; сама Recovery проверяет A/B slots и выполняет rollback/repair по DEC-018…DEC-020. Она не доверяет volatile state предыдущего запуска.

Reset не гарантирует очистку всей физической RAM или возврат «100% памяти». Инициализация памяти, reset domains и возможные остаточные данные зависят от платформы и firmware; Recovery должна безопасно переинициализировать доступную память и не принимать прежние указатели/таблицы как доверенные.

### 13.3 Boot Handoff Capsule
Минимальная `RecoveryReason` capsule может содержать: version/length, reason code (`OOM_EXHAUSTED`, `INTEGRITY_VIOLATION`, `ESSENTIAL_SERVICE_FAILURE`), boot/session identifier, bounded attempt counter и диагностический digest. Секреты и полные логи запрещены. Capsule валидируется по версии, длине, полям, целостности/аутентичности и anti-replay/rollback policy; недействительная capsule трактуется как недоверенная подсказка, а не как команда ослабить защиту.

UEFI NVRAM variable, reserved RAM, ACPI ERST/pstore/ramoops или отдельная boot-control область — альтернативные platform-specific backends, не универсальная гарантия. Нужно проверить сохранение при конкретном reset type, atomicity, endurance, доступность из Limine/Recovery, permissions и защиту от подмены. Произвольная EFI variable не считается автоматически известной Limine; Android BCB — только архитектурный референс, не совместимый интерфейс.

### 13.4 Boot-loop breaker
Boot manager/Recovery отслеживает ограниченное число неудачных boot/recovery attempts и не допускает бесконечный автоматический цикл. После достижения настроенного и протестированного порога — минимальная диагностическая консоль, выбор доверенного слота/внешнего Recovery либо controlled stop. Порог не фиксируется без модели отказов и платформенного тестирования. Persistent counter должен иметь защиту от corruption/replay/rollback; при отсутствии надёжного monotonic storage гарантия ограничена и это явно документируется.

### 13.5 Trust downgrade и TPM
После достоверно установленного `INTEGRITY_VIOLATION` или компрометации security-critical path автоматическая TPM-assisted unlock для затронутого recovery flow запрещается; требуется пароль или независимый Recovery Key согласно политике ключей. PCR используются для measured boot и policy evaluation, но не являются универсальным persistent flag/NVRAM. Состояние запрета должно храниться/передаваться через проверенный authenticated boot policy mechanism. Неизвестная или неподтверждённая причина не должна автоматически менять unlock policy в сторону меньшей защиты.

### 13.6 Проверки
Проверить: отказ/исчерпание persistent sink; torn/partial capsule; повреждённую, устаревшую и replayed capsule; холодный и тёплый reset; Recovery image verification failure; boot-loop и повреждение counter; отсутствие monotonic storage; integrity failure с TPM-assisted unlock disabled; OOM без необоснованного trust downgrade; zeroization best-effort и недоступные копии; interrupted flush; Limine interoperability; A/B rollback после чистой загрузки.

### 13.7 DEC-037 — гибридное хранение Boot Handoff Capsule

#### Backend policy
Используется гибридная модель с проверкой возможностей платформы. Предпочтительный постоянный backend-кандидат — выделенная Boot Control metadata region на накопителе. Reserved RAM может быть вторичным быстрым каналом только при доказанной сохранности через конкретный reset type. UEFI NVRAM и ACPI ERST остаются альтернативами. Ни один backend не считается обязательным или доступным по умолчанию.

Отдельный раздел/диапазон не означает, что Limine умеет читать его формат. Нужен отдельный проверенный reader/writer в загрузочной цепочке или Recovery. Аварийная запись не должна требовать полноценной файловой системы; block I/O, ordering, flush/barrier, readback и durability semantics должны быть определены для конкретного backend. При зависании дискового контроллера disk backend может оказаться недоступен.

Reserved RAM исключается из Bitmap Allocator и имеет строгого владельца. Сохранность при warm reset проверяется на целевой платформе; cold reset и потеря питания не сохраняют volatile state. Linux pstore/ramoops — только референс.

#### Torn-write and record format
Предпочтителен bounded ping-pong формат из двух независимых record slots либо эквивалентный журнал. Запись выполняется в неактивный слот; каждый record содержит version, length, generation/sequence, reason code, bounded identifiers, digest и commit state. Backend подтверждает commit только после проверяемых flush/readback/order guarantees. Recovery выбирает самый новый полностью валидный record. Если durability semantics неизвестны, нельзя обещать защиту от torn write.

CRC32C может выявлять случайное повреждение, но не защищает от злонамеренной подмены. MAC/signature применяется только с проверенной схемой ключей. `seq_num` и два слота не защищают от replay старой корректной копии.

#### Authentication, rollback and schema
Runtime доступ ограничивается capabilities и доступен только доверенному boot/recovery контурy. Для offline tampering нужна криптографическая аутентификация. Эфемерный session key нельзя считать доступным после reboot без защищённой передачи/обёртывания. TPM-sealed key — platform-specific кандидат с measured-boot policy, а не обязательная зависимость. Защита от rollback требует независимого доверенного monotonic anchor; без него counter/anti-replay guarantees ограничены и должны быть обозначены.

Формат — переносимая byte-level schema с фиксированным endian, version/length, allowlisted reason codes, строгой проверкой диапазонов и reserved fields. Не полагаться на `#[repr(C)]`, padding или конкретный ABI. Размер record и алгоритмы не утверждаются до выбора backend и анализа протокола.

#### Backend failure semantics
Backend discovery/qualification выполняется по платформе и reset type. Один канал может отказать; bounded handoff продолжается без бесконечных повторов и без ожидания недоступного sink. При отказе обоих каналов Recovery трактует отсутствие capsule как `UNVERIFIED_CRASH`, проверяет boot-chain trust и критические A/B metadata. Полная диагностика/repair и дополнительная аутентификация запускаются по evidence и security policy, а не автоматически только из-за отсутствия записи.

#### Required validation
Проверить: disk controller hang, partial/torn writes, reordered writes, interrupted flush, readback mismatch, corrupt slots, stale/replayed valid records, counter rollback, key unavailable, TPM absent/policy mismatch, invalid schema/length/version, reserved RAM overwritten by allocator, warm/cold reset persistence, power loss, Limine handoff interoperability, unavailable Recovery reader, simultaneous backend failures и bounded timeout. До прохождения испытаний backend остаётся experimental.

### DEC-038 — доверенный monotonic counter и уровни anti-rollback

Выбрана гибридная модель: TPM 2.0 NV Counter — предпочтительный кандидат после квалификации; альтернативный platform-backed monotonic backend допускается только при доказанной поддержке и защищённом пути доступа. При отсутствии квалифицированного якоря используется явно деградированный режим SoftwareOnlyDegraded; MAC, подпись, generation и ping-pong slots сами по себе не предотвращают replay старой корректной копии.

NV writes должны быть редкими и ограниченными. Запрещено увеличивать TPM counter на каждое штатное выключение или каждую запись Boot Handoff Capsule. Точные security events, транзакции и правила повторов задаются отдельным протоколом. Write-endurance не задаётся универсальной цифрой: проверяются характеристики конкретного TPM, firmware behavior, NV limits и последствия TPM clear/update. User-space не получает прямого доступа к increment; требуется узкий доверенный authority, rate limiting, quotas и audit для защиты от wear-out DoS.

TPM NV attributes и policies (TPMA_NV_POLICYWRITE, PolicyPCR, hierarchy/ownership attributes и прочие) выбираются только после проверки TCG semantics и platform behavior. Нельзя считать фиксированную комбинацию универсальной. PCR-bound write policy обязана учитывать легитимные обновления measured boot и Recovery; она не должна создавать необратимую блокировку восстановления.

RPMB и иные platform backends остаются кандидатами, а не общей возможностью любого NVMe/eMMC/UFS. Требуются конкретная поддержка устройства/controller, provisioning/authentication key, доверенный boot/recovery access path, документированные counter/replay semantics и fault-injection.

AntiRollbackLevel фиксируется в RecoveryReason и audit:
- HardwareBackedQualified — backend и протокол квалифицированы; это не абсолютная защита от компрометации TPM/firmware.
- SoftwareOnlyDegraded — независимого monotonic anchor нет; подлинность записи может проверяться, но физический replay старой копии надёжно не предотвращается.
- UnavailableOrFaulted — ожидаемый anchor недоступен, повреждён, policy mismatch или операция отказала; запрещено молча понижать гарантию.

Уровень отражает фактическую qualification/health, а не факт обнаружения TPM. Hardened/Amnestic могут ограничивать высокорисковые операции без квалифицированного anchor; базовая загрузка старого оборудования и QEMU не блокируется автоматически. Транзакция anchor/capsule/A-B state должна иметь определённые ordering, power-loss recovery и идемпотентность. При ошибке нельзя заменять hardware anchor software counter на том же диске и продолжать заявлять anti-rollback.

Обязательные проверки: TPM absent/clear/lockout/NV exhaustion, legitimate PCR changes, firmware update, authorization loss, power loss вокруг increment/commit, stale capsule/A-B replay, counter mismatch, RPMB key/controller failure, QEMU/software-only и Recovery без qualified anchor. Конкретные атрибуты, write budget, event triggers и backend matrix остаются открытыми до протокольной и аппаратной квалификации.
## 14. Security Epoch и Boot-Attempt State — DEC-039
### 14.1 Разделение состояния
Security Epoch — редкая монотонная версия доверенного security state в qualified TPM NV Counter или другом qualified anchor. Boot-Attempt State — локальные попытки старта, tries, pending/confirmed slot и boot-loop breaker в Boot Control metadata. Не смешивать их и не инкрементировать аппаратный счётчик на каждый boot/shutdown.

Security Epoch меняется только по versioned policy для существенных security transitions: новая подтверждённая security baseline, отзыв/замена ключа, критическое Recovery, меняющее доверенное состояние. Все переходы проходят через boot/recovery authority; user-space не может произвольно менять эпоху.

Boot-Attempt State обеспечивает crash consistency, но его локальная копия может быть replayed атакующим с возможностью восстановить disk snapshot. Не заявлять, что локальный tries counter сам по себе даёт anti-rollback защиту. Для hostile replay нужна привязка к qualified monotonic anchor или явное принятие residual risk.

### 14.2 TPM hybrid counter — уточнение
TCG TPM 2.0 Part 1, §37.2.4.3 определяет counter hybrid index с TPMA_NV_ORDERLY. Его семантика специально сохраняет монотонность при orderly и non-orderly startup: после non-orderly startup значение корректируется на основании MAX_ORDERLY_COUNT, чтобы не потерять уже использованные increments. Это отличается от обычных hybrid NV indices, где volatile data может быть потеряна при нештатном shutdown.

Такой counter — допустимый кандидат для Security Epoch, но не обязательное решение: проверить поддержку TPMA_NV_ORDERLY для counter index, TPM_PT_ORDERLY_COUNT, rate limiting/TPM_RC_NV_RATE, поведение reset/clear, потерю питания, TPM firmware и конкретные vendor implementation. Если свойства не квалифицированы, не использовать его как trust anchor; применить обычный NV Counter или DEC-038 degraded level. Не предполагать, что все TPM имеют одинаковый modulus, endurance или availability.

### 14.3 Привязка записей к эпохе
Boot Control, A/B metadata и Boot Handoff Capsule содержат bound_security_epoch (или эквивалент в versioned schema). Поле должно быть покрыто MAC/signature, если требуется аутентификация; оно само по себе не предотвращает подделку или replay.

Управляющая запись для текущей загрузки должна быть согласована с текущим anchor. Старая эпоха не может разрешить загрузку образа ниже rollback floor. Старые capsules допускается хранить для диагностики, но они помечаются stale и не могут управлять boot/rollback. Отсутствие/неисправность anchor ведёт в DEC-038 Recovery/degraded path, а не к автоматическому повышению эпохи.

### 14.4 Crash-consistent переход эпохи
Протокол использует pending transaction, probationary boot и идемпотентное завершение:
1. Записать новую конфигурацию в неактивный слот; проверить подписи, manifest, digest, совместимость и readback; предыдущий подтверждённый слот сохранить.
2. Записать и проверить durable authenticated PENDING_EPOCH_TRANSITION с old/target epoch, slot digest, keyset/manifest version, transaction ID и recovery metadata.
3. Загрузить новый слот в probationary state и выполнить boot health assessment. Простого запуска user-space или app-controlled boot_successful недостаточно.
4. После успешной проверки boot/recovery authority выполняет monotonic increment.
5. Зафиксировать COMMITTED для target epoch и нового активного слота.
6. При power loss после increment, но до COMMITTED, Recovery сопоставляет anchor с pending transaction и идемпотентно завершает commit. Если increment не состоялся — безопасно возобновляет/откатывает pending transition. При противоречии — Recovery; никогда не понижать anchor автоматически.
7. После commit старый слот ниже rollback floor исключён из обычного fallback. Recovery должен оставаться доступным и совместимым с новым trust state.

Нельзя обещать атомарность TPM+disk. Нужны fault-injection tests на каждом write/flush/readback/boot/increment/commit boundary, а также повторное выполнение transaction. Boot-loop tries не расходуют Security Epoch.

### 14.5 Гарантии и остаточные риски
- Epoch binding помогает обнаруживать устаревшие управляющие записи только при доверенном anchor и аутентификации записи.
- Старый disk snapshot может восстановить локальный Boot-Attempt State; если он не привязан к защищённому anchor, атакующий может сбросить tries/boot-loop history.
- Anti-rollback anchor защищает только те версии/компоненты, которые реально включены в rollback policy; одна глобальная эпоха не заменяет per-component version constraints.
- TPM/firmware compromise, physical attacks, TPM clear/lockout, vendor bugs и отсутствие qualified anchor остаются отдельными residual risks.
- Recovery не должен автоматически понижать Security Epoch или отключать signature/integrity verification для «починки» старой установки.

Нормативные ориентиры:
- TCG TPM 2.0 Library Specification, Part 1, §37.2.4.3 (hybrid counter indices): https://trustedcomputinggroup.org/wp-content/uploads/TPM-2.0-1.83-Part-1-Architecture.pdf
- Android Verified Boot rollback protection: https://source.android.com/docs/security/features/verifiedboot/verified-boot
- systemd Automatic Boot Assessment: https://github.com/systemd/systemd/blob/main/docs/AUTOMATIC_BOOT_ASSESSMENT.md
- ChromiumOS Verified Boot design: https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot/
## 15. Rollback domains и совместимость компонентов — DEC-040
### 15.1 Три разных понятия
- `Security Epoch` (DEC-039) — глобальная монотонная граница доверия платформы.
- `Rollback Index` — монотонный минимум версии в конкретном критическом rollback domain; может повышаться без смены глобальной Security Epoch.
- `Compatibility Constraint` — минимальная/допустимая версия зависимого компонента или ABI. Это проверка совместимости, а не anti-rollback anchor.

### 15.2 Ограниченный vector
Вводится bounded logical rollback vector для небольшого числа критических domains: Boot/Recovery Chain, Microkernel/HAL, Base System Security Services. Глобальная Security Epoch учитывается отдельно. Это логические domains; не утверждается, что каждому нужен отдельный TPM NV index. Физическое размещение (один/несколько NV indices, иной qualified backend) выбирается после проверки TPM NV capacity, endurance, authorization, atomicity, reset/clear и vendor behavior. Универсальное число индексов или размер NVRAM не фиксируются.

Не создавать аппаратные счётчики для каждого драйвера, приложения или пакета. Для user-space использовать TUF/package metadata, подписанные manifests и dependency constraints. TUF metadata без доверенного persistent freshness state не защищает от всех сценариев восстановления старого полного disk snapshot.

### 15.3 Signed BOM и compatibility matrix
Системный release manifest/BOM должен содержать component identity/digest, security version/rollback index, ABI/API compatibility, допустимые версии зависимостей, keyset/trust version, Recovery compatibility и transaction identity. Boot chain проверяет подпись, digest, rollback floors и согласованность всего выбранного набора до commit; отдельные валидные подписи не должны позволять mix-and-match или downgrade через слабейший компонент.

Матрица versioned и декларативна. Manifest не может понижать аппаратный rollback floor. Package layer проверяет TUF targets/delegations, зависимости и package integrity; runtime права по-прежнему выдаются только через capability/permission model.

### 15.4 Recovery update independence
Recovery — отдельный boot-critical rollback domain. Его обновление — отдельная транзакция либо staged sequence с основным образом. Не вводится абсолютный запрет на один release train: обязательное условие — на каждом durable transition остаётся хотя бы одна доступная и проверенная Recovery environment, совместимая с текущим и целевым trust state. Новый Recovery должен быть записан, readback-проверен и верифицирован до того, как старый станет недопустимым по rollback floor. Recovery не может разрешать downgrade основной ОС ниже активного floor.

### 15.5 Staged rollout
- M1–M3: одна глобальная Security Epoch и один system rollback index для цельного base image; versioned compatibility manifest проверяется уже на этом этапе.
- При независимом обновлении критических слоёв вводится ограниченный logical rollback vector с миграционным протоколом и fault injection.
- Для user-space packages/drivers отдельные TPM counters не создаются; применяются TUF/package version policy и dependency constraints. Для hostile disk snapshot replay требуется отдельный qualified persistent anchor.

### 15.6 Референсы и residual risks
AVB rollback index locations — логические позиции в tamper-evident storage, не обязательные TPM NV indices. TUF не заменяет hardware monotonic storage. TCG RIM/platform certificates и Fuchsia ABI revision — ориентиры для состава и совместимости, а не готовая реализация anti-rollback. Ошибки матрицы, несогласованные индексы, компрометация signing keys, TPM clear/lockout и восстановление старых snapshots остаются в threat model.
## 16. Двухсторонняя авторизация Rollback Index — DEC-041
### 16.1 Authorize Target vs. Commit State
Release Authority подписывает release manifest/BOM, который связывает component/domain identity, целевой rollback index, digest образов, trust/keyset version, Security Epoch, compatibility constraints и transaction identity. Это разрешение на целевую версию, не команда немедленной записи в TPM.

Boot/Recovery Authority проверяет подпись и signer role, freshness, digest фактического образа, текущий rollback floor, DEC-040 compatibility matrix и pending transaction. Только этот доверенный контур может commit-ить защищённое monotonic state. Network updater, package manager, обычные приложения, user-space drivers и обновляемые службы не имеют прямой capability записи в anchor.

### 16.2 Probationary Boot
Новый слот запускается в probationary состоянии, пока прежний подтверждённый слот сохраняется. `boot_verified` формируется только Boot/Recovery Authority по заранее заданному набору проверок: boot-chain/image integrity, критические службы, Recovery availability, состояние storage/update transaction и ограниченное health window. Достижение user-space, app-controlled флаг или одиночное сообщение обновляемой службы не являются достаточным доказательством. Таймауты/health criteria версионируются; универсальная длительность не задаётся.

До успешного probationary boot rollback floor не повышается. При неудаче допускается возврат только к слоту, который не ниже уже committed floor и совместим с текущей Security Epoch.

### 16.3 Индекс и защита от исчерпания
Для каждого domain target index не ниже текущего committed floor. Равный индекс допустим только при разрешённой политике повторной установки той же security version; digest и transaction identity всё равно проверяются. Не устанавливается универсальный максимальный скачок. Для TPM NV Counter с increment-by-one нельзя выполнять неограниченный цикл инкрементов для достижения произвольного большого значения: схема версионирования, число записей, wear/rate limits и recovery semantics квалифицируются на конкретном TPM.

Boot/Recovery Authority проверяет ожидаемое текущее значение, обеспечивает idempotency/rate limiting и обрабатывает TPM errors без бесконечных повторов. Несогласованность, NV exhaustion или rate/lockout переводят update flow в Recovery/degraded anti-rollback state. Multi-domain commit следует DEC-039/DEC-040: TPM и disk не считаются одной атомарной транзакцией; pending state, readback, reconciliation и fault injection обязательны.

### 16.4 User-owned builds
Пользовательские сборки могут использовать отдельный user-owned trust namespace/profile/slot или rollback domain после явной активации через доверенную Recovery/присутствие пользователя. Пользовательский ключ не подписывает vendor manifest, не понижает vendor rollback floor, не меняет глобальную Security Epoch и не подменяет vendor Recovery. Переключение trust domains требует явного подтверждения и документированного recovery path. Если custom mode ослабляет anti-rollback, UI должен явно показывать это и не заявлять vendor baseline compliance.

### 16.5 Референсы и ограничения
AVB boot-control success marking, ChromiumOS Verified Boot, IETF SUIT RFC 9019/9124 и TPM PolicySigned/PolicyAuthorize/PolicyPCR — исследовательские ориентиры. TPM policy primitives требуют явной композиции; они не означают автоматически, что два независимых условия уже enforced. Конкретный протокол должен тестироваться на power loss, replay, signer compromise, probation failure, TPM rate/lockout и Recovery.

## 17. Компрометация Release Authority — DEC-042
### 17.1 Containment и Update Freeze
При достоверном отзыве либо подтверждённом подозрении затронутый key_id/delegated role немедленно исключается из новых установок. Соответствующий update domain переводится в UPDATE_FROZEN до проверки новой доверенной metadata. Сигнал отзыва не должен зависеть исключительно от потенциально скомпрометированного update channel: нужны metadata expiry/freshness, защита от freeze attacks, независимая доставка Root/Recovery metadata и ручной Recovery path.

Неактивный подозрительный слот исключается из загрузки, probationary boot и commit; его rollback index не повышается. Слот изолируется и сохраняется для ограниченного расследования. Автоматическое стирание не является обязательным: очистка выполняется после решения Recovery/политики сохранения доказательств. Уже committed rollback floor не понижается.

### 17.2 Threshold Root rotation и Security Epoch
Восстановление выполняется независимым offline Root threshold с проверкой последовательности Root metadata и пороговых подписей. Скомпрометированный ключ/role отзывается, новый ключ получает минимально необходимую делегацию. Base OS/boot-critical signing и app/package repository signing разделяются, чтобы компрометация app key не давала полномочий подписывать kernel/base image.

Security Epoch повышается, если инцидент меняет глобальное доверенное состояние или требует отсечь старую trust generation. Отзыв отдельного делегированного ключа не вызывает epoch increment автоматически: область компрометации и последствия определяются по DEC-039. Нельзя считать Root rotation завершённой, пока клиенты не проверяют цепочку новой Root metadata и не определены offline/stale-client ограничения.

### 17.3 Post-compromise image audit
Boot/Recovery Authority проверяет активный и предыдущие слоты: component/domain identity, image digest, signer key/role, release manifest/BOM, rollback index, Security Epoch, transaction/install evidence и окно возможной компрометации. Один только факт подписи отозванным ключом — индикатор расследования, но не полная оценка: важны полномочия ключа, момент компрометации и диапазон потенциально затронутых релизов.

Подозрительный активный образ ограничивается. Допустимое восстановление — verified repair/reinstall либо rollback только к образу, удовлетворяющему действующему rollback floor и trust policy. Нельзя обещать автоматическое обнаружение всех скомпрометированных образов или очистку всех следов.

TPM-assisted unlock приостанавливается, если затронуты соответствующая measured-boot chain, PCR policy, unlock authority или достоверность Recovery state. Безусловно отключать TPM unlock при любом отзыве release key нельзя.

### 17.4 Делегации, гарантии и residual risks
TUF/Uptane delegations и threshold Root уменьшают blast radius, но не заменяют monotonic anti-rollback anchor и не гарантируют доставку отзыва изолированному устройству. Release signing, build infrastructure, Root governance и Boot/Recovery commit authority должны оставаться разными ролями. Подписанный release manifest разрешает target, но локальный rollback state фиксирует только Boot/Recovery Authority после DEC-041 probation protocol.

Сроки metadata, offline grace, аварийная доставка и критерии компрометации остаются предметом отдельной спецификации. Все recovery transitions требуют crash consistency, idempotency и fault injection; TPM и disk не считаются одной атомарной транзакцией.

Референсы: TUF, Uptane, NIST SP 800-57 Part 1 и AWS tough. Это ориентиры, а не доказательство реализации или гарантии мгновенного глобального отзыва.

## 18. Компрометация Offline Root — DEC-043
### 18.1 Штатная ротация
Если основной Root threshold остаётся доверенным, выполняется штатная пороговая ротация: отзыв скомпрометированных ключей, замена ключей и последовательная проверка Root metadata от локально доверенной версии. Проверяются подписи порога предыдущего и нового Root, freshness/expiry и контекст инцидента. Версия metadata сама по себе не является доказательством доверия. Если порог основного Root скомпрометирован или доверие к нему не обосновано, его подписи не используются для восстановления.

### 18.2 Ограниченный Emergency Root
Emergency Root — независимо хранимый и управляемый пороговый trust anchor. Его права ограничены BREAK_GLASS_REVOKE: отозвать/заблокировать основной Root, перевести затронутый domain в UPDATE_FROZEN и DISPUTED_ROOT, инициировать Recovery. Он не подписывает обычные релизы, не выпускает повседневные Root metadata и не назначает новый основной Root без отдельной ceremony. Аварийное сообщение привязывается к domain, инциденту, Root keyset/version и разрешённому действию; требуется replay protection, отдельные custodians, аудит и независимое хранение. Общие инфраструктурные зависимости могут разрушить фактическую независимость Emergency Root.

После Emergency Root revoke автоматическое принятие новых Root transitions блокируется до проверки через Recovery и явного подтверждения владельца. Emergency Root не может молча выполнить trust re-anchoring.

### 18.3 DISPUTED_ROOT и защита от гонки
DISPUTED_ROOT устанавливается при неразрешимом конфликте кандидатов Root/переходов по локальной цепочке доверия, полномочиям, freshness и incident state либо после валидного Emergency Root freeze/revoke. В этом состоянии запрещены автоматическая установка, принятие нового Root и повышение rollback floors; система сохраняет проверяемую текущую базу и требует Recovery.

Запрещено выбирать корень только по максимальной версии или времени доставки. Само наличие двух различных Root metadata не доказывает компрометацию: TUF-подобный клиент последовательно проверяет каждую версию и подписи порога предыдущего и нового Root. Если после проверки неоднозначность остаётся, применяется freeze, а не эвристический выбор.

### 18.4 Физическая ceremony при утрате обоих корней
Если основной и Emergency Root скомпрометированы, недоступны или не могут быть независимо подтверждены, сетевое автоматическое восстановление запрещено. Владелец запускает проверенную внешнюю Recovery, проверяет носитель и boot chain, явно подтверждает замену Root и проходит независимую локальную аутентификацию (пароль/Recovery Key; аппаратная кнопка/TPM — только на квалифицированной платформе).

Новый корень закрепляется как новая trust generation с transaction identity и anti-replay. Security Epoch повышается, если меняется глобальное доверенное состояние; Boot/Recovery Authority согласованно выполняет DEC-039…DEC-041 commit/anti-rollback protocol. При отсутствии квалифицированного monotonic anchor честно показывается degraded anti-rollback level по DEC-038. Физическое присутствие само по себе не обеспечивает anti-rollback.

Внешний Recovery носитель не считается доверенным только потому, что он внешний: его происхождение, подписи и boot chain должны проверяться независимо от скомпрометированных Root. При невозможности проверки требуется отдельный заранее определённый путь восстановления платформенного trust anchor.

### 18.5 User-Owned Root и ограничения
User-Owned Root — отдельный trust namespace: vendor Root compromise не даёт полномочий подписывать обновления в нём. Переход vendor/user требует явного подтверждения и Recovery; пользовательский Root не меняет vendor floor/Recovery. Компрометация собственных пользовательских ключей остаётся отдельным риском.

### 18.6 Проверка и ориентиры
Fault injection включает partial/compromised Root quorum, Emergency Root compromise/unavailability, replay/delay/conflicting metadata, offline/stale clients, cancellation/power loss на каждом шаге ceremony, TPM absent/clear/lockout и частично завершённые транзакции.

TUF описывает последовательную обычную Root rotation и предупреждает, что безопасное восстановление после компрометации Root threshold крайне сложно; Emergency Root и owner ceremony — дополнительные механизмы Titmouse OS. NIST SP 800-193 — ориентир для отдельных Root of Trust for Update/Detection/Recovery и физически авторизованного локального обновления. Uptane помогает анализировать разделение ролей и проверку метаданных, но не является готовым протоколом восстановления Offline Root Titmouse OS. Требования остаются архитектурными до реализации и тестирования.



## 19. Первоначальное доверие внешней Recovery — DEC-044
Внешняя Recovery проверяется по эшелонированной модели, независимой от внутреннего диска и затронутых vendor Root keys.

1. **Platform firmware tier (условный):** UEFI Secure Boot проверяет EFI executable в пределах firmware policy, если функция и owner key management квалифицированы на конкретной платформе. PK/KEK/db/dbx имеют разные роли; MOK не является универсальным UEFI механизмом. Limine не создаёт Secure Boot chain самостоятельно. Проверяется вся цепочка до Recovery modules/config; неподтверждённые возможности маркируются unavailable/degraded.
2. **Independent Recovery Root:** отдельный offline threshold keyset только для Recovery images/manifests, с отдельными custodians/storage/ceremony. Manifest связывает digest, modules, platform compatibility, ABI, security version, keyset и scope. Проверяются revocation/freshness и anti-rollback; валидная подпись не делает устаревший Recovery безопасным.
3. **Owner OOB confirmation:** при полной утрате доверия владелец физически инициирует Recovery и сверяет fingerprint образа и нового Root с заранее аутентифицированным независимым эталоном. Общие HTTPS/Tor/Git mirrors не считаются независимыми без анализа общих ключей, аккаунтов, CI и hosting. SHA-256 — кандидат, формат/SAS/QR UX остаются открытыми; короткий код не заменяет полное значение. Несовпадение или отказ останавливает re-anchoring.
4. **Pre-Trust Isolation:** до проверки Recovery и явного разрешения запрещены запрос пароля/Recovery Key, cryptod key access, TPM-assisted unlock и plaintext mount пользовательского тома. После проверки доступ возможен только интерактивно по DEC-015/DEC-016; автоматический TPM unlock в Recovery не используется. Device discovery не даёт plaintext capability.
5. **Reproducible artifact:** Recovery входит в reproducible/hermetic build scope, с pinned inputs/toolchain, provenance, SBOM, независимыми builders и digest comparison. Побайтовая воспроизводимость должна быть доказана для конкретного артефакта; она не доказывает безопасность исходников/компилятора/build recipe. Fingerprint публикуется по независимому OOB каналу.
6. Recovery отображает фактические уровни firmware verification, Recovery Root, OOB confirmation и anti-rollback; отсутствующая возможность не считается PASS. Fault injection покрывает firmware reset/Setup Mode, revoked signer, tampered module, stale signed Recovery, Recovery Root compromise, compromised mirror, wrong fingerprint, owner cancel, TPM absent/clear/lockout, pre-trust data access и interrupted ceremony.

NIST SP 800-193 RTRec, UEFI Secure Boot, Tails verification и RFC 9019 — ориентиры для отдельных элементов, а не готовая полная реализация. Все пункты остаются архитектурными требованиями до прототипа и платформенной квалификации.



## 20. Компрометация Recovery Root — DEC-045
Выбрана лестница восстановления без отдельного четвёртого Emergency Recovery Root:
1. **Offline Root** — штатно отзывает скомпрометированный Recovery Root и назначает новый через проверяемую threshold ceremony, если основной кворум остаётся доверенным.
2. **Единый Emergency Root (DEC-043)** — ограниченный BREAK_GLASS_REVOKE/FREEZE для Offline Root и Recovery Root domains. Может установить DISPUTED_RECOVERY/UPDATE_FROZEN и инициировать проверенную Recovery, но не подписывает Recovery images, не назначает новый Recovery Root и не завершает re-anchoring.
3. **Owner OOB ceremony (DEC-043/044)** — финальный путь при потере доверия к проектным корням: независимая проверка образа и нового Recovery Root fingerprint, локальная аутентификация, явное подтверждение и транзакционное закрепление.

DISPUTED_RECOVERY блокирует автоматическое принятие Recovery images. Встроенный Recovery-раздел помечается QUARANTINED/UNTRUSTED; запрещены его автоматический запуск и тихое обновление до независимой проверки/замены. Неудачная проверка или отмена не открывает пользовательские данные.

Recovery rollback index отделён от глобального Security Epoch. Индекс повышается Boot/Recovery Authority только через проверяемую транзакцию с qualified monotonic anchor. Security Epoch меняется только при глобальном trust transition по DEC-039/DEC-040. TPM NV — кандидат после qualification; RPMB — только для конкретного проверенного устройства. Secure Boot Platform Key не является универсальным monotonic counter. Без аппаратного anchor отображается degraded anti-rollback level; подпись/индекс на том же диске не защищают от snapshot replay.

Аварийный revoke строго domain/incident-bound и не отзывает другой trust domain без явной policy. Решение требует fault injection compromised roots, stale/replayed images, quarantine, OOB mismatch/cancel, power loss и anchor failure. Документальная фиксация не означает реализации.



## 21. Zero Prior Trust Anchor и безопасное спасение данных — DEC-046
При полной утрате OOB эталона и недоверии к проектным корням новый ключ не может быть аутентифицирован только собственной подписью/fingerprint. Требуются независимый trust anchor либо несколько независимых свидетельств. При конфликте или недостаточности — TRUST_UNESTABLISHED/RECOVERY_LOCKED, без автоматической установки Root или разблокировки тома.

Multi-Channel Corroboration сравнивает fingerprint Recovery Root, digest образа, source revision, provenance и security version через источники с независимыми ключами, операторами, CI, hosting/control plane и custodians. Несколько URL с общей инфраструктурой не образуют quorum; Tor/Git tag не аутентифицируют издателя сами по себе. Transparency logs подтверждают inclusion/consistency зарегистрированных statements, но не истинность statement или начальную идентичность issuer; нужны persisted checkpoints и independent witnesses/gossip. RFC 9162 ограничен TLS Certificate Transparency; SCITT RFC 9943/RFC 10103 и Rekor подходят как supply-chain transparency candidates, но не заменяют trust anchor. DDC и reproducible builds — дополнительное доказательство с явными предпосылками, не гарантия безопасности исходников/toolchain.

Data Rescue — отдельная минимальная среда, не переустанавливающая ОС. Она получает cryptod read capability только после независимой проверки и явной аутентификации владельца. Источник открывается read-only на block/FS уровнях; запрещены journal replay, repair и metadata writes. Экспорт — только на выбранный внешний target. Data Rescue не меняет Root, Security Epoch или rollback floor. Если среда не проверена, ключи/пароль не запрашиваются, plaintext не монтируется.

В TRUST_UNESTABLISHED том сохраняется зашифрованным; нет автоматического TPM unlock, форматирования или wipe. TPM release зависит от конкретной PCR policy, поэтому не заявляется универсальная физическая невозможность раскрытия ключа. Отказ от доверия не гарантирует восстановимость данных, но предотвращает автоматическую порчу/раскрытие системой. Нужны тесты split-view, witness conflict, missing checkpoints, malicious reproducible source, DDC assumptions, read-only enforcement, journal replay, export authorization, cancellation и power loss.
## 22. Equivocation доверенного Witness — DEC-048
При доказанной equivocation система локализует инцидент в затронутом trust domain. Один Witness не получает возможности вызвать глобальный отказ в обновлениях/Recovery, но его противоречащие утверждения не могут использоваться для принятия нового Root.

1. **Validate before revoke:** проверить подписи, key identity, log origin, subject, trust domain, epoch/security version и policy context. Для Merkle checkpoints одинаковый tree size с разными root hashes означает несовместимость; для разных размеров проверить consistency proof и lineage — меньший checkpoint может быть допустимым предком большего.
2. **Preserve evidence:** сохранить обе валидные несовместимые подписи и необходимые metadata как Witness Equivocation Evidence (рабочее название Fraud Proof) в защищённом bounded audit store. Не требовать сетевой доставки для безопасной реакции; gossip — только best-effort и privacy-preserving.
3. **Scoped revoke:** исключить Witness key/role из соответствующего журнала и policy scope. Отзыв — аутентифицированная, версионированная и аудируемая запись, а не безусловный глобальный вечный blacklist.
4. **Quarantine:** связанный log origin и затронутые checkpoints/statements получают TAINTED/FROZEN. Снять карантин можно только по отдельной policy после проверки истории, consistency и независимости оставшихся witnesses; один новый proof не достаточен.
5. **Recalculate DEC-047:** повторно проверить Authorization и требуемые независимые corroboration categories с анализом общих операторов, ключей, CI, source, hosting и control plane. При достаточном quorum не затронутые операции продолжаются с audit record; при недостаточном — блокируется только зависимая от спорного evidence операция, без скрытого downgrade Hardened/Amnestic.
6. **Escalate narrowly:** UPDATE_FROZEN/DISPUTED_ROOT/DISPUTED_RECOVERY включаются при доказанном распространении на соответствующие root/authority domains. Несколько конфликтующих Witness сами по себе не доказывают компрометацию Offline Root или Recovery Root.

Timeout, недоступность log/witness и отсутствие gossip — отсутствие свидетельства, не согласие. Evidence не должно раскрывать приватные данные устройства или пользователя. Fault injection должен покрывать same-size/different-root, valid ancestor/descendant, invalid proof, unknown/revoked witness, shared dependencies, offline operation, bounded audit storage, quorum thresholds, privacy-safe gossip и power loss при фиксации incident state.

Документальная политика; implementation, evidence format, state machine и recovery tests остаются открытыми.
