# PayHorizon — Промпты Stage 0

> **Файл:** готовые промпты для AI-агентов (Claude Code, Codex, Cursor и др.) на Stage 0 «Спека и контур» (ROADMAP §3, 2–3 нед).
> **Основание:** [ARCHITECT.md](ARCHITECT.md) v2.1 (слои L1–L6, инварианты AI-1..AI-8, угрозы §16), [ROADMAP.md](ROADMAP.md) §3 Stage 0, [BACKLOG.md](BACKLOG.md) Stage 0 + сквозные треки, [docs/ADR/](../docs/ADR/) ADR-PH-0001..0010 и amendments (ADR-PH-0010-amendment, -vrf, -ed25519).
> **Версия:** 1.1. Статус: Stage 0 — Done (все PH-S0-* в BACKLOG закрыты).
> **Изменения 1.1** (выравнивание с фактом; промпты v1.0 сохранены): PH-S0-S06 реализован Rust-крейтом `crates/ph_prob` вместо Python-скрипта; UI-скрипты U01/U03 — Rust-бинарниками `ph_design`/`ph_i18n` вместо `scripts/design/*.py`; каталог ADR расширен до ADR-PH-0010 + amendments; DoD §5 отмечен по факту.
> **Ключевая особенность:** UI-трек стартует уже в Stage 0 (§3) — дизайн-контур (tokens, карта экранов, i18n, QA-базлайн) не зависит от отложенного решения ADR-PH-0008 по стеку рендеринга, т.к. `tokens.toml` — единый источник, независимый от стека (ARCHITECT §14, ADR-PH-0007).

---

## 0. Правила использования

1. **Один промпт = один work-item = один PR.** В PR обязательно входят артефакт и обновление строки BACKLOG (commit-linked; orphan-items запрещены).
2. Перед запуском промпта вставьте **контекстный префикс §1** — сами промпты его не повторяют.
3. Промпты самодостаточны относительно репозитория: агент обязан сначала прочитать актуальные версии ARCHITECT/ROADMAP/BACKLOG/ADR и только потом исполнять.
4. **Honesty (наследие strangecoin):** нереализованное — `Planned`; «почти готово» без ссылки на коммит запрещено.
5. **ADR до кода:** если промпт вскрывает архитектурное решение, не покрытое ADR — остановиться и оформить ADR, а не расширять scope.
6. Для UI-треков §3: первым шагом агент добавляет строку work-item в таблицу Stage 0 BACKLOG (PH-S0-U01..U05) в том же PR.

## 1. Общий контекстный префикс (вставлять перед каждым промптом)

```text
Ты — инженер проекта PayHorizon (github.com/Reider85/PayHorizon).

PayHorizon — криптовалюта на Holochain-архитектуре (agent-centric, без глобальной цепочки
блоков): у каждого агента своя подписанная source chain, валидация — случайные свидетели в
DHT. Гарантии даёт Horizon Consensus: пороговые BLS-подписи свидетелей (t = floor(2n/3)+1),
ECVRF-детерминированный выбор свидетелей, внешний beacon drand с fallback (пороговый
BLS-beacon commit-reveal), ECC-аккумулятор потраченных nonce (countereign), чекпоинт корня
аккумулятора в BTC OP_RETURN / ETH calldata каждые 10 минут, bonds/slashing за эквивокацию.
Классы комитетов: n=16/t=11 обычные переводы, n=64/t=43 финансовые, escrow, DNA-обновления.
Динамический n = max(16, min(64, ceil(k*sqrt(N)))). Слои L1–L6 (ARCHITECT.md §3), крейты
ph_crypto/ph_dna/ph_chain/ph_dht/ph_consensus/ph_econ/ph_agent/ph_a2a/ph_ui/ph_node и др.

Проект testnet-only до PHP-gate (genesis key сжигается). Правила:
- ADR до кода (docs/ADR/, каталог ADR-PH-0001..0010 и amendments).
- Детерминизм валидации: без float, wall-clock, случайности.
- 80/20: P2/P3 не блокируют переход стейджа; всё вне ядра — deferred с критерием возврата.
- Orphan-items запрещены: результат привязывается к строке BACKLOG.md.

Перед исполнением прочитай: analytics/ARCHITECT.md, analytics/ROADMAP.md,
analytics/BACKLOG.md, релевантные ADR из docs/ADR/.

Результат: артефакт по спецификации промпта + обновление строки work-item в
analytics/BACKLOG.md (статус/ссылка) в том же PR. Не выдумывай факты: каждое число —
либо из документов, либо помечено как предположение.
```

