# Управление CI, workflow и автоматизацией

Статус: implementation policy; GitHub Actions is the current CI execution platform. Этот документ определяет полномочия автоматизации, но не предоставляет ботам право менять код, обходить проверки или выпускать систему.

## 1. Основной принцип

Сначала — детерминированные проверки, затем — вспомогательные боты. Workflow должен давать воспроизводимый ответ PASS/FAIL на точный commit. AI review, code-review bots и автоматические комментарии могут находить подозрительные места, но не заменяют тесты, человеческое review или release authorization.

Не создавать множество конкурирующих ботов, которые проверяют одно и то же разными правилами. Каждый обязательный gate должен иметь одного владельца, понятный вход, проверяемый результат и documented failure policy.

## 2. Слои проверок

### G0 — безопасность запуска CI

- GitHub Actions — текущая платформа CI.
- Минимальные permissions; обычные PR jobs получают только read access.
- Actions закрепляются по полному commit SHA, а не по плавающим tags.
- Для внешних PR использовать событие pull_request; не применять pull_request_target для запуска недоверенного кода.
- У каждого job есть timeout-minutes; у конкурирующих запусков — ограниченная concurrency policy.
- Не передавать секреты сборки в untrusted PR workflows.
- Системные workflow не должны автоматически менять исходники, пушить formatter commits или сливать PR.

### G1 — быстрые проверки каждого PR

- cargo fmt --all -- --check — только проверка, без автоисправления.
- Workspace/lockfile consistency.
- Host-side unit tests.
- cargo clippy по мере стабилизации lint policy; warnings не должны бесконтрольно накапливаться.
- Проверка изменённых документов, конфигураций и схем.
- Проверка опасных изменений: unsafe blocks, linker scripts, boot code, privileged build scripts и workflow permissions.

### G2 — сборка и структурная проверка

- Компиляция затронутых target configurations закреплённым Rust toolchain.
- ABI layout tests для протокольных структур.
- Проверка ELF entry, секций, PHDR permissions и отсутствия W+X.
- Проверка наличия обязательных Limine request sections.
- Build artifacts должны быть связаны с commit SHA и входными версиями.

### G3 — provenance и supply chain

- Проверять checksum и detached signature внешних bootloader/tool artifacts до распаковки и запуска.
- Проверять закреплённый signing fingerprint, а не доверять одному имени файла или URL.
- Проверять license notices и сохранять сторонние notices в redistributable artifacts.
- Фиксировать версии QEMU, OVMF, xorriso, Rust и GitHub Actions.
- В дальнейшем добавить cargo-deny, cargo-audit, cargo-vet, SBOM и provenance; эти инструменты не объявляются внедрёнными до появления реальных workflow и проверенных результатов.

### G4 — интеграционные тесты

- Headless QEMU UEFI boot.
- Проверка последовательности kernel markers, panic/error markers и serial log.
- Внешний timeout в xtask и общий job timeout в GitHub Actions.
- Уникальный OVMF_VARS copy на каждый запуск; OVMF_CODE read-only.
- Артефакты serial logs, image и test evidence сохраняются даже при падении теста.
- Различать boot failure, guest panic, QEMU crash, timeout и успех. Сам факт завершения QEMU не является PASS.
- Не объявлять тест подсистемы PASS, если соответствующая подсистема ещё не реализована.

### G5 — расширенная безопасность и надёжность

Добавлять по мере появления соответствующего кода: fault injection, parser fuzzing, Miri там, где применимо, memory invariants, allocator tests, IPC/capability tests, storage integrity, crypto vectors, network policy, driver isolation, recovery tests и hardware matrix. Не запускать формальные проверки на несуществующие компоненты ради зелёного бейджа.

### G6 — release authorization

- CI не имеет полномочий подписывать или публиковать доверенный release.
- Build success не является release approval.
- Подпись и TUF metadata остаются за отдельной Release Authority и Offline Root ceremony согласно архитектуре.
- Продвижение артефакта разрешается только после проверки digest, provenance, SBOM, release gates и явного approval.
- Никакой бот не может самостоятельно снижать anti-rollback floor, отменять emergency freeze или заменять Offline Root.

