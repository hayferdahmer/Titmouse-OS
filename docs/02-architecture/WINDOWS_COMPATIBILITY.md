# Windows Compatibility Subsystem

Статус: целевая архитектура; реализация не начата. Основание: DEC-002, DEC-056 и Q17–Q19.

## 1. Цель

Titmouse OS — самостоятельная ОС с собственным микроядром и системными службами, но её пользовательская совместимость ориентирована прежде всего на Windows-приложения и игры. Проект не является Linux-дистрибутивом и не принимает Linux ABI как основной путь совместимости.

Цель — чтобы поддерживаемые приложения и игры работали для пользователя привычным образом: установка, запуск, окна, ввод, звук, сеть, GPU, Steam и интеграция с рабочим столом. Это целевой результат, а не обещание полной совместимости с любым Windows software.

## 2. Гибридная модель исполнения

Основной путь — собственная **Windows Compatibility Subsystem (WCS)** в user-space. Резервный/альтернативный путь — полноценная виртуальная машина с отдельно лицензированной Windows.

Для приложения доступны режимы:
- **Subsystem** — запуск в WCS;
- **VM** — запуск в виртуальной машине;
- **Auto** — анализ и рекомендация подходящего пути.

Auto не должен незаметно переключать приложение в VM или менять его окружение без информирования пользователя. Пользователь может выбрать режим вручную.

VM-приложения по возможности интегрируются в Titmouse desktop: окна, ярлыки, уведомления, буфер обмена, аудио, ввод и файловые ассоциации. Полная интеграция зависит от гипервизора, guest tools и графического backend.

## 3. Совместимость и профили

WCS должна поддерживать 32-bit и 64-bit приложения как целевое требование. Для приложения или группы приложений может задаваться профиль окружения: заявленная версия/поведение Windows, доступные API и runtime, виртуальный registry/config namespace, библиотеки и зависимости, environment variables и системные настройки, графические и multimedia capabilities.

Нельзя механически возвращать одну и ту же версию Windows из всех API. Поведение должно учитывать manifest приложения, ожидаемые compatibility quirks и тестируемую модель профиля.

Поддержка Windows XP/7/10/11-era приложений является направлением совместимости, но не означает, что все API, драйверы и программы этих поколений будут работать без исключений.

## 4. Приоритеты совместимости

Планировать тестирование по реальному спросу и измеряемой совместимости:
- Win32/Win64 и PE loading;
- системные DLL/API и runtime;
- COM и необходимые компоненты;
- .NET/runtime profiles;
- Steam client, login/library/download/update flows;
- Steam overlay, controller/input, cloud saves и Workshop — поэтапно;
- DirectX 9–12 и Vulkan/OpenGL interop;
- audio, HID, gamepad и multimedia;
- anti-cheat compatibility — отдельно для каждого продукта/provider.

Steam, Dota 2 и Wallpaper Engine являются важными пользовательскими acceptance targets, но их совместимость не может считаться достигнутой до тестирования конкретных версий клиента, игры, графического стека и anti-cheat.

## 5. Графика и DirectX

WCS интегрируется с Eagle Vision и его Vulkan-based low-level infrastructure. DirectX 9–12 compatibility может использовать подходящие translation/runtime components после адаптации, upstream/license review и тестирования.

DXVK, VKD3D-Proton и Wine/Proton ecosystem — исследовательские референсы и возможные источники отдельных совместимых компонентов, но не готовая ОС-подсистема и не доказательство, что Titmouse является Linux-based.

Не следует форсировать все графические API в один универсальный command format. Общими могут быть device/resource ownership, synchronization, memory accounting и compositor handoff, при сохранении семантики исходных API.

## 6. Anti-cheat и драйверы

Поддержка пользовательских Windows-приложений не означает поддержку Windows kernel drivers. Kernel-mode anti-cheat, DRM и hardware drivers — отдельная категория с собственными trust и compatibility requirements.

TPM 2.0 и Secure Boot сами по себе не гарантируют, что anti-cheat provider разрешит запуск игры в Titmouse, WCS или VM. Некоторые продукты могут запрещать compatibility layers или VM, а passthrough не является универсальным решением.

Нельзя обещать поддержку Vanguard, EAC, BattlEye или другого anti-cheat без явного тестирования и/или подтверждения соответствующего поставщика.

## 7. Сезоны и доступность

Базовая WCS и обычная Windows app/game compatibility — системная цель, доступная в бесплатных профилях по мере реализации. Лето может включать профессиональные инструменты, расширенное управление рабочими средами и виртуализацией, но не должно искусственно блокировать базовый запуск Windows-приложений в Весне или Осени.

## 8. Измерение качества

Для каждого приложения/игры вести versioned compatibility record: приложение и версия, архитектура PE и runtime, WCS profile и backend, hardware/driver configuration, functional test results, FPS/1% low/frame-time distribution, input latency, audio/video behavior, known limitations, crashes/workarounds и anti-cheat status, если применимо.

«Без лагов», «идеальная производительность» и «100% совместимость» не являются критериями без измерений и заранее заданной тестовой матрицы.

## 9. Этапы

1. PE loader, ABI boundaries, process model.
2. Минимальный Win32 API и системные библиотеки с тестами.
3. Runtime/COM/.NET profiles.
4. Graphics/audio/input integration.
5. Steam workflows и игровые acceptance tests.
6. VM fallback и desktop integration.
7. Compatibility catalog, fuzzing, crash isolation и performance tuning.

WCS не входит в текущий M1 kernel bootstrap; это самостоятельная крупная будущая подсистема.
