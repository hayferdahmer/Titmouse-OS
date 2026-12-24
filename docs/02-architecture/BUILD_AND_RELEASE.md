# Сборка, тестирование и выпуск

Статус: архитектурное решение DEC-030; конкретный toolchain и CI platform открыты. Вопрос 29/30.

## 1. Цель и модель доверия

Выбрана многоуровневая модель C с постепенным внедрением reproducible/hermetic builds из D.

Нужно разделять:
- **Build success:** заданные исходники и build inputs успешно собраны.
- **Test evidence:** определённые тесты прошли в описанной среде.
- **Provenance:** артефакт с конкретным digest произведён определённым builder-ом из задокументированных source/build inputs.
- **Reproducibility:** независимые сборки из эквивалентных inputs дают ожидаемо идентичные outputs.
- **Release authorization:** уполномоченные лица/процедуры одобрили артефакт и его публикацию в доверенной update chain.

Ни одно свойство само по себе не доказывает, что исходный код безопасен, compiler/toolchain не скомпрометирован или в системе нет backdoor.

## 2. Trust boundaries and key separation

PR CI и обычные build workers:
- не имеют доступа к offline TUF Root private keys;
- не могут подписывать/заменять Root metadata;
- не получают полномочий менять TUF trust policy;
- не должны иметь постоянные release credentials;
- получают минимальные permissions, краткоживущие credentials и изолированные build environments.

Release process:
1. принимает артефакт только по проверенному digest;
2. проверяет source revision, CI status, provenance, SBOM и required test evidence;
3. требует отдельного release approval;
4. выполняет signing ceremony вне обычных PR jobs; Root keys остаются offline и threshold-controlled по DEC-020;
5. публикует targets и metadata через TUF после согласованной проверки.

Provenance signing identity, которую предоставляет hardened build platform, не является TUF release/root signing key. Build provenance не заменяет TUF и наоборот.

## 3. Build orchestration and toolchain

Единая команда/оркестратор сборки желательна, чтобы одинаково запускать локальные и CI workflows. cargo xtask — подходящий кандидат для Rust workspace tasks (build, test, image, qemu, lint, docs), но не обязательный стандарт и не security boundary. Он должен вызывать явно определённые шаги и не скрывать host dependencies.

Нужно документировать host OS/tool dependencies, target triples/custom Rust targets, compiler/linker/assembler/bootloader/image tools, feature flags, environment variables, build scripts, build graph, generated artifacts and hashes, plus QEMU version/machine/firmware/device configuration.

Rust toolchain фиксируется конкретной версией и компонентами. Название nightly без pinned date недостаточно. Stable Rust предпочтителен, если поддерживает необходимые функции; nightly разрешён для обоснованных kernel/custom-target features с зафиксированной версией и review. Toolchain updates — отдельное изменение с полным test run.

Lockfiles фиксируются для применимых Cargo workspaces и build tools. Вендоринг — не автоматическое требование: использовать его, когда это повышает availability/auditability и есть процесс обновления vendor tree; он не доказывает безопасность зависимостей.

## 4. CI stages

### PR gates
Formatting/lint, compilation всех затронутых targets, unit tests, manifest/docs/schema validation, dependency license/source/advisory checks, secret scanning and diff review for unsafe code/privileged build scripts. CI не должен автоматически переписывать файлы/создавать formatter commits в защищённых ветках. Ошибка quality gate блокирует merge.

### Integration tests
Headless QEMU boot, serial output assertions and panic detection, deterministic timeout and success/failure exit code, boot protocol/early memory tests once implemented, then IPC, capabilities, scheduler, storage, crypto, network, driver and recovery tests as implementations appear.

isa-debug-exit — один из возможных каналов возврата статуса из QEMU, а не единственный источник истины. CI различает guest test result, emulator crash, timeout and boot failure. Test matrix documents exact coverage. Unimplemented subsystems are marked NOT IMPLEMENTED/NOT TESTED, never PASS.

