# Модель угроз и безопасности Titmouse OS

Статус: итоговое архитектурное решение DEC-031; нормативная модель для проектирования и критериев приёмки. Версия: v1.0 threat-model baseline. Дата: 2026-12-24.

## 1. Решение и область действия

Выбрана многоуровневая модель C с обязательным фундаментом безопасности из B. Профили меняют дополнительные ограничения и удобство, но не отключают базовые гарантии. Наличие архитектурного требования не означает, что оно уже реализовано или прошло аудит: до реализации и проверок соответствующий контроль помечается NOT IMPLEMENTED / NOT VERIFIED.

Модель относится к первой целевой платформе x86-64/UEFI и архитектуре микроядра Titmouse OS. Она является живым документом: пересматривается при появлении новых аппаратных платформ, компонентов, уязвимостей, внешних интерфейсов и результатов adversarial testing.

## 2. Цели безопасности и защищаемые активы

Основные активы:
- конфиденциальность пользовательских файлов, ключей, паролей, токенов, памяти и метаданных;
- целостность ядра, загрузочной цепочки, системных служб, пакетов, обновлений и пользовательских данных;
- доступность загрузки, восстановления, критических служб и пользовательских данных в пределах возможностей платформы;
- полномочия процессов, capabilities, IPC endpoints, устройства и системные политики;
- приватность сетевой активности, DNS, идентификаторов устройств и пользовательской диагностики;
- достоверность trusted UI, подтверждений пользователя, аудита, SBOM и build provenance;
- возможность безопасного обновления, отката только к допустимым версиям и восстановления без разрушения пользовательского тома.

Цели не включают абсолютную анонимность, гарантированную доступность при физическом уничтожении/блокировке оборудования или защиту от любого аппаратного/firmware компромисса.

## 3. Противники и сценарии

В базовую модель входят:
1. вредоносное или скомпрометированное пользовательское приложение;
2. удалённый атакующий, использующий сетевой сервис, браузерный контент или ошибку протокола;
3. вредоносный файл, архив, образ файловой системы, HID descriptor/report или другой недоверенный ввод;
4. скомпрометированная user-space служба/драйвер, пытающаяся выйти за выданные полномочия;
5. вредоносное периферийное устройство, включая USB, и попытка злоупотребления DMA/IRQ/MMIO;
6. атакующий, подменяющий пакет, зеркало, update metadata, release artifact или dependency;
7. атакующий с физическим доступом к выключенному устройству и его накопителю;
8. пользовательская ошибка: установка недоверенного ПО, подтверждение чрезмерных прав, раскрытие секрета или ввод credentials на фишинговом ресурсе.

Усиленные сценарии рассматривают временный физический доступ к устройству, попытки вмешательства в загрузочную цепочку/Recovery, malicious peripherals и целевые атаки на работающие службы. Модель не предполагает, что все эти сценарии полностью предотвращаются программными средствами.

## 4. Неотключаемые инварианты

Следующие требования обязательны во всех профилях и редакциях:
- изоляция address spaces, supervisor/user separation, W^X/NX и zero-on-allocation перед передачей памяти новому владельцу;
- object-capability security и zero ambient authority: процесс получает только явно выданные минимальные полномочия; pathname, PID, имя сервиса и manifest не являются authority;
- драйверы, файловые системы, сеть, графика, аудио и другие сложные парсеры по возможности работают в user-space; компрометация службы не должна автоматически давать kernel authority;
- MMIO, IRQ, I/O ports и DMA выдаются только ограниченно и через проверяемые capability contracts; IOMMU применяется там, где платформа и конфигурация действительно обеспечивают изоляцию. Без подтверждённой IOMMU-защиты недоверенному драйверу нельзя приписывать DMA containment;
- DMA quiesce/stop и отзыв mappings/capabilities выполняются до повторной выдачи ресурса или перезапуска владельца; завершение процесса само по себе не останавливает DMA;
- системные образы, пакеты и обновления проверяются по аутентифицированной цепочке доверия DEC-019/020; транспорт (HTTPS, mirror, Tor) не заменяет подпись и TUF verification;
- FDE системного/пользовательского хранилища — целевое базовое средство защиты продукта. Это архитектурное направление не означает обязательного включения FDE по умолчанию при каждой установке: default-on/opt-in policy, исключения и пользовательский выбор не утверждены и требуют отдельного решения с учётом keyslots и Recovery. Алгоритм/формат и полноценная реализация должны пройти отдельные решения и тесты. AES-XTS сам по себе не обеспечивает аутентичность; production integrity требует DEC-017;
- проверка целостности и обработка ошибок следуют DEC-017/018: не выдавать непроверенный plaintext; изолировать неисправный объект/том или переходить в Recovery, когда безопасное продолжение невозможно;
- trusted UI, portals, подтверждение доступа к микрофону/устройствам/экрану и clipboard mediation не могут подменяться приложением; цветные рамки/индикаторы сами по себе не являются доказательством подлинности UI;
- Tor-only, если включён, обеспечивается Network Broker fail-closed для IPv4/IPv6, DNS, альтернативных API и reconnect; нет direct fallback. Tor-only не является обязательной сетевой политикой каждого приложения в стандартном профиле;
- Zero-Telemetry: никакая диагностика, crash report, log, metric или trace не отправляется автоматически; экспорт только явным действием пользователя;
- PR CI не имеет offline TUF Root/release keys; CI success, SBOM и provenance не заменяют независимое release approval и TUF authorization;
- capabilities, квоты, backpressure, audit и Recovery path являются частью enforcement, а не только UI promises.

