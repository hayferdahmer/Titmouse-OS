# Архитектура запуска и супервизии служб

Статус: архитектурное решение DEC-027 (вопрос 26/30). Ветка: main. Точная реализация, ABI и форматы конфигурации не выбраны.

## 1. Цель и модель

Синица использует модульную распределённую модель супервизии. Минимальный root Supervisor контролирует критический bootstrap и lifecycle, а профильные Domain Supervisors управляют группами служб и их зависимостями. Логические границы важнее числа процессов: на раннем этапе несколько ролей могут находиться в одном процессе, если полномочия и IPC-контракты не смешиваются.

Начальный практический состав — root Supervisor и ограниченное число менеджеров доменов (например, устройства, сеть, пользовательская сессия/системные службы). Это не окончательная топология. Не создавать сложную динамическую компонентную систему до появления рабочего boot path, IPC и первых графических окон.

## 2. Root Supervisor и bootstrap

Root Supervisor — часть trusted computing base. Его обязанности:
- принять ограниченное bootstrap capability set;
- запустить и проверить критические службы;
- создать/запустить Domain Supervisors и выдать им минимальные capabilities;
- координировать системный lifecycle и health gate;
- передавать отказавшие домены в recovery/degraded policy.

Root Supervisor не получает автоматически все physical memory, все IRQ, произвольные MMIO mappings или безусловное владение всеми Limine modules. Ядро/ограниченный bootstrap broker удерживает контроль над ресурсами и делегирует конкретные полномочия по DEC-026. Загрузочный модуль — не автоматически работающий процесс и не автоматически доверенная служба; provenance/integrity проверяются по DEC-020 и boot chain.

PID 1 может использоваться как convention, но не определяет привилегии. PID, имя службы и endpoint address не заменяют capability. Root process должен оставаться малым: без сетевого стека, сложных конфигурационных парсеров и неограниченного device access.

## 3. Domain Supervisors и service contracts

Менеджеры доменов отвечают за lifecycle только своих служб и ресурсов. Примеры логических доменов:
- device manager — обнаружение устройств в пределах выданных полномочий, запуск драйверов, IRQ/MMIO/DMA lifecycle и восстановление;
- network manager — сеть и взаимодействие с Network Broker; Tor-only fail-closed policy остаётся в Network Broker, а не в доверии к одному процессу Tor;
- session/system manager — compositor, user session и приложения; применяет DEC-026 и не выдаёт права только по манифесту.

Эти имена — примеры, не утверждённый окончательный список. Менеджер не получает полномочия сверх собственных capabilities и не может произвольно раздавать права за пределами делегированной области.

Каждый service contract должен описывать:
- стабильную identity и проверяемую provenance executable/package;
- requested и granted capabilities, объект и rights scope;
- зависимости и startup mode (boot-critical, ordered, on-demand);
- readiness/health criteria и timeout;
- ресурсные quotas и резервирование;
- restart budget/window/backoff/circuit-breaker policy;
- shutdown, suspend/resume и recovery behavior;
- протокол диагностики без ключей, паролей и plaintext.

Manifest декларирует запрос и ограничения, но не является разрешением. Подпись пакета подтверждает provenance в рамках DEC-020, но не заменяет runtime policy и user consent.

## 4. Dependency graph, readiness и activation

Критические службы запускаются по явному dependency DAG. Для каждой зависимости различаются:
- процесс создан;
- endpoint доступен;
- служба прошла readiness;
- критические integrity/policy checks пройдены.

Одного факта запуска процесса недостаточно. Циклические зависимости должны выявляться до запуска; timeout не должен приводить к бесконечному ожиданию. Службы могут объявлять degraded mode, если это безопасно и явно разрешено политикой.

On-demand activation разрешается для некритических служб. Broker/supervisor заранее создаёт activation object или endpoint и запускает службу после авторизованного запроса. Запрос проверяется по caller capability, service policy и quotas; очереди и частота ограничены для предотвращения spoofing, queue flooding и activation storms. On-demand не применяется к boot-critical зависимостям, необходимым для доступа к корневому тому, безопасности или запуска самой системы.

## 5. Отказ и restart policy

Restart policy настраивается по классу службы и ресурса. Она включает ограниченное окно/бюджет попыток, backoff, jitter, circuit breaker и escalation. Число вроде пяти падений за десять секунд — пример конфигурации, не универсальная константа. Для драйвера с потенциальным DMA последствия отказа отличаются от падения некритичного пользовательского сервиса.

