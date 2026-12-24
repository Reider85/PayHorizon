# THREAT_MODEL.md v1 — STRIDE + агентский контур

> **Версия:** v1. **Статус:** Stage 0 — создан (PH-S0-S07); сопровождение — PH-T-SEC01.
> **Сгенерировано:** `cargo run -p ph_threat` из [`crates/ph_threat`](../crates/ph_threat). Не редактировать вручную.
> **Источники:** [ARCHITECT.md](ARCHITECT.md) §1, §3, §4, §5, §7, §11–§16; [ADR-PH-0001..0009](../docs/ADR/); [review ADR-PH-0003 §3](../docs/ADR/review/ADR-PH-0003-review.md); [BACKLOG.md](BACKLOG.md).
> **Правило митигаций:** ссылка на существующий механизм (ARCHITECT/ADR), не на «будущие улучшения».
> **Honesty:** нереализованное помечено `Planned` со ссылкой на work-item; где в ARCHITECT §15 нет прямого AI-*, поле оставлено пустым.

## 1. STRIDE по слоям L1–L6 (ARCHITECT §3)

### L1 — Криптослой

**Активы:** BLS12-381 пороговые доли и 96-байт агрегат свидетелей; ECVRF-ключи и 80-байт proof выбора свидетелей; идентичность агента ed25519 + слот algId; ECC-аккумулятор потраченных nonce (countereign); Noise-XX сессионные ключи узлов.

**Границы доверия:** L1 → L2: подписи и proof проверяются до записи в source chain; L1 → L3: BLS-агрегат и VRF-выборка как вход комитета; внешний drand-beacon: публичный источник случайности, локальная верификация.

| STRIDE | Угроза | Митигация (существующий механизм) | Ссылка |
|---|---|---|---|
| S — Spoofing (подмена) | подмена идентичности агента или подделка доли BLS без порога | порог BLS12-381 t = ⌊2n/3⌋+1 (blst); ed25519 + algId-слот гибрида | ARCHITECT §1, §3 L1; ADR-PH-0002 |
| T — Tampering (изменение данных) | подмена корня ECC-аккумулятора или повторная трата nonce | batch non-membership proof, proof O(1); проверка witness до записи | ARCHITECT §1, §3 L1, §3 L3; ADR-PH-0002 |
| R — Repudiation (отказ от авторства) | witness отказывается от своей подписи/доли | эквивокация доказуема двумя подписями одного ключа → slashing | ARCHITECT §1, §4 L4; ADR-PH-0001 |
| I — Information disclosure (раскрытие) | раскрытие приватных долей или привязка узла к IP | Noise-XX поверх TCP; идентификатор узла — ключ подписи, не IP | ARCHITECT §3 L1; ADR-PH-0002 |
| D — Denial of service (отказ в обслуживании) | недоступность beacon делает выборку предсказуемой (attack preparation) | drand 30 с + fallback: пороговый BLS-beacon commit-reveal (G1) | ARCHITECT §3 L3, §8; ADR-PH-0003 |
| E — Elevation of privilege (повышение привилегий) | откат/подмена algId гибридной подписи | algId зафиксирован в wire-формате v1 с первого дня без хардфорка id | ADR-PH-0002; ADR-PH-0004 |

### L2 — Слой данных

**Активы:** source chains агентов (линейные цепочки подписанных записей); DHT Kademlia + hardening (/16, redundancy 8/32); WASM DNA на wasmi (детерминированный verdict); snapshot sync до genesis.

**Границы доверия:** source chain ↔ DHT: публикация подписанных записей; DHT ↔ L3: выбор witness-набора и поиск карточек; WASM DNA ↔ валидация: verdict без float, wall-clock, случайности.

| STRIDE | Угроза | Митигация (существующий механизм) | Ссылка |
|---|---|---|---|
| T — Tampering (изменение данных) | форк source chain (эквивокация) | две подписи одним ключом = proof → slashing; каноническая ветка по наибольшему BLS-агрегату | ARCHITECT §3 L2, §8 (G3); ADR-PH-0001 |
| S — Spoofing (подмена) | Sybil-карточки и подмена узла в Kademlia | hardening DHT: лимит ведёр per /16, redundancy 8/32, node id = ключ подписи | ARCHITECT §3 L2; ADR-PH-0006 |
| I — Information disclosure (раскрытие) | неполный или подменённый snapshot при синхронизации | snapshot = source chain + accumulator checkpoint + anchor, верификация до genesis | ARCHITECT §3 L2, §8 (G5); ADR-PH-0003 |
| D — Denial of service (отказ в обслуживании) | рост состояния DHT/аккумулятора и DHT-флуд | батчи аккумулятора + ротация witness-набора; snapshot несёт чекпоинт, не историю | ARCHITECT §3 L2, §8 (G4); ADR-PH-0003 |
| E — Elevation of privilege (повышение привилегий) | недетерминированный DNA-код меняет правила валидации | WASM на wasmi, детерминизм; verdict — вход Horizon Consensus | ARCHITECT §3 L2 |
| R — Repudiation (отказ от авторства) | отказ агента от факта записи в цепочке | линейная source chain подписанных записей; форк = эквивокация | ARCHITECT §3 L2 |

