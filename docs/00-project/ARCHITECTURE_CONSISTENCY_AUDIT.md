# Итоговый аудит согласованности архитектуры Titmouse OS

Статус: завершён документальный cross-review после опроса 30/30. Дата: 2026-12-24.
Объём: архитектурные решения DEC-001…DEC-031, ключевые спецификации `docs/02-architecture/`, архитектурный контекст, roadmap и reference catalog.

## 1. Итог

**Архитектурных противоречий, требующих отмены или пересмотра одного из 30 принятых решений, в проведённом документальном аудите не обнаружено.** Решения образуют совместимую целевую архитектуру: x86-64 + HAL, Limine boot protocol, микроядро, изоляция адресных пространств и capabilities, user-space службы, проверяемая цепочка обновлений, модульные подсистемы и многоуровневая модель угроз.

Это вывод о согласованности документации, а не сертификат безопасности и не результат тестирования реализации. Titmouse OS находится на стадии архитектурного проектирования; ни один контроль нельзя считать реализованным только потому, что он описан.

## 2. Проверка 30 архитектурных вопросов

1. **Q01 / DEC-001 — x86-64 и HAL.** Согласуется с первой платформой UEFI/QEMU и оставляет будущие ISA за границей первого этапа.
2. **Q02 / DEC-002 — Windows compatibility.** User-space compatibility subsystem и отдельный Windows VM fallback не требуют превращать ядро в Windows kernel. Совместимость с драйверами не следует из поддержки приложений; права compatibility runtime должны оставаться под DEC-026.
3. **Q03 / DEC-003 — микроядро.** Совместимо с размещением драйверов, FS, сети и графики в user-space; ядро оставляет только минимальные механизмы.
4. **Q04 / DEC-005 — Limine.** Это boot protocol/loader choice, а не готовая Secure Boot, signature verification или anti-rollback система. Ограничение согласовано с DEC-019/020/031.
5. **Q05 / DEC-006 — bitmap physical allocator.** Согласуется с zero-on-allocation, reserved memory ranges и отдельным DMA pool при необходимости.
6. **Q06 / DEC-007 — per-process virtual address spaces.** Согласуется с W^X/NX, supervisor mappings, отсутствием HHDM в user-space и явным shared memory через IPC/capabilities.
7. **Q07 / DEC-008 — hybrid heap.** Временный bump allocator, будущий общий heap и возможные slab pools разделены по этапам; конкретный allocator не выбран преждевременно.
8. **Q08 / DEC-009 — priority preemptive scheduler.** Round Robin внутри приоритета, starvation prevention и priority inheritance согласуются с IPC scheduling; time-slice donation ограничена и отложена до тестов.
9. **Q09 / DEC-010 — hybrid synchronization.** IRQ state preservation, SMP locks и запрет блокирующих операций в interrupt context согласуются с scheduler/IPC. Конкретный global lock order не выдуман до инвентаризации.
10. **Q10 / DEC-011 — hybrid IPC.** Call/Reply, async notifications и shared memory разделены по назначению; bounded queues, quotas и capability endpoints согласуются с DEC-026/027.
11. **Q11 / DEC-012 — syscall ABI.** Минимальные kernel primitives не втягивают VFS/network/graphics в ядро; user APIs и ABI versioning остаются в user-space.
12. **Q12 / DEC-013 — user-space drivers.** Согласуется с микроядром и supervisor. DMA/IRQ/MMIO revocation требует quiescence; process kill не считается остановкой устройства.
13. **Q13 / DEC-014 — filesystem services.** FS parsers остаются в user-space; VFS — контракт/namespace routing, а не обязательно монолитный kernel service. Конкретный persistent FS format открыт.
14. **Q14 / DEC-015 — layered encryption.** FDE является целевой базовой политикой; cryptographic service изолирован. AES-XTS не ошибочно трактуется как integrity mechanism.
15. **Q15 / DEC-016 — unlock/keyslots.** Password, optional TPM-assisted unlock и independent recovery key согласуются с Recovery; TPM unlock не подразумевается автоматически.
16. **Q16 / DEC-017 — storage integrity.** Разделены immutable system integrity и mutable data integrity; AEAD/Merkle/anti-replay implementation остаются открытыми.
17. **Q17 / DEC-018 — integrity failure response.** Контекстная деградация вместо безусловного kernel panic согласуется с fail-closed для критических компонентов и локальной изоляцией обычных данных.
18. **Q18 / DEC-019 — A/B + Recovery.** Inactive-slot update, health gate, bounded rollback и external signed Recovery согласуются с TUF и сохранением пользовательского тома.
19. **Q19 / DEC-020 — update trust.** TUF hierarchy, offline threshold Root trust и пользовательские trust roots не смешиваются с UEFI keys, OS manifest и CI provenance.
20. **Q20 / DEC-021 — network.** User-space networking и unified Network Broker согласуются с Tor-only fail-closed, DNS policy и ограниченными capabilities. Arti не считается установленной зависимостью.
21. **Q21 / DEC-022 — graphics.** User-space compositor, shared surfaces и trusted UI path согласуются с input routing, portals и запретом выдавать цветную рамку за доказательство доверия.
22. **Q22 / DEC-023 — audio.** Capture deny-by-default, scoped consent и shared-memory PCM data plane согласуются с compositor/system UI и privacy policy.
23. **Q23 / DEC-024 — power.** AML в изолированном user-space, kernel early ACPI primitives и осторожная suspend/hibernate policy согласуются с защитой ключей и DMA lifecycle.
24. **Q24 / DEC-025 — input.** Input Service и compositor имеют разные обязанности; compositor владеет focus. USB HID — недоверенный ввод; OS-level timing jitter обоснованно не принят.
25. **Q25 / DEC-026 — application security.** Object capabilities/zero ambient authority, manifests, portals, quotas и confused-deputy protection согласуются с package manager и service brokers.
26. **Q26 / DEC-027 — supervisor.** Root Supervisor минимален, domain roles могут объединяться на старте; service restart включает revocation, DMA quiescence и resource lifecycle.
27. **Q27 / DEC-028 — audit/telemetry.** Zero-Telemetry, разделение audit/diagnostics, bounded queues и минимизация данных согласуются с Network Broker и privacy profiles.
28. **Q28 / DEC-029 — packages.** Apps не меняют base image; package manifest не выдаёт права; permission diff и GC учитывают runtime/rollback/recovery references.
29. **Q29 / DEC-030 — build/release.** CI, provenance, reproducibility, independent approval, offline signing и TUF publication разделены; reproducibility не объявлена доказательством безопасности исходников.
30. **Q30 / DEC-031 — threat model.** Многоуровневые профили построены поверх неотключаемых invariants; Recovery выделена отдельно; out-of-scope и residual risks сформулированы явно.

