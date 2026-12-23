# Архитектура подсистемы ввода Синицы

Статус: архитектурное решение DEC-025; проектирование. Конкретный драйвер, crate, USB authorization UX, SAK combination и event ABI пока не выбраны.

## 1. Цели и модель
Подсистема ввода модульная и преимущественно user-space. Логические компоненты: изолированные transport/device drivers (PS/2, VirtIO Input, USB HID, Bluetooth HID, I2C-HID); Input Service для нормализации событий, seat state, timestamps, ordering, rate limits и device lifecycle; device authorization policy; keyboard/input-method service; compositor для оконного focus и окончательной маршрутизации. Роли могут быть объединены на раннем этапе, но полномочия и интерфейсы разделяются.

## 2. Kernel / user-space boundary
Обычные input drivers и HID parsers работают в user-space. Kernel/HAL предоставляет только ограниченные I/O-port/MMIO mappings, IRQ routing, DMA buffers, IOMMU domains, device lifecycle и bounded IPC. Драйвер не получает произвольную физическую память, порты или DMA. При сбое сначала quiesce controller, stop DMA, revoke mappings/IRQs/capabilities и reset where safe; завершение процесса само по себе DMA не останавливает.

## 3. Недоверенные HID данные
USB descriptors, report descriptors и input reports считаются недоверенными. Проверяются длины, коллекции, usage ranges, report sizes, contact counts, coordinate ranges, event rates и memory quotas. Нужны fuzzing и resource-exhaustion tests. Каноническое событие содержит device identity, seat, event type/code, press/release state, monotonic timestamp, coordinates/units, provenance и lifecycle generation. Потеря/переполнение очереди явно обозначается; press/release ordering нельзя молча нарушать.

## 4. Авторизация устройств
Новые USB HID устройства по умолчанию не получают право вводить события в системный seat до применения политики доверия. VID/PID/product strings не являются криптографическим доказательством личности и могут подделываться. Учитываются composite interfaces, hotplug и смена конфигурации. Авторизация не должна зависеть от ввода с ещё не авторизованного устройства: требуется уже доверенный input path или out-of-band подтверждение. Это снижает риск BadUSB, но не защищает от физического кейлоггера или firmware compromise.

## 5. Compositor-owned focus routing
Compositor — единственный авторитет по оконному focus, hit-testing и маршрутизации событий. Input Service передаёт нормализованные события и состояние устройств. Клавиатурные события получает только сфокусированная поверхность; pointer/touch маршрутизируются по hit-testing, capture и gesture policy. Обычные приложения не получают global raw-input hooks и не читают события других окон. Переключение focus во время удержания клавиши должно корректно обрабатывать release, чтобы избежать утечек и залипших клавиш.

Input Service не сливается полностью с compositor: device authorization, HID parsing, normalization и seat management отличаются по trust boundary от оконного focus routing. Compositor сохраняет системный фокус и маршрутизацию, как предусмотрено DEC-022.

## 6. Secure Attention Key и Trusted Input
SAK — зарезервированный системный жест, который обычное приложение не может перехватить или подменить; конкретная комбинация не выбрана. Критичные credential dialogs используют trusted compositor/system UI path: приложение не может рисовать поверх trusted surface, перехватить focus или получить события. Clipboard, accessibility, screen capture и remote input ограничиваются. Цветная рамка/затемнение — только индикатор, не доказательство подлинности. Trusted UI не защищает от скомпрометированного compositor/kernel, firmware или физического кейлоггера.

## 7. Synthetic input и специальные полномочия
Обычные приложения не могут инъецировать события в другое окно или глобальный seat. Synthetic input запрещён по умолчанию. Accessibility, automation, test harness и remote desktop получают отдельные scoped/revocable capabilities с ограничением seat, event types, target surfaces и срока действия. Пользователь видит активную remote/automation session и может её отозвать. Synthetic events маркируются provenance.

## 8. Privacy
Raw input и точные timestamps чувствительны. Обычные приложения получают только минимально необходимые события. Глобальный случайный jitter в Input Service не принимается: он повышает latency, нарушает accessibility и не гарантирует устранения keystroke dynamics fingerprinting. Mitigation должна находиться в браузере/приложении — например, ограничение раскрытия высокоточных timestamps и permission policy.

## 9. Поэтапная реализация
1. QEMU: VirtIO Input как предпочтительный детерминированный backend; PS/2 — ограниченный fallback. Keyboard, pointer, event ordering и hotplug simulation.
2. Input Service и compositor: canonical events, seat model, focus routing, SAK и trusted system surface.
3. USB HID: xHCI, descriptor/report parser, fuzzing, default-deny authorization, IOMMU/DMA isolation.
4. Bluetooth HID, I2C-HID, multitouch, stylus, gamepads, accessibility и input methods.
5. Scoped synthetic input для remote control/automation с consent, audit и revocation.

## 10. Тестирование
- Fuzz HID descriptors/reports, malformed/oversized reports и resource exhaustion.
- Event flood, queue overflow, timestamp regression, ordering и stale-generation tests.
- Проверка, что unfocused/background apps не получают события.
- Проверка SAK и trusted credential UI против interception/overlay/spoofing.
- Проверка, что unauthorized USB HID не генерирует события до approval; forged VID/PID не обходит policy.
- Synthetic input denied без capability; revocation немедленно прекращает доступ.
- Driver crash, USB disconnect, DMA quiesce, controller reset и reconnect.
- Latency, accessibility, layouts, multi-seat и multiple keyboards tests.

## 11. Research candidates
VirtIO 1.3 Input specification, Linux Input subsystem, Wayland seat/focus protocol, USBGuard, pc-keyboard, virtio-drivers, usbd-hid и kbvm — research references/candidates only. До adoption проверить версию, license, upstream, no_std/alloc, unsafe, parser bounds, fuzzing, feature coverage и ABI fit. Ни один crate/driver не утверждён как обязательная зависимость.

## Общая модель угроз — DEC-031
Требования этого документа применяются совместно с нормативной [моделью угроз и безопасности Titmouse OS](THREAT_MODEL.md). Профили не отключают базовые security invariants; реализация и residual risks должны подтверждаться тестами/evidence. Специализированные контракты этого документа определяют детали соответствующей подсистемы.