### L3 — Horizon Consensus

**Активы:** пороговый BLS-агрегат комитета; ECVRF-выборка свидетелей и beacon round; ECC-аккумулятор nonce и его чекпоинт; fee-split 50/30/20 и три уровня финальности.

**Границы доверия:** tx ↔ комитет: pub(tx,fee,nonce) → ECVRF → validate WASM-DNA → aggregate; комитет ↔ L2: запись в source chains и обновление аккумулятора; L3 ↔ L5: чекпоинт корня каждые 10 минут.

| STRIDE | Угроза | Митигация (существующий механизм) | Ссылка |
|---|---|---|---|
| S — Spoofing (подмена) | подделка «консенсуса» без t подписей | t = ⌊2n/3⌋+1 при n=16/t=11 и n=64/t=43; P подделки ≈ 3·10⁻¹⁶ при n=64 | ARCHITECT §1, §3 L3; ADR-PH-0001 |
| T — Tampering (изменение данных) | лидер комитета подменяет агрегат BLS | любой узел пересчитывает агрегат из долей в DHT; расхождение = proof → slashing | ARCHITECT §3 L3, §8 (G8); ADR-PH-0003 |
| R — Repudiation (отказ от авторства) | двойная запись/эквивокация свидетеля | доказательство двумя подписями + автоматический slashing | ARCHITECT §4 L4, §8 (G3); ADR-PH-0001 |
| I — Information disclosure (раскрытие) | предсказуемость выборки witnesses (подготовка атаки) | внешний drand 30 с с локальной верификацией + fallback commit-reveal; ECVRF | ARCHITECT §1, §3 L3; ADR-PH-0002 |
| D — Denial of service (отказ в обслуживании) | комитет не собрал порог в раунде | до 3 раундов пере-выборки из нового beacon-раунда; затем tx → unwitnessed и возврат fee | ARCHITECT §3 L3, §8 (G2); ADR-PH-0003 |
| E — Elevation of privilege (повышение привилегий) | долгоживущие Sybil занимают > 1/3 слотов | динамический n = max(16, min(64, ceil(k·√N))); удвоение n по алерту VRF-гистограмм | ARCHITECT §1, §3 L3, §8 (G9); ADR-PH-0003 |

### L4 — Экономический слой

**Активы:** bonds участников и bootstrap-комитета; fee за запись и fee-split 50/30/20; slashing-доказательства; PHP-управление параметрами.

**Границы доверия:** witness ↔ bond: bond выставляется до участия в комитете; L4 ↔ L3: fee-split и активация параметров эпохи; governance ↔ epoch: изменение только после on-chain сигналинга.

| STRIDE | Угроза | Митигация (существующий механизм) | Ссылка |
|---|---|---|---|
| S — Spoofing (подмена) | дешёвый Sybil без экономического взноса в ранней сети | bootstrap-комитет из genesis-узлов с обязательными bonds | ARCHITECT §4 L4, §8 (G7); ADR-PH-0003 |
| T — Tampering (изменение данных) | подмена экономических параметров через governance | PHP-изменения активируются только в эпохе после on-chain сигналинга | ARCHITECT §4 L4 |
| R — Repudiation (отказ от авторства) | отказ от slashing-доказательства | эквивокация доказуема двумя подписями → автоматический slashing | ARCHITECT §1, §4 L4; ADR-PH-0001 |
| D — Denial of service (отказ в обслуживании) | fee-спам и вытеснение обычных переводов | адаптивный base fee по загрузке шарда с нулевым полом; бесплатный коридор обычных переводов (G6) | ARCHITECT §4 L4, §8 (G6); ADR-PH-0003 |
| E — Elevation of privilege (повышение привилегий) | обход ограничений testnet и сжигания genesis key | testnet-only, genesis key burning (SCIP-0001), mainnet только через PHP-gate (G10) | ARCHITECT §4 L4, §8 (G10); ADR-PH-0003 |

### L5 — Мост / чекпоинты

**Активы:** корень аккумулятора и Merkle-root срезов source chain; якоря BTC OP_RETURN / ETH calldata; light client проверки заголовков внутри узла.

**Границы доверия:** L3 → L5: чекпоинт корня раз в 10 минут; L5 ↔ BTC/ETH: только проверка заголовков, без доверия внешним сервисам; L5 → L2: проверка snapshot до genesis.

