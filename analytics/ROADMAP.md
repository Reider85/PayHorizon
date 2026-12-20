# PayHorizon — ROADMAP

> План разработки PayHorizon — криптовалюты на Holochain с консенсусом Horizon Consensus (пороговые BLS-подписи свидетелей + ECVRF-выбор + beacon + аккумулятор countereign + якорные чекпоинты).
>
> Версия: 2.1. Построен по методике 80/20 и ТРИЗ-проходу (обоснование — в [ARCHITECT.md](ARCHITECT.md), §5–§6, §8).

> **Изменения 2.1** (дополнения; текст и решения v2.0 сохранены):
> - Stage 4 детализирован до уровня задач (MCP — ADR-PH-0004, ACP — ADR-PH-0005, изоляция ключей агентов — ADR-PH-0009);
> - добавлены стейджи **Stage 4A — A2A поверх ACP** (ADR-PH-0006) и **Stage 4B — суперсовременный UI** (ADR-PH-0007/0008);
> - добавлены KPI агентского стека и UI (§6.1), риски (§5), deferred-позиции (§7);
> - создан каталог решений [docs/ADR/](../docs/ADR/) и сквозной бэклог [BACKLOG.md](BACKLOG.md).

---

## 1. Принципы плана

1. **80/20 в каждом стейдже:** стейдж закрывается, когда его P0/P1-элементы работают и покрыты тестами; P2/P3 не блокируют переход
2. **Каждое архитектурное решение — ADR** (наследие UltraFasterCoin)
3. **Testnet-only до PHP-gate:** genesis key сжигается, mainnet активируется решением PHP (наследие SCIP-0001 strangecoin)
4. **Стейдж = работающий артефакт,** а не «закрытая задача»: каждый стейдж заканчивается демо-сценарием на тестнете
5. **Режимы деградации проектируются до фич** (разрывы G1–G10 из ARCHITECT.md §8 закрыты в соответствующих стейджах, не «потом»)
6. **Агентские и UI-слои — только надстройки** (новое в 2.1): MCP/ACP/A2A/UI не меняют консенсус, wire-формат v1 и классы комитетов (n=16/64); любое пересечение с ядром — отдельный PHP

## 2. Приоритетная матрица 80/20 (что строим первым)

```
impact
 10 ┤ ● пороговая BLS          ● ECVRF-выбор
  9 ┤           ● аккумулятор + якорь
  8 ┤ ● bonds/slashing   ● MCP/ACP   ● A2A-делегирование
  7 ┤ ● Kademlia hardening            ○ UI (design system + SPA)
  6 ┤ ● WASM-детерминизм              ○ zk-STARK (deferred)
  5 ┤ ○ PQ-миграция (слот)            ○ EigenTrust (deferred)
  4 ┤ ○ erasure coding (deferred)
    └──┬────┬────┬────┬────┬── effort
       2    4    6    8    10
```

Ядро 20%: **пороговая BLS → ECVRF → аккумулятор+якорь → slashing → MCP/ACP.** В v2.1 в ядро продукта (не консенсуса) добавлены **A2A-делегирование** (impact 8 при effort 3) и **UI** (продуктовый критерий приёмки mainnet-gate). Остальное — deferred с явным критерием возврата (см. §7).

## 3. Стейджи

### Stage 0 — Спека и контур (2–3 нед)
- ADR-PH-0001: Horizon Consensus (математика порогов, вероятности, параметры n/t, формула динамического n)
- ADR-PH-0002: крипто-контур (BLS12-381, ECVRF, `algId`-слот гибридных подписей)
- ADR-PH-0003: модель деградации G1–G10 из ARCHITECT.md §8
- Wire-формат транзакции и witness-подтверждения (v1)
- Выбор библиотек: `blst`, реализация ECVRF (draft-irtf-cfrg-vrf), drand client
- **Критерий приёмки:** спеки ревьюированы, вероятностные оценки воспроизводимы скриптом, wire-формат заморожен

