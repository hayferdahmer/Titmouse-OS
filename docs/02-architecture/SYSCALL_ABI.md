# Syscall ABI и пользовательские системные API

Статус: архитектурная спецификация принципов DEC-012. Полный ABI и номера вызовов не утверждены.

## 1. Решение

«Синица» использует минимальный syscall ABI ядра и высокоуровневые API в user-space. Ядро предоставляет привилегированные примитивы, а файловые, сетевые, графические и POSIX-подобные интерфейсы реализуются пользовательскими службами и библиотеками.

Не фиксируется искусственное число syscall (включая предложенный ориентир 15–25). Состав определяется минимальными kernel objects и требованиями безопасности.

## 2. Границы ответственности

Кандидаты на низкоуровневые операции: управление потоками и адресными пространствами; map/unmap memory objects с capability rights; IPC Call/Reply, notifications, wait/wakeup; создание/передача/отзыв capabilities; таймеры; контролируемый доступ к назначенным устройствам и interrupt objects.

В ядре не реализуются VFS, файловые форматы, TCP/IP, DNS, Tor, POSIX process model, графический compositor или высокоуровневые GUI APIs. Эти функции принадлежат user-space службам.

## 3. User-space API

Рабочее имя базовой системной библиотеки — libsynitsa. Она предоставляет стабильные wrappers и переводит запросы в syscall или IPC к системным службам. Возможны отдельные библиотеки базового runtime, POSIX compatibility layer, Rust platform layer/runtime, network/socket API, filesystem API и graphics/windowing API.

open() не означает syscall ядра для открытия файла: wrapper обращается к файловой службе. Аналогично TcpStream::connect() требует socket API, network broker и сетевого стека. Arti и Slint нельзя считать совместимыми до проверки platform/runtime dependencies, entropy, async runtime, filesystem, socket, clock, threading и graphics requirements.

## 4. x86-64 syscall entry/exit

Для первой x86-64 платформы исследуется аппаратный механизм SYSCALL/SYSRET с MSR IA32_LSTAR, IA32_STAR и IA32_FMASK. Это направление реализации, не готовый ABI.

До реализации требуется определить syscall number и точную схему аргументов/результата; сохранение пользовательского RIP/RFLAGS и volatile registers; безопасный переход на kernel stack и per-CPU state; корректное использование SWAPGS или эквивалентной схемы GS base, включая NMI/interrupt edge cases; маскирование флагов и правила interrupt/preemption; проверку canonical user RIP/RSP и безопасный путь возврата; обработку ошибок, исключений, termination и tracing; применимые mitigation для speculative execution.

Нельзя автоматически объявлять System V AMD64 function calling convention syscall ABI. Аппаратная инструкция SYSCALL использует/изменяет RCX и R11; следовательно, регистры syscall аргументов и сохранения должны быть явно определены. Использование R10 для одного из аргументов может быть рассмотрено, но окончательное решение принимается в ABI после проверки manuals и assembler/compiler constraints.

int 0x80 не выбирается как основной fast path для x86-64, но interrupt gates могут оставаться необходимыми для исключений и прерываний. SYSRET имеет ограничения по canonical addresses и состоянию возврата; безопасный fallback/return path должен быть специфицирован.

## 5. Безопасный доступ к user memory

Любой адрес, полученный из user-space, является недоверенным. Внутренний тип UserPtr<T> может быть полезной абстракцией, но сам по себе не доказывает безопасность.

Проверки охватывают canonicality для активного режима paging и допустимый user virtual range; весь диапазон [ptr, ptr + len) с integer overflow; фактические mappings и permissions; конкурентное изменение mapping/permissions; безопасную обработку page fault при copyin/copyout; запрет доступа к kernel mappings и другим address spaces; корректную обработку nested faults и частичного копирования.

Проверка «адрес меньше 0x0000_8000_0000_0000» недостаточна: canonical width зависит от CPU paging mode, а допустимый user range определяется картой адресного пространства ОС. Нужны checked arithmetic и проверка каждого участка отображения.

Ядро не должно безусловно разыменовывать raw user pointers. Использовать узкие copyin/copyout primitives либо контролируемый fault-safe access; не удерживать spinlock при операции, которая может fault/sleep.

## 6. ABI stability, vDSO и библиотеки

Приложения используют документированные user-space wrappers, а не встраивают номера syscall по всему коду. Внутренние syscall numbers могут эволюционировать при соблюдении версии/совместимости библиотечного ABI.

vDSO — необязательная библиотека/страница с безопасными быстрыми user-space helpers (например, чтение времени), а не универсальная библиотека вызовов и не замена IPC. Добавлять её только для конкретных use cases после измерений.

Custom Rust target и интеграция std — самостоятельная работа. Начинать с no_std ядра и user-space core/alloc runtime, затем реализовать необходимые std platform abstraction hooks. Таргет x86_64-unknown-synitsa не является обязательным для первого bootable milestone.

## 7. Roadmap и критерии

См. SYS-01A…SYS-01F в ROADMAP.md. До объявления ABI стабильным требуются kernel object inventory и threat model; реализация и тестирование syscall entry/exit; fault-safe UserPtr/copyin/copyout; fuzzing аргументов, handles и диапазонов памяти; тесты concurrent unmap, page fault, thread teardown, interrupt/preemption; библиотечные wrappers и compatibility tests; отдельная матрица возможностей для POSIX, Rust std, Arti и Slint.

## 8. Референсы

- Redox relibc: https://github.com/redox-os/relibc
- Rust std platform abstraction: https://github.com/rust-lang/rust/tree/master/library/std/src/sys
- OSDev SYSCALL: https://wiki.osdev.org/SYSCALL
- Intel SDM: https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html
- AMD APM: https://www.amd.com/en/search/documentation/hub.html
- Xous Core: https://github.com/betrusted-io/xous-core

Учебные материалы не заменяют архитектурные manuals. Любой код для заимствования проходит проверку upstream, лицензии, зависимости, unsafe и threat model.