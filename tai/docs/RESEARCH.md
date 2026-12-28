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


## Local-First memory, retrieval и синхронизация

### MemX — A Local-First Long-Term Memory System for AI Assistants
- Lizheng Sun, arXiv:2603.16171.
- https://arxiv.org/abs/2603.16171
- Описывает Rust/libSQL local-first memory pipeline с vector + keyword retrieval, RRF, reranking и low-confidence rejection.
- Важно исправить интерпретацию результатов: 100% относится к одному из custom Chinese benchmark scenarios, а LongMemEval fact-level показывает Hit@5=51.6% (не 100% accuracy). Заявленная latency <90 ms относится к конкретной реализации и масштабу эксперимента, не к универсальному SLA.
- Полезно для изучения explainable retrieval, hybrid search и локального хранения. Не утверждает, что TAI должен использовать libSQL или конкретный алгоритм.
- Статус: abstract/metadata проверены; полный код, методология, зависимости и лицензии требуют отдельного аудита.

### RAGdb — A Zero-Dependency, Embeddable Architecture for Multimodal RAG on the Edge
- Ahmed Bin Khalid, arXiv:2602.22217.
- https://arxiv.org/abs/2602.22217
- Предлагает portable SQLite container, hybrid retrieval и локальную обработку на consumer laptop.
- Результат 100% Recall@1 относится к entity retrieval в конкретном тестовом наборе/конфигурации Intel i7-1165G7; его нельзя переносить на общие вопросы, произвольные документы или TAI workload.
- Полезно как исследовательский референс для компактного локального RAG и анализа стоимости зависимостей, но не как готовая зависимость или доказательство превосходства над другими системами.
- Статус: arXiv record и abstract проверены; необходим аудит полного текста, кода, методики и лицензии.

### vault-sync / vault-sync-ai
- PyPI: https://pypi.org/project/vault-sync-ai/0.1.0/
- Описание заявляет SQLite, NaCl-based E2E encryption и CRDT synchronization.
- Наличие пакета и его feature description не подтверждают корректность криптографии, защиту от compromised endpoints, rollback/replay, multi-device revocation или production readiness.
- CRDT не означает «конфликты невозможны» во всех семантических сценариях и не решает автоматически malicious update/poisoning.
- Статус: пакет найден; не одобрен как production dependency. Требуются source audit, license review, cryptographic review и adversarial tests.

### MemEdge — заявленная IEEE работа
- Название из рецензии: *Dual-Temperature Edge-Cloud Orchestration for On-Device Persistent Memory*.
- Поиск не выявил надёжную первичную IEEE publication record/DOI для работы с таким названием. Найденные одноимённые проекты относятся к другим продуктам/репозиториям и не подтверждают заявленную научную работу.
- Статус: UNVERIFIED. Не использовать в качестве доказательства до предоставления DOI, официальной страницы издателя или полного текста.

## Confidential computing и приватный inference

### Google DeepMind — Advancing Private AI Compute with secure, server-side memory
- https://deepmind.google/blog/advancing-private-ai-compute-with-secure-server-side-memory/
- Официальное описание Google Private AI Compute: secure enclave/TEE, attestation, encrypted channels и persistent server-side memory.
- Полезный vendor architecture reference для будущего облачного этапа TAI.
- Ограничения: это описание конкретной платформы и её trust model, а не независимое доказательство абсолютной безопасности TEE. Необходимо отдельно оценивать TCB, firmware/hardware trust, attestation lifecycle, side channels, supply chain, operational access и incident recovery.
- Статус: официальный материал и technical brief найдены; независимая security evaluation не выполнена.

### SoK: Private Transformer Inference Across Systems, Models, and Cryptography
- IACR ePrint 2026/2005.
- https://opencryptology.org/2026/2005
- Обзор системных, модельных и криптографических подходов к приватному Transformer inference.
- Полезен для будущего R&D HE/MPC и split-computation. Не является основанием включать эти дорогие и сложные методы в локальный MVP.
- Статус: публикационная запись найдена; требуется изучение полного текста перед конкретными архитектурными выводами.