Эти инварианты — архитектурные требования, не заявление об их текущей реализации.

## 5. Профили безопасности

Security profiles являются наборами защитных политик поверх одного и того же обязательного фундамента. В продукте существуют три ортогональные оси, которые нельзя отождествлять:

- **Сезон (Весна, Осень, Лето, Зима)** задаёт назначение рабочей среды и доступные продуктовые возможности; он описан в [SEASONS_AND_EDITIONS.md](../03-product/SEASONS_AND_EDITIONS.md).
- **Security profile (Standard, Hardened, Amnestic)** задаёт строгость дополнительных защитных политик поверх обязательных security invariants.
- **TIPS state** отражает текущее состояние enforcement/реакции системы (например, Normal, Local Isolation, Restricted Mode, Defense Mode или Recovery) и описан в [TIPS_ARCHITECTURE.md](TIPS_ARCHITECTURE.md).

Эти оси ортогональны: сезон не является security profile; TIPS state не является пользовательским профилем; название сезона или профиля само по себе не доказывает текущее состояние enforcement. Ни одна ось не может ослабить обязательные системные инварианты.

Матрица допустимых сочетаний сезонов и security profiles, влияние TIPS states на доступность функций и переходы между сочетаниями остаются OPEN и требуют отдельной системной policy-спецификации. Названия и точный UX пользовательских security profiles предварительные; переключение и политика по умолчанию также требуют отдельного проектирования.

### 5.1 Стандартный

Для повседневной работы:
- обычные приложения запускаются в sandbox и получают полномочия через portals;
- сетевые права выдаются по приложению/назначению; прямой доступ, VPN или Tor возможны только в пределах явной системной политики и capability grants;
- авторизованные устройства работают в пределах device policy; новые/неизвестные USB HID устройства не получают автоматического права вводить события;
- пользовательские данные находятся на защищённом томе; базовая проверка целостности, подписи и изоляция сохраняются;
- Zero-Telemetry и минимизация логов остаются включёнными.

### 5.2 Усиленный

Для повышенного риска:
- deny-by-default для новых устройств и более строгая device authorization; исключения требуют явного доверенного подтверждения;
- Tor-only может быть принудительно включён для выбранных приложений или всей пользовательской сессии; Network Broker блокирует прямой egress и DNS leaks fail-closed;
- сокращаются capabilities, persistent grants, фоновые службы и сетевые поверхности; временные полномочия предпочтительны;
- запуск пакетов подчиняется строгой provenance/signature policy; запрет неподписанных пакетов возможен только после определения доверенной модели пользовательских сборок и recovery;
- захват микрофона, камеры, экрана и clipboard transfer требует отдельного scoped consent и видимого системного состояния;
- sleep/suspend policy может быть ограничена из-за секретов в RAM. Нельзя обещать «затирание ключей при уходе в сон» без доказанного протокола, поскольку suspend-to-RAM сохраняет содержимое памяти.

### 5.3 Повышенная конфиденциальность / амнестический

Для сессий, где приоритет — минимизация постоянных следов:
- пользовательская сессия использует временное RAM-backed пространство и не сохраняет пользовательские изменения на постоянный диск без явного export/consent;
- swap и hibernation должны быть отключены либо иметь отдельно спроектированное шифрование, аутентификацию и anti-replay; иначе профиль не может заявлять отсутствие записи на диск;
- сеть может работать в обязательном Tor-only режиме; MAC randomization может применяться, если драйвер/устройство поддерживают её корректно;
- микрофон, камера и необязательная периферия могут быть отключены политикой; USB removal может инициировать закрытие сессии/отзыв полномочий, но не является гарантированным физическим erase trigger;
- при shutdown выполняется best-effort очистка доступных секретов и временных буферов по определённому lifecycle protocol.

Термин «амнестический» не означает «без следов» и не гарантирует forensic zeroization. Остатки могут оставаться в RAM cells, CPU caches/registers, device buffers, firmware, SSD remapped blocks, crash dumps, external systems, network observations и физических артефактах. RAM-backed storage не автоматически зашифровано. OS-level random timing jitter для клавиатуры не принят как защита от fingerprinting; он не гарантирует анонимность и может ухудшить доступность/latency.