### Release candidate
Pinned toolchain and dependency graph, full required QEMU/integration matrix, SBOM for components and assembled image, build provenance tied to exact artifact digest, artifact hashes and manifest validation, isolated/restricted builder, reproducibility check according to current maturity gate.

### Release authorization and publication
Independent review of candidate and evidence, artifact digest re-verification after transfer/promotion, explicit release approval, offline/isolated signing ceremony according to DEC-020, TUF metadata generation/validation and publication, post-publication verification and recovery/rollback readiness.

Implementation workflow policy: [CI_WORKFLOW_GOVERNANCE.md](../03-implementation/CI_WORKFLOW_GOVERNANCE.md). GitHub Actions is the current CI execution platform; required checks and bot authority boundaries are defined there.

## 5. Reproducible and hermetic builds

Start by reducing uncontrolled inputs: pin compiler/linker/assembler/host tools/dependencies; use controlled build environment/container or Nix-like declarative environment after evaluation; avoid network access during compile where feasible; normalize file ordering, archive metadata, permissions, paths and timestamps; eliminate hostnames/usernames/random build IDs/ambient environment from outputs unless explicitly controlled; record all build inputs and generated sources.

SOURCE_DATE_EPOCH must be a deterministic timestamp derived from source revision or packaging inputs. It is not universally correct to set it to 0. Path remapping and archive normalization are useful but must be verified per tool.

Later stage: independent builders on separately administered environments rebuild the same release from the same declared inputs and compare artifact digests. Builder independence must include environment/toolchain/cache separation; two jobs using the same compromised image do not provide meaningful independent evidence.

Define reproducibility scope explicitly: kernel ELF, user-space binaries, boot artifacts, package blobs, filesystem image and final release image may have different reproducibility constraints. Signing timestamps/signatures can intentionally make outer release envelopes differ; compare unsigned payloads or normalized reproducible artifacts, then bind signatures to exact digests.

Reproducibility detects some build-process divergence and increases confidence in correspondence between inputs and outputs. It does not prove source correctness, compiler correctness, absence of malicious source, or absence of hardware/firmware compromise.

## 6. Dependency and Rust safety policy

Evaluate complementary tools: cargo-deny for licenses/sources/advisories/duplicate policy; cargo-audit for RustSec advisory scanning; cargo-vet for recorded supply-chain audits and dependency trust review; SBOM tooling for inventory and artifact binding.

Policy defines allowed licenses/sources, exception owner/expiry, advisory severity handling, unmaintained crate handling, transitive dependency review and update cadence. No blanket whitelist of only selected organizations: provenance/ownership is useful evidence but does not replace code/license/maintenance/unsafe review.

unsafe is expected in kernel/HAL/FFI and may be required in selected user-space boundaries. Minimize and isolate unsafe blocks; document safety invariants and caller obligations; prefer safe wrappers with narrow interfaces; enable unsafe_op_in_unsafe_fn lint at deny level where feasible; review changes that add/expand unsafe blocks; add targeted tests, Miri where applicable, fuzzing and static analysis where compatible.

Unsafe block count or cargo-geiger output is inventory/trend evidence only. A low count does not prove safety; a high count is not by itself a failure. Do not prohibit all unsafe in kernel.

## 7. SBOM and provenance

Generate SBOM for individual components and assembled system image, bound to exact artifact digest. Include dependency names/versions, source identifiers, licenses and available build configuration/feature information. Select SPDX or CycloneDX only after evaluating ecosystem support and required detail.

Provenance describes source revision, build definition, builder identity, toolchain, dependencies/inputs and output digest. Verify it independently. Assess SLSA Build requirements and adopt a realistic level as platform controls become available. SLSA Level 3 is a target to substantiate through hardened builder isolation and provenance controls, not a label declared by configuration.

SBOM tells what is believed to be included; it does not prove components are safe or that the SBOM is complete unless bound to trustworthy build evidence.

