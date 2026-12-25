# Eagle Vision — графическая платформа Titmouse OS

Статус: целевая архитектура; конкретные process boundaries, ABI и GPU backend implementation не утверждены. Основание: DEC-056 и Q20–Q28.

## 1. Назначение и границы

**Eagle Vision** — полная модульная графическая платформа Titmouse OS, а не только compositor или библиотека рендеринга. Она обеспечивает обнаружение и управление GPU, памятью и синхронизацией, графические API, отображение окон/мониторов, инструменты диагностики и восстановление после отказов.

Eagle Vision не является монолитом. Логические компоненты могут быть отдельными службами, библиотеками или процессами в зависимости от требуемой границы привилегий.

## 2. Логические компоненты

- **Eagle Vision Core** — общие контракты, discovery, coordination, IPC и lifecycle. Core не становится центральным монолитным GPU controller.
- **Eagle Vision GPU** — user-space device drivers, GPU resource/VRAM management, command submission, DMA, reset/recovery.
- **Eagle Vision Compositor** — desktop composition, windows, effects, frame pacing и trusted system surfaces.
- **Eagle Vision Display** — monitors, modes, resolution, refresh rate, HDR/output configuration.
- **Eagle Vision API** — Vulkan integration/loader/ICD, native Eagle Vision API и API compatibility interfaces.
- **Eagle Vision Tools** — debugging, profiling, diagnostics и developer-facing tooling. Tools не получают runtime hardware privileges по умолчанию.

Это логические роли, а не окончательная карта процессов. Привилегированные driver/device-manager components отделяются от compositor, application API clients и shader/compiler workers.

## 3. Capability security

GPU device access не выдаётся всем процессам по умолчанию. Kernel capability mechanism ограничивает доступ к устройству, BAR/MMIO, IRQ, DMA domains, queues и memory objects. System policy broker принимает решения о выдаче полномочий в пределах policy. TIPS проверяет целостность и может инициировать restriction/revocation, но не принимает решение о каждом draw call.

Компрометация compositor не должна автоматически давать raw MMIO или произвольный DMA. Компрометация shader compiler/ICD не должна автоматически компрометировать privileged GPU device manager.

GPU passthrough для VM требует эксклюзивного ownership и явного протокола передачи/возврата устройства. Host compositor не может продолжать произвольное использование устройства, пока оно передано гостю.

## 4. Графические API

Целевая многоуровневая стратегия:
1. **Vulkan** — основной низкоуровневый графический API и первый backend target.
2. **Eagle Vision Low-Level API** — собственный versioned contract для ресурсов, очередей, памяти, синхронизации и расширенных GPU capabilities. Первичная реализация может использовать Vulkan, но публичный контракт не должен быть архитектурно привязан к нему.
3. **Eagle Vision High-Level API** — более простой интерфейс для типовых приложений, UI, 2D и сцен/3D workloads. Он должен быть самодостаточен для своего класса задач и не требовать постоянного ухода в low-level API.
4. **Direct Vulkan path** — доступ для профессиональных приложений и движков, которым нужен полный контроль Vulkan, при явной выдаче соответствующей GPU capability.
5. **OpenGL** — legacy compatibility path.
6. **DirectX 9–12** — через Windows Compatibility Subsystem и подходящие translation/runtime components.
7. **WebGPU** — возможный дополнительный interface, не обязательный core API v1.

Разные API имеют разные execution models. Общая инфраструктура может унифицировать ownership, memory accounting, synchronization primitives и compositor handoff, но не должна насильно сводить все API к одному семантически неполному command format.

## 5. Графические ресурсы и межпроцессная передача

Titmouse должен определить собственный контракт shared graphics buffers, ownership transfer, synchronization/fences, format/modifier negotiation и lifetime/revoke. DMA-BUF и другие внешние механизмы можно изучать как референсы, но нельзя принимать Linux-specific ABI как обязательную основу.

Zero-copy между разными GPU — оптимизация, а не универсальная гарантия. Нужны явные fallback paths с copy/resolve/format conversion, если shared memory или direct peer transfer не поддерживается.

## 6. Планирование GPU

Eagle Vision использует адаптивное планирование с классами нагрузки, например:
- System Critical / trusted UI;
- Active Foreground;
- Visible Background / Media;
- Occluded / Minimized.

Compositor и trusted UI получают зарезервированный приоритет/бюджет, насколько это поддерживает устройство. Foreground workload сохраняет responsiveness; background и occluded workloads могут throttle/pause в рамках app contract. Weighted fairness предотвращает бесконечное starvation менее приоритетных клиентов.

Нельзя обещать hardware preemption, отдельную очередь или гарантированный frame budget на каждом GPU. При отсутствии соответствующей возможности применяется деградированный программный режим с измеряемыми ограничениями.

VRAM accounting и residency priority отделены от GPU-time scheduling. Eviction и quotas должны учитывать активные ресурсы, а не просто жёстко отрезать память приложению.

## 7. Power, thermal и multi-GPU

GPU scheduler и system Power Service — разные компоненты с ограниченным control interface. Сезонные профили могут влиять на предпочтения производительности/энергии, но не обходят аппаратные thermal/power limits.

Multi-GPU selection — гибридный режим: автоматический выбор с объяснимой причиной и ручным override. Разделение Display GPU и Render GPU используется, если его поддерживают routing, driver и hardware. Shared buffers, peer transfer, MUX, dGPU power-off, device groups, SR-IOV и passthrough — только при явной поддержке; ни один из этих механизмов не универсален.

При смене GPU приложение может потребовать пересоздания swapchain/resources или перезапуска. Универсальная hot migration не обещается.

## 8. Vendor neutrality

Архитектура не должна быть привязана к одному поставщику. AMD, NVIDIA и Intel являются целевыми направлениями поддержки, но последовательность реализации определяется доступностью тестового железа, документации, лицензий и сложности конкретных поколений.

Linux-драйверы и Mesa/NVK, AMDGPU, Intel i915/xe, Fuchsia Magma и другие проекты — источники архитектурных/технических референсов, а не готовые драйверы Titmouse. Поддержка конкретной NVIDIA GPU не считается достигнутой только из-за существования NVK или проприетарного Windows/Linux драйвера.

## 9. Производительность и acceptance

Оценка должна включать FPS, 1% low, p50/p95/p99 frametime, CPU/GPU frame time, input latency, shader compilation, VRAM pressure, power draw и thermal throttling. Нужны повторяемые workloads и аппаратная матрица.

«Идеальная производительность» не является обещанием до появления измерений. Для каждого GPU/driver/API сочетания фиксируются поддерживаемые функции и ограничения.

## 10. Этапность

Eagle Vision зависит от user-space process/IPC/capability model, device manager, DMA/IOMMU, memory objects, scheduler, compositor и driver infrastructure. Это будущая крупная подсистема, не часть текущего M1.4b page-table work.
