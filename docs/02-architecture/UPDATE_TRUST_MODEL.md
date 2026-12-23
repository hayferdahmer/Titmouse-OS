# Иерархическая модель доверия обновлений и пользовательских сборок

Статус: архитектурное решение DEC-020; спецификация требований, не готовая реализация.
Связанные решения: DEC-019 (A/B и Recovery), DEC-018 (реакция на нарушения целостности), DEC-017 (целостность хранения), DEC-016 (TPM и recovery key).

## 1. Цель и границы

Система должна принимать только те обновления и boot-critical образы, чьи происхождение, целостность, назначение, совместимость и актуальность подтверждены цепочкой доверия. При компрометации одного делегированного ключа должно быть возможно ограничить ущерб и отозвать полномочия без переустановки ОС.

Модель состоит из четырёх взаимосвязанных, но не взаимозаменяемых уровней:
1. UEFI Secure Boot / firmware trust — проверка EFI boot chain в пределах возможностей платформы.
2. TUF repository metadata — доверие к метаданным репозитория и target artifacts.
3. Подписанный OS manifest и DEC-019 boot/A-B policy — связь проверенного релиза с конкретными компонентами, платформой и security version.
4. Пользовательская custom trust policy — отдельная opt-in цепочка для пользовательских сборок.

TUF не заменяет secure/measured boot, component verification, anti-rollback state или Recovery. HTTPS, onion routing и certificate pinning не заменяют криптографическую проверку metadata.

## 2. Роли TUF

Принять TUF как основу формата и алгоритма обновления. Перед реализацией зафиксировать версию specification и требуемые профили.

- **Root:** список ключей, пороги подписей, делегированные роли и их полномочия. Root metadata меняется редко; root keys хранятся офлайн.
- **Targets:** описывает допустимые файлы/образы, версии, длины и хэши; возможны ограниченные делегации по продукту, архитектуре или классу компонентов.
- **Snapshot:** фиксирует согласованный набор версий metadata, предотвращая смешивание файлов из разных публикаций.
- **Timestamp:** короткоживущая metadata, часто обновляемая отдельным ограниченным ключом; указывает на snapshot и позволяет обнаружить freeze, когда клиент видит просроченную metadata.

Клиент проверяет подписи и threshold, уникальность ключей в подсчёте threshold, версии, expiry, согласованность metadata, hashes/lengths, делегации, ограничения размера/глубины и защиту от rollback/freeze/mix-and-match. Срок Timestamp не фиксируется в этой архитектурной записи: его нужно выбрать с учётом доступности сервиса, частоты обновлений и надёжности часов клиента.

## 3. Корневые и делегированные ключи

- Root private keys не хранятся на обычном CI runner, build server, web server или update mirror.
- Критические root metadata и trust-policy transitions требуют threshold независимых подписей. Значение threshold и число ключей не утверждаются до threat model и операционного плана.
- Делегированные ключи получают только минимальный scope. Timestamp key не может подписывать Root или произвольные Targets; release/targets key не может менять root trust.
- Онлайн-ключи ограничиваются по полномочиям и сроку действия. Компрометация роли должна приводить к отзыву/замене через проверяемое root metadata update.
- Root rotation выполняется по процедуре принятой версии TUF, включая проверку требуемых подписей старым и новым доверенным root. Нельзя реализовывать собственный упрощённый протокол ротации.
- Операционная модель должна включать безопасные офлайн backup, независимых custodians, аудит ceremonies, recovery при потере части ключей и процедуру объявления компрометации. Несколько копий одного private key не считаются threshold независимых подписей.

## 4. Freeze, rollback и доверенное время

Timestamp expiry помогает обнаружить freeze attack, но только если клиент может сравнить expiry с достаточно надёжным текущим временем. Поэтому до production необходимо определить:
- источник времени при первой установке и после длительного offline;
- допустимую погрешность и реакцию на скачок/откат часов;
- хранение последней принятой metadata version/expiry в защищённом от локального rollback состоянии;
- взаимодействие с DEC-019 security-version floor и будущим monotonic state;
- безопасный режим при невозможности доказать свежесть.

Нельзя бесконечно принимать старую metadata только потому, что устройство offline, и нельзя молча отключать expiry check при неверных часах. UX должен различать «новых обновлений нет», «репозиторий недоступен» и «свежесть metadata не подтверждена».

## 5. Связь TUF с загрузкой и A/B

После TUF verification updater проверяет signed OS manifest: product/platform, release identity, component list, hashes/Merkle roots, security version, dependencies и совместимость. Boot manager должен проверить все boot-critical компоненты до исполнения; не предполагается, что TUF клиент работает на каждом этапе загрузки.

Далее применяются DEC-019 правила: писать только в inactive slot; read-back verify записанного образа и metadata; атомарно обновить slot state; пройти supervisor health gate; разрешить fallback только на подпись/целостность-проверенный слот, не ниже security-version floor; при неудаче перейти в проверенную Recovery, а не обходить проверку.