### Stage 1 — ph_crypto (4–6 нед) — P0
- Пороговая BLS: генерация долей (Distributed Key Generation), агрегация, пороговая верификация
- ECVRF-доказательства + бенчмарки (цель: проверка < 1 мс)
- Гибридные подписи: ed25519 + слот `algId` для Dilithium
- ECC-аккумулятор: batch non-membership proof
- Property-based тесты (proptest), fuzz на десериализации
- WASM-детерминизм: линт-правила DNA (запрет float/wall-clock/random в валидации)
- **Критерий приёмки:** 100% property-тесты зелёные; бенчмарки уложены в SLO (ARCHITECT.md §7); G8 (пересчёт агрегата из долей) покрыт тестом

### Stage 2 — Данные и witness-протокол (6–8 нед) — P0
- Source chains: линейность, подписи, детекция форка (= эквивокация)
- DHT: Kademlia + hardening (лимит /16, redundancy 8/32)
- VRF-выбор свидетелей с beacon-энтропией drand; привязка к шард-зоне
- Witness-протокол: раунды пере-выборки (до 3), статус `unwitnessed`, возврат fee (G2)
- Fallback beacon: пороговый BLS-beacon commit-reveal (G1), авто-переключение по SLO
- Динамический n по формуле ARCHITECT.md §3
- **Критерий приёмки:** симуляция сети 100 узлов с 20% враждебных: атака на валидацию не воспроизводится; деградация при отключении drand — горизонт свидетелей собирается из fallback без ручного вмешательства (100 узлов — масштаб симуляции; вероятностные оценки ARCHITECT §1 даны для N=10 000)

### Stage 3 — Countereign и тестнет-alpha (6–8 нед) — P1
- Аккумулятор эмиссии в witness-протоколе: non-membership proof при каждой трате
- Ротация witness-набора, батч-аккумуляторы, контроль роста состояния (G4)
- Snapshot sync: source chain + чекпоинт аккумулятора + верификация по якорю (G5)
- Тестнет-alpha: docker-compose devnet (наследие strangecoin), faucet, базовый explorer
- **Критерий приёмки:** попытка double-spend в симуляции отвергается аккумулятором в 100% случаев; новый узел синхронизируется snapshot'ом за < 60 с

### Stage 4 — Агентский слой и devnet (5–7 нед) — P2 (детализация 2.1)

Решения: ADR-PH-0004 (MCP), ADR-PH-0005 (ACP v2), ADR-PH-0009 (изоляция ключей). Инварианты AI-1..AI-5 (ARCHITECT.md §15).

**MCP-сервер (`ph_agent`, ADR-PH-0004):**
- [ ] Tools v1: `get_balance`, `get_nonce`, `get_tx`, `submit_tx`, `get_witness_proof`, `get_anchor_status`, `call_dna`, `estimate_fee`
- [ ] Subscriptions (SSE): `subscribe_events` — события `finalized`, `anchor`, `witness_round`
- [ ] Resources: `chain://tip`, `chain://tx/{txid}`, `chain://agent/{addr}`, `chain://anchor/{round}` (+ `chain://card/{agent_id}` с Stage 4A)
- [ ] Транспорты: stdio (только локально) + HTTP+SSE (remote, Noise-XX по ключу агента)
- [ ] Детерминизм output (AI-1): чистая функция от chain state; каждое значение несёт источник (`txid` / `round`); без local time / network jitter
- [ ] Ответы подписаны node_id Ed25519 (AI-2); версия MCP-спеки пинуется
- [ ] Pagination cursor-based (лимит 100); session auth challenge-response, TTL 15 мин
- [ ] Fuzz-target `mcp_determinism`: `get_tx(txid)` byte-identical на N узлах