---

## 2. Промпты по work-items Stage 0 (BACKLOG Stage 0)

### PH-S0-S01 — Ревью и приёмка ADR-PH-0001 Horizon Consensus (статус: Done)

```text
Проведи техническое ревью ADR-PH-0001 (docs/ADR/ADR-PH-0001-horizon-consensus.md) против
ARCHITECT.md §1 и §3. Проверь по чек-листу:
1. Математика порогов: t = floor(2n/3)+1 для классов n=16/t=11 и n=64/t=43; условия
   safety (>= t подписей) и liveness (>= n - t + 1 честных узлов до блокировки).
2. Формула динамического n = max(16, min(64, ceil(k*sqrt(N)))) — границы, параметр k,
   привязка к эпохе, метрика активных узлов.
3. Вероятностные оценки §1 воспроизводимы: safety P ~ 3e-16 (N=10000, f=20%, n=64,
   требуется >= 43 враждебных слотов — гипергеометрическое распределение); liveness
   P ~ 5e-3 за раунд, с 3 раундами пере-выборки ~ 1.2e-7. Сверь с текстом ADR; расхождения
   выпиши явно.
4. Fee-split 50/30/20 (свидетели / maintenance / сжигание) и уровни финальности
   (локальная детерминированная / вероятностная realtime / детерминированная с лагом
   <= 10 мин через якорь) описаны без противоречий с ARCHITECT §3 (L3).
5. ТРИЗ-таблица §5: каждый принцип действительно соответствует решению (разделение
   гарантий по времени, а не компромисс).

Артефакт: docs/ADR/review/ADR-PH-0001-review.md — таблица замечаний
(critical / major / minor), ссылка на раздел, proposed fix. Все critical замечания
закрыть правкой ADR в этом же PR. Обнови строку PH-S0-S01 в BACKLOG.md
(In Review -> Done при отсутствии critical).
```

### PH-S0-S02 — Ревью и приёмка ADR-PH-0002 крипто-контур (статус: Done)

```text
Проведи техническое ревью ADR-PH-0002 (docs/ADR/ADR-PH-0002-crypto-contour.md) против
ARCHITECT.md §3 (L1) и ТП-7 (§5). Проверь:
1. BLS12-381 для пороговых подписей и ECVRF (библиотека blst, audited Ethereum-стек);
   обоснование выбора кривой.
2. Идентичность агента ed25519 + слот algId в wire-формате с первого дня (гибрид
   ed25519+Dilithium/ML-DSA без хардфорка идентификаторов — принцип ТРИЗ 40).
3. ECC-аккумулятор на билинейных парах: batch non-membership proof, proof O(1).
4. Noise-XX поверх TCP; идентификаторы узлов — ключи подписи, не IP.
5. Квантовая стратегия: только слот algId сейчас, полная PQ-миграция — deferred
   (ROADMAP §7), без пересмотра границ.

Артефакт: docs/ADR/review/ADR-PH-0002-review.md (та же форма, что в PH-S0-S01).
Critical-замечания закрыть правкой ADR. Обнови строку PH-S0-S02 в BACKLOG.md.
```

### PH-S0-S03 — Ревью и приёмка ADR-PH-0003 модель деградации G1–G10 (статус: Done)

