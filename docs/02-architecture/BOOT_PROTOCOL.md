# Загрузочная архитектура: Limine и x86-64

Статус: архитектурное решение принято. M1.1a–M1.1c, M1.2, M1.3a–M1.3c, M1.4a и M1.4b.1 объединены в main (PR #2–#10, #12 и #16). M1.4b.1 добавил Limine entry ABI, сохранение исходного RSP и paging primitives; собственный PageTableBuilder, новые page-table mappings и CR3 handoff ещё не реализованы. M1.4b.1 прошёл M1 UEFI/QEMU на exact PR HEAD #51837142948.

## 1. Назначение

Limine используется как внешний загрузчик и реализация boot protocol для первой платформы Синицы. Его задача — подготовить среду запуска, загрузить ELF-образ ядра и запрошенные модули, передать ядру управление и структурированные сведения о платформе.

Limine не является частью микроядра и не заменяет менеджер памяти, драйверы, процессный менеджер, проверку доверия или Secure Boot policy.

## 2. Источники истины

- Закреплённая спецификация: https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md
- Официальные структуры: https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/include/limine.h

Перед реализацией закрепить версии загрузчика и protocol по точному release/tag/commit. Сторонние Rust bindings допустимы только после проверки соответствия официальной спецификации, no_std, unsafe boundaries, лицензии и транзитивных зависимостей.

## 3. Ожидаемый boot handoff

На первом этапе целевая среда — UEFI x86-64 в QEMU. Ядро запрашивает только необходимые protocol features и проверяет каждый response до использования.

Планируемые данные:
- base revision — проверить совместимость базовой версии протокола;
- memory map — классифицировать физические диапазоны и не выделять reserved/bad/firmware regions;
- HHDM — получить смещение отображения физической памяти; использовать только в привилегированном коде ядра и через проверенные преобразования;
- executable address — получить физическую и виртуальную базу ядра, если это требуется выбранной схеме размещения;
- framebuffer — получить адрес, размер, pitch, формат пикселя и режим; не предполагать фиксированный формат;
- module list — получить адреса и размеры init/служебных образов;
- ACPI RSDP — передать точку входа к таблицам ACPI последующему платформенному сервису;
- SMP information — включать при реализации запуска дополнительных CPU, а не усложнять ранний минимальный boot без необходимости.

Наличие feature response не подразумевается: проверять указатель response, revision, количество элементов и согласованность полей. Для текущего x86-64 bootstrap Limine Paging Mode Request revision 1 явно фиксирует 4-level paging (mode/max/min = 0); 5-level paging не принимается, пока не появится отдельная реализация и тесты.

## 4. HHDM и память

Текущая реализация и acceptance criteria: [M1_2_MEMORY_MAP_VALIDATION.md](../03-implementation/M1_2_MEMORY_MAP_VALIDATION.md). Kernel проверяет HHDM через PhysAddr/VirtAddr и отдельный Limine Paging Mode response; текущий bootstrap закрепляет 4-level paging.

HHDM — виртуальное отображение физических адресов с возвращаемым загрузчиком offset. Это удобство для раннего ядра, а не capability для приложений и не замена виртуальной памяти.

Правила:
1. Не вычислять адрес без checked arithmetic и проверки canonicality; перед фактическим доступом дополнительно проверять диапазон по validated Memory Map и reservation state.
2. Не считать всю физическую память RAM: учитывать memory map и типы областей.
3. Не предоставлять HHDM напрямую user-space процессам.
4. После инициализации собственных таблиц страниц перейти на контролируемую карту ядра; определить точный момент, когда bootloader-reclaimable memory можно освободить.
5. Зафиксировать права страниц (W^X, NX, read-only для кода/данных где применимо) и запретить случайное исполнение данных.
6. Limine Base Revision 6 гарантирует, что записи отсортированы по base; USABLE и BOOTLOADER_RECLAIMABLE выровнены на 4 KiB и не пересекаются с любыми другими записями. Остальные non-usable entries могут пересекаться друг с другом и быть невыровненными. Kernel проверяет контракт, а не ремонтирует его.

## 5. Загружаемые модули и запуск init

Limine Modules — механизм доставки бинарных файлов в память, а не механизм создания процессов.

Предварительная схема:
1. Загрузчик размещает заявленные модули и сообщает ядру их адреса/размеры/метаданные.
2. Ядро проверяет границы диапазонов, размер, формат, версию ABI и manifest; в дальнейшем — криптографическую подпись/хэш относительно доверенного манифеста.
3. Ядро копирует или отображает образ в контролируемые страницы с минимальными правами.
4. Process manager создаёт отдельное адресное пространство и начальный thread.
5. Первый user-space supervisor получает только необходимые capabilities и запускает остальные службы через определённый IPC/API.
6. Невалидный обязательный модуль приводит к безопасному отказу загрузки с диагностикой; неизвестный/необязательный модуль не должен запускаться автоматически.

До появления полноценной модели подписи нельзя представлять наличие файла в module list как доказательство его подлинности.

## 6. Ранний вывод и диагностика

Framebuffer может использоваться для ранней диагностики ядра, но не является готовым графическим сервером. На раннем этапе предусмотреть serial output в QEMU как независимый канал диагностики. Проверять размер буфера, pitch, ширину/высоту, bpp и маски каналов перед записью.

Позднее управление GPU и окнами переходит к user-space display service через контролируемые буферы и IPC. Произвольный доступ приложений к физической видеопамяти запрещён.

## 7. Безопасность и отказоустойчивость

Обязательные проверки:
- protocol base revision и поддерживаемые revisions отдельных responses;
- null/invalid pointers, count/size mismatch и integer overflow;
- выравнивание и выход за пределы memory map;
- пересечение диапазонов ядра, модулей, framebuffer и зарезервированной памяти;
- неизвестные типы memory map и отсутствующие обязательные responses;
- отсутствие, повреждение и несовместимость обязательного init module;
- отказ framebuffer без потери serial diagnostics;
- корректное освобождение bootloader-reclaimable regions только после завершения handoff.

Limine сам по себе не утверждает полную цепочку доверия. Secure Boot, проверка подписи ядра/модулей, anti-rollback, обновление ключей, firmware/UEFI trust, DMA/IOMMU и защита от физического доступа требуют отдельных threat model и проектных решений.

## 8. Этапы реализации

1. Собрать минимальный Rust kernel ELF и загрузить его через Limine в QEMU.
2. Вывести диагностическое сообщение в serial.
3. Проверить memory map и HHDM до дальнейшего использования.
4. Установить собственные GDT/TSS/IST/IDT и exception handlers (M1.3); runtime IDT, stubs, #BP/#PF handlers, CR2 capture и genuine #DF/IST1 уже объединены в main (PR #6–#10).
5. Использовать M1.4a bitmap frame allocator из main (PR #12) для validated USABLE frames; полный reclaim, DMA/contiguous pools и SMP ownership/synchronization остаются отдельными этапами.
6. Выполнить M1.4b по отдельным вертикальным срезам, каждый в самостоятельном PR:
   - **M1.4b.1 — ABI и primitives:** entry ABI, BootState, CPU/control-register helpers и typed paging entries; объединено в main (PR #16), без построения таблиц и переключения CR3.
   - **M1.4b.2 — inactive builder:** построение 4-KiB page tables, kernel/HHDM mappings, software walker/audit и rollback; без переключения CR3.
   - **M1.4b.3 — controlled handoff:** сохранение текущего Limine stack, проверка register state и контролируемая активация нового CR3.
   - **M1.4b.4 — permission fault matrix:** RO/NX/non-present profiles, точные CR2/error-code assertions и итоговая M0/M1 проверка.
7. После появления собственных page tables определить framebuffer mapping и вывести диагностический экран с проверкой формата.
8. Загрузить тестовый модуль, проверить его metadata и целостность.
9. Создать первый изолированный user-space процесс init и передать ему минимальные capabilities.
10. Добавить негативные тесты на некорректные responses и модули.

Критерий готовности этапа — повторяемая загрузка в QEMU, проверяемый boot handoff, отсутствие использования непроверенных диапазонов/указателей и запуск первого user-space процесса без переноса драйверов в ядро.



## Связь с DEC-016: доверенная загрузка для TPM unlock
Limine сам по себе не создаёт доверенную цепочку и не обеспечивает TPM-sealed unlock. До реализации TPM slot требуется отдельный проект Secure Boot/measured boot: корень доверия, проверка подписей, последовательность измеряемых компонентов (firmware/UEFI, bootloader/configuration, kernel и критические ранние модули), PCR selection, event-log validation, обновление и отзыв ключей, anti-rollback и recovery. Изменение легитимного ядра/загрузчика должно иметь контролируемый переход политики; несовпадение измерений приводит к отказу автоматического unlock и запросу пароля/recovery, но не к потере данных.

Framebuffer password prompt или отключение context switching сами по себе не доказывают trusted input path. Раннее окружение ввода должно быть минимальным, проверяемым и включённым в измеряемую цепочку; защита от физического вмешательства и перехвата ввода остаётся частью отдельного threat model. Подробности — [STORAGE_ENCRYPTION.md](STORAGE_ENCRYPTION.md).

## Доверие к системному образу и DEC-017
Для системного образа Merkle-tree проверка может обнаруживать изменение отдельных блоков по требованию, но её безопасность зависит от аутентичности доверенного root digest. Сам по себе хэш, хранящийся рядом с образом, не защищает от подмены обоих.

До исполнения системных компонентов цепочка загрузки должна аутентифицировать ключ/manifest и root digest через доверенный boot policy (например, подпись, проверяемая ранее аутентифицированным загрузчиком/firmware). Measured boot и TPM PCR могут фиксировать измерения и ограничивать раскрытие ключей, но не заменяют проверку подписей и корректную политику обновлений. Secure Boot и measured boot — связанные, но разные свойства.

Обновление образа должно атомарно переключать версию и её доверенный digest, иметь recovery path и защищаться от downgrade согласно отдельной anti-rollback политике. TPM NV monotonic state остаётся кандидатом, пока не доказаны crash consistency, reset/replacement handling и восстановление. Конкретный boot chain, подписи, hash и формат manifest этим разделом не утверждаются.

## A/B system slots и доверенная среда восстановления (DEC-019)

### Архитектурная цель
Синица использует комбинированную модель: два системных слота A/B, компактная локальная Recovery-среда и внешний подписанный Recovery-носитель. Это архитектурное направление, а не утверждение о готовой реализации Limine или уже выбранной таблице разделов.

### A/B update flow
1. Система определяет активный рабочий слот и не изменяет его во время обновления.
2. Update service получает пакет и проверяет подписанный manifest: product/platform compatibility, release identity, security version, размеры/границы компонентов, hashes/Merkle root и зависимости. Проверка TLS/транспорта сама по себе не заменяет подпись пакета.
3. Образ записывается в неактивный слот; запись должна быть ограничена его диапазоном. После записи выполняется read-back verification всего требуемого образа и метаданных.
4. Slot metadata переключается транзакционно: candidate slot, ограниченное число попыток, версия безопасности, digest/manifest identity. Torn write/power loss должны оставлять либо старую, либо новую корректную запись, а не неопределённое состояние.
5. Boot manager проверяет подпись manifest и целостность слота до передачи управления. Merkle root должен быть связан с подписанным manifest/цепочкой доверия. Один лишь Merkle hash не доказывает авторство.
6. Новый слот получает статус successful только после прохождения заданного health gate: критические службы запущены, обязательные integrity checks пройдены, storage/recovery policy доступна, а supervisor подтвердил устойчивое состояние.
7. Если попытки исчерпаны или проверки не пройдены, boot manager выбирает предыдущий слот только при успешной проверке подписи/целостности и соблюдении минимального security version. Иначе запускается Recovery или безопасно прекращается загрузка.

Нужно определить судьбу общих boot-critical компонентов, ESP, firmware variables и recovery metadata: нельзя обновить только системный rootfs и оставить уязвимый общий компонент, обходящий ожидаемую цепочку доверия.

### Slot metadata и anti-rollback
- Metadata должна быть аутентифицирована, версионирована и защищена от torn writes/replay. Нужны дублированные записи или иной проверенный атомарный протокол.
- tries_remaining, successful_boot, active/candidate slot и security version — полезные поля модели, но их формат и хранение не копируются из Android автоматически.
- Anti-rollback сравнивает подписанный security version образа с доверенным monotonic minimum. Release version/дата не являются надёжным security counter.
- TPM 2.0 NV counter — кандидат, требующий проверки платформы, authorization policy, write limits, reset/replacement semantics и атомарного взаимодействия с обновлением слотов. Нельзя просто увеличить счётчик при каждом обновлении до подтверждения нового слота: это может лишить пользователя рабочего старого слота при прерванном обновлении.
- EFI variables могут хранить состояние загрузки, но обычная переменная не считается защищённым монотонным anti-rollback механизмом. UEFI Secure Boot db/dbx защищают проверку подписей/отзыв сертификатов в пределах firmware model, но не заменяют OS security-version counter.
- Если нет доступного и согласованного monotonic state, нельзя заявлять полноценную защиту от физического rollback только на основании подписей и A/B slots.

### Локальная и внешняя Recovery
- Локальная Recovery-среда — минимальный доверенный образ, способный проверить слоты, диагностировать boot state, управлять recovery и выполнять безопасное восстановление. Она не монтирует системный слот как исполняемую среду и не запускает его службы.
- Локальная Recovery не является независимым спасательным путём от компрометации внутреннего ESP/boot manager/ключей. Для этого используется внешний подписанный носитель.
- Внешний носитель проверяется по trust anchor, не зависящему от образа на внутреннем диске; проверяются подпись, manifest, security version, совместимость платформы и целостность всех загружаемых модулей.
- Внешняя Recovery должна поддерживать безопасную переустановку системных слотов без форматирования/перезаписи пользовательского зашифрованного тома по умолчанию. Изменения пользовательских данных требуют отдельного явного действия и проверок.
- Recovery mode не использует автоматическое TPM-sealed unlock пользовательского тома. Доступ разрешается после интерактивного ввода пароля или независимого recovery key; ошибка credentials не запускает форматирование или починку оригинального тома.
- Recovery tools должны создавать диагностический отчёт без ключей/plaintext и, где возможно, работать с read-only образом источника. Автоматический repair допускается только после создания резервной копии и отдельного протокола.

### Корень доверия и Limine
UEFI Secure Boot проверяет подпись EFI executable по firmware trust database. Для цепочки Синицы необходимо отдельно удостовериться, что проверяются boot manager, конфигурация, ядро, init/recovery modules, system manifest и все последующие исполняемые компоненты. Известная документация Limine описывает Secure Boot при подписанном EFI executable и enrolled config hash, а также проверку хэшей загружаемых файлов; это не доказывает наличие полноценного A/B slot manager, security-version anti-rollback или проверки собственного подписанного update manifest. Эти функции должны быть проверены/спроектированы отдельно.

Публичный ключ/набор trust anchors может быть встроен в доверенный boot component, но он не должен быть единственной неизменяемой точкой без процедуры key rotation/revocation. UEFI DB/KEK/PK и MOK — не взаимозаменяемые универсальные механизмы; их доступность и semantics зависят от firmware/boot chain. Не утверждать MOK как обязательную часть UEFI.

Ed25519 и ed25519-dalek — исследовательские кандидаты. Совместимость no_std не доказывает пригодность для раннего boot: нужны точная версия, target/backend, panic/alloc profile, dependency audit, test vectors, signature malleability/strict verification review, performance и independent cryptographic review. Ни алгоритм, ни crate не утверждены.

### Минимальные сценарии проверки
- Прерывание питания при записи неактивного слота, записи manifest и переключении active slot.
- Повреждение подписи, manifest, Merkle root, отдельных блоков и slot metadata.
- Новый слот не проходит health gate; retry exhaustion; restart-loop prevention.
- Оба внутренних слота повреждены; повреждены ESP/boot manager/local Recovery; запуск внешнего носителя.
- Внешний носитель со старой, отозванной или неподписанной версией.
- Rollback атаки с валидно подписанным, но уязвимым старым образом; TPM reset/replacement и отказ TPM.
- Recovery reinstall без уничтожения пользовательского зашифрованного тома; ошибочный пароль/recovery key; отсутствие автоматического TPM unlock.
- Key rotation/revocation, обновление boot manager, firmware и recovery образа без потери единого корня доверия.

## Иерархия доверия обновлений и пользовательские ключи (DEC-020)

Проверка загрузки и обновлений использует отдельную спецификацию [UPDATE_TRUST_MODEL.md](UPDATE_TRUST_MODEL.md). Здесь фиксируются только границы boot chain:

- До передачи управления каждому boot-critical компоненту должны быть проверены подпись/аутентифицированный digest, совместимость платформы, роль компонента и security version. TUF metadata связывает доверие к release artifacts, но boot manager обязан самостоятельно проверить подписанный OS manifest и каждый компонент согласно определённой цепочке.
- Корневое доверие проекта делегирует полномочия отдельным ролям. Ключ, которым регулярно подписывается Timestamp metadata, не должен иметь полномочия менять root metadata, ключи других ролей или произвольные Targets. Компрометация одной роли ограничивается её scope и исправляется ротацией/отзывом через доверенный root update.
- Root metadata и критические изменения trust policy требуют threshold-подписей независимых ключей. Threshold, независимость custodians, хранение резервов и восстановление после потери ключей задаются отдельной операционной политикой; одно лишь размещение нескольких копий одного секрета не создаёт независимый threshold.
- Пользовательский custom root добавляется только отдельной подтверждённой процедурой в pre-boot/Recovery. Пользовательский ключ не должен незаметно заменять официальный root, а boot screen/diagnostics показывают активный trust mode и идентификатор корня. Наличие физической кнопки не предполагается на всех платформах.
- TUF Root/Targets/Snapshot/Timestamp metadata и UEFI Secure Boot PK/KEK/db — разные механизмы. UEFI проверяет EFI boot chain в рамках firmware policy; TUF проверяет repository metadata и target artifacts. Нужна явная связь между ними через проверенный boot manager/manifest, а не предположение об автоматической интеграции.
- Expiry Timestamp metadata помогает обнаружить freeze/replay старого состояния, только если клиент может надёжно оценить текущее время. Требуется отдельная политика часов, persisted trusted time/monotonic state и поведения после длительного offline; нельзя ослаблять проверку молча при неверных часах.
- Сетевой updater получает данные через network broker. Tor-only режим из сетевой политики применяется fail-closed; недоступность Tor не разрешает прямой egress. Независимо от транспорта клиент проверяет TUF metadata и подписи локально. Onion endpoint, TLS и certificate pinning не заменяют TUF.
- После проверки metadata и образа применяются DEC-019 A/B правила: запись только в inactive slot, read-back verification, атомарное изменение slot state, health gate и rollback только в пределах security-version floor. TUF не заменяет anti-rollback state и recovery transaction.
- Алгоритм подписей, Rust implementation, timestamp lifetime, trusted-time design и аппаратные гарантии остаются открытыми. Не считать Ed25519, tough, Sigstore или UEFI MOK утверждёнными компонентами.


### DEC-024 — ACPI handoff и ранняя загрузка
Загрузчик передаёт адрес ACPI RSDP как недоверенную платформенную ссылку; kernel/HAL проверяет signature, revision, checksum, длины, адреса и доступность памяти до чтения таблиц. Критичные для раннего старта статические данные (в частности, MADT для APIC topology) извлекаются до запуска user-space служб минимальным ограниченным кодом. Полный AML interpreter не запускается в ранней загрузке и размещается в изолированном user-space platform service. FADT и другие таблицы не дают права на произвольный I/O/MMIO: доступ предоставляется через проверенные resource descriptors и capabilities.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.



## Trust bootstrap внешней Recovery — DEC-044
DEC-044 дополняет DEC-019/DEC-020 и DEC-043. Внешний Recovery не получает доверие из внутреннего диска, если именно его boot chain/root keys могли быть скомпрометированы.

### Platform firmware tier
UEFI Secure Boot может аутентифицировать EFI executable по firmware signature policy до передачи управления. Это условный первый эшелон, не гарантия проверки всего Recovery payload. PK, KEK, db/dbx имеют разные роли и authenticated-variable semantics; возможность enroll/replace owner keys зависит от firmware и её User/Setup Mode. MOK — механизм отдельных boot chains, не универсальная функция UEFI и не обязательная часть ОС. Limine сам по себе не является Root of Trust. Для каждой платформы квалифицировать firmware state, key enrollment/revocation, boot manager, configuration, kernel, Recovery modules и цепочку проверки. Если нельзя доказать — tier unavailable/degraded, не PASS.

### Independent Recovery Root
Отдельный offline threshold Recovery Root подписывает только минимальные Recovery images/manifests, не обычные OS releases. Он имеет отдельные custodians, storage, ceremony, revocation/rotation и disaster recovery. Проверяются общие зависимости людей, HSM, workstation, backups, identity provider, build pipeline и delivery channels. Manifest связывает digest образа и модулей, platform/product compatibility, ABI, security version, keyset и допустимые действия. Валидная подпись не отменяет проверки отзыва, freshness, совместимости и anti-rollback.

Старый/отозванный Recovery image не принимается только на основании валидной подписи. Проверяется recovery security version против qualified monotonic state. При отсутствии qualified anchor показывается DEC-038 degraded level; должен сохраняться совместимый проверенный Recovery fallback.

### Owner out-of-band ceremony
При полной утрате vendor Offline Root и Emergency Root владелец физически инициирует Recovery и сверяет полный fingerprint Recovery image и нового trust anchor с заранее аутентифицированным независимым эталоном. Несколько HTTPS/Tor/Git mirrors не считаются независимыми автоматически при общих ключах, аккаунтах, CI, hosting control plane или канале публикации. Предварительно выданная recovery card/printed fingerprint — один из возможных OOB эталонов; цифровой канал допустим после анализа независимости.

SHA-256 — консервативный fingerprint candidate, но алгоритм, формат, длина отображения и SAS/QR UX остаются открытыми. Короткий код/QR только помогает сравнить полное значение и не является самостоятельным trust anchor. Несовпадение, неоднозначность или отказ владельца прерывают ceremony. Успех фиксирует digest, Root fingerprint, transaction identity и подтверждение без записи секретов в audit.

### Pre-Trust Isolation
До полной проверки Recovery chain и явного разрешения операции Recovery не запрашивает пароль/Recovery Key, не получает cryptod keys, не выполняет TPM-assisted unlock и не открывает plaintext пользовательского тома. Обнаружение block device не даёт capability на plaintext. После проверки Recovery и явного решения владельца интерактивная разблокировка возможна по DEC-015/DEC-016; автоматический TPM unlock в Recovery не включается. Диагностика до unlock ограничена несекретными необходимыми метаданными.

### Reproducible Recovery artifact
Recovery включается в reproducible/hermetic build scope: pinned inputs/toolchain, provenance, SBOM, независимые builders и сравнение digest. Побайтовая воспроизводимость — цель/проверяемый критерий, не уже достигнутая гарантия. Она не доказывает безопасность исходников, компилятора или build recipe. Невоспроизводимые inputs и отклонения документируются; owner fingerprint ceremony сохраняется.

Recovery показывает фактический профиль: firmware Secure Boot qualified/unavailable, Recovery Root verification, owner OOB confirmation и anti-rollback level. Fault injection включает firmware Setup Mode/reset, revoked EFI signer, подменённый config/module, compromised Recovery Root threshold/mirror, stale signed image, неверный fingerprint, owner cancellation, TPM absent/clear/lockout, попытки доступа к данным до trust и interrupted ceremony.

Референсы: UEFI Secure Boot specification, NIST SP 800-193 (RTRec), Tails image verification, RFC 9019 (trust anchor provisioning). Они поддерживают отдельные принципы, но не определяют готовую полную ceremony Titmouse OS.



## Восстановление Recovery Root — DEC-045
DEC-045 дополняет DEC-043/DEC-044. Отдельный четвёртый Emergency Recovery Root keyset не создаётся. Существующий Emergency Root из DEC-043 получает ограниченные полномочия BREAK_GLASS_REVOKE/FREEZE для Offline Root и Recovery Root domains, но не подписывает Recovery images, не назначает новый Recovery Root и не завершает owner re-anchoring.

### Штатная ротация
Если Offline Root threshold остаётся доверенным, он отзывает скомпрометированный Recovery Root и назначает новый Recovery Root через отдельную threshold ceremony и проверяемую последовательность trust metadata. Проверяются role scope, keyset/version, freshness, revocation, platform compatibility и Recovery security version. Recovery Root не получает право изменять monotonic anchor.

### Emergency Root containment
Единый Emergency Root может отправить domain/incident-bound threshold-signed revoke/freeze для Recovery Root domain, установить DISPUTED_RECOVERY и UPDATE_FROZEN, остановить автоматическое принятие Recovery images и инициировать проверенную Recovery ceremony. Он не подписывает образы, не выбирает новый Recovery Root, не изменяет owner trust anchor и не повышает rollback floor. Нужны replay protection, freshness, keyset binding, независимые custodians/storage и аудит. Общие организационные/технические зависимости проверяются отдельно.

### DISPUTED_RECOVERY и локальный Recovery
DISPUTED_RECOVERY возникает при компрометации/отзыве Recovery Root, валидном emergency freeze, конфликте metadata или неразрешимой цепочке доверия. Локальный Recovery-раздел помечается QUARANTINED/UNTRUSTED: запрещены его автоматический запуск и тихое обновление до независимой проверки/замены. Байты могут сохраняться для диагностики, но не считаются доверенными. Внешний носитель должен пройти DEC-044 verification; если это невозможно, re-anchoring останавливается, пользовательские данные остаются закрытыми.

### Owner re-anchoring
При утрате Offline/Emergency trust либо компрометации всей Recovery trust chain владелец выполняет физически инициированную OOB ceremony по DEC-043/DEC-044: сверяет образ и новый Recovery Root fingerprint с заранее аутентифицированным независимым эталоном, проходит локальную аутентификацию и явно подтверждает замену. Пароль/PIN сам по себе не доказывает подлинность образа. Аппаратная кнопка не обязательна для всех платформ. Отмена, fingerprint mismatch и power loss не должны завершать частичную тихую установку.

### Anti-rollback
Recovery rollback index отделён от глобального Security Epoch. Boot/Recovery Authority повышает recovery index через транзакцию с qualified monotonic anchor только после проверки candidate и доверенного commit. Security Epoch меняется только при существенном глобальном trust transition по DEC-039/DEC-040. TPM NV — предпочтительный, но платформенно квалифицируемый backend; RPMB применим только на конкретном квалифицированном устройстве. Secure Boot Platform Key не является универсальным монотонным счётчиком. Без qualified anchor состояние явно degraded; подпись и индекс на том же диске не предотвращают snapshot replay.

Fault injection покрывает compromised Recovery Root, Root/Emergency Root states, scoped revoke, replay/conflicting metadata, local Recovery quarantine, stale signed images, wrong OOB fingerprint, cancellation, power loss, TPM absent/clear/lockout/NV exhaustion, anchor failure и проверку отсутствия cross-domain revoke без явной связи инцидентов. Решение архитектурное, не реализовано и не проверено на железе.



## Zero Prior Trust Anchor и Data Rescue — DEC-046
DEC-046 задаёт гибридную процедуру, когда владелец потерял независимый OOB эталон и проектные корни недоверенны.

**Невозможность trust from nothing.** Новый ключ нельзя аутентифицировать только его собственным fingerprint/подписью. Нужен хотя бы один независимый trust anchor либо несколько независимых свидетельств с явными предположениями. При конфликте/недостаточности — TRUST_UNESTABLISHED: новый Root не устанавливается, том не разблокируется.

**Multi-Channel Corroboration.** Сопоставляются Recovery image digest, Recovery Root fingerprint, source revision, signed statements, provenance и security version через инфраструктурно независимые источники. Независимость оценивается по ключам, операторам, custodians, CI, DNS/hosting, аккаунтам, сетям и control plane; несколько URL с общей инфраструктурой не являются quorum. Tor не удостоверяет издателя. Git tag signature не доказывает исходную идентичность ключа. Количество каналов/quorum не фиксируется до threat analysis.

Transparency logs дают inclusion/consistency evidence для записанных statements, но не доказывают истинность содержимого или первоначальную идентичность issuer. Требуются persisted checkpoints, consistency proofs и независимые witnesses/gossip для снижения split-view риска. RFC 9162 — Certificate Transparency для TLS certificates, не универсальный журнал произвольных Recovery keys. SCITT RFC 9943/RFC 10103 и Sigstore Rekor — кандидаты для supply-chain statements/transparency, не самостоятельные trust anchors. SHA-256/BLAKE3 — digest candidates до отдельного algorithm/encoding profile.

**Hardware.** Secure Boot/TPM используются только при квалификации полной цепочки и policy; TPM measured boot не подтверждает принадлежность нового Root проекту. Setup Mode, firmware reset, отсутствующий/сброшенный TPM и PCR mismatch показываются как degraded/unavailable, не PASS. Нет автоматического TPM unlock в TRUST_UNESTABLISHED.

**Source/build.** Independent/hermetic/reproducible build и SBOM/provenance добавляют доказательства, но не подтверждают безопасность исходников или build recipe. DDC помогает против определённого класса trusting-trust атак только при выполнении предпосылок и действительно независимом compiler chain; это не универсальное доказательство безопасности образа. cargo build на случайной машине недостаточен.

**Read-Only Data Rescue.** Отдельная минимальная среда может извлекать файлы без переустановки ОС, но сама обязана пройти независимую проверку до получения cryptod capability. После проверки и явной аутентификации владельца источник открывается read-only на block/FS уровнях; запрещены journal replay, fsck repair, metadata writes и запись в исходный том/boot partitions. Экспорт разрешён только на явно выбранный внешний target. Data Rescue не меняет Root, Security Epoch или rollback floors. Read-only не защищает от злонамеренной среды или ошибок; абсолютная сохранность не обещается.

**Fail-closed.** При недостаточном trust — TRUST_UNESTABLISHED/RECOVERY_LOCKED; нет автоматического Root install, key access, TPM-assisted unlock или plaintext mount. Исходный том не форматируется и не перезаписывается автоматически. TPM sealed-key release определяется PCR policy; архитектурное правило запрещает Recovery запрашивать его в untrusted state, не заявляя невозможность выдачи при любой чужой TPM-конфигурации.

Тесты включают shared-channel quorum, split view, stale checkpoints, witness disagreement, CT/SCITT scope, firmware/TPM loss, malicious source with reproducible build, DDC assumptions, read-only enforcement, journal replay, export target confusion, cancellation/power loss и pre-trust key access. Quorum policy, digest profile и Data Rescue implementation остаются открытыми.




## DEC-047 — категориальный кворум Recovery Root
Новый Recovery Root принимается не по голому числу подписей, а по ортогональным категориям свидетельств. Обязательная категория — **Authorization/identity continuity**: доказательство полномочия назначить новый Root и его связи с Titmouse OS. Ключ не может аутентифицировать сам себя.

Дополнительные категории:
- **Platform/execution integrity:** квалифицированные Secure Boot/TPM measurements подтверждают конкретную цепочку загрузки/среду, но не принадлежность нового ключа проекту.
- **Transparency/witness:** receipts, signed checkpoints, consistency proofs и cosignatures подтверждают регистрацию/согласованность statement, но не его истинность или issuer identity.
- **Independent build:** rebuilders и in-toto/SLSA-подобные attestations подтверждают соответствие артефакта заявленным inputs/policy; не доказывают безопасность source/compiler/recipe.

Для обычного восстановления: Authorization плюс минимум одна независимая corroboration category. Для Hardened/Amnestic целевой порог: Authorization плюс минимум две независимые corroboration categories, если доступны и квалифицированы; отсутствие усиленного набора не даёт права молча снижать требования. Числовой quorum внутри категории и окончательные комбинации остаются предметом отдельной policy.

Пять серверов/подписей одной категории не заменяют другую категорию. Независимость оценивается по операторам, ключам/custodians, CI/build, source, identity provider, DNS/hosting/control plane и общим upstream. URL/домены сами по себе не доказывают независимость.

Валидное противоречие от доверенного релевантного authority/witness для одного trust domain, subject, epoch/version и policy context переводит процедуру в DISPUTED_ROOT/RECOVERY_LOCKED. Перед veto проверяются authority, подпись, freshness, scope и checkpoint consistency; неизвестный witness или timeout не имеют глобального veto. Недоступность — отсутствие свидетельства, не согласие и не основание уменьшать quorum.

User-Owned Root использует отдельную owner-defined policy и trust namespace. Локальные OOB anchor/source/build/hardware evidence оцениваются по реально подтверждённым категориям; локальная сборка не считается независимой, если source/toolchain не проверены. Это не меняет vendor Root/Recovery, global Security Epoch или vendor rollback floors.

C2SP Witness Protocol, SCITT RFC 9943/10103, in-toto и reproducible-builds/rebuilderd — исследовательские механизмы, а не готовая политика Titmouse Root. Точные комбинации, registry, freshness, revocation и fault tests остаются открытыми.

## Политика свежести metadata и доверенного времени — DEC-049
Freshness проверяется по операции и trust domain, а не единым глобальным таймером.

- Локальный запуск ранее проверенного слота и обычная работа не блокируются только потому, что внешний Witness checkpoint/receipt устарел. Обязательны локальная проверка boot chain/image integrity, совместимость и committed rollback floors.
- Доступ к пользовательским данным не должен зависеть только от свежести внешнего Witness. Он всё равно требует доверенной локальной boot/Recovery среды, штатной аутентификации и cryptod policy; при DISPUTED_ROOT, DISPUTED_RECOVERY, UNTRUSTED или нарушенной локальной целостности key release запрещён.
- Локальный rollback разрешён только к ранее проверенному образу, совместимому с текущими trust state и rollback floors. Он не снижает Security Epoch/rollback index и не превращает новый носитель/ключ в доверенный.
- Сетевые обновления, Root/Recovery Root rotation, re-anchoring и commit rollback state требуют свежих metadata/evidence и достоверной оценки времени. Expired TUF metadata не становится допустимой из-за оффлайн-режима или пользовательского подтверждения.
- Корректная подпись оффлайн-пакета не доказывает отсутствие более позднего revoke. Offline update media требует отдельной anti-replay/freshness/authorization policy; до её утверждения не считать подпись единственным достаточным условием.
- TPM TPMS_CLOCK_INFO может помочь обнаружить разрывы монотонной последовательности, но его Clock не является UTC и advances while TPM powered. Полное выключение, TPM clear/reset, safe=NO и платформенные особенности требуют qualification. TPM Clock не измеряет гарантированно календарное время всего периода выключения.
- Security Epoch/rollback counters фиксируют порядок доверительных переходов, не календарное время. RTC не является trust anchor.
- Freshness state: FRESH, SOFT_STALE, HARD_STALE, TIME_UNCERTAIN, ANCHOR_DEGRADED. Интервалы и конкретные пороги остаются открытыми. При неизвестном времени критичные операции fail-closed; локальная проверенная работа может продолжаться.
- UI показывает checkpoint/version, доверенный источник времени и confidence, anchor status и ограниченные операции. Не показывать точный возраст, если его нельзя надёжно вычислить.

TUF expiry/freeze workflow, RFC 9334 freshness models (timestamp/nonce/epoch), TCG TPM 2.0 Part 2 TPMS_CLOCK_INFO и Whonix Time Attacks — исследовательские ориентиры, не готовая реализация Titmouse OS. DEC-049 не выбирает конкретный time daemon, provider, TPM vendor или числовой freshness window.

## Разрешение конфликтов доверенного времени — DEC-050
Trusted time — не простое большинство серверов. Каждое свидетельство проверяется по закреплённой identity/key, подписи/MAC, nonce/request binding, replay protection, timestamp/radius, receive order и протокольной свежести. Независимость оценивается по operator/key custody/upstream clock/hosting/ASN/DNS/CA/control-plane, а не по числу URL, IP или Tor circuits.

- Tor/Arti stream isolation помогает разделить маршруты и снизить linkability, но не создаёт независимость time authorities. В Tor-only режиме Time Service не имеет clearnet fallback.
- NTS (RFC 8915) аутентифицирует NTP exchange и защищает от replay, но не подтверждает истинность часов сервера. Roughtime RFC 10049 (Experimental RFC, October 2026) использует nonce-bound signatures и chained multi-server measurements для rough time и доказательств причинной несогласованности.
- NTS не означает, что все NTP time fields конфиденциальны; запрет неаутентифицированного NTP не следует подменять запретом любого UDP/123 транспорта без анализа выбранного защищённого протокола.
- Marzullo/NTP-style interval selection применим к correctness intervals с uncertainty, но не является универсальным BFT-консенсусом и не устраняет Sybil/common-mode compromise. Перед расчётом нужно объединить correlated sources в один failure domain.
- Если независимого согласованного набора недостаточно, интервалы не пересекаются в допустимых пределах или есть проверенное protocol malfeasance, TrustedTimeState становится TIME_UNCERTAIN. Не выбирать среднее или победителя автоматически.
- last_verified_time сопоставляется с защищённой историей, boot identity и qualified monotonic continuity. Монотонное время контролирует ход времени в непрерывной сессии; TPM Clock не доказывает elapsed calendar time через полный power-off. RTC не может откатить сохранённую границу.
- Roughtime causal malfeasance report сохраняет подписанные request/response и цепочку nonce в bounded audit record. Report может доказывать несовместимое поведение сервера, но не автоматически глобальный компромисс/постоянную вину; revocation и server-list governance отдельны.
- Разделять monotonic runtime clock, wall clock и TrustedTimeState. При конфликте не делать резкий системный time jump; wall clock correction — контролируемая/slew-based policy. Scheduler durations используют monotonic clock.
- TIME_UNCERTAIN не блокирует локальную работу и загрузку уже проверенного слота; операции, требующие достоверного времени (TUF expiry, Root/Recovery rotation, re-anchoring), fail-closed по DEC-049. TLS и приложения продолжают собственную проверку сертификатов/времени, поэтому универсальная доступность сетевых приложений не гарантируется.

DEC-050 дополняет DEC-049. RFC 10049 — Experimental, RFC 8915 и RFC 5905 — нормативные протокольные ориентиры; ни один из них не задаёт готовый trust policy Titmouse OS.

## Длительный оффлайн и восстановление доверия — DEC-054
Устройство после длительного оффлайна сохраняет ограниченную локальную работу по последнему проверенному состоянию, если локальная integrity/rollback policy остаётся валидной. В HARD_STALE/TIME_UNCERTAIN запрещено принимать новые BREAK_GLASS_FREEZE/REVOKE только на основании устаревшего Emergency Root metadata. Ранее принятые freezes сохраняются; отсутствие сети не вызывает общий shutdown.

При восстановлении связи Root metadata catch-up идёт строго N -> N+1 -> ... -> M: каждая следующая версия проверяется порогом предыдущего и нового Root, точным increment версии, scope, lineage и anti-rollback. Нельзя перескакивать сразу к последней версии. Expiry/freshness проверяются по DEC-049/050, а не по произвольным локальным часам. Root metadata rotation не следует путать с универсальным revocation log: применяются только те revoke/delegation statements, которые определены доверенной policy.

Transparency checkpoints проверяются по log identity, signature, tree size/root hash, inclusion и consistency proofs относительно локального checkpoint; Witness учитываются по DEC-047/048. Merkle consistency доказывает непрерывность дерева, но не истинность записей или полномочия issuer.

Security Epoch выравнивается через pending/commit/probation DEC-039/040 только после полной проверки обязательной metadata chain и evidence. Не предполагать атомарность TPM и диска; без qualified hardware anchor anti-rollback assurance деградирует.

Для air-gapped устройств предусмотрен Trust Catch-Up Bundle на переносном носителе. Носитель недоверенный; bundle проходит ту же проверку Root chain, delegation/revocation, epoch, checkpoint и freshness. Наличие bundle не доказывает его текущую свежесть и не разрешает автоматически устанавливать payload. См. DEC-054 в ARCHITECTURE_CONTEXT.md.


## Потеря или замена TPM — DEC-055
TPM является optional hardware anti-rollback/unlock anchor, но не единственным способом доступа к зашифрованным данным. При TPM reset/clear/replacement, EK mismatch или потере qualified NV state boot flow должен явно установить ANCHOR_DEGRADED, запретить TPM-assisted auto-unlock и сохранить парольный/Recovery Key путь, если keyslot metadata целы.

Нельзя считать новый TPM продолжением старого или переносить его монотонный счётчик простым копированием локального значения. Re-binding требует owner ceremony, проверенной актуальной Root/Recovery chain (или допустимого DEC-054 bundle), platform/TPM qualification и Offline Root authorization. Signed re-anchor record связывает old/new anchor identity, Security Epoch, rollback floors, checkpoints и owner authorization. Если текущий rollback floor не подтверждён независимыми evidence, re-binding не выполняется.

Bootloader/Recovery не понижает committed rollback floor при потере TPM. При повреждённой локальной trust history используется изолированный Read-Only Data Rescue по DEC-046; исходный том не изменяется. Подробности и открытые engineering decisions — DEC-055 в ARCHITECTURE_CONTEXT.md.
