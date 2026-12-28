# TAI — каталог исследований и референсов

Статус: рабочий каталог. Ссылки — источники для изучения, а не автоматическое одобрение технологии или зависимости. Перед реализацией требуется изучить полный текст, методологию, код, лицензию и применимость.

## Hardware-aware local inference

### Private LLM Inference on Consumer Blackwell GPUs
- Jonathan Knoop, Hendrik Holtmann, arXiv:2601.09527.
- https://arxiv.org/abs/2601.09527
- Исследование сравнивает consumer Blackwell GPU на конкретных моделях, квантованиях, контекстах и workloads. Полезно для понимания, почему нельзя назначить Tier только по объёму VRAM.
- Указанные авторами результаты NVFP4 относятся к конкретным конфигурациям; не превращать их в общую гарантию качества/энергоэффективности.
- Статус: найден и изучен abstract/metadata; полный методический аудит и воспроизведение для TAI не выполнены.

### NightLab — How far can an 8 GB GPU go?
- Dataset: https://huggingface.co/datasets/tripax/nightlab-local-inference-benchmarks
- Опубликованный набор наблюдений по RTX 3060 Ti 8 GB, Ryzen 7 5700X3D и 32 GB RAM. Включает выбранный результат 64.27 decode tok/s для конкретной 9B конфигурации и экспериментальные методы offload.
- Важно: это отдельный независимый dataset, не универсальный benchmark. В сообщении ИИ 2 он был назван Zenodo; найденная запись сейчас находится на Hugging Face. Перед использованием результатов необходимо сверить датасет, методику, артефакты и воспроизводимость.
- Статус: запись найдена; результаты требуют независимой проверки.

### Измерения RTX 4060 8 GB
- https://itrunslocal.com/benchmarks/rtx-4060/
- Пример прозрачного benchmark отчёта: указывается GPU, CPU, RAM, ОС, версия llama.cpp, quantization, prompt/generation lengths, число повторов и VRAM peak. Показывает, что 7B–8B Q4 могут полностью помещаться в 8 GB в одной конкретной конфигурации, а 12B/14B/32B могут требовать частичного offload и работать существенно медленнее.
- Это независимый single-rig результат, не нормативная hardware guarantee.
- Статус: изучена опубликованная методика и таблица.

### localLLMrig open data
- DOI, предоставленный рецензентом: https://doi.org/10.5281/zenodo.23535232
- Статус: требуется отдельная проверка существования DOI, содержимого набора и происхождения измерений. Не использовать цифры до проверки.

## Fine-tuning

### Why QLoRA Fails on CPUs: A Comparative Evaluation with LoRA
- Авторы, указанные рецензентом: Arshad Ali Nagarchi и K. Ramalakshi.
- Найдена индексированная запись J-GLOBAL: https://jglobal.jst.go.jp/en/detail?JGLOBAL_ID=202602250206730509
- Также найден профиль автора с указанием конференционного представления CCIC 2026, но это не первичный издательский источник.
- Важное уточнение: поиск не подтвердил доступную запись IEEE Xplore. Поэтому существование работы выглядит правдоподобным, но до проверки официального proceedings/paper нельзя считать все процитированные выводы полностью верифицированными.
- Архитектурное следствие TAI: не выбирать QLoRA на CPU по умолчанию; делать pre-flight compatibility check. Не утверждать, что QLoRA принципиально невозможен на любом CPU.

## Fine-tuning lifecycle security

### Security in the Fine-Tuning Lifecycle of Large Language Models
- DOI: https://doi.org/10.1002/spe.70098
- Полезная рамка pre-tuning / during-tuning / post-tuning. Поддерживает многофазную безопасность Model Studio, но не заменяет собственную threat model и test suite TAI.
- Статус: публикационная запись и описание проверены ранее в исследовательском разборе; дальнейшее изучение полного текста желательно.

### OWASP LLM05:2026 — Data and Model Poisoning
- https://owasp.org/
- Референс для угроз отравления данных и моделей в жизненном цикле AI-систем. Перед нормативным использованием нужно закрепить точную версию документа и его разделы.
- Статус: направление подтверждено; требуется привязка к конкретной версии OWASP Top 10 for LLM Applications.

## Federated learning

### Personalized Federated Learning for Sovereign Personal AI Agents: A Review
- IEEE ICECCO 2026, DOI: https://doi.org/10.1109/ICECCO67619.2026.11488769
- Рассматривает PFL, LoRA, knowledge graphs, differential privacy и secure aggregation. Это обзор 39+ работ, не готовая production architecture.
- https://ieeexplore.ieee.org/abstract/document/11488769
- Статус: публикационная запись и abstract проверены.

### Fed-SB: A Silver Bullet for Extreme Communication Efficiency and Performance in (Private) Federated LoRA Fine-Tuning
- https://arxiv.org/abs/2502.15436
- В рецензии ИИ 2 работа названа NeurIPS 2026. По найденным материалам работа опубликована в Transactions on Machine Learning Research в феврале 2026 года; OpenReview и arXiv подтверждают метод Fed-SB. Поэтому библиографическая маркировка «NeurIPS 2026» в рецензии неточна.
- Работа предлагает Fed-SB/LoRA-SB для уменьшения коммуникационных затрат и рассматривает private settings. Она не доказывает, что любой federated LoRA автоматически приватен.
- Статус: первичный текст найден; полезен для будущего исследования, не для MVP.

## Security boundaries for agents

### Authority Is Not a String: A Capability-Scoped Harness for Prompt-Injection-Resistant Coding Agents
- DOI: https://doi.org/10.1145/3843750.3843843
- Полезный аргумент в пользу capability-scoped tool authorization и отделения полномочий от текста/вывода LLM. Конкретные экспериментальные результаты нельзя обобщать на все модели, агенты и prompt-injection атаки.
- Статус: publication record и результаты ранее проверены.

## Rust and GPU inference

### Fearless Concurrency on the GPU / Grout
- https://arxiv.org/abs/2606.15991
- Исследует Rust GPU programming и inference engine. Полезно как доказательство направления развития Rust GPU ecosystem, но не доказывает зрелость универсального Rust inference stack на всех устройствах.
- Статус: запись найдена; нужна оценка кода, лицензии и hardware support перед возможным использованием.

## Источники, требующие дальнейшей верификации

- LocalMind OS (Zenodo): проверять точную запись, авторов, содержание и методику; пока не архитектурное основание.
- CORAL: не использовать без надёжной библиографической записи и полного текста.
- IronClad AI Agent: GitHub/проектные материалы не равны независимой оценке безопасности.
- localLLMrig Zenodo DOI: проверить DOI и фактические данные.
- Числа 52–56 tok/s, 64.27 tok/s, 1.6× throughput, −41% energy и 2–4% quality loss применимы только к исходным тестовым конфигурациям. Не переносить их на TAI без воспроизводимых тестов.

## Правило источников

Для каждого источника записывать:
1. точную публикационную запись и DOI/URL;
2. тип источника (peer-reviewed paper, preprint, dataset, vendor benchmark, blog, GitHub project);
3. дату и версию;
4. методологию, hardware/software configuration и ограничения;
5. лицензию кода/данных, если планируется заимствование;
6. какие именно требования TAI он поддерживает и какие выводы из него делать нельзя.
