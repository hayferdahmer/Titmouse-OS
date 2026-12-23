# Пакетная система и установка приложений

Статус: архитектурное решение DEC-029; формат и реализация открыты. Вопрос 28/30.

## 1. Архитектурный выбор

Выбрана гибридная модель C с постепенным внедрением принципов неизменяемой декларативной системы D.

1. **Base OS** — подписанный системный образ с ядром, boot-critical components, базовыми службами, compositor и обязательными runtime components. Он обновляется как единое проверяемое поколение через TUF, OS manifest и A/B transaction по DEC-019/020.
2. **Applications** — независимо устанавливаемые и обновляемые подписанные пакеты, запускаемые в sandbox и получающие только capabilities, рассчитанные runtime policy по DEC-026.

Установка приложения не меняет активный base image, системные каталоги или доверенную загрузочную цепочку.

## 2. Package Manager / Resolver

Package Manager — user-space service под контролем Supervisor. Его полномочия ограничены чтением repository metadata, получением targets через Network Broker, записью в staging/content store, запросом package lifecycle operations и пользовательского consent. Нет произвольного raw storage, direct network sockets, kernel privileges или возможности самостоятельно выдавать capabilities.

Установка транзакционная: resolve → fetch → verify → stage → permission review → atomic publish/activate. Ошибка до commit оставляет текущую установленную версию неизменной.

## 3. Package manifest

Будущий manifest описывает package ID, publisher/repository identity, version/channel, entry points, runtime ABI, dependencies, content objects/digests/sizes, requested capabilities, data schema/migration requirements и security version. Manifest только запрашивает права. Effective grants рассчитываются по DEC-026 с учётом system baseline, provenance, sandbox profile, user consent и контекста. Подпись пакета не заменяет consent.

## 4. Permission Diff Check

При обновлении сравниваются effective grants старой и новой версии, а не только текстовые поля manifest. Проверяются новые capabilities, расширение scope, persistent вместо temporary grant, новые устройства/порталы, изменение network class, межпроцессные связи и зависимости, расширяющие authority. Любое расширение effective permissions требует отдельного понятного подтверждения до активации. При отказе текущая версия остаётся активной, если её ключ/версия отдельно не отозваны security policy. Сокращение прав применяется без дополнительного разрешения, но отражается в истории.

## 5. Content-addressed immutable store

Исследовать хранилище immutable objects, адресуемых криптографическим digest содержимого. Package metadata связывает логические пути с content objects. Повторяющийся blob между приложениями хранится один раз при совпадении digest и проверенного содержимого. Объект проверяется при ingest/read; publication атомарна; executable package view read-only. GC удаляет только объекты, недостижимые из active packages, rollback generations, running mounts, in-flight operations и recovery pins. Quotas защищают от большого числа мелких объектов, decompression bombs и disk exhaustion.

BLAKE3 — кандидат, не утверждён. Fuchsia Merkle root — отдельный algorithm/model; не называть его BLAKE3. Digest addressing не заменяет подпись, TUF metadata, trusted root или anti-rollback.

## 6. Verification and supply-chain security

До extraction/mount/execute: проверить TUF metadata по DEC-020; target hash/length и security version; package manifest/schema и его связь с target; все object digests; archive boundaries; dependency source and identity; выполнить safe staging с path normalization, link policy, limits на число файлов, глубину, compression ratio, expanded size и время; сделать permission diff и получить consent; атомарно опубликовать package generation. Изолированный verifier/parser предпочтителен, но process boundary не выбрана. Partially verified package не попадает в executable namespace.

## 7. Network and Tor policy

Package Manager не имеет direct egress. Он использует Network Broker и наследует DEC-021. В Tor-only режиме repository metadata и downloads идут только по разрешённому Tor path; при недоступности Tor система fail-closed. Никакого fallback на clearnet, alternative DNS, DoH/DoT или direct socket. TUF verification обязательна независимо от транспорта.

## 8. Runtime, dependencies and data

Package code/resources доступны как read-only namespace. Варианты зависимостей для исследования: app-bundled dependencies или общие проверенные immutable runtimes. Ни один вариант не выбран универсально. Rust binaries не считаются автоматически fully static: linking зависит от target, toolchain, libc/system runtime и build config. Writable app state хранится отдельно в per-app namespace с quotas. Package rollback не обязан откатывать пользовательские данные автоматически; data migration должна иметь versioning и recovery plan. Uninstall отдельно предлагает сохранить или удалить user data.

## 9. Lifecycle and garbage collection

Install/update: stage новую версию рядом с текущей, verify content/capabilities, consent on escalation, atomic switch, retain old generation for bounded rollback. Uninstall: stop app/cancel IPC, revoke capabilities/derived handles по DEC-026/027, wait for quiescence, remove active reference, apply user-data choice, later GC unreachable objects. zeroize не гарантирует физическое стирание старых NAND страниц SSD/flash.

## 10. Acceptance tests

Malicious archives, path traversal, decompression bombs, symlink/hardlink attacks, forged/expired/rolled-back TUF metadata, revoked keys, target digest mismatch, dependency confusion, permission escalation, denial preserving current version, process crash, power loss during commit, GC/reference races, disk full, Tor unavailable, IPv4/IPv6/DNS leak attempts and proof that app install cannot modify base image.

## 11. Open decisions

Не выбраны package archive format, manifest schema, digest/signature algorithms, signing roles, repository layout, verifier process boundary, dependency solver, shared runtime ABI, app-data migration format, package store filesystem, delta updates, retention/rollback window and GC implementation. Fuchsia packages/BlobFS, OSTree, Nix, TUF, BLAKE3, Ed25519 and tough are research references/candidates only; no dependency or algorithm approved by DEC-029.

Реализация tracked by PKG-01…PKG-12 in ROADMAP.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.
