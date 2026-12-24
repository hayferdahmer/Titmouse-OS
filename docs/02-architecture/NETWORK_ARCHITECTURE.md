# Сетевая архитектура

Статус: DEC-021, архитектурное направление; не реализация и не выбор зависимостей.

## Решение

Выбрана гибридная архитектура C. Ядро не содержит TCP/IP, DNS, VPN или Tor stack. Оно предоставляет минимальные механизмы изоляции, IPC/capabilities, контролируемого MMIO/IRQ/DMA/IOMMU и жизненного цикла устройств. Драйверы и сетевые протоколы работают в user-space.

Внутри user-space сеть модульна: драйвер оборудования, IP/TCP stack, resolver, VPN и Tor могут быть отдельными изолированными службами. Это уточнение из предложения D, но не отказ от C. Разделение на процессы применяется там, где оно улучшает границы доверия, тестируемость и восстановление, а не механически «один протокол — один процесс».

Network Broker — единый арбитр сетевых полномочий и egress policy, но не обязан обрабатывать пакеты. Приложения получают capability-controlled API, а не прямой доступ к каналам драйвера или произвольным сокетам внутреннего стека.

## Политики и полномочия

- Deny-by-default: capability задаёт субъект, назначение, протокол/режим, квоты и срок действия; поддерживаются отзыв и аудит.
- Режимы как минимум различают Tor-only, VPN-required, явно разрешённый direct access и offline/deny. Точные пользовательские режимы определяются отдельно.
- Tor-only запрещает прямой egress по IPv4 и IPv6, включая fallback, альтернативные интерфейсы, reconnect и multi-homing. При отказе Tor/IPC/Broker доступ закрывается, а не переключается на direct.
- Принцип распространяется на updater, системные службы, плагины и дочерние процессы; наследование сетевых полномочий должно быть явным.
- Broker является критической доверенной службой. Разделение процессов не исключает его компрометацию, ошибки политики, kernel/firmware/DMA атаки или корреляцию трафика.

## DNS, Tor и stream isolation

В Tor-only режиме запрещены обходные DNS-запросы к локальному/внешнему resolver и любые прямые DNS transports. Запрос имени проходит через поддерживаемый Tor API/протокол или завершается отказом. Запрет UDP/53 сам по себе недостаточен: нужно проверять DNS API, IPv6, DoH/DoT, локальные resolver endpoints и прямые сокеты.

Bootstrap Tor — отдельная узкая системная политика. Адреса directory/guard/bridge и способ их обновления не должны создавать общий прямой egress-канал для приложений. Жёстко заданные адреса не являются универсальным постоянным решением; bootstrap, trusted time, bridges и поведение при отказе требуют спецификации.

Arti/arti-client — кандидат на Tor-службу, не утверждённая зависимость и не готовый системный ABI. Потоковый IPC/API предпочтительнее обязательного локального TCP/SOCKS listener, но транспорт интерфейса будет выбран после прототипа. Stream isolation должна использовать разные контексты/токены для приложений или identity scopes. Это может разделять Tor circuits, но не гарантирует уникальный exit IP для каждого соединения и не устраняет timing correlation, fingerprinting, login correlation и иные метаданные.

VPN — отдельная служба. Tor-over-VPN/VPN-over-Tor, DNS semantics и аварийные переходы требуют отдельного решения. Никакого неявного fallback.

## Raw sockets, LAN и WebRTC

Raw packet/socket, ICMP, multicast, broadcast, packet capture и promiscuous mode требуют отдельных полномочий и запрещены обычным приложениям по умолчанию. Явно задаются правила для loopback, RFC1918, IPv6 link-local/ULA, multicast, mDNS/SSDP, gateway/admin endpoints и локальных устройств.

WebRTC/STUN/UDP — отдельная поверхность утечки. Блокировка raw sockets сама по себе не предотвращает WebRTC/IP disclosure; нужно ограничивать прямые UDP/STUN/TURN пути и проверять реальное поведение браузера. Разрешение локальной сети — opt-in для конкретного приложения/назначения, не отключающий Tor-only enforcement.

## Shared memory и IPC datapath