**ACP v2 (`ph_agent` + `ph_node`, ADR-PH-0005):**
- [ ] Wire-семейство поверх Noise-P2P: `ACP_NEGOTIATE` → `ACP_TASK` → `ACP_SETTLE` / `ACP_REVOKE`
- [ ] Lifecycle state machine (persisted): `NEGOTIATED → TASKED → SETTLED | REVOKED | TIMEOUT`; двойной settle → typed reject (AI-5)
- [ ] Escrow — транзакция класса n=64 с таймаут-возвратом; `ACP_SETTLE` обязан ссылаться реальный txid, witness-подтверждённый до accept (AI-4)
- [ ] Replay protection: монотонный `agent_nonce` per `(agent_id, counterparty)`; reject при `nonce ≤ last_seen`
- [ ] Rate limit: reuse L2 token-bucket (V-ACP-01); нарушение → peer-ban

**Devnet и инфраструктура:**
- [ ] docker-compose devnet (наследие strangecoin), faucet, базовый explorer backend
- [ ] Кошелёк (CLI), indexer (GraphQL)
- [ ] SDK v1 (Rust): wallet, sign, submit, MCP-клиент, ACP-клиент
- [ ] e2e-тест: two-agent сессия negotiate → task → settle (escrow txid реален, replay отклонён, timeout-sweep возвращает fee)

**Критерий приёмки:**
- LLM-агент выполняет полный цикл: открыть escrow → подтвердить задачу → settle — без кастомного кода, только MCP-tools
- MCP: 3 узла дают byte-identical `get_tx(txid)`; подпись ответов верифицируется reference-клиентом `mcp-cli`
- ACP: property-тесты lifecycle покрывают двойной settle / replay / timeout; все — reject по спецификации

### Stage 4A — A2A поверх ACP (4–6 нед) — P2 (новое в 2.1)

Решение: ADR-PH-0006. Собственный agent-to-agent-слой поверх ACP/Noise-P2P: discovery, делегирование задач, multi-hop escrow, verifiable reputation. Консенсус не знает про агентов; никакого центра и внешнего HTTP-протокола. Инварианты AI-6/AI-7, угрозы V-A2A-01..03 (ARCHITECT.md §13, §15, §16).

**Discovery (Kademlia, без реестра):**
- [ ] Agent Card — подписанный JSON-профиль (`agent_id`, capabilities, fee schedule, endpoints, `issued_at`); публикация в DHT под ключом `a2a/card/{agent_id}`, TTL 24 ч; MCP resource `chain://card/{agent_id}`
- [ ] `A2A_DISCOVER {capability_filter, max_results}` — поиск по capability-ключам; ответ: карточки + расстояние DHT
- [ ] Свежесть: карточка старше TTL фильтруется; смена ключа агента = новая карточка

**Делегирование (цепочки задач):**
- [ ] `A2A_DELEGATE {task_spec, budget, deadline, escrow_txid}` — принципал делегирует подрядчику; escrow класса n=64
- [ ] `A2A_REPORT {task_id, result_hash, proof}` — отчёт подрядчика; `result_hash = blake3(artifact)`
- [ ] `A2A_REJECT` / таймаут на каждом шаге; возврат escrow по истечении deadline
- [ ] Цепочки A→B→C: каждый хоп — свой escrow; погашение строго в порядке хопов; depth ≤ 3, ацикличность графа делегирования (AI-6)

**Verifiable reputation (off-chain):**
- [ ] `A2A_ENDORSE {task_id, settle_txid, score}` — подписанный отзыв принципала; валиден только при реальном settle (AI-7)
- [ ] Публикация отзывов в DHT (`a2a/endorse/{agent_id}/{task_id}`); агрегация локально у опрашивающего
- [ ] EigenTrust и глобальные рейтинги — deferred (§7)

**Anti-spam / лимиты:**
- [ ] Rate limit `A2A_DISCOVER`/`A2A_DELEGATE` per-peer; лимит открытых escrow per agent; лимит карточек per /16 (reuse L2 hardening)

**Тесты:**
- [ ] e2e: 3-агентная цепочка A→B→C, settle всех хопов без ручного вмешательства
- [ ] Property: цикл в графе делегирования → reject 100%; ENDORSE без settle → reject 100%; replay → reject 100%