**DEC-004 — редакции продукта** является отдельным продуктовыми решением, а не одним из 30 архитектурных вопросов. Его правило одинаковых security updates и запрет продавать базовую безопасность согласуются с DEC-031.

## 3. Проверка межподсистемных связей

- **CPU/boot → kernel → memory/VM → scheduler/synchronization → IPC/syscall:** последовательность архитектурно непротиворечива. Bootloader responses проверяются до использования; физические фреймы очищаются до передачи; user-space не получает HHDM; IPC и shared memory требуют полномочий.
- **Kernel → drivers/services → Supervisor:** user-space изоляция не используется как оправдание неограниченного DMA. Supervisor управляет lifecycle, но не получает автоматически все аппаратные полномочия.
- **Storage → encryption → integrity → recovery → update:** confidentiality и integrity разделены; recovery credentials не уничтожаются при ошибке ввода; A/B rollback ограничен security version; TUF metadata не заменяет boot-time image verification.
- **Network → applications/packages/telemetry:** приложения и Package Manager не получают ambient direct egress; Tor-only enforced Network Broker; TUF verification остаётся обязательной независимо от транспорта; Zero-Telemetry не имеет скрытого сетевого исключения.
- **Graphics/input/audio → application capabilities:** compositor владеет focus и trusted UI; capture/clipboard/device access проходит через scoped consent; цветовые индикаторы сами по себе не считаются security proof.
- **Power/suspend → memory/keys/storage:** suspend-to-RAM сохраняет секреты в RAM; hibernation image нельзя хранить незашифрованным; обещание wipe-on-sleep не принято.
- **Packages/build/release → update trust:** SBOM/provenance привязаны к digest; CI не владеет offline root/release keys; build success не является release authorization.
- **Profiles → all components:** профиль может только добавить ограничения; ни один профиль не может отключить подписи, изоляцию, integrity checks, минимальные полномочия и Zero-Telemetry.