## 8. QEMU test strategy

Use headless QEMU where possible for deterministic automated integration. Test harness may use serial output and isa-debug-exit, but must handle boot failure before test harness, guest panic, QEMU process crash, timeout/hang, unexpected reset, partial test output and success exit without expected completion marker.

Coverage grows by milestones. Initially test boot handoff, serial diagnostics, allocator invariants and panic/fault paths when those features exist. Later add IPC, capability revocation, storage integrity, cryptographic vectors, network policy and driver isolation. Hardware-specific properties require separate hardware test matrix; QEMU does not emulate all DMA/IOMMU/firmware behavior.

## 9. Release gates and failure policy

No trusted release if any required gate fails, provenance is missing/invalid, SBOM is not bound to artifact, digest changes after approval, signing authority is unavailable, TUF metadata fails, or rollback/recovery constraints are unmet. Emergency release exception must be explicit, scoped, signed/audited and never silently bypass Root trust or integrity verification.

CI status is not release authorization. No automatic production publication solely because a branch merged or a workflow succeeded.

## 10. Open decisions

Не выбраны: build container/Nix, SBOM format, provenance format, SLSA target level, independent builder operators, signing hardware/ceremony, reproducibility scope, unsafe inventory tooling and release approval quorum. GitHub Actions выбран как текущий CI provider; это не выбор Release Authority и не означает, что branch protection уже настроен. Эти решения требуют implementation-specific threat model and prototype.

## 11. References

- cargo-xtask pattern: https://github.com/matklad/cargo-xtask
- Reproducible Builds: https://reproducible-builds.org/docs/
- SOURCE_DATE_EPOCH: https://reproducible-builds.org/specs/source-date-epoch/
- SLSA build requirements: https://slsa.dev/spec/v1.2/build-requirements
- RustSec: https://rustsec.org/
- cargo-deny: https://github.com/EmbarkStudios/cargo-deny
- cargo-vet: https://github.com/mozilla/cargo-vet
- Rust unsafe_op_in_unsafe_fn: https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html
- QEMU testing reference: https://os.phil-opp.com/testing/

## 12. Threat-model alignment — DEC-031

Build/release security is evaluated against [THREAT_MODEL.md](THREAT_MODEL.md). CI compromise, malicious dependencies, builder compromise, artifact substitution, missing/forged provenance and unauthorized signing are explicit threat scenarios. SBOM/provenance and reproducibility are evidence inputs, not proofs of source/compiler correctness. Release approval, artifact digest verification, offline TUF signing and recovery/rollback readiness remain separate mandatory controls.




## Recovery image как отдельный воспроизводимый артефакт
В дополнение к общим build/release gates, Recovery image и его manifest должны входить в reproducible/hermetic build scope. Требуются зафиксированные исходники и зависимости, pinned toolchain/build environment, provenance и SBOM, независимые builders и сравнение итоговых digest. Нельзя заявлять побайтовую воспроизводимость до успешного независимого повторения сборки для конкретной версии и документирования всех non-deterministic inputs.

Reproducibility — evidence того, что проверенный артефакт соответствует заявленным исходникам и build recipe в границах проверенной цепочки; она не доказывает безопасность исходного кода, компилятора или самого build recipe. Recovery Root signing и build provenance остаются разными полномочиями. Fingerprint для owner out-of-band ceremony должен публиковаться/передаваться независимо от канала загрузки образа.

Для Recovery release добавляются отдельные gates: Recovery Root threshold signature, platform/product compatibility, component/module digests, security version/anti-rollback policy, revocation/freshness, compatibility with current Security Epoch and at least one verified fallback Recovery. Failure любого gate запрещает выпуск как trusted Recovery.



## Recovery trust bootstrap and reproducible evidence — DEC-046
Recovery images and their build provenance require independent verification. Reproducibility establishes correspondence to declared source/build inputs within the verified chain; it does not prove source, compiler or recipe safety. DDC is a candidate technique for a defined trusting-trust threat under its assumptions, not a universal proof. A self-built Recovery image does not become trusted solely because it was built locally.