## 3. Роли автоматизации

**Required CI workflows:** обязательные проверки, результат которых блокирует merge при FAIL.

**Advisory review bots:** статический/AI анализ diff, потенциальных unsafe regressions, документации и test coverage. Их комментарии — сигналы для review, не самостоятельное разрешение на merge.

**Dependency automation:** может открывать PR на обновления зависимостей с полным diff, лицензией, advisory impact и CI. Не может самостоятельно принимать обновления в kernel trust boundary.

**Release automation:** готовит candidate artifacts и evidence, но не владеет ключами подписи и не выпускает production release без независимой авторизации.

Ни один бот не получает write/merge permissions по умолчанию. Исключения рассматриваются отдельно с threat-model review и audit trail.

## 4. Правила PR и merge

- PR остаётся Draft, пока автор не объявит scope готовым к review.
- Все обязательные gates должны завершиться на актуальном HEAD SHA; результат старого commit не считается доказательством для нового.
- Merge запрещён при failing, pending или отсутствующем required check.
- Для kernel, boot, memory, security, crypto, update trust и release changes требуется содержательное human review.
- Форматтер только проверяет; разработчик исправляет формат отдельным обычным commit.
- Не использовать auto-merge на ранних этапах проекта.
- Для stacked PR сохранять порядок зависимостей. Не squash-merge промежуточный PR, если от его commit ancestry зависят следующие PR; при последовательном слиянии использовать merge commits или заранее пересобрать stack.

### 4.1. Исключение для документационных изменений

Обычный и предпочтительный путь для изменений репозитория — pull request с review и применимыми CI gates. Прямой commit в `main` не является стандартным способом работы и допустим только как узкое исключение при **явном предварительном разрешении владельца репозитория**.

Такое исключение ограничено изменениями только Markdown-документации (например, корневой `README.md`, `docs/**/*.md`, `tools/README.md`):
- diff не должен содержать исходный код, конфигурацию, workflow, build scripts, lockfiles, executable assets или изменения security policy, требующие реализации;
- после прямого commit обязателен M0 CI PASS на точном commit SHA; это post-commit контроль и он не заменяет pre-merge gate, которого при прямой записи не было;
- если M0 CI не прошёл, исправление выполняется обычным PR, а не серией неконтролируемых прямых коммитов;
- разрешение на один прямой документационный commit не создаёт постоянного разрешения на последующие прямые записи.

Изменения кода, конфигурации, workflow, скриптов сборки, lockfiles и security-sensitive implementation выполняются через PR. Для них required checks должны пройти на точном актуальном PR HEAD до merge. После merge CI на merge commit является отдельной post-merge verification и не заменяет pre-merge gate.

Этот документ устанавливает процессуальное правило, но не включает GitHub Branch Protection / Rulesets и не доказывает, что они настроены. Техническое ограничение прямых push и обязательность status checks остаются отдельной задачей владельца репозитория.

## 5. Текущая реализация M1

- m0-ci.yml: Rust 1.100.1, formatting, host tests и kernel ELF checks.
- m1-boot-ci.yml: verified Limine v12.12.0 binary, pinned host packages, UEFI ISO, QEMU smoke boot и evidence artifact.
- M1.1c не считается завершённым до наблюдения TITMOUSE_ENTRY и TITMOUSE_BOOT_OK в serial log успешного QEMU run.
- Branch protection / rulesets и обязательный список status checks должны быть настроены отдельно после проверки фактических стабильных check names; наличие workflow файла само по себе не означает, что GitHub блокирует merge.

## 6. Failure policy

- Исправлять первопричину; не запускать бесконечные reruns в надежде получить PASS.
- Retry допустим для доказанного transient infrastructure failure и должен оставлять видимую историю.
- Flaky test не превращается в non-blocking без владельца, issue, срока и компенсирующей проверки.
- Missing artifact, missing log или incomplete test run — не PASS.
- CI не переписывает ветку и не коммитит исправления автоматически.