После исчерпания бюджета:
1. прекратить автоматические рестарты;
2. пометить службу/устройство как unavailable или quarantined;
3. сохранить диагностическое событие без секретов;
4. применить разрешённый degraded mode либо перейти в Recovery/controlled stop, если компонент критичен;
5. не выполнять автоматический destructive repair без отдельного протокола.

Сбой обычной user-space службы не вызывает автоматически kernel panic. Критичность определяется системной политикой и возможностью безопасного продолжения.

## 6. Resource teardown и безопасный restart

Перезапуск — не просто kill + spawn. До передачи ресурсов новому экземпляру:
1. остановить выдачу новых запросов и перевести endpoint в controlled state;
2. завершить, отменить или пометить in-flight операции по контракту; не повторять неидемпотентные действия вслепую;
3. отозвать старые capabilities и derived/duplicated descendants по определённой семантике;
4. закрыть handles, IPC bindings и mappings; дождаться TLB/cache/device quiescence там, где это требуется;
5. остановить DMA, отозвать DMA mappings/IOMMU domain access, подтвердить quiescence; IRQ/MMIO bindings отозвать;
6. выполнить reset устройства только если это безопасно и поддерживается hardware;
7. вернуть ресурсы менеджеру; страницы должны пройти zero-on-allocation до передачи новому владельцу по DEC-006.

Если DMA нельзя гарантированно остановить, память/устройство нельзя безопасно передавать новому владельцу. Завершение процесса само по себе не прекращает DMA. Zero-on-allocation защищает нового владельца от чтения прежнего содержимого, но не доказывает физическое стирание всех копий в регистрах, кэше, firmware или устройстве.

## 7. IPC endpoint ownership и handoff

Broker-owned stable endpoint — полезный паттерн: endpoint/очередь может оставаться под контролем broker, а текущему экземпляру службы выдаётся ограниченное право принимать/обрабатывать запросы. Но сохранение endpoint не делает restart бесшовным автоматически.

Протокол должен определить:
- владельца очереди и backpressure;
- generation/epoch, чтобы stale handles старого экземпляра не принимались;
- судьбу запросов, принятых, но не завершённых к моменту crash;
- cancellation, timeout, replay, deduplication и idempotency;
- порядок отзыва старого accept capability и выдачи нового;
- поведение клиентов при потере ответа и reconnect.

Для первой версии предпочтителен безопасный disconnect/reconnect с явной ошибкой неопределённого результата для операций, исход которых неизвестен. Прозрачный handoff и replay — отдельная оптимизация после тестов. Неидемпотентные операции нельзя автоматически повторять только потому, что новый процесс получил тот же endpoint.

## 8. Root Supervisor failure

Root Supervisor сам является критическим компонентом и не может полностью восстановить себя обычным user-space кодом после собственного падения. Требуется отдельный механизм наблюдения/восстановления, предоставленный ядром или минимальным trusted monitor, с ограниченными возможностями. Его точная реализация не выбрана.

Политика должна определить, можно ли безопасно перезапустить root Supervisor с восстановлением состояния и capability ownership. Если нет — система прекращает обычную работу и передаёт управление доверенной Recovery либо выполняет контролируемую остановку. Kernel panic не является безусловным первым действием; обычный kernel panic также не заменяет корректный recovery protocol.

## 9. Lifecycle взаимодействие

Supervisor координирует:
- boot ordering и DEC-019 A/B health gate;
- обновление служб и проверку provenance по DEC-020;
- capability grant/revocation и resource quotas по DEC-026;
- ordered shutdown и отказные таймауты;
- suspend/resume с quiesce DMA, device state и повторной инициализацией по DEC-024;
- переход в Recovery без автоматической потери пользовательских данных.

## 10. Проверки и этапы

Минимальные тесты:
- crash каждой критической и некритической службы;
- restart storm, backoff, circuit breaker и recovery;
- зависимость отсутствует, зависает, сообщает ложную readiness или циклически зависит;
- stale capability/handle после restart;
- IPC запрос завершён до crash, выполнялся во время crash или потерял ответ;
- повторная доставка идемпотентных и неидемпотентных операций;
- DMA/IRQ/MMIO teardown, reset failure и hot-unplug;
- исчерпание quotas, queue flooding и activation storm;
- root Supervisor crash и failure recovery monitor;
- suspend/resume/shutdown в присутствии отказавшей службы;
- A/B health gate не отмечает систему успешной при непрошедших critical services.

Реализация идёт по SUP-01…SUP-11 в ROADMAP. До завершения прототипов не утверждаются конкретные процессы, ABI, manifest format, thresholds, endpoint handoff protocol или Rust dependencies.