Transparency evidence (for example, Rekor or SCITT statements) can make signed events and supply-chain claims auditable. It does not independently authenticate the initial issuer or prove statement truth. RFC 9162 is scoped to TLS Certificate Transparency; SCITT RFC 9943 and RFC 10103 address supply-chain statements/transparency workflows. The owner re-anchoring policy must verify issuer identity, statement policy, inclusion/consistency and independent witnesses separately.

A future Read-Only Data Rescue artifact is a separate product of the Recovery build pipeline. It must have its own provenance, trust verification, minimal capability scope and tests proving source block/FS read-only behavior, no journal replay/repair, explicit export target authorization and no modification of boot partitions or trust anchors. It may access cryptod keys only after the environment passes the required trust ceremony and the owner explicitly authorizes data rescue. No pre-trust password prompt, TPM-assisted unlock or plaintext mount.




## Recovery Root category quorum — DEC-047
The Root acceptance policy is category-based, not a raw signature count. Authorization/identity continuity is mandatory: evidence that the authority assigning the replacement Root is entitled to do so and that the key belongs to the Titmouse OS trust domain. A new key cannot authenticate itself.

Corroboration categories are distinct:
- Platform/execution integrity (qualified Secure Boot and TPM measurements) attests a platform chain/state, not project-key identity.
- Transparency/witness evidence (SCITT/Rekor receipts, signed checkpoints, consistency proofs and witness cosignatures) attests registration and consistency of statements, not their truth or initial issuer identity.
- Independent build evidence (independent rebuilders and in-toto/SLSA-style attestations) attests artifact correspondence to declared inputs/policy, not source/compiler/recipe safety.

Normal recovery requires Authorization plus at least one independent corroboration category. Hardened/Amnestic target Authorization plus at least two qualified independent corroboration categories where available; no silent downgrade is permitted. Exact combinations and within-category thresholds remain policy work. Multiple signatures or servers in one category cannot replace another category.

Independence review covers operators, keys/custodians, CI/build, source repositories, identity providers, DNS/hosting/control planes and shared upstream dependencies. Different URLs/domains are insufficient proof.

A valid contradiction from an already trusted, relevant authority/witness for the same trust domain, subject, epoch/version and policy context blocks acceptance and enters DISPUTED_ROOT/RECOVERY_LOCKED after validating authority, signature, freshness, scope and checkpoint consistency. Unknown witnesses do not get global veto. Unavailability is missing evidence, not consent and not a reason to lower the quorum.

User-Owned Root has a separate owner-defined trust namespace and policy. Local evidence is assessed by the categories actually established; a local build is not independent if source/toolchain provenance is unverified. Owner trust cannot modify vendor Root/Recovery, global Security Epoch or vendor rollback floors.

C2SP Witness Protocol, SCITT RFC 9943/10103, in-toto and reproducible-builds/rebuilderd are implementation references, not a ready-made Titmouse authorization policy. Exact quorum combinations, authority registry, witness onboarding/revocation, freshness and tests remain open.

## Freshness и защита release metadata от Freeze — DEC-049
Release client должен независимо проверять подписи/threshold, metadata version, expiry, snapshot/target consistency, digest, role scope, revocation и compatibility. Валидная подпись не делает metadata свежей; возрастающая version не доказывает, что клиент видел последнее опубликованное состояние.