| STRIDE | Угроза | Митигация (существующий механизм) | Ссылка |
|---|---|---|---|
| T — Tampering (изменение данных) | подмена якоря во внешней цепи или локального light client | light client проверяет только заголовки внутри узла; безопасность подтверждённой BTC-сети | ARCHITECT §1, §3 L5; ADR-PH-0001 |
| S — Spoofing (подмена) | ложный anchor_id в клиенте/UI | каждое значение несёт источник anchor_id; верификация цепочки якорей до genesis | ARCHITECT §3 L5, §8 (G5); ADR-PH-0003 |
| R — Repudiation (отказ от авторства) | отсутствие публичного доказательства якорения | якорь в BTC OP_RETURN / ETH calldata — публично проверяем | ARCHITECT §3 L5 |
| D — Denial of service (отказ в обслуживании) | лаг якорей сверх SLO | мониторинг лага (SLO ≤ 10 мин) и детерминированная финальность через якорь | ARCHITECT §3 L3, §5, §7 |

### L6 — Агентский слой

**Активы:** MCP-ответы и подписи node_id; ACP-сессии, escrow и state machine; Agent Card и граф делегирования A2A; значения UI и доступ к OperatorKeystore/AgentKeystore.

**Границы доверия:** MCP: stdio только локально / HTTP+SSE через Noise-XX; ACP: wire-семейство поверх Noise-P2P; A2A: Agent Card в DHT, делегирование поверх ACP; UI ← ph_explorer/MCP, никогда не компонент консенсуса; AgentKeystore ↔ OperatorKeystore: разделение типами на этапе компиляции.

| STRIDE | Угроза | Митигация (существующий механизм) | Ссылка |
|---|---|---|---|
| S — Spoofing (подмена) | MCP tool poisoning и фиктивные данные в UI (ложное состояние) | AI-1 pure-core + AI-2 подпись node_id, mcp-cli verify; AI-8 unavailable-бейдж и источник значений | ARCHITECT §11, §14, §15; ADR-PH-0004; ADR-PH-0007 |
| T — Tampering (изменение данных) | фейковый escrow txid в ACP | AI-4: ACP_SETTLE ссылается на реальный txid, проверка get_witness_proof до accept | ARCHITECT §12, §15; ADR-PH-0005 |
| R — Repudiation (отказ от авторства) | двойной SETTLE / replay ACP-сообщений | AI-5: persisted state machine + typed reject + монотонный agent_nonce | ARCHITECT §12, §15; ADR-PH-0005 |
| I — Information disclosure (раскрытие) | кража agent-ключа через stdio-пайп или remote-сессию | stdio local-only, HTTP+SSE Noise-XX, AI-3 compile-time split keystores, session keys TTL | ARCHITECT §11, §15; ADR-PH-0004; ADR-PH-0009 |
| D — Denial of service (отказ в обслуживании) | ACP-спам NEGOTIATE и discovery-спам/Sybil-карточки | rate limit L2 + peer-ban; TTL карточек 24 ч и лимит per /16 | ARCHITECT §12, §13, §16; ADR-PH-0005; ADR-PH-0006 |
| E — Elevation of privilege (повышение привилегий) | делегационные циклы и фейковый ENDORSE без settle | AI-6: depth ≤ 3 + ацикличность; AI-7: ENDORSE только при реальном settle_txid | ARCHITECT §13, §15; ADR-PH-0006 |

## 2. Агентский контур (ARCHITECT §16)

Для V-ACP-01 и V-A2A-03 ARCHITECT §15 не задаёт прямой AI-*; поле инварианта оставлено пустым со ссылкой на enforcement в ADR.