```text
Проведи техническое ревью ADR-PH-0003 (docs/ADR/ADR-PH-0003-degradation-model.md) против
ARCHITECT.md §8. Проверь по каждому разрыву G1..G10, что в ADR есть: триггер деградации,
детекция (кто и как замечает), реакция системы, критерий возврата в нормальный режим,
покрытие тестом на соответствующем стейдже ROADMAP:
- G1 fallback beacon (пороговый BLS commit-reveal, авто-переход по SLO beacon);
- G2 комитет не собрал порог: до 3 раундов пере-выборки, далее tx -> unwitnessed, возврат fee;
- G3 форк source chain = эквивокация -> slashing, каноническая ветка по наибольшему
  агрегату BLS;
- G4 рост состояния аккумулятора: батчи + ротация witness-набора, snapshot несёт чекпоинт;
- G5 snapshot sync: source chain + чекпоинт + якорь, верификация до genesis;
- G6 бесплатный коридор обычных переводов;
- G7 bootstrap-комитет genesis-узлов с bonds;
- G8 пересчёт агрегата из индивидуальных долей (расхождение -> slashing);
- G9 долгоживущие Sybil > 1/3: динамический n, мониторинг VRF-гистограмм, удвоение n;
- G10 testnet-only, сжигание genesis key (SCIP-0001).

Артефакт: docs/ADR/review/ADR-PH-0003-review.md + матрица «разрыв -> стейдж -> тест».
Обнови строку PH-S0-S03 в BACKLOG.md.
```

### PH-S0-S04 — Wire-формат транзакции и witness-подтверждения v1 (заморозка)

```text
Спроектируй и зафиксируй wire-формат v1 транзакции и witness-подтверждения PayHorizon.
Требования (ARCHITECT §3 L3, §7, §8, ADR-PH-0002):
1. Транзакция: версия формата, отправитель/получатель, nonce, fee, класс комитета
   (n=16 обычная / n=64 финансовая, escrow, DNA-обновление), payload.
2. Witness-подтверждение: пороговый BLS-агрегат (96 байт), VRF-proof выборки (80 байт),
   идентификатор beacon-раунда (drand round или fallback).
3. Поле algId — слот гибридных подписей ed25519+Dilithium с первого дня; reserved
   ZK-slot (приватность сумм — deferred, ROADMAP §7).
4. Каноническая детерминированная сериализация (никаких map-порядков, float, local
   time); оверхед подписи/proof на транзакцию <= 300 байт (SLO §7).
5. Обратная совместимость: добавление полей без хардфорка идентификаторов.

Артефакт: docs/SPEC/wire-format-v1.md — таблица полей (имя, тип, размер, назначение),
байтовая схема, правила канонической сериализации, набор тестовых векторов (JSON:
валидный tx, валидное witness-подтверждение, replay-кейс с тем же nonce, double-spend
кейс). Тестовые векторы — только структура и инварианты, без живых ключей.
DoD: спека ревьюирована, формат объявлен замороженным (changelog-раздел), строка
PH-S0-S04 в BACKLOG.md обновлена. Это закрывает пункт DoD Stage 0 «wire-формат заморожен».
```

### PH-S0-S05 — Выбор библиотек: blst, ECVRF, drand client

```text
Подготовь сравнительный анализ и зафиксируй выбор библиотек для Stage 1 (ADR-PH-0002
amendment / приложение):
1. BLS12-381: blst (кандидат) против альтернатив; критерии — аудит и история уязвимостей,
   кроссплатформенность CI (3 платформы), отсутствие float/non-determinism, производительность
   (проверка пороговой подписи ~1–2 мс, подпись 96 байт), поддержка aggregation.
2. ECVRF: реализации draft-irtf-cfrg-vrf; цель — проверка proof < 1 мс, proof 80 байт.
3. Drand client: официальный клиент/lean-client, проверка публичности и локальности
   верификации раунда (30 с), обработка недоступности (переход на fallback G1).
4. Для каждой библиотеки: лицензия, поддерживаемые targets, версия, стратегия пиннинга
   в Cargo.toml, план действий при найденном CVE.

Артефакт: docs/SPEC/libs-selection.md + бенчмарк-требования (таблица SLO из ARCHITECT §7:
проверка валидации <= 5 мс CPU на мобильном классе). Если выбор меняет решения ADR-PH-0002 —
оформи amendment ADR в том же PR, а не правку по факту. Обнови строку PH-S0-S05 в BACKLOG.md.
```

### PH-S0-S06 — Скрипт воспроизведения вероятностных оценок