- TUF Timestamp/Snapshot/Targets expiry и rollback/freeze checks применяются по спецификации. Проверка expiry требует time input с определённой моделью доверия; обычные RTC/wall clock нельзя автоматически считать достоверными.
- Для установки/принятия новых release artifacts, root metadata и Recovery images требуется operation-specific freshness. Expired metadata или TIME_UNCERTAIN не могут быть молча приняты как FRESH.
- Длительно offline клиент сохраняет возможность загрузить уже проверенный слот, но не может доказать отсутствие более нового revoke/release без нового независимого evidence. Он явно сообщает об этом ограничении.
- TPM Clock/TPMS_CLOCK_INFO и persistent monotonic anchors могут поддерживать continuity/anti-rollback только после platform qualification; они не являются универсальными календарными часами и не гарантируют измерение времени полного power-off интервала.
- Offline release bundle требует отдельного подписанного authorization, freshness/expiry, anti-replay и revocation model. До утверждения такой модели подпись пакета сама по себе недостаточна для vendor trust transition.
- Exact freshness windows, trusted-time sources, uncertainty bounds, mirror quorum and offline bundle policy остаются открытыми. Ни один уровень профиля не может молча понизить требование к свежести.

TUF Specification — primary reference for metadata expiry/version/freeze workflow; RFC 9334 is an Informational freshness architecture (timestamps, nonces, epoch IDs), not a concrete protocol; TCG TPM 2.0 Part 2 defines TPMS_CLOCK_INFO; Whonix Time Attacks is operational security guidance, not a Titmouse normative dependency.

 
## Управление реестром доверенных серверов времени — DEC-051
Реестр time authorities следует обновлять через ограниченную делегированную роль, а не через один постоянно используемый Offline Root и не через безусловно доверенного единственного подписанта. Time Authority может выполнять обычные scoped changes; критические изменения требуют независимых Witness attestations по DEC-047; Offline Root сохраняет верховные revoke/rotation/recovery полномочия. Проверять delegated scope, подписи/threshold, version/parent lineage, freshness, revocation и anti-rollback до активации. TUF delegated metadata roles — основной исследовательский ориентир, но конкретная схема остаётся открытой.

Обычная ротация endpoint/key не должна автоматически менять Security Epoch. Registry generation — отдельное состояние; его anti-rollback зависит от защищённой локальной истории и квалифицированного anchor. При недостаточной corroboration или подозрении на компрометацию — scoped freeze, сохранение evidence и продолжение локальной работы с последним проверенным registry при явном stale/degraded статусе. См. DEC-051 в ARCHITECTURE_CONTEXT.md.


## Экстренная заморозка Time Authority — DEC-052
Клиент может временно поместить конкретную Time Authority/key в scoped quarantine по строгим локальным триггерам; это не равнозначно глобальному компромиссу. Emergency Root может подписать узкий BREAK_GLASS_FREEZE/REVOKE в пределах DEC-043. Окончательная ротация/переназначение роли и восстановление доверия остаются полномочием Offline Root.

Локальный quarantine имеет ограниченный TTL до повторной оценки, но истечение TTL не реактивирует ключ автоматически. Проверка повторяется по независимому evidence; другой Tor circuit не доказывает независимость оператора/upstream/control plane. При freeze клиент отвергает новые изменения от роли и сохраняет last_good_registry, но использует его только пока локальная целостность, lineage, expiry/freshness, revoke state и DEC-049/050 policy допускают это. В TIME_UNCERTAIN expiry не оценивается по недоверенному RTC.

Аварийный приказ связывает trust domain, target_role, target_key_id, действие/scope, Security Epoch, монотонный freeze_seq_num, delegation/checkpoint lineage и срок/условия применимости. Проверяются подпись, полномочия, scope, sequence, epoch и anti-replay до атомарного применения. Истечение приказа не снимает freeze автоматически. Time Authority и Emergency Root не могут отменить активный Emergency freeze; возврат роли требует Offline Root metadata/delegation transition, предпочтительно с ротацией ключа.

Локальный карантин и аварийный freeze не должны удалять последний проверенный реестр или останавливать всю ОС. Они ограничивают только новые изменения и операции, которым требуется свежая trusted-time evidence. Все переходы и evidence сохраняются в bounded protected audit store. См. DEC-052 в ARCHITECTURE_CONTEXT.md; точные TTL, триггеры, формат приказа и persistence остаются открытыми.


