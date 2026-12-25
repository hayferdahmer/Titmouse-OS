# Модель доверия и изоляции GPU-драйверов

Статус: целевая модель; уровни доверия и точная capability matrix требуют отдельного утверждения. Основание: DEC-056 и Q21–Q29.

## 1. Базовые правила

Подпись доказывает происхождение и целостность артефакта в пределах доверия к ключу; она не доказывает отсутствие уязвимостей или безопасность драйвера.

Ни один GPU driver не получает произвольный доступ к физической памяти. MMIO/BAR, IRQ, DMA buffers, queues и reset/power controls выдаются отдельными ограниченными capabilities. Device ownership назначается контролируемо.

До передачи устройству DMA buffers должны проходить kernel-managed ownership и domain mapping. При наличии IOMMU должны быть настроены и проверены translation/remapping и requester isolation; одно наличие аппаратного блока недостаточно.

Если IOMMU отсутствует, выключена или не может изолировать устройство, система не должна молча разрешать unrestricted DMA. Существующий driver architecture contract задаёт отказ от назначения недоверенного DMA-capable устройства без безопасной изоляции, кроме отдельно обоснованного ограниченного режима.

## 2. Предлагаемая таксономия доверия

Рабочая четырёхуровневая модель:
1. **Titmouse Official** — first-party/audited builds, подписанные Release Authority и распространяемые через проверяемые TUF metadata.
2. **Verified Vendor** — драйверы/firmware от производителя, прошедшие проверку подписи, совместимости ABI, версии и anti-rollback policy.
3. **Community** — сторонние подписанные сборки с opt-in, более ограниченными capabilities и отдельным sandbox/policy.
4. **User-Built** — локальные сборки пользователя с явным локальным подтверждением и ограниченным режимом доверия.

Четвёртый уровень и точная семантика всех уровней являются предложенной детализацией Q29, а не окончательно утверждённым security policy. До отдельного решения нельзя считать, что User-Built получает тот же доступ, что Titmouse Official или Verified Vendor.

## 3. Привилегии и разделение компонентов

Архитектура должна разделять:
- privileged user-space device manager/driver service;
- user-mode Vulkan ICD/API runtime;
- shader compiler и parser workers;
- compositor и обычные приложения.

Shader compiler не получает raw MMIO или произвольный DMA только потому, что он обрабатывает GPU code. Компрометация одного worker не должна автоматически давать права device manager.

Предлагаемые capability scopes: device discovery, ограниченный BAR/MMIO, IRQ object, DMA domain/buffer, queue submission, reset/power management и diagnostics. Конкретные комбинации и ограничения для каждого trust tier не утверждены.

## 4. Проверка и обновление

До выдачи hardware capabilities: проверить signed manifest и digest бинарного файла; проверить issuer/key scope, revocation/freshness и anti-rollback; проверить driver ABI, GPU generation, firmware requirements и supported feature set; применить trust tier и capability policy; только затем назначить устройство и ресурсы.

Обновление выполняется через staging/inactive package, проверку и probationary startup. При неуспехе — rollback к последней проверенной версии, если это безопасно для firmware/device state. Firmware update требует отдельного recovery plan; нельзя считать его эквивалентным обычной замене user-space driver.

## 5. IOMMU policy — открытый вопрос

Точная обязательность IOMMU для разных trust tiers не утверждена. Нельзя записывать «уровни 1–2 требуют IOMMU, 3–4 могут без него» как принятое решение без отдельного согласования.

Безопасная исходная позиция: недоверенный DMA не выдаётся без проверяемой изоляции. Исключения должны быть ограничены threat model, типом устройства, режимом и явной политикой; предупреждение само по себе не заменяет изоляцию.

## 6. NVIDIA и другие vendor paths

AMD, NVIDIA и Intel — цели vendor-neutral архитектуры. Для NVIDIA возможны разные исследовательские пути:
- адаптация open-source компонентов/драйверных проектов с полной оценкой Linux-specific dependencies и лицензий;
- vendor cooperation или самостоятельный поддерживаемый vendor interface, если он технически и юридически доступен;
- VM passthrough как ограниченный fallback при поддержке hardware/IOMMU и эксклюзивном ownership.

Ни один путь не утверждён как единственный. NVK не является готовым драйвером для микроядра Titmouse; проприетарный драйвер не считается автоматически доступным для переноса; VM passthrough не гарантирует anti-cheat acceptance, совместимость или производительность.

## 7. Открытые вопросы

- Утвердить ли четыре trust tiers, включая User-Built.
- Capability matrix и restrictions каждого уровня.
- IOMMU requirement и safe behavior на платформах без IOMMU.
- Vendor/firmware signature trust roots и revocation policy.
- NVIDIA implementation strategy по поколениям GPU.
- Firmware update, recovery и rollback protocol.
- Qualification matrix и security testing для каждого драйвера.

До закрытия этих вопросов документ задаёт направления и запрещает опасные предположения, но не утверждает окончательную driver trust policy.