```text
Напиши скрипт analytics/tools/prob_model.py, воспроизводящий вероятностные оценки
ARCHITECT.md §1 (гипергеометрическая модель):
- входные параметры: N (активные узлы, базовый сценарий 10000), доля враждебных f
  (базовый 20%), размер комитета n (16 и 64), число раундов пере-выборки (1..3);
- выход: P атаки на безопасность (>= floor(2n/3)+1 враждебных слотов в комитете) и
  P атаки на liveness (>= n - t + 1 враждебных слотов, блокировка порога) за раунд
  и с учётом пере-выборки;
- контрольные числа из §1: safety ~ 3e-16 при n=64; liveness ~ 5e-3 за раунд,
  ~ 1.2e-7 при трёх раундах; при расхождении > 10% — не подгонять результат, а выпиши
  расхождение и вероятностное объяснение отдельным блоком отчёта;
- график кривых safety/liveness по n от 16 до 64 при N=10000, f=20% (matplotlib,
  сохранение в analytics/tools/prob_model.png).

Требования: Python 3, только stdlib + matplotlib + scipy (гипергеометрическое
распределение); детерминированный вывод (фиксированный seed, если используется
симуляция Монте-Карло — только как дополнение к аналитике); запуск одной командой
`python analytics/tools/prob_model.py`. Артефакт: скрипт + README-блок в шапке файла.
Обнови строку PH-S0-S06 в BACKLOG.md. Это закрывает пункт DoD Stage 0 «вероятностные
оценки воспроизводимы скриптом».
```

> **Примечание (1.1):** реализовано иначе, чем в промпте: Rust-крейт [`crates/ph_prob`](../crates/ph_prob) (`cargo run -p ph_prob`) вместо Python-скрипта — по решению исполнителей; контрольные числа §1 воспроизводятся, график — `analytics/tools/prob_model.png`.

### PH-S0-S07 — THREAT_MODEL.md v1 (STRIDE + агентский контур)

```text
Создай analytics/THREAT_MODEL.md v1. Структура:
1. STRIDE по слоям L1–L6 (ARCHITECT §3): для каждого слоя — активы, границы доверия,
   угрозы, митигации со ссылками на разделы ARCHITECT и ADR.
2. Агентский контур (ARCHITECT §16): V-MCP-01 (tool poisoning) / V-MCP-02 (кража ключей
   через stdio-пайп) / V-ACP-01..03 (спам, escrow fraud, double settle/replay) /
   V-A2A-01..03 (делегационные циклы, фейковые ENDORSE, discovery-спам/Sybil-карточки) /
   V-UI-01..02 (a11y-регрессия, фиктивные данные) — каждая угроза: вектор, инвариант
   (AI-1..AI-8), enforcement-механизм, статус покрытия тестом.
3. Разрывы G1–G10 — ссылка на ADR-PH-0003, без дублирования текста.
4. Допущения и out-of-scope (кросс-DNA мультивалюта, приватность сумм — deferred).

Требования: каждая митигация ссылается на существующий механизм (ADR/раздел ARCHITECT),
не на «будущие улучшения». Артефакт: analytics/THREAT_MODEL.md. Свяжи с треком PH-T-SEC01
(сопровождение) — в BACKLOG.md обнови строку PH-S0-S07 и добавь ссылку из PH-T-SEC01.
```

### PH-S0-O08 — CI-контур

```text
Настрой CI-контур PayHorizon (GitHub Actions):
1. Матрица 3 платформ (linux x86_64, linux aarch64, macOS; windows — опционально
   с пометкой P3), toolchain по rust-toolchain.toml.
2. Джобы: cargo fmt --check; cargo clippy -- -D warnings; cargo build; cargo test.
3. Каркасы: proptest-харнессы (пустой шаблон с примером), cargo-fuzz target-скелет
   (fuzz/deserialization) — компилируется, но не блокирует PR на первом этапе.
4. Джоба «generated files check»: сгенерированные файлы (сначала tokens.css/tokens.rs
   из PH-S0-U01) не должны содержать ручных правок — регенерация и git diff --exit-code.
5. Кеширование cargo (Swatinem/rust-cache или эквивалент), таймауты джобов < 15 мин.

Артефакт: .github/workflows/ci.yml + rust-toolchain.toml (если отсутствует) + краткий
раздел в docs/SPEC/ci.md (какие джобы блокирующие, какие advisory на Stage 0).
Свяжи с треками PH-T-OPS03. Обнови строку PH-S0-O08 в BACKLOG.md.
```