**Критерий приёмки:**
- 3-агентная delegation-цепочка settle'ится e2e на devnet (50 узлов)
- Discovery: подрядчик по capability находится за p50 ≤ 2 с
- Все replay / циклы / фейковые ENDORSE отклоняются в 100% кейсов

### Stage 4B — Суперсовременный UI (5–7 нед) — P2 (новое в 2.1)

Решения: ADR-PH-0007 (design system), ADR-PH-0008 (стек рендеринга — отложен, критерии зафиксированы). UI — потребитель `ph_explorer`/`ph_indexer`/MCP; не компонент консенсуса. Инвариант AI-8, угрозы V-UI-01/02 (ARCHITECT.md §14–§16).

**Design system (ADR-PH-0007):**
- [ ] `tools/design/tokens.toml` — единый источник: color, typography, spacing, radius, motion, z-index, breakpoints
- [ ] Codegen: `tokens.css` (web) + `tokens.rs` (задел desktop); ручные правки сгенерированных файлов запрещены (CI-check)
- [ ] Dark-first + light theme; контраст текста ≥ 4.5:1 во всех темах (WCAG AA)
- [ ] Состояния данных: loading (skeleton), empty, partial (**unavailable-бейдж** — honesty), error, offline
- [ ] i18n: en/ru/zh из одного источника; паритет строк — CI-gate

**Экраны (web-SPA):**
- [ ] **Explorer:** карта DHT, source chain браузер, witness-раунды, якоря (BTC/ETH), tx/agent detail
- [ ] **Agent console:** ACP inspector (lifecycle-диаграмма), A2A delegation graph (интерактивный DAG: фильтры agent/capability/status, drill-down до escrow txid), escrow timeline, MCP playground
- [ ] **Wallet:** балансы, witness-fee отчёт, agent-ключи (создание/ротация)
- [ ] **Network health:** гистограммы VRF, доля раундов с порогом с 1-й попытки, лаг якорей, концентрация /16 (ARCHITECT.md §10)
- [ ] Командная палитра (⌘K), keyboard-first навигация, live-обновления (SSE/WebSocket)

**Honesty-принцип (AI-8):**
- [ ] Недоступные данные — явный «unavailable», никогда не заглушка и не «0»
- [ ] Каждое числовое значение экрана несёт источник (txid / anchor round / метрика)

**QA-гейты:**
- [ ] axe-core audit в CI на каждый экран (WCAG AA)
- [ ] Lighthouse ≥ 90 (performance, a11y) на эталонном CI-раннере
- [ ] Визуальные регресс-тесты (screenshot-diff) на ключевые экраны

**Критерий приёмки:**
- Все экраны проходят axe-core; ни одного фиктивного значения (ревью по чек-листу AI-8)
- Delegation graph интерактивен и drill'ится до escrow txid
- Lighthouse ≥ 90 на эталонном раннере; i18n-паритет по строкам

### Stage 5 — Экономика и якорный мост (6–8 нед) — P1
- Bonds/slashing: DKG bonds, авто-slashing по двум противоречащим подписям (G3, G8), оспаривание
- Fee market: адаптивный базовый fee, бесплатный коридор (G6), fee-split 50/30/20
- Якорный мост: чекпоинт аккумулятора → BTC OP_RETURN / ETH calldata каждые 10 мин; light-client верификация из узла
- PHP-механика: on-chain сигналинг, epoch-активация параметров (G7 — bootstrap-комитет с bonds)
- **Критерий приёмки:** полный цикл slashing воспроизводится в тесте (эквивокация → доказательство → slash); якорь подтверждается мостом; промах якоря > 2 подряд — алерт