## 6. Recovery profile

Recovery — отдельная доверенная среда/режим исполнения, а не сезон или пользовательский security profile. TIPS может перевести систему в состояние Recovery; запуск Recovery environment и её полномочия при этом определяются собственной доверенной цепочкой:
- запускается по проверенной цепочке и валидирует подписи, manifest, security version и integrity до изменения системных слотов;
- внешнее Recovery media не считается доверенным без проверки подписи и совместимости по независимо доверенному anchor;
- доступ к зашифрованному пользовательскому тому требует интерактивного пароля или recovery key согласно DEC-016; автоматическое TPM unlock в Recovery не предполагается;
- credential failure не разрешает форматировать том или удалять keyslots;
- переустановка системных слотов по умолчанию сохраняет пользовательский том;
- при невозможности подтвердить доверие Recovery должна отказать в опасной операции, а не обходить проверку.

## 7. Поверхности атаки и границы доверия

Ключевые поверхности:
- UEFI/firmware, Limine handoff, boot modules, kernel entry and syscall boundary;
- memory manager, page tables, scheduler, interrupt routing, IPC, capability transfer/revocation;
- MMIO/I/O ports/DMA/IOMMU, USB/HID, storage, network and other device protocols;
- filesystem parsers, package/archive parsers, metadata and cryptographic formats;
- Network Broker, IP/TCP/DNS/VPN/Tor services and application network APIs;
- compositor, trusted UI, keyboard/input routing, portals, clipboard and screen capture;
- audio/microphone/camera capture, power/ACPI/AML and suspend/resume;
- Supervisor, service manifests, restart/activation endpoints and lifecycle transitions;
- boot/update/recovery, TUF metadata, signing keys, build workers, dependencies, SBOM and provenance;
- logs, audit records, crash dumps, export interfaces and persistent storage.

Основные границы доверия:
1. firmware/bootloader → kernel;
2. kernel ↔ user-space service;
3. service ↔ service через IPC/capability;
4. application ↔ portal/broker/compositor;
5. driver ↔ device/DMA domain;
6. network namespace/application ↔ Network Broker ↔ external network/Tor;
7. untrusted package/archive ↔ verifier/staging ↔ executable namespace;
8. CI/build worker ↔ release approval/signing ↔ TUF repository;
9. normal system ↔ Recovery;
10. encrypted storage ↔ key-management/unlock path.

Каждая граница должна иметь документированный формат входа, авторизацию, memory/size/time limits, failure behavior, audit/privacy treatment и adversarial tests.

## 8. Out of scope и ограничения гарантий v1.0

В v1.0 не обещается программная защита от:
- злонамеренного или скомпрометированного firmware/SMM, Intel ME/AMD PSP, embedded controller, SSD controller, Option ROM и аппаратных закладок;
- компрометации CPU/microcode, неустранимых hardware side channels и физического извлечения секретов специализированной лабораторией;
- физического доступа к включённому и разблокированному устройству, когда атакующий может управлять вводом/экраном или использовать активную сессию;
- компрометации доверенного пользователя, добровольно раскрывшего секрет, одобрившего чрезмерные права или запустившего вредоносный код с достаточными полномочиями;
- абсолютной защиты от traffic analysis, timing correlation, global passive adversary, deanonymization через учётные записи, браузерный fingerprinting или поведение пользователя;
- гарантированной физической очистки RAM, CPU caches, firmware/device buffers и SSD flash cells;
- доступности при физическом повреждении, отказе накопителя, firmware brick, уничтожении ключей или DoS на внешнем канале.

Это не означает, что такие угрозы игнорируются. Возможны mitigation, hardening, operational guidance и отдельные будущие исследования, но без обещания полной защиты.

## 9. Условия и критерии проверки

Для каждой угрозы в реализации ведётся связка: asset → attacker capability → attack path → control → test/evidence → residual risk. Непроверенный контроль не объявляется действующим.

Минимальная программа adversarial verification:
- попытки чтения/записи чужих address spaces, HHDM, kernel mappings и W^X violations;
- forged/stale/over-privileged capability, confused deputy, revocation races и IPC queue exhaustion;
- malformed boot responses, ACPI/AML, HID reports, filesystem images, archives and network protocol inputs;
- driver crash с активным DMA, IRQ storm, stale MMIO mapping, IOMMU unavailable/misconfigured;
- TUF expiry/rollback/freeze/mix-and-match, revoked keys, invalid signatures, compromised mirror and artifact digest substitution;
- power loss/torn writes during storage commit, AEAD tag failure, replay/rollback and recovery tests;
- Tor-only DNS/IPv4/IPv6/DoH/DoT/direct-socket/reconnect leaks;
- trusted UI spoofing, portal confused-deputy, clipboard cross-domain and unauthorized screen/audio capture;
- CI compromise simulation, provenance mismatch, missing SBOM, artifact swap after approval and offline signing separation;
- RAM/session persistence, swap/hibernation, crash dumps, shutdown and USB-removal behavior for amnestic profile;
- Recovery media tampering, credential errors and user-volume preservation.