---

## 3. UI-промпты в Stage 0 (дизайн-контур стартует в фазе 0)

**Обоснование.** ARCHITECT §14 и ADR-PH-0007 фиксируют: `tools/design/tokens.toml` — единый источник дизайн-токенов, независимый от стека рендеринга; выбор стека (ADR-PH-0008) отложен до входа в Stage 4B. Значит, дизайн-контур (токены, карта экранов, i18n, QA-базлайн, критерии стека) можно и нужно готовить уже в Stage 0 — это снимает риск «Churn UI-фреймворка» (ROADMAP §5) и не трогает консенсус (принцип 6 ROADMAP §1: UI — только надстройка).

**Новые work-items для добавления в таблицу Stage 0 BACKLOG (первым шагом соответствующего PR, anti-orphan):** PH-S0-U01..U05, приоритет P2, ссылки — ADR-PH-0007/0008, ARCHITECT §14, §10, §15 (AI-8).

### PH-S0-U01 — `tools/design/tokens.toml` v0 + codegen-прототип + CI-check

```text
Создай фундамент UI design system PayHorizon (ADR-PH-0007, ARCHITECT §14). ВАЖНО: это
Stage 0 — стек рендеринга НЕ выбирается (ADR-PH-0008 отложен); всё, что ты делаешь, должно
быть stack-agnostic.

1. Первым шагом добавь work-item PH-S0-U01 в таблицу Stage 0 в analytics/BACKLOG.md
   (Work item: «tokens.toml v0 + codegen tokens.css/tokens.rs + CI-check»; P: P2;
   Status: In Progress; Links: ADR-PH-0007; ARCHITECT §14).
2. Создай tools/design/tokens.toml — единый источник токенов со схемой секций:
   color (dark-first + light, базовая палитра, состояния data-state: loading/empty/
   partial/error/offline/unavailable), typography, spacing, radius, motion (длительности
   и easing), z-index, breakpoints. Контраст текста >= 4.5:1 (WCAG AA) в обеих темах —
   проверь пары «фон/текст» и зафиксируй значения в комментарии секции.
3. Напиши codegen: scripts/design/gen_tokens.py — читает tokens.toml, генерирует
   tokens.css (CSS custom properties, dark/light через [data-theme]) и tokens.rs
   (задел desktop-клиента, простые константы). Codegen идемпотентен: повторный запуск
   даёт пустой git diff. Ручные правки сгенерированных файлов запрещены — проверка
   включается в CI-джобу «generated files check» (PH-S0-O08).
4. Скрипт проверки контраста: scripts/design/check_contrast.py — по парам из tokens.toml,
   exit code != 0 при < 4.5:1; гонять в CI.

Артефакты: tools/design/tokens.toml, scripts/design/gen_tokens.py,
scripts/design/check_contrast.py, сгенерированные tokens.css/tokens.rs, раздел в
docs/SPEC/design-system-v0.md (структура, процесс правки токенов, Definition of Done
для будущих итераций). Обнови строку PH-S0-U01 в BACKLOG.md (Done при зелёном CI).
```

> **Примечание (1.1):** реализовано иначе: codegen и проверка контраста — Rust-бинарники [`crates/ph_design`](../crates/ph_design) (`gen_tokens`, `check_contrast`) вместо `scripts/design/*.py` (каталога `scripts/` в репозитории нет).

### PH-S0-U02 — Карта экранов и модель источников данных