### Stage 6 — Харднинг (8+ нед)
- TLA+ спека Horizon Consensus, model checking пороговых переходов (G9: сценарии >⅓ Sybil)
- Мониторинг здоровья: гистограммы VRF, доля раундов с порогом с 1-й попытки, лаг якорей, концентрация /16 (ARCHITECT.md §10)
- Fuzz агентского стека: `mcp_determinism`, ACP-codec, A2A lifecycle (наследие harness'ов Stage 4/4A) — включается в scope при закрытых 4A/4B
- UI-audit: расширенный a11y + нагрузочное тестирование explorer backend — при закрытом 4B
- Erasure coding DHT — при подтверждённой базовой репликации
- Внешний аудит ph_crypto и ph_consensus (обязательно), bug bounty (наследие ADR-0024 UltraFasterCoin)
- **Критерий приёмки:** отчёт аудита без critical/high в консенсус-ядре; TLA+ не нашёл недостижимых deadlock-состояний

### Stage 7 — Mainnet gate
- PHP-решение об активации mainnet (финальный аудит + экономический регламент + план инцидентов)
- Сжигание genesis key, генезис mainnet
- **Критерий приёмки:** кворум PHP, публичный отчёт готовности

## 4. Критический путь и зависимости

```
Stage 0 ──> Stage 1 ──> Stage 2 ──> Stage 3 ──> Stage 5 ──> Stage 6 ──> Stage 7
                                    │                     ▲
                                    ├─> Stage 4 ──> Stage 4A ──┐
                                    │           └──> Stage 4B ─┴──> Stage 6 (UI-audit + A2A-fuzz)
```
Stage 4 (агентский слой) параллелится с Stage 3→5 и не блокирует критический путь безопасности. Stage 4A и 4B параллельны между собой (4B зависит только от indexer/MCP API Stage 4). Приёмка 4A/4B — precondition для включения UI-audit и A2A-fuzz в Stage 6; без них Stage 6 проводится в консенсус-only scope (mainnet-gate решает PHP).

## 5. Риски и митигации

| Риск | Вероятность | Митигация |
|---|---|---|
| Недоступность drand | низкая | Fallback пороговый BLS-beacon (G1), авто-переключение |
| Комитет не собирает порог в ранней сети | средняя | Bootstrap-комитет genesis-узлов с bonds (G7), пере-выборка (G2) |
| Криптобиблиотека blst даёт дефект на платформе | низкая | Кроссплатформенный CI, fuzz, аудиторская проверка Stage 6 |
| Сложность ECC-аккумулятора | средняя | Stage 3 начинает с простейшего countereign; batch-proof — улучшение в том же стейдже |
| Долгоживущие Sybil | средняя | Динамический n, мониторинг VRF-гистограмм, удвоение n по алерту (G9) |
| Регуляторные требования | средняя | Testnet-only до PHP-gate, сжигание genesis key (G10) |
| A2A-спам (дискавери, делегации, фейковые ENDORSE) | средняя | rate limit per-peer, depth ≤ 3, лимит открытых escrow, TTL карточек, привязка ENDORSE к settle (ADR-PH-0006) |
| Churn UI-фреймворка | средняя | design system изолирован от стека (tokens.toml — единый источник, ADR-PH-0007); выбор стека — отложенный ADR-PH-0008 |
| Дрейф внешней MCP-спеки | средняя | версия пинуется; MCP-сервер — тонкая оболочка над pure-ядром (ADR-PH-0004) |

## 6. KPI по стейджам

| KPI | Stage 2 | Stage 3 | Stage 5 | Stage 6 |
|---|---|---|---|---|
| p50 вероятностной финальности | ≤ 5 с | ≤ 3 с | ≤ 2 с | ≤ 2 с |
| Double-spend отклонён | — | 100% | 100% | 100% |
| Раунды с порогом с 1-й попытки | > 95% | > 97% | > 99% | > 99% |
| Лаг якоря | — | — | ≤ 10 мин | ≤ 10 мин |
| Проверка валидации (мобильный класс) | ≤ 5 мс | ≤ 5 мс | ≤ 5 мс | ≤ 5 мс |

### 6.1 KPI агентского стека и UI (новое в 2.1)

| KPI | Stage 4 | Stage 4A | Stage 4B |
|---|---|---|---|
| MCP tool latency (p95, локальный узел) | ≤ 200 мс | ≤ 200 мс | — |
| MCP determinism (byte-identical на N узлах) | 100% | 100% | — |
| ACP replay / double-settle reject | 100% | 100% | — |
| A2A discovery (p50, devnet 50 узлов) | — | ≤ 2 с | — |
| A2A delegation chain settle без таймаута | — | ≥ 90% | — |
| UI: axe-core WCAG AA (все экраны) | — | — | 100% |
| UI: Lighthouse performance / a11y | — | — | ≥ 90 / ≥ 90 |

## 7. Deferred и критерии возврата

| Отложено | Критерий возврата в план |
|---|---|
| zk-STARK валидация | дешёвые ZK-пруверы (< 1 с на мобильном) или регуляторное требование приватности |
| Полная PQ-миграция | стандартизованные ML-DSA-стеки стабильны в Rust-экосистеме |
| EigenTrust-репутация | > 10 000 активных узлов (bonds перестают масштабироваться) |
| Erasure coding DHT | наблюдаемая потеря шардов на тестнете > 0 за месяц |
| Кросс-DNA мультивалюта | после mainnet, отдельный ADR |
| Приватность сумм (ZK-slot) | отдельный ADR, после аудита ядра |
| Google A2A (Agent Card HTTP / JSON-RPC) совместимость (новое в 2.1) | ≥ 1 внешняя интеграция из A2A-экосистемы, запрос через PHP-gateway |
| EigenTrust поверх A2A_ENDORSE (новое в 2.1) | > 10 000 активных агентов (локальная агрегация отзывов перестаёт масштабироваться) |
| Desktop-клиент (Tauri поверх tokens.rs) (новое в 2.1) | после web-SPA v1 и решения ADR-PH-0008 |
| On-chain реестр агентов и репутации | никогда — anti-goal ADR-PH-0006: консенсус не знает про агентов |

## 8. ТРИЗ-памятка для стейдж-ревью

На каждом стейдж-ревью — 2 вопроса по ТРИЗ:
1. Какое противоречие мы разрешаем этим стейджем и **каким принципом** (не компромиссом)?
2. Что в стейдже можно вырезать, не потеряв 80% эффекта? (защита от feature creep)

## 9. Связь с документами

- [ARCHITECT.md](ARCHITECT.md) — архитектура v2.1 (§11–§16 — детализация агентского стека: MCP, ACP v2, A2A, UI, инварианты AI-1..AI-8, угрозы)
- [BACKLOG.md](BACKLOG.md) — сквозной бэклог: work-items по стейджам, статусы, приоритеты, cross-links
- [../docs/ADR/](../docs/ADR/) — каталог решений:
  - ADR-PH-0001 — Horizon Consensus (Stage 0)
  - ADR-PH-0002 — крипто-контур (Stage 0)
  - ADR-PH-0003 — модель деградации G1–G10 (Stage 0)
  - ADR-PH-0004 — MCP-сервер (Stage 4)
  - ADR-PH-0005 — ACP v2: lifecycle, escrow, replay (Stage 4)
  - ADR-PH-0006 — A2A поверх ACP (Stage 4A)
  - ADR-PH-0007 — UI design system (Stage 4B)
  - ADR-PH-0008 — UI rendering stack (отложенное решение)
  - ADR-PH-0009 — изоляция ключей агентов (Stage 4)
  - ADR-PH-0010 — выбор криптобиблиотек Stage 1 (Stage 0)
  - ADR-PH-0010-amendment — пороговая BLS Stage 1 (Stage 1)
  - ADR-PH-0010-amendment-vrf — домен `PHV1` для ECVRF (Stage 1)
  - ADR-PH-0010-amendment-ed25519 — `ed25519-dalek` и `algId`-слот (Stage 1)
