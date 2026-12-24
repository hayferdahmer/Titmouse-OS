# M1.3 — GDT, TSS/IST и обработка исключений x86-64

Статус: **план реализации; код и QEMU acceptance ещё не заявлены.**
База: M1.2 validation slice, ветка `work/m1-memory-validation`, commit `fa6f6f83a79fb1da3d0126b7a90cb4e0174c8b4b`.
Целевая ветка: `work/m1-gdt-idt-exceptions`.
Архитектурная основа: DEC-001…DEC-055. Этот этап не меняет утверждённые решения.

## 1. Цель и границы

Создать собственную таблицу GDT, 64-битный TSS с отдельными IST-стеками, IDT и минимальный набор корректных exception entry stubs для x86-64. Получить ограниченную UART-диагностику и отдельные QEMU fault scenarios.

M1.3 — инфраструктура CPU exceptions, а не полноценная interrupt subsystem:
- IF остаётся выключенным; STI/PIC/APIC и обработка внешних IRQ не входят в этап.
- Не включать scheduler, SMP, allocator, heap, собственные page tables или user mode.
- Не включать SYSCALL/SYSRET и не программировать IA32_STAR/LSTAR.
- Не включать SMEP/SMAP: до появления собственного VM и проверенного user-memory access contract это преждевременно.
- Не использовать framebuffer как зависимость exception path; UART остаётся единственным ранним каналом диагностики.
- Не считать наличие IDT/TSS гарантией защиты от Triple Fault при повреждении самих таблиц или IST.

## 2. GDT и селекторы

Создать собственную GDT с фиксированной раскладкой:
| Selector | Назначение |
|---|---|
| 0x00 | Null |
| 0x08 | Kernel Code, 64-bit, DPL 0 |
| 0x10 | Kernel Data, DPL 0 |
| 0x18 | User Data, DPL 3 (резерв) |
| 0x20 | User Code, 64-bit, DPL 3 (резерв) |
| 0x28–0x37 | 64-bit TSS descriptor (16 bytes) |

Порядок User Data перед User Code выбран для совместимости с будущим SYSRETQ: IA32_STAR[63:48]+8 задаёт SS, +16 задаёт CS; RPL устанавливается в 3. Сами syscall MSR и переходы привилегий в M1.3 не настраиваются.

Переход на собственную GDT должен:
1. Сформировать корректный 10-байтовый GDTR с точным limit.
2. Выполнить LGDT.
3. Перезагрузить CS через безопасный far control transfer.
4. Перезагрузить DS/ES/SS на Kernel Data; не предполагать, что загрузка GDTR автоматически меняет сегментные регистры.
5. Загрузить TSS selector через LTR после установки корректного TSS descriptor.
6. Проверить selector constants, descriptor bytes, TSS descriptor base/limit/type/present и границы GDT host-side тестами.

GDT и TSS должны иметь статическое время жизни и не размещаться в bootloader-reclaimable memory.

## 3. TSS и IST

Использовать 64-bit TSS только для RSP0/IST. Hardware task switching не используется.