QEMU is necessary for deterministic early tests but does not prove real hardware DMA/IOMMU, firmware, TPM, thermal, sleep or device behavior. Maintain a separate supported-hardware validation matrix as hardware becomes available.

## 10. Связь с архитектурными решениями

DEC-001…DEC-030 сохраняют свои области ответственности; DEC-031 задаёт общую threat model и не заменяет специализированные контракты:
- DEC-001…005: ISA, compatibility, microkernel, bootloader and boot trust boundary;
- DEC-006…012: physical/virtual memory, heap, scheduler, synchronization, IPC and syscall ABI;
- DEC-013…018: drivers, filesystem, encryption, unlock, integrity and failure policy;
- DEC-019…020: Recovery/A-B and update trust;
- DEC-021…025: network, graphics, audio, power and input;
- DEC-026…029: application capabilities, supervision, observability and packages;
- DEC-030: build, test, provenance and release pipeline.

Специализированные архитектурные документы остаются источниками точных интерфейсов и реализационных требований. При конфликте формулировок требуется согласованное изменение DEC-031 и соответствующего специализированного решения, а не неявное ослабление контроля.

## 11. Нормативные референсы

Qubes OS Security Design Goals/Non-Goals, GrapheneOS Security & Privacy Features, Whonix threat model, Tails security documentation, OWASP Threat Modeling и NIST SP 800-160 используются как методические/архитектурные референсы. Их свойства нельзя переносить на Titmouse OS без проверки различий платформы, реализации и модели доверия:
- Qubes compartmentalizes separate qubes using Xen VMs; его документация отдельно отмечает, что приложения внутри одного qube не получают такой же межприложной изоляции. Это не эквивалентно нашей per-process capability isolation.
- GrapheneOS показывает полезные device attack-surface controls, включая режимы USB-C, но они зависят от конкретного мобильного оборудования и не являются готовым USB policy service для x86-64.
- Whonix прямо описывает ограничение Tor против traffic confirmation, если противник наблюдает оба конца потока; поэтому Tor-only не равен абсолютной анонимности.
- Tails описывает очистку RAM при штатном выключении для снижения cold-boot риска. Это не доказывает возможность мгновенного стирания RAM при извлечении USB, не очищает автоматически все device/firmware copies и не переносится как гарантия без аппаратных и lifecycle tests.
- OWASP/NIST полезны как методика scope, assets, actors, trust boundaries, mitigations и verification; они не заменяют собственную threat analysis.

Эти проекты не являются доказательством эквивалентной защиты Синицы и не являются автоматически одобренными зависимостями.

## 12. Открытые решения

Не выбраны: точные названия/UX профилей; механизм безопасного переключения профилей; набор hardware security prerequisites; Secure Boot key enrollment UX; TPM anti-rollback protocol; storage format/AEAD/Merkle implementation; алгоритмы и crates; правила для конкретных USB классов; supported hardware matrix; side-channel mitigations; sleep/hibernation policy; критерии сертификации и независимого аудита.

Реализация и проверки отслеживаются задачами THR-01…THR-14 в ROADMAP.md.


## Аппаратный anchor loss и восстановление — DEC-055
TPM loss/reset/replacement не означает автоматически потерю пользовательских данных: парольный и Recovery Key slots архитектурно независимы от TPM slot. При сохранных keyslot metadata и действительном credential пользовательский том может быть открыт интерактивно. Нельзя обещать доступ при повреждении metadata, утрате credentials или повреждении носителя.

ANCHOR_DEGRADED означает отсутствие квалифицированного аппаратного anti-rollback continuity. TPM auto-unlock и доверительные операции, требующие старого hardware anchor, запрещены; committed rollback floors не снижаются. Более строгие security postures остаются доступными, но их аппаратные гарантии должны быть явно помечены как недоступные.

Новый TPM привязывается только через owner ceremony и Offline Root authorization, после квалификации TPM/platform, проверки Root chain/DEC-054 catch-up и signed re-anchor record. EK credential — доказательство в пределах доверия к издателю, не доказательство всей платформы. Новый TPM monotonic counter не наследует произвольное старое значение; mapping к текущей Security Epoch/floors требует отдельного протокола. При неразрешимой истории применяется Recovery/Read-Only Data Rescue без записи в исходный том. См. DEC-055.