| ID | Вектор | Инвариант | Enforcement | Ссылка | Покрытие тестом |
|---|---|---|---|---|---|
| V-MCP-01 | MCP tool poisoning — подмена ответов, LLM принимает ложное состояние | AI-1; AI-2 (подпись node_id) | pure core + подпись node_id Ed25519, mcp-cli верифицирует, fuzz mcp_determinism | ARCHITECT §11, §15; ADR-PH-0004 | Не покрыт; Planned: [PH-S4-A05](BACKLOG.md) |
| V-MCP-02 | кража agent-ключа через stdio-пайп / remote-подключение | AI-3 | compile-time split OperatorKeystore/AgentKeystore, session keys TTL, ephemeral Noise key | ARCHITECT §11, §15; ADR-PH-0004; ADR-PH-0009 | Не покрыт; Planned: [PH-S4-A04](BACKLOG.md) |
| V-ACP-01 | ACP-спам (флуд NEGOTIATE) | — (в ARCHITECT §15 нет прямого AI-*; enforcement — ADR-PH-0005 и лимиты L2) | rate limit L2 (token bucket), nonce-window, peer-ban | ARCHITECT §12, §16; ADR-PH-0005 | Не покрыт; Planned: [PH-S4-A09](BACKLOG.md) |
| V-ACP-02 | escrow fraud (фейковый txid) | AI-4 | ACP_SETTLE ссылается на реальный witness-подтверждённый txid, вызов get_witness_proof; peer-ban | ARCHITECT §12, §15; ADR-PH-0005 | Не покрыт; Planned: [PH-S4-A08](BACKLOG.md) |
| V-ACP-03 | double settle / replay | AI-5 | persisted lifecycle state machine, typed reject при двойном SETTLE, монотонный agent_nonce | ARCHITECT §12, §15; ADR-PH-0005 | Не покрыт; Planned: [PH-S4-A09](BACKLOG.md) |
| V-A2A-01 | делегационные циклы / бесконечные цепочки | AI-6 | depth ≤ 3, ацикличность графа, погашение escrow строго в порядке хопов | ARCHITECT §13, §15; ADR-PH-0006 | Не покрыт; Planned: [PH-S4A-A05](BACKLOG.md) |
| V-A2A-02 | фейковые отзывы (ENDORSE без settle) | AI-7 | A2A_ENDORSE {task_id, settle_txid, score} валиден только при реальном settle | ARCHITECT §13, §15; ADR-PH-0006 | Не покрыт; Planned: [PH-S4A-A06](BACKLOG.md) |
| V-A2A-03 | discovery-спам, Sybil-карточки | — (в ARCHITECT §15 нет прямого AI-*; enforcement — ADR-PH-0006 и лимиты DHT) | Agent Card TTL 24 ч, per-peer rate limit, лимит открытых escrow и карточек per /16 | ARCHITECT §13, §16; ADR-PH-0006 | Не покрыт; Planned: [PH-S4A-A07](BACKLOG.md) |
| V-UI-01 | a11y-регрессия | AI-8 | контраст ≥ 4.5:1 во всех темах, axe-core CI-gate на каждый экран | ARCHITECT §14, §15; ADR-PH-0007 | Частично закрыт: [PH-S4B-U02](BACKLOG.md) — контраст 76 пар ≥ 4.5:1, линт цветов и темы в CI; axe-core на экраны — Planned: [PH-S4B-S10](BACKLOG.md) |
| V-UI-02 | фиктивные данные в UI (ложное чувство достоверности) | AI-8 | unavailable-бейдж, источник у каждого значения (txid/round/метрика), ревью-чек-лист | ARCHITECT §14, §15; ADR-PH-0007 | Не покрыт; Planned: [PH-S4B-U03](BACKLOG.md) |

## 3. Разрывы G1–G10

Источник — [ADR-PH-0003](../docs/ADR/ADR-PH-0003-degradation-model.md) (таблица G1–G10 в §8) и [review §3](../docs/ADR/review/ADR-PH-0003-review.md) (матрица «разрыв → стейдж → тест»). Текст разрывов здесь не дублируется.

| Разрыв | Источник |
|---|---|
| G1 | ADR-PH-0003 (§8, G1); review §3 |
| G2 | ADR-PH-0003 (§8, G2); review §3 |
| G3 | ADR-PH-0003 (§8, G3); review §3 |
| G4 | ADR-PH-0003 (§8, G4); review §3 |
| G5 | ADR-PH-0003 (§8, G5); review §3 |
| G6 | ADR-PH-0003 (§8, G6); review §3 |
| G7 | ADR-PH-0003 (§8, G7); review §3 |
| G8 | ADR-PH-0003 (§8, G8); review §3 |
| G9 | ADR-PH-0003 (§8, G9); review §3 |
| G10 | ADR-PH-0003 (§8, G10); review §3 |

## 4. Допущения и out-of-scope

| Тема | Причина | Источник |
|---|---|---|
| Кросс-DNA мультивалюта | обмен между разными DNA выходит за границы v1, отдельное решение после mainnet | ARCHITECT §9; ROADMAP §7 |
| Приватность сумм и получателей | ZK-slot зарезервирован в wire-формате, реализация — deferred после аудита ядра | ARCHITECT §9; ROADMAP §7 |
| Выбор UI rendering-стека (ADR-PH-0008) | решение отложено до закрытия Stage 4A; в v1 зафиксированы только критерии | ADR-PH-0008; ARCHITECT §14 |
| Отсутствующие AI-* для V-ACP-01 и V-A2A-03 | ARCHITECT §15 не определяет для них инвариант; поле оставлено пустым, enforcement указан в ADR | ARCHITECT §15, §16 |