```text
Подготовь спеку экранов web-SPA PayHorizon в виде карты данных, а не макетов (Stage 0 —
стек ещё не выбран, ADR-PH-0008 отложен). Основа — ARCHITECT §14 и §10.

1. Первым шагом добавь work-item PH-S0-U02 в таблицу Stage 0 BACKLOG.md.
2. Для каждого из 4 экранов опиши: блоки данных, источник каждого значения (txid /
   round / anchor_id / метрика Prometheus / DHT-ключ), интерактивные элементы и
   live-обновления (SSE/WebSocket):
   - Explorer: карта DHT, source chain браузер, witness-раунды, якоря BTC/ETH,
     tx/agent detail;
   - Agent console: ACP inspector (lifecycle NEGOTIATED -> TASKED -> SETTLED |
     REVOKED | TIMEOUT), A2A delegation graph (интерактивный DAG: фильтры
     agent/capability/status, drill-down до escrow txid), escrow timeline, MCP playground;
   - Wallet: балансы, witness-fee отчёт, agent-ключи (создание/ротация, UX по
     ADR-PH-0009);
   - Network health: гистограммы VRF, доля раундов с порогом с 1-й попытки, лаг якорей,
     концентрация слотов по /16-подсетям.
3. Для каждого блока данных задай полный набор состояний: loading (skeleton), empty,
   partial, error, offline, unavailable-бейдж (honesty-принцип AI-8: недоступные данные —
   явный «unavailable», никогда не заглушка и не «0»).
4. Командная палитра (Cmd+K) и keyboard-first навигация: перечень команд и их targets
   на каждом экране.

Артефакт: docs/SPEC/ui-screens-v0.md (таблицы «экран -> блок -> источник -> состояния»).
Не рисуй макеты и не выбирай фреймворк. Обнови строку PH-S0-U02 в BACKLOG.md.
```

### PH-S0-U03 — i18n-контур en/ru/zh

```text
Подготовь i18n-контур UI (ADR-PH-0007: en/ru/zh из одного источника, паритет строк —
CI-gate).

1. Первым шагом добавь work-item PH-S0-U03 в таблицу Stage 0 BACKLOG.md.
2. Определи формат единого источника строк (рекомендация: JSON/TOML по экранам,
   ключи вида screen.block.element.state), правила именования, запрет хардкода строк
   в компонентах (правило для будущих Stage 4B-ревью).
3. Заведи файлы строк для всех 4 экранов (основа — блоки из PH-S0-U02) на трёх языках;
   для zh — корректная терминология крипто-домена, для ru — терминология документов
   PayHorizon (свидетели, якорь, source chain).
4. Скрипт проверки паритета: scripts/design/check_i18n_parity.py — сравнивает множества
   ключей в трёх локалях, exit code != 0 при расхождении; подключи в CI.

Артефакты: tools/design/i18n/{en,ru,zh}/… + скрипт проверки + раздел в
docs/SPEC/ui-i18n-v0.md. Обнови строку PH-S0-U03 в BACKLOG.md.
```

> **Примечание (1.1):** parity-гейт реализован Rust-бинарником [`crates/ph_i18n`](../crates/ph_i18n) (`check_i18n_parity`) вместо Python-скрипта.

### PH-S0-U04 — Матрица критериев выбора rendering-стека (baseline для ADR-PH-0008)

```text
Подготовь baseline для отложенного решения ADR-PH-0008 (выбор UI rendering stack).
Решение НЕ принимается — фиксируются только критерии и кандидаты (триггер решения:
закрытие Stage 4A + tokens v1, см. PH-S4B-U11).

1. Первым шагом добавь work-item PH-S0-U04 в таблицу Stage 0 BACKLOG.md.
2. Матрица критериев (веса задай как proposal, финальные — предмет ADR):
   live-обновления SSE/WebSocket; интерактивный DAG (delegation graph) и готовность
   граф-визуализации; keyboard-first/командная палитра; a11y-инструментарий (совместимость
   с axe-core, WCAG AA); Lighthouse >= 90 (perf/a11y) на эталонном CI-раннере; SSR/SEO
   для explorer; зрелость i18n en/ru/zh; churn-риск и стабильность мажорных версий;
   размер бандла для explorer-страниц.
3. Список кандидатов (3–5) с фактами по каждому критерию из официальной документации;
   никаких оценок «на слух» — если факт неизвестен, ячейка «unknown».
4. Отметь, какие критерии может закрыть уже существующий стек репозитория/команды.

Артефакт: docs/SPEC/ui-stack-criteria-matrix.md. Явно укажи в шапке: «Решение отложено
до ADR-PH-0008 amendment; этот документ — вход, не решение». Обнови строку PH-S0-U04
в BACKLOG.md.
```

### PH-S0-U05 — QA-план и a11y/honesty baseline