## 4. Намеренно не выбранные детали

Следующие пункты — не противоречия, а открытые engineering decisions, которые должны решаться после прототипов и тестов:
- точные ABI/структуры page tables, scheduler, synchronization, IPC, syscalls и capabilities;
- конкретные Rust toolchain, allocator, криптографические crates, TUF implementation и build platform;
- формат файловой системы, package archive/manifest, storage AEAD/Merkle format и anti-replay mechanism;
- Secure Boot enrollment/signing chain, TPM NV anti-rollback transaction и recovery UX;
- аппаратная матрица IOMMU/DMA/TPM/USB/audio/GPU/sleep;
- точные UX и policy bundles для трёх профилей, включая переключение без privilege escalation;
- Windows compatibility coverage, ABI scope и список приложений;
- release quorum, SBOM/provenance formats, SLSA target level и reproducibility scope.

Нельзя заменять эти открытые решения догадками или автоматически принимать упомянутые в reference catalog проекты как зависимости.

## 5. Обнаруженные ограничения и действия до реализации

1. **Документы задают архитектурные намерения, а не доказанные свойства.** Все security claims должны быть связаны с реализацией, тестом, evidence и residual risk.
2. **QEMU не заменяет hardware validation.** IOMMU, DMA, TPM, firmware, sleep/resume, thermal и реальное поведение устройств требуют отдельной матрицы оборудования.
3. **Threat model требует сопровождения.** Новая поверхность атаки, новый broker, format, driver, hardware target или trust role требуют обновления threat model и связанных спецификаций.
4. **Профили пока архитектурные.** До реализации нужно определить атомарное применение политик, состояние при сбое и невозможность незаметно ослабить invariants.
5. **Security-critical formats и protocols ещё не выбраны.** Нельзя объявлять шифрование, целостность, anti-rollback или secure boot готовыми до end-to-end тестов и независимого review.
6. **Редакционная работа остаётся открытой.** Требуется отдельное согласование Vision, security principles и общего словаря терминов; это не блокирует факт завершения опроса 30/30, но должно быть закрыто до стабилизации внешней спецификации.

## 6. Результат аудита

- Архитектурный опрос: **30/30 завершён**.
- Основной реестр: DEC-001…DEC-031 присутствуют в ARCHITECTURE_CONTEXT.md.
- Threat model: создан THREAT_MODEL.md и связан с основными спецификациями.
- Roadmap: добавлены BLD-01…BLD-12 и THR-01…THR-14; этап 0 обновлён.
- Cross-links: проверены в README, context, roadmap, reference catalog, build/release, boot, storage, network, microkernel, application, package, update, filesystem, driver, graphics, input, audio, power и observability documents.
- **Итог:** архитектурный baseline внутренне согласован на уровне документации; готовность к реализации требует закрытия открытых engineering decisions и превращения invariants в проверяемые acceptance tests.

Этот аудит не является code audit, penetration test, formal verification, reproducible-build run, hardware validation или независимой security certification.