TUF version и security version — разные поля. Номер релиза или timestamp сборки не заменяет anti-rollback counter. Обновление TUF metadata не должно автоматически повышать hardware monotonic counter до того, как новый slot успешно принят.

## 6. Пользовательские ключи и суверенитет

Пользователь может включить отдельный custom trust mode для самостоятельно собранных образов. Требования:
- opt-in и явное предупреждение о последствиях;
- официальная trust policy остаётся сохранённой и доступной;
- custom key не получает полномочий менять официальный Root или подписывать официальные релизы;
- на boot/recovery screen видны режим доверия и идентификатор/отпечаток ключа;
- добавление, удаление и замена custom root подтверждаются через доверенную pre-boot/Recovery процедуру;
- Recovery проверяет подпись собственным независимым trust anchor согласно DEC-019;
- ошибка/утрата custom key не должна уничтожать пользовательские данные или делать невозможным возврат к официальному режиму.

Нельзя предполагать аппаратную кнопку или универсальный механизм физического присутствия на всех ПК. Конкретный confirmation factor и защищённый input path определяются для поддерживаемых платформ. Запрос из обычной работающей ОС недостаточен для критической смены trust root.

## 7. Разделение с UEFI и сетевой приватностью

UEFI PK/KEK/db/dbx, TUF Root, OS manifest signing keys и user custom root имеют разные форматы, полномочия и жизненные циклы. MOK — специфичный механизм отдельных boot ecosystems, а не обязательный слой Синицы. Их связка документируется как trust graph.

Updater использует network broker. Если включена Tor-only policy, обновления разрешены только через Tor/Arti route, иначе fail-closed; прямой egress и DNS leaks должны быть протестированы. Onion endpoint не отменяет TUF verification. Certificate pinning не заменяет проверку TUF и требует отдельного процесса ротации pins.

## 8. Кандидаты и запреты на преждевременный выбор

- TUF specification — normative design reference.
- awslabs/tough — кандидат для аудита, но текущая документация crate указывает ограничения по delegated roles и TAP 3/4; нельзя предполагать полную поддержку требуемого профиля.
- GrapheneOS AVB — reference custom verified-boot key и rollback policy на конкретном Android hardware; не универсальная PC/UEFI схема.
- sbctl — UX/workflow reference для UEFI PK/KEK/db, не библиотека для Синицы.
- sigstore/sigstore-rs — экспериментальный crate по собственному описанию; не утверждён и не заменяет TUF.
- Другие Sigstore Rust проекты рассматриваются отдельно; их зрелость и область применения нельзя смешивать по похожим названиям.

Не утверждены алгоритм подписи, конкретный Rust crate, threshold value, Timestamp lifetime, trusted-time mechanism, custom-key UI, hardware presence mechanism и формат OS manifest.

## 9. Проверки перед production

Обязательны conformance tests и негативные сценарии: подмена/просрочка metadata; rollback version; freeze при остановленном Timestamp; mix-and-match Snapshot/Targets; threshold edge cases и дублированные signatures; компрометация каждой роли; root rotation с частичным отказом; неверные часы и offline period; отозванный ключ; пользовательский ключ, добавленный из скомпрометированной ОС; потеря root custodians; прерывание питания при публикации metadata и A/B switch; Tor unavailable, прямой egress/DNS leak; Recovery с повреждённым внутренним boot chain.

Критерий production-ready: независимый review TUF implementation и trust ceremonies, полный audit trail, повторяемые fault-injection tests, документированная ротация/отзыв/восстановление и доказанная связь TUF → manifest → boot verification → A/B anti-rollback.

## Package repository и TUF — DEC-029
TUF остаётся механизмом доверия к repository metadata и target artifacts по DEC-020. Package manifest/metadata связывается с проверенным TUF target: identity, version, digest, size и release/security policy не берутся из недоверенного имени файла. Проверка metadata, expiry, version, delegation, threshold, hash и length выполняется до распаковки/публикации. Подпись пакета может быть дополнительным provenance layer, но не создаёт параллельный несогласованный root of trust. Она не разрешает requested capabilities; authorization определяется DEC-026/029. Package resolver использует Network Broker и Tor-only fail-closed policy DEC-021.


## Сборка артефактов и TUF release pipeline — DEC-030
Build provenance и TUF release signatures решают разные задачи. Provenance связывает artifact digest с source revision, builder identity, build definition, toolchain и inputs; TUF metadata управляет доверием клиента к repository targets, версиям, делегациям и freshness. Provenance signing key не является TUF Root key и не заменяет release approval.

Обычные CI jobs не имеют доступа к offline TUF Root/Targets signing keys. После успешных PR/integration gates release candidate проходит SBOM/provenance generation, artifact digest verification, независимый approval и release signing ceremony. Только после этого artifact публикуется как TUF target. CI-produced artifact не становится trusted release автоматически. Root rotation/threshold и delegated roles остаются под DEC-020.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.
