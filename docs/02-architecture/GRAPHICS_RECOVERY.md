# Восстановление графической подсистемы Eagle Vision

Статус: целевая архитектура; конкретные reset APIs и аппаратные возможности зависят от GPU/driver. Основание: DEC-056 и Q28.

## 1. Цель

Сбой GPU, драйвера, очереди или compositor не должен автоматически приводить к потере всей пользовательской сессии или повреждению пользовательских данных. Восстановление выполняется ступенчато, с явным учётом того, какие уровни изоляции поддерживает конкретное устройство.

Нельзя обещать, что любая игра или Vulkan application переживёт потерю GPU device. Например, после VK_ERROR_DEVICE_LOST приложение обычно должно пересоздать device/resources или завершиться и быть перезапущено.

## 2. Лестница восстановления

1. **Context/queue recovery** — остановить/сбросить отдельный context или queue, если драйвер и GPU действительно обеспечивают такую изоляцию.
2. **Engine/IP recovery** — сбросить отдельный GPU engine/IP block, если это поддерживается и не затрагивает другие клиенты.
3. **Device recovery** — выполнить GPU reset и контролируемый restart user-space driver/device service.
4. **Backup GPU** — переключить display/rendering на резервный GPU, только если поддерживаются физическая маршрутизация, MUX/connector path, совместимый driver и перенос/пересоздание ресурсов.
5. **Application recovery** — уведомить приложения, передать device-lost/fence failure, пересоздать контексты или перезапустить только затронутые приложения. Состояние сохраняется лишь если приложение само поддерживает checkpoint/recovery.
6. **Compositor/service recovery** — перезапустить compositor/графические службы как более широкую операцию; при наличии — перейти на минимальный software framebuffer/display path.

Устройство может не поддерживать отдельные reset levels. Если безопасный reset возможен только целиком для GPU, система не должна выдавать device-wide reset за изолированное восстановление.

## 3. Ресурсы и синхронизация

При потере устройства/контекста прекратить выдачу новых submissions; завершить или отменить ожидающие операции с bounded timeout; пометить незавершённые fences и buffers как failed/lost; отозвать capabilities и DMA mappings, связанные с потерянным device state; запретить повторное использование stale handles/resources; очистить ownership state перед повторной выдачей ресурсов; уведомить compositor и клиентов через versioned IPC.

Ни один клиент не должен бесконечно ждать fence, который никогда не завершится после reset.

## 4. Защита от циклов отказа

Повторные сбои должны приводить к bounded retry/backoff и временному quarantine неисправного GPU/driver path. Точные числа и временные окна определяются измерениями и тестами, а не переносятся автоматически из WDDM/Linux driver defaults.

Пользователь получает информацию о причине, масштабе отказа, временно недоступных функциях и возможном переключении на fallback. Повторный запуск драйвера не должен молча возвращать устройство в эксплуатацию, если предыдущая проверка целостности или reset не прошли.

## 5. Роли TIPS и Eagle Vision

Eagle Vision управляет GPU lifecycle, reset, resource invalidation и восстановлением графических клиентов. TIPS проверяет целостность драйверов/служб и policy state, может инициировать restriction/revocation при нарушении доверия, но не выбирает каждый аппаратный reset и не обрабатывает каждую GPU команду.

## 6. Acceptance и открытые вопросы

Проверки должны включать: hung queue, context loss, engine reset, device-wide reset, driver crash/restart, stale fence, DMA revoke, compositor crash, backup GPU unavailable, MUX limitations, app restart, repeated failure/quarantine, power loss during driver update и failure of software fallback.

Открыты: device-specific reset capabilities, recovery ABI, timeout budgets, persistent app checkpoint contract, GPU switching criteria, fallback renderer and hardware qualification matrix.

Документ не утверждает, что GPU reset, backup-GPU migration или compositor fallback уже реализованы.