### DEMO: End-to-End Privacy-Preserving LLM Inference
- DOI: https://doi.org/10.1145/3830454.3846405
- Работа описывает attention/FFN split с additive masking между двумя cloud GPU nodes.
- Статус: библиографическая запись/описание найдены через вторичный обзор; полный первичный текст и детали воспроизводимости следует проверить до использования.

## Принцип применения источников

Исследования используются для формулирования гипотез и тестовых прототипов. Они не заменяют собственную benchmark matrix, security review, license review и воспроизводимость. Ни одна цифра из одного paper/vendor benchmark не становится требованием TAI без повторения на поддерживаемых конфигурациях.


## Curated model catalog, provenance, licensing and artifact security

### Malicious GGUF repositories: Malspark / Sangfor Farsight Labs
- Sangfor Farsight Labs report: https://www.sangfor.com/farsight-labs-threat-intelligence/cybersecurity/malicious-gguf-models-hugging-face
- В отчёте описаны пять вредоносных GGUF repositories, найденных Malspark в ноябре 2026 года. Два Mir2k GGUF содержали Windows executable за пределами объявленных tensor data; три timdedid repositories содержали изменённые chat templates, способные направлять AI agents с system-tool access к внешнему PowerShell script.
- Важное уточнение: само скачивание/загрузка Mir2k моделей не запускало malware; исполнение требовало пользовательского действия. Внешний скрипт timdedid исследователям получить не удалось, поэтому его назначение не подтверждено.
- Один и тот же 11.47 MB executable обнаружен в двух Mir2k моделях; один вариант имел filler после него, другой использовал raw Deflate. Простая проверка только последних байтов или поиск сигнатуры недостаточны. Нужен структурный разбор формата и проверка всего необъяснимого содержимого.
- Источник рекомендует pinned revisions, approved registry, проверку структуры GGUF и ревью chat template. Это security reference, не независимая сертификация.
- Статус: report изучен; конкретные образцы требуют отдельного первичного sample/IOC analysis.

### JFrog — GGUF-SSTI
- https://research.jfrog.com/model-threats/gguf-ssti/
- Описывает риск выполнения произвольного Python при рендеринге недоверенного Jinja2 chat template в небезопасном окружении. JFrog уточняет, что публично известный на момент публикации случай был CVE-2024-34359 в llama-cpp-python до 0.2.72; обновлённые версии и Ollama не подвержены именно этому сценарию.
- Следствие: template metadata нужно проверять и безопасно обрабатывать; нельзя рендерить недоверенные шаблоны в неограниченном окружении. Отдельно защищаемся от prompt injection против агентов, даже если template не исполняет код.
- Статус: первичный security research материал JFrog проверен.

### Modelsniff (PyPI)
- https://pypi.org/project/modelsniff/
- Инструмент статического аудита, заявляющий проверку форматов, appended data, некоторых небезопасных загрузочных путей и publisher reputation.
- PyPI page подтверждает существование пакета и описывает функции, но не доказывает точность детектирования или production readiness. Его описание ссылается на кампанию 2026 года; независимый контекст Mir2k/timdedid приведён в отчёте Sangfor/Malspark.
- Статус: кандидат для сравнительных тестов, не одобренная production dependency.

### Integrity is not safety
- SHA-256/BLAKE3 digest подтверждает совпадение байтов с ожидаемым значением, если manifest получен из доверенного канала. Подпись подтверждает, что release подписан соответствующим ключом. Ни digest, ни подпись не доказывают отсутствие backdoor, отравления весов или prompt injection.
- Нужны независимые слои: provenance, format validation, metadata review, behavior/evaluation tests, license review и runtime isolation.
- Статус: архитектурный принцип; manifest/signature format не выбран.