```text
Зафиксируй QA-гейты UI до появления кода экранов (Stage 0, вход для Stage 4B приёмки).

1. Первым шагом добавь work-item PH-S0-U05 в таблицу Stage 0 BACKLOG.md.
2. A11y-базлайн: axe-core audit на каждый экран в CI (WCAG AA), контраст >= 4.5:1
   в обеих темах (ссылка на scripts/design/check_contrast.py из PH-S0-U01),
   keyboard-first навигация как требование, а не улучшение.
3. Performance-гейт: Lighthouse >= 90 (performance и a11y) на эталонном CI-раннере;
   зафиксируй конфигурацию раннера в спеке, чтобы цифры были сравнимы.
4. Визуальная регрессия: screenshot-diff на ключевые экраны и состояния
   (loading/empty/partial/error/offline/unavailable).
5. Honesty-чек-лист (AI-8) для код-ревью Stage 4B: каждое числовое значение несёт
   источник (txid / round / anchor_id / метрика); недоступные данные — unavailable-бейдж,
   не заглушка и не «0»; фиктивные значения запрещены (V-UI-02).
6. KPI-таблица Stage 4B из ROADMAP §6.1 переносится в спеку как измеримые гейты:
   axe-core 100%, Lighthouse >= 90/90.

Артефакт: docs/SPEC/ui-qa-baseline.md. Обнови строку PH-S0-U05 в BACKLOG.md.
```

---

## 4. Порядок запуска и зависимости

```text
Крипто-ядро Stage 0:
  S01 (ревью ADR-0001) ─┬─> S04 (wire-формат v1) ─┐
  S02 (ревью ADR-0002) ─┤                          ├─> Stage 1
  S03 (ревью ADR-0003) ─┴─> S07 (THREAT_MODEL)
  S05 (выбор библиотек) — после S02; выполнен, зафиксирован в ADR-PH-0010
  S06 (модель оценок, Rust `ph_prob`) — независим, ранний старт
  O08 (CI-контур)       — независим, ранний старт (нужен для всех остальных)

UI-контур Stage 0 (полностью параллелен ядру, критический путь 0 -> 1 не затрагивает):
  U01 (tokens.toml + codegen) ─┬─> U03 (i18n)
                               └─> U05 (QA-базлайн; использует U01+U02)
  U02 (карта экранов)          ─┬─> U05
                               └─> U04 (матрица критериев стека)
```

Рекомендуемая последовательность недельно: неделя 1 — O08, S01–S03 (ревью), U01; неделя 2 — S04, S05, S06, U02, U03; неделя 3 — S07, U04, U05, финальная приёмка DoD.

## 5. Definition of Done Stage 0 (контрольный список)

- [x] Спеки ревьюированы (S01–S03: reviews в docs/ADR/review/, critical-замечания закрыты в тех же PR)
- [x] Вероятностные оценки воспроизводимы (S06: Rust `crates/ph_prob`, контрольные числа §1 сходятся)
- [x] Wire-формат заморожен (S04: docs/SPEC/wire-format-v1.md + тестовые векторы, `crates/ph_chain`)
- [x] THREAT_MODEL.md v1 создан (S07)
- [x] CI-контур зелёный на 3 платформах (O08)
- [x] UI-контур фазы 0: tokens.toml v0 + идемпотентный codegen + CI-check (U01); карта
      экранов с источниками данных и состояниями (U02); i18n en/ru/zh с паритет-гейтом
      (U03); матрица критериев ADR-PH-0008 (U04); QA/a11y/honesty-базлайн (U05)
- [x] BACKLOG.md: строки PH-S0-* обновлены commit-linked; PH-S0-U01..U05 добавлены

## 6. Связь с документами

- [ARCHITECT.md](ARCHITECT.md) — архитектура v2.1 (§14 — UI, §15 — инварианты AI-1..AI-8, §16 — угрозы)
- [ROADMAP.md](ROADMAP.md) — план v2.1 (§3 Stage 0, §6.1 KPI, §7 deferred-критерии)
- [BACKLOG.md](BACKLOG.md) — сквозной бэклог (Stage 0 + предлагаемые PH-S0-U01..U05)
- [../docs/ADR/](../docs/ADR/) — ADR-PH-0001..0010 и amendments (в т.ч. ADR-PH-0007 design system, ADR-PH-0008 отложенный стек, ADR-PH-0010 — выбор библиотек Stage 1)