Минимальная политика:
- IST1 — Double Fault (#DF, vector 8), отдельный статический стек.
- IST2 — NMI (vector 2), отдельный стек.
- IST3 — Machine Check (#MC, vector 18), отдельный стек.
- Page Fault (#PF) на данном этапе использует текущий kernel stack; IST для #PF не назначается до отдельного решения после появления VM/guard pages.

Стеки — отдельные статические массивы в BSS, с согласованным размером и 16-byte alignment верхней границы. Начальный размер определить в реализации с обоснованием и запасом; 16–32 KiB — кандидат, а не заранее доказанная достаточность. Проверить, что вершина стека canonical, не переполняет адресную арифметику и не совпадает с другими IST.

Пока нет page-table manager, нельзя обещать аппаратные guard pages вокруг этих стеков. Запретить их использование как обычных kernel stacks. Общий IST для NMI и Machine Check не использовать: повторный/вложенный вход способен перезаписать диагностический контекст.

## 4. IDT и exception entry ABI

- Создать IDT с 256 слотами; все записи должны быть инициализированы до LIDT. Для 0–31 установить специализированные exception stubs; для остальных — безопасный unexpected-vector stub без включения внешних IRQ.
- Все gates — 64-bit interrupt gates, DPL 0, present; DPL 3 для software INT не выставлять.
- Error-code и no-error-code vectors должны иметь разные входные stubs либо эквивалентную проверенную нормализацию stack frame.
- На входе сохранить все GPR, привести DF к ожидаемому состоянию через CLD и обеспечить корректное выравнивание стека перед вызовом Rust handler.
- Структура нормализованного trap frame должна быть документирована и покрыта layout tests; порядок полей обязан совпадать с assembly.
- Возврат через IRETQ разрешён только для обработчиков, которым явно разрешено продолжение. Fatal exceptions завершаются диагностикой и halt, не возвращаются.
- Не использовать форматирование с heap/alloc и не разыменовывать потенциально недоверенные указатели при диагностике.
- Для #PF прочитать CR2 немедленно в assembly/раннем обработчике до потенциальных вложенных fault paths; вывести error code и CR2 как числа.
- #DF handler должен быть минимальным, использовать только выделенный IST и bounded UART writes, после чего halt.

Error-code vector set должен быть сверён с выбранным x86-64 CPU baseline и спецификациями Intel/AMD; не считать один список универсальным для всех будущих расширений. Для исходного набора архитектурных exceptions отдельно документировать в коде vectors 8, 10–14, 17 и поддерживаемые дополнительные vectors (например #CP/#VC/#SX), если они включены в baseline.

## 5. Порядок инициализации

1. Сохранить раннюю диагностику UART.
2. Создать и проверить статические GDT/TSS/IST/IDT данные.
3. Установить GDT и выполнить far reload CS + reload data selectors.
4. Загрузить TSS через LTR.
5. Загрузить IDT через LIDT.
6. Только после успешной установки всех структур вывести `TITMOUSE_GDT_OK`, `TITMOUSE_TSS_OK`, `TITMOUSE_IDT_OK`.
7. Оставить IF=0 и продолжить обычный boot.
8. Вывести `TITMOUSE_BOOT_OK` только после успешной CPU exception foundation и предыдущих M1.2 validations.

До LIDT/GDT switch любая ошибка должна оставаться в существующем fail-visible path. После загрузки IDT неожиданные exceptions должны попадать в диагностируемый stub, насколько позволяет целостность CPU state.

## 6. QEMU acceptance matrix

Обычный smoke boot:
- Проверить три новых маркера GDT/TSS/IDT и прежние M1.2 markers.
- Проверить отсутствие `TITMOUSE_ERROR:`, `TITMOUSE_PANIC:`, QEMU timeout и reboot.
- Сохранить serial log как artifact.

Изолированные тестовые образы/режимы:
- **#BP:** выполнить INT3, обработчик выводит `TITMOUSE_EXCEPTION_BP`, корректно возвращается, затем kernel выводит `TITMOUSE_FAULT_TEST_BP_OK`.
- **#UD:** выполнить UD2; обработчик выводит `TITMOUSE_EXCEPTION_UD` и завершает тест контролируемым halt/test exit.
- **#PF:** вызвать гарантированно unmapped access только после проверки тестового адреса/карты; обработчик фиксирует CR2 и error code, затем controlled halt/test exit. Не предполагать, что произвольный адрес unmapped.
- **#DF:** отдельный тестовый образ должен детерминированно вызвать fault во время доставки/обработки другого исключения при сохранённом корректном #DF gate/IST. Не использовать случайное переполнение стека как единственное доказательство. Проверить маркер `TITMOUSE_EXCEPTION_DF` и отсутствие Triple Fault/reset/timeout.
- Тестовые сценарии включать compile-time features или отдельными xtask build profiles; стандартный boot не должен намеренно fault-ить.
- Для тестов с halt/exit определить точный QEMU exit contract; не считать любой ненулевой exit code успехом.

## 7. Host tests и статическая проверка

Обязательны:
- GDT descriptor encoding, selector offsets, TSS descriptor size/base/limit.
- TSS size/alignment/offsets и IST index mapping.
- IDT gate layout, selector, type, DPL, present, IST.
- Trap-frame layout и нормализация error/no-error code.
- Таблица соответствия exception vector → error-code policy.
- Проверка, что все IDT slots инициализированы до LIDT.
- Проверка границ и непересечения статических стеков на уровне linker symbols/адресов там, где это возможно.

## 8. Не входит и последующие этапы

- PHYS-01: полная reservation/ownership map.
- PHYS-02: bitmap frame allocator.
- Собственные page tables, VM, guard pages, heap.
- SMEP/SMAP activation и user-pointer access wrappers.
- SYSCALL/SYSRET ABI и Ring 3.
- PIC/APIC, внешние IRQ, timer, SMP и scheduler.
- Framebuffer output остаётся отдельной необязательной задачей после UART; не должен блокировать M1.3.

## 9. Источники и provenance

- Limine protocol source (pinned): https://github.com/limine-bootloader/limine-protocol/blob/877c2d4c50e170575f8b8e7fbf7b8fa89b1dc157/PROTOCOL.md
- Intel SDM: https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html
- AMD64 Architecture Programmer's Manual: https://www.amd.com/content/dam/amd/en/documents/processor-tech-docs/programmer-references/24593.pdf
- Rust x86_64 IDT IST safety reference: https://docs.rs/x86_64/latest/x86_64/structures/idt/struct.EntryOptions.html
- Rust x86_64 STAR selector arithmetic: https://docs.rs/x86_64/latest/x86_64/registers/model_specific/struct.Star.html

Внешние учебные проекты и PR используются только как сравнительные примеры, не как нормативные источники. Все API, версии и лицензии перепроверяются перед добавлением зависимости.