## Реакция на компрометацию Emergency Root — DEC-053
Emergency Root — ограниченный аварийный делегат, не альтернативный Offline Root. Клиент различает отказ конкретному некорректному приказу, локальный EMERGENCY_ROOT_QUARANTINED и окончательный revoke. Локальный quarantine разрешён при криптографически доказуемом превышении scope/мандата, equivocation (несовместимые валидно подписанные команды в одинаковом domain/epoch/sequence context) или доказуемом replay/rollback. Неподписанный malformed packet, timeout, отсутствие Witness receipt или само появление записи без ожидаемого incident context не доказывают компрометацию ключа.

При quarantine новые BREAK_GLASS_FREEZE/REVOKE от изолированного key/version отклоняются и сохраняются вместе с доказательствами в bounded protected audit store. Ранее принятые freeze/revoke остаются действующими; quarantine подписанта не размораживает домены. Приказ, изначально не прошедший подпись/scope/epoch/anti-replay, не применяется.

Rate limits и blast-radius caps задаются per key/domain/target. Превышение квоты сначала вызывает rate limiting/rejection и audit; само по себе не обязано вести к quarantine. Не вводить универсальный лимит «один активный freeze на весь trust domain»: независимые scopes могут требовать параллельных распоряжений. Witness/SCITT evidence поддерживает проверку equivocation и аудируемость, но не доказывает истинность инцидента или полномочия issuer.

Окончательный revoke/rotation Emergency Root выполняет только Offline Root. Подтверждённая компрометация является значимым trust transition: Offline Root запускает повышение Security Epoch по pending/commit/probation protocol DEC-039/040; локальный quarantine не меняет committed epoch. Не предполагать атомарность metadata и TPM counter. См. DEC-053 в ARCHITECTURE_CONTEXT.md; exact rate limits, command schema, witness policy и implementation остаются открытыми.

## Offline trust catch-up — DEC-054
При длительном оффлайне устройство продолжает ограниченную локальную работу по последнему проверенному состоянию, но в HARD_STALE/TIME_UNCERTAIN не принимает новые аварийные приказы от устаревшего Emergency Root. При reconnect Root metadata проверяются последовательно N+1; пропуск промежуточной версии недопустим. Проверяются пороги предыдущего и нового Root, lineage, scope, anti-rollback, revocation/delegation metadata и freshness по DEC-049/050.

Повышение Security Epoch выполняется через pending/commit/probation DEC-039/040 только после полной верификации цепочки и применимых checkpoints. Transparency consistency proofs подтверждают непрерывность Merkle log, но не истинность записей. Air-gapped Trust Catch-Up Bundle переносится на недоверенном носителе и проверяется теми же правилами; он не доказывает свежесть timestamp и не активирует OS payload автоматически. См. DEC-054 в ARCHITECTURE_CONTEXT.md.


## TPM anchor loss and re-binding — DEC-055
TPM reset/replacement/EK mismatch/expected NV state loss переводит устройство в ANCHOR_DEGRADED; TPM-assisted auto-unlock и операции, зависящие от прежней hardware monotonic continuity, приостанавливаются. Password и Recovery key slots остаются независимыми от TPM slot и не удаляются из-за TPM failure. Локально подтверждённый rollback floor не понижается.

Новый TPM не наследует старый аппаратный counter. Re-binding требует owner ceremony, квалификации TPM/platform и EK credential (если доступен) по доверенной issuer/revocation policy, актуальной Root chain/DEC-054 bundle и Offline Root authorization. Signed re-anchor record связывает старый/новый anchor, Security Epoch, component rollback floors и checkpoint generation. При невозможности независимо подтвердить текущий floor re-binding запрещён. TPM NV layout/counter mapping и ceremony protocol остаются открытыми engineering decisions. См. DEC-055 в ARCHITECTURE_CONTEXT.md.