Ring buffers/shared memory допустимы как оптимизация после прототипа, но zero-copy не является требованием первой реализации или гарантией безопасности.

- Каждый буфер/дескриптор связан с capability, владельцем, направлением, длиной, поколением и состоянием владения.
- Проверяются границы, wraparound, переполнения, повторная отправка, double-submit и чтение неинициализированных данных.
- Producer/consumer индексы и memory ordering определяются для SMP.
- Kernel notifications только сигнализируют о событии и не заменяют состояние владения.
- Очереди ограничены по памяти/дескрипторам; обязательны quotas, backpressure, fairness, cancellation и crash recovery.
- Для недоверенного потребителя предпочтительны copy/read-only lending, если безопасный writable zero-copy контракт не доказан.
- io_uring/DPDK — источники общих идей, но их Linux/kernel assumptions и API не переносятся напрямую.

## Отказы и восстановление

При отказе драйвера остановить/ограничить DMA, отозвать IRQ/MMIO/DMA capabilities, quiesce/reset устройства при поддержке и только затем перезапускать службу. Завершение процесса само по себе не гарантирует остановку DMA.

При отказе IP/DNS/Tor/Broker закрыть затронутые каналы, отозвать полномочия и применить deny/fail-closed. После рестарта старые дескрипторы не восстанавливаются автоматически: Broker повторно проверяет identity, policy и состояние служб. Логи не должны без обоснования сохранять DNS-запросы, полные URL и другие чувствительные данные.

## Кандидаты и критерии приёмки

smoltcp — кандидат для прототипа IP/TCP/UDP, но upstream явно перечисляет отсутствующие функции; требуется feature matrix, IPv6/conformance/fuzzing, license/dependency/unsafe audit и benchmark. Arti — кандидат на Tor; проверить release, runtime, bootstrap, DNS, bridges/PT, advisories и resource limits. Redox networking/drivers, Fuchsia и Qubes — референсы, не готовые зависимости. Qubes использует Xen/VM boundaries, которые нельзя автоматически приравнять к процессам микроядра. Aya/eBPF не входит в первую архитектуру: eBPF исполняется в Linux kernel, Aya не является переносимым user-space packet filter.

До production обязательны capability tests, отказ/рестарт служб, Tor-only IPv4/IPv6 egress tests, DNS leak tests, WebRTC/STUN/UDP/QUIC и LAN tests, multi-homing/reconnect, malformed packet fuzzing, DoS/backpressure tests, DMA/IOMMU lifecycle и ring-buffer ownership/memory-order tests. Updater следует DEC-020 независимо от транспорта.

Связанные решения: DEC-003, DEC-010/011, DEC-013, DEC-020, DEC-021. Ни один crate, драйвер, resolver, VPN/Tor runtime или eBPF механизм не утверждён.


## Package Manager — сетевые полномочия (DEC-029)
Package Manager/Resolver — user-space client без ambient network access. Репозитории и package targets доступны только через Network Broker с текущей egress policy; в Tor-only режиме direct egress и DNS fallback запрещены, включая ошибки Tor/bootstrap/reconnect. TUF metadata и package content verification выполняются локально независимо от транспорта. Отказ сети не является основанием ослаблять проверку подписи/metadata или переключаться на clearnet.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.

## Trusted Time traffic — DEC-050
Time Service использует Network Broker и egress policy. В Tor-only profile весь запрос времени должен идти через разрешённый Tor/Arti path без direct fallback; stream isolation снижает linkability, но не доказывает независимость операторов, ключей или upstream clocks. Источники группируются по common-mode failure domains.

NTS (RFC 8915) и Roughtime (RFC 10049, Experimental RFC) — кандидаты для authenticated time evidence; конкретные transports, server/key-list bootstrap, DNS/CA dependencies, Tor compatibility, retry/backoff and privacy review остаются открытыми. Неаутентифицированный NTP не считается trusted time. NTS time fields themselves are not inherently confidential; protocol-level authentication and network privacy are separate properties.

При TIME_UNCERTAIN сеть может оставаться доступной согласно обычной egress policy, но конкретные TLS applications могут отклонять сертификаты из-за неверного wall clock. Time Service не должен насильно менять global clock скачком и не должен обходить Network Broker.