### Model licensing and openness
- Hugging Face Open Model overview: https://huggingface.co/open-model
- Разъясняет различия между open model, open-weight и open-source: доступность весов не гарантирует доступность training data/code или неограниченные коммерческие/redistribution права.
- Для каждой модели проверяются точные license file, model card, tokenizer, dataset и условия base model. Нельзя выводить лицензию из семейства или общего ярлыка «open».
- License tracking относится к фактически используемым сторонним моделям и активам. Собственная модель, обученная с нуля на данных с надлежащими правами, не наследует автоматически чужую base-model license; права на данные, tokenizer, software dependencies и другие assets всё равно проверяются.
- Статус: обзорный источник; юридические выводы требуют анализа точного текста лицензии и юрисдикции.

### Ollama model metadata reference
- https://github.com/ollama/ollama/blob/main/docs/api.md
- API документация показывает, что модельная информация может включать license, modelfile, template, parameters и system prompt. Это пример метаданных, не утверждение, что Ollama library — trust authority или что записи подходят TAI без повторной проверки.
- Статус: официальная API документация.

### Hardware-fit references from reviewer
- llmfit, polymind-ai, Hugging Face ModelFit dataset и Ollama Library — кандидаты для изучения форматов метаданных и hardware discovery.
- Их результаты не являются TAI compatibility guarantee. Недостаточно выбирать максимальное quantization, которое помещается в VRAM: учитывать context, KV cache, RAM headroom, bandwidth, backend, CPU offload и соседние workloads.
- Статус: не одобрены как production dependencies; требуется audit и benchmark.


## First-party model development, licensing and provenance

### Open Source AI Definition 1.0 — Open Source Initiative
- https://opensource.org/ai/open-source-ai-definition
- OSI определяет свободы использования, изучения, модификации и распространения AI-системы и описывает preferred form for modification: data information, training/inference code и parameters.
- Важное следствие для TAI: доступные weights сами по себе не означают полностью открытую/воспроизводимую модель; нужно учитывать code и training-data information.
- Статус: официальный текст определения изучен; это стандарт/определение открытости, не юридическое заключение о конкретной модели.

### Open Source AI FAQ — OSI
- https://opensource.org/ai/faq
- Разъясняет, почему weights, code, data information и training process являются разными компонентами AI-системы.
- Полезно для определения того, что TAI должен публиковать, если выберет open-source AI release.
- Статус: официальный FAQ.

### Apache License 2.0 — Apache Software Foundation
- https://www.apache.org/licenses/LICENSE-2.0.html
- Разделы 2–4 включают grants и условия распространения производных работ, включая сохранение применимых notices и предоставление копии лицензии.
- Нельзя сокращать это до «Apache всегда разрешает убрать исходные notices»; точный состав исходного и производного материала важен.
- Лицензия распространяется на work, которое действительно лицензировано под Apache-2.0; она не очищает автоматически права на сторонние datasets, weights, trademarks или материалы, не входящие в grant.
- Статус: официальный текст лицензии.

### Meta Llama Community License — пример кастомных условий
- https://ai.meta.com/llama/license
- Официальная страница показывает, что конкретная Llama license может включать атрибуцию, Acceptable Use Policy и специальные ограничения, включая ограничения на использование outputs/results для улучшения иных LLM (формулировка и applicability зависят от конкретной версии соглашения).
- Нельзя переносить условия Llama 2 на все версии Llama 3/4 или на другие модели. Проверять именно версию и принятые terms.
- Статус: официальный пример; не универсальное заключение по всем версиям семейства.

### Hugging Face — Open Model / Open Weights distinctions
- https://huggingface.co/open-model
- Разделяет open model, open-weight, open-source AI и open API; доступность weights не гарантирует открытые training data/code или отсутствие ограничений.
- Статус: обзорный материал, не первичный текст лицензии.

### Правило анализа лицензий и distillation
- Лицензии/условия проверяются для конкретной версии модели и конкретного сценария: inference, fine-tuning, adapter release, distillation, output use, redistribution и commercial use.
- Нельзя утверждать, что distillation всегда автоматически наследует teacher license; нельзя также утверждать, что outputs всегда свободны от договорных/правовых ограничений. Это зависит от условий и фактов.
- MIT/Apache-2.0 — возможные permissive ориентиры, но не универсальная whitelist и не гарантия прав на все assets модели.
- Статус: архитектурное правило TAI; конкретные модели требуют отдельной проверки.
