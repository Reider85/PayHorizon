# PayHorizon — BACKLOG

> Сквозной бэклог проекта. Формат — наследие strangecoin BACKLOG: у каждого work-item есть ID, приоритет, стейдж ROADMAP и cross-links на ADR/раздел ARCHITECT; **orphan-items запрещены** (item без стейджа и без ссылки на решение не принимается в работу).

## Правила ведения

- **ID:** `PH-S{стейдж}-{область}{нн}`; Stage 4A → `PH-S4A-`, Stage 4B → `PH-S4B-`; сквозные треки — `PH-T-{область}{нн}`.
- **Области:** `C` crypto/consensus, `D` данные/DHT, `N` сеть/witness, `E` экономика, `A` агенты (MCP/ACP/A2A), `U` UI, `I` инфраструктура/devnet/tools, `S` security/spec, `O` operations, `G` governance.
- **Статусы:** `Planned` → `In Progress` → `Done` | `Blocked` | `Deferred`.
- **Приоритеты:** P0 — критический путь безопасности; P1 — критический путь продукта; P2 — продуктовые стейджи 4/4A/4B и важное; P3 — nice-to-have/отложенное.
- **Закрытие item:** все DoD-чекбоксы пройдены + код смёржен + строка BACKLOG обновлена в том же PR (commit-linked).
- **Честность** (наследие strangecoin): нереализованное — `Planned`; «почти готово» без ссылки на коммит запрещено.
- **Deferred:** переносится только с критерием возврата (ROADMAP §7), статус меняется на `Deferred`.

## Снимок состояния

- Stage 0 — Done: дизайн-документы v2.1, каталог ADR-PH-0001..0010 (с amendments), замороженный wire-формат v1 (`crates/ph_chain`), инструментальные крейты (`ph_prob`, `ph_threat`, `ph_ci`, `ph_design`, `ph_ui_screens`, `ph_i18n`, `ph_ui_stack`, `ph_ui_qa`).
- Stage 1 — P0/P1 закрыты: `ph_crypto` (C01/C02/C03/C04/S05 — Done, SLO §7 подтверждён на эталонном CI-раннере); D06 (P2 в BACKLOG / P3 в ARCHITECT §7 и шапке `prompt-stage1.md`) — Done: `crates/ph_dna`, ADR-PH-0011, блокирующий CI-гейт; `wasmparser`/`wasmi` установлены и `ph_dna` проверен на rustc 1.97.1, полный workspace — в CI).
- Критический путь: Stage 0 → 1 → 2 → 3 → 5 → 6 → 7 (ROADMAP §4); Stage 4/4A/4B — параллельный продукт-путь.

---

## Stage 0 — Спека и контур (ROADMAP §3)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S0-S01 | ADR-PH-0001 Horizon Consensus: математика порогов, n/t, динамический n | P0 | Done | [ADR-PH-0001](../docs/ADR/ADR-PH-0001-horizon-consensus.md); [review PH-S0-S01](../docs/ADR/review/ADR-PH-0001-review.md); ARCHITECT §1, §3 |
| PH-S0-S02 | ADR-PH-0002 крипто-контур: BLS12-381, ECVRF, `algId`-слот | P0 | Done | [ADR-PH-0002](../docs/ADR/ADR-PH-0002-crypto-contour.md); [review PH-S0-S02](../docs/ADR/review/ADR-PH-0002-review.md); ARCHITECT §3 (L1) |
| PH-S0-S03 | ADR-PH-0003 модель деградации G1–G10 | P0 | Done | [ADR-PH-0003](../docs/ADR/ADR-PH-0003-degradation-model.md); [review PH-S0-S03](../docs/ADR/review/ADR-PH-0003-review.md); ARCHITECT §8 |
| PH-S0-S04 | Wire-формат транзакции и witness-подтверждения v1 — заморозка | P0 | Done | [`wire-format-v1.md`](../docs/SPEC/wire-format-v1.md); [`ph_chain`](../crates/ph_chain); ARCHITECT §3, §8 |
| PH-S0-S05 | Выбор библиотек: `blst`, ECVRF (draft-irtf-cfrg-vrf), drand client | P0 | Done | [ADR-PH-0010](../docs/ADR/ADR-PH-0010-crypto-libraries.md); [`libs-selection.md`](../docs/SPEC/libs-selection.md); [`ph_crypto`](../crates/ph_crypto) |
| PH-S0-S06 | Скрипт воспроизведения вероятностных оценок (гипергеометрическая модель) | P1 | Done | [`ph_prob`](../crates/ph_prob); [`prob_model.png`](tools/prob_model.png); ARCHITECT §1 |
| PH-S0-S07 | THREAT_MODEL.md v1 (STRIDE + агентский контур; Rust: `ph_threat` — данные + генератор) | P1 | Done | [`THREAT_MODEL.md`](THREAT_MODEL.md); [`ph_threat`](../crates/ph_threat); ARCHITECT §16; PH-T-SEC01 |
| PH-S0-O08 | CI-контур: 3 платформы, clippy -D warnings, proptest, fuzz-harness (Rust: `ph_ci` — валидация конфигов) | P1 | Done | [`ci.yml`](../.github/workflows/ci.yml); [`rust-toolchain.toml`](../rust-toolchain.toml); [`ci.md`](../docs/SPEC/ci.md); [`ph_ci`](../crates/ph_ci); PH-T-OPS03 |
| PH-S0-U01 | `tools/design/tokens.toml` v0 + codegen `tokens.css`/`tokens.rs` + CI-check (Rust: `ph_design`) | P2 | Done | [ADR-PH-0007](../docs/ADR/ADR-PH-0007-ui-design-system.md); ARCHITECT §14; [`ph_design`](../crates/ph_design); [`design-system-v0.md`](../docs/SPEC/design-system-v0.md) |
| PH-S0-U02 | Карта экранов и модель источников данных (Rust: `ph_ui_screens` — модель + генератор) | P2 | Done | ARCHITECT §14, §10; ADR-PH-0007/0008/0009; [`ph_ui_screens`](../crates/ph_ui_screens); [`ui-screens-v0.md`](../docs/SPEC/ui-screens-v0.md) |
| PH-S0-U03 | i18n-контур en/ru/zh + Rust parity-гейт (Rust: `ph_i18n` — модели, гейт, генератор) | P2 | Done | ADR-PH-0007 §6; ARCHITECT §14; [`ph_i18n`](../crates/ph_i18n); [`i18n/`](../tools/design/i18n); [`ui-i18n-v0.md`](../docs/SPEC/ui-i18n-v0.md) |
| PH-S0-U04 | Матрица критериев выбора rendering-стека baseline для ADR-PH-0008 (Rust: `ph_ui_stack` — модель критериев/кандидатов, генератор) | P2 | Done | [ADR-PH-0008](../docs/ADR/ADR-PH-0008-ui-stack-deferred.md); ARCHITECT §14; [`ph_ui_stack`](../crates/ph_ui_stack); [`ui-stack-criteria-matrix.md`](../docs/SPEC/ui-stack-criteria-matrix.md); PH-S4B-U11 |
| PH-S0-U05 | QA-план и a11y/honesty baseline (Rust: `ph_ui_qa` — модель гейтов, генератор) | P2 | Done | ARCHITECT §14, §15; ADR-PH-0007 §6; ROADMAP §6.1; [`ph_ui_qa`](../crates/ph_ui_qa); [`ui-qa-baseline.md`](../docs/SPEC/ui-qa-baseline.md); PH-S4B-S10; PH-S4B-U11 |

## Stage 1 — ph_crypto (ROADMAP §3)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S1-C01 | Пороговая BLS: DKG, агрегация, пороговая верификация | P0 | Done — код, property (n=4/t=3) и G8-тесты зелёные; латентность не тестовый гейт (константа SLO ARCHITECT §1/§7 + criterion-бенч); локальный GNU-замер 2.84 мс раскрыт как системный сдвиг раннера, повтор на эталонном CI-раннере в PH-S1-S05 — 1.1513 мс (первый прогон 0.6830 мс; уложено в ~1–2 мс, `bench-stage1.md` v0.8) | ADR-PH-0001/0002, [ADR-PH-0010-amendment v2.2](../docs/ADR/ADR-PH-0010-amendment-threshold-bls.md); ARCHITECT §3 (L1); [bench-stage1.md v0.5](../docs/SPEC/bench-stage1.md); [prompt-stage1.md v1.2](../analytics/prompt-stage1.md) |
| PH-S1-C02 | ECVRF-доказательства; бенчмарк проверки < 1 мс | P0 | Done — код, property-тесты и структурные векторы зелёные; локальный GNU-замер 1.20–1.67 мс раскрыт как системный сдвиг раннера, повтор на эталонном CI-раннере в PH-S1-S05 — 0.1854 мс (первый прогон 0.1225 мс; < 1 мс, `bench-stage1.md` v0.8) | ADR-PH-0010, [ADR-PH-0010-amendment-vrf](../docs/ADR/ADR-PH-0010-amendment-vrf.md); ARCHITECT §1/§7; wire-format-v1 §2.2; [bench-stage1.md](../docs/SPEC/bench-stage1.md) |
| PH-S1-C03 | Гибридные подписи ed25519 + слот `algId` (Dilithium) | P1 | Done — ed25519 (32-байтовый ключ, подпись, верификация), `algId` по wire v1, типизированный reject для зарезервированных слотов, trait `SignatureScheme` + `Composite` (PQ — только слот); property-тесты и кросс-проверка векторов добавлены, fmt/clippy/check зелёные, тесты sign-модуля зелёные; коммиты [7e35a10](https://github.com/Reider85/PayHorizon/commit/7e35a10) и [b0f4c16](https://github.com/Reider85/PayHorizon/commit/b0f4c16) | [ADR-PH-0002](../docs/ADR/ADR-PH-0002-crypto-contour.md), [ADR-PH-0010-amendment-ed25519](../docs/ADR/ADR-PH-0010-amendment-ed25519.md); ТП-7; `crates/ph_crypto/src/sign/` |
| PH-S1-C04 | ECC-аккумулятор: batch non-membership proof | P0 | Done — модуль `accumulator/` (аутентифицированный набор с пороговыми BLS-аттестациями без билинейной алгебры; канонический набор, `root_share`/`slice_share`/`slice_root`, `prove_non_membership`/`verify_non_membership`, `AccumulatorCheckpoint` = Merkle-корень slice'ов + BLS-аттестация, детерминированная сериализация чекпоинта), все ветви `AccumulatorError` покрыты тестами, 9 property-тестов + unit/интеграционные зелёные; O(1) от записей подтверждён бенчем (16/256/4096) и структурным инвариантом (O(t) от подписавших); латентность не тестовый гейт; локальные GNU-замеры раскрыты как системный сдвиг раннера, повтор на эталонном CI-раннере в PH-S1-S05 — n=16 1.5106 мс / n=64 2.6587 мс (первый прогон 0.8873 / 1.5603 мс; уложено в ≤ 5 мс, `bench-stage1.md` v0.8) | [ADR-PH-0001](../docs/ADR/ADR-PH-0001-horizon-consensus.md)/[ADR-PH-0002](../docs/ADR/ADR-PH-0002-crypto-contour.md), [ADR-PH-0010-amendment-accumulator v2.2](../docs/ADR/ADR-PH-0010-amendment-accumulator.md); ARCHITECT §3 (L1/L5), §7, §8 (G4/G5); wire-format-v1 §2.2/1.0.3; [bench-stage1.md v0.6](../docs/SPEC/bench-stage1.md); [prompt-stage1.md v1.3](../analytics/prompt-stage1.md); `crates/ph_crypto/src/accumulator/` |
| PH-S1-S05 | Property-тесты (proptest) + fuzz десериализации | P0 | Done — 6 proptest-харнессов (36 свойств, 64 cases, сиды в `regressions/`) зелёные; 5 fuzz-таргетов с отслеживаемыми сидами (`fuzz/seeds/<target>/`) и блокирующим bounded-прогоном в CI; G8-тест и одноимённый fuzz-таргет; джоба `bench-stage1` на эталонном `windows-latest` (MSVC 1.97.1) зафиксировала медианы C01/C02/C04 в `docs/SPEC/bench-stage1-ci.json` — все цели SLO ARCHITECT §1/§7 уложены (`bench-stage1.md` v0.8) | PH-S0-O08; [bench-stage1.md v0.8](../docs/SPEC/bench-stage1.md); [bench-stage1-ci.json](../docs/SPEC/bench-stage1-ci.json); [ci.md v1.2](../docs/SPEC/ci.md); `crates/ph_crypto/tests/*_properties.rs`; `crates/ph_crypto/regressions/`; `fuzz/fuzz_targets/`; `fuzz/seeds/` |
| PH-S1-D06 | WASM-детерминизм: линт-правила DNA (запрет float/wall-clock/random) | P2 | Done — крейт `crates/ph_dna` (`src/lint/`, `src/policy/`, `src/runtime/`, CLI `dna_lint`): fail-closed статический линт на `wasmparser` (полный набор float-опкодов incl. `0x2A..0x39`, `0x43/0x44`, `0x45..0x78`, `0x92..0xA6`, `0xB2..0xBD`, SIMD), замкнутый allowlist `ph_host`, атрибуция по замыканию достижимости от строгих экспортов; второй слой — политика `wasmi` (`floats(false)`, отключённые предложения, `consume_fuel`, `allow_start_fn(false)`, `Linker` по allowlist, без wall-clock); 10 golden-векторов (`docs/SPEC/vectors/dna-determinism-lint.json`), все варианты `DnaLintError` покрыты; блокирующий CI-гейт `dna-determinism-check` + валидатор `ph_ci`. Проверено локально на rustc 1.97.1 с реальными `wasmparser`/`wasmi`: `build`/`test`/`clippy -D warnings` для `ph_dna`, `fmt --all -- --check`, CLI по 10 векторам, `ph_ci` 17/17; полный workspace на MSVC (`windows-latest`) подтверждается CI | [ADR-PH-0011](../docs/ADR/ADR-PH-0011-wasm-dna-determinism.md); ARCHITECT §3 (L2), §4; [dna-determinism-lint.md](../docs/SPEC/dna-determinism-lint.md); [vectors/dna-determinism-lint.json](../docs/SPEC/vectors/dna-determinism-lint.json); [ci.md v1.3](../docs/SPEC/ci.md); `crates/ph_dna` |

## Stage 2 — Данные и witness-протокол (ROADMAP §3)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S2-D01 | Source chains: линейность, подписи, детекция форка (= эквивокация) | P0 | Planned | ARCHITECT §3 (L2); G3 |
| PH-S2-D02 | DHT: Kademlia + hardening (лимит /16, redundancy 8/32) | P0 | Planned | ARCHITECT §3 (L2) |
| PH-S2-N03 | VRF-выбор свидетелей: beacon-энтропия drand, шард-зона | P0 | Planned | ADR-PH-0001; ARCHITECT §3 (L3) |
| PH-S2-N04 | Witness-протокол: раунды пере-выборки (до 3), `unwitnessed`, возврат fee | P0 | Planned | G2 |
| PH-S2-N05 | Fallback beacon: пороговый BLS commit-reveal, авто-переключение по SLO | P1 | Planned | G1 |
| PH-S2-C06 | Динамический n по формуле `n = max(16, min(64, ceil(k·√N)))` | P1 | Planned | ARCHITECT §3 (L3) |
| PH-S2-S07 | Симуляция: 100 узлов, 20% враждебных — атака на валидацию не воспроизводится (масштаб симуляции; оценки ARCHITECT §1 — для N=10 000) | P0 | Planned | ROADMAP §3 (Stage 2, приёмка) |

## Stage 3 — Countereign и тестнет-alpha (ROADMAP §3)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S3-C01 | Аккумулятор эмиссии в witness-протоколе: non-membership proof при трате | P0 | Planned | ADR-PH-0001; ARCHITECT §3 (L3) |
| PH-S3-C02 | Ротация witness-набора, батч-аккумуляторы, контроль роста состояния | P1 | Planned | G4 |
| PH-S3-D03 | Snapshot sync: source chain + чекпоинт аккумулятора + якорь | P1 | Planned | G5; наследие UFC ADR-0017 |
| PH-S3-I04 | Тестнет-alpha: docker-compose devnet, faucet, базовый explorer | P1 | Planned | наследие strangecoin |

## Stage 4 — Агентский слой и devnet (ROADMAP §3, детализация 2.1)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S4-A01 | MCP tools v1: `get_balance`, `get_nonce`, `get_tx`, `submit_tx`, `get_witness_proof`, `get_anchor_status`, `call_dna`, `estimate_fee` | P2 | Planned | [ADR-PH-0004](../docs/ADR/ADR-PH-0004-mcp-server.md); ARCHITECT §11 |
| PH-S4-A02 | MCP SSE-подписки `subscribe_events` (`finalized`, `anchor`, `witness_round`) | P2 | Planned | ADR-PH-0004 |
| PH-S4-A03 | MCP resources `chain://tip|tx|agent|anchor` (+ `chain://card/{agent_id}` с Stage 4A) | P2 | Planned | ADR-PH-0004 |
| PH-S4-A04 | Транспорты: stdio (локально) + HTTP+SSE (Noise-XX) | P2 | Planned | ADR-PH-0004; V-MCP-02 |
| PH-S4-A05 | Детерминизм output (AI-1) + подпись node_id (AI-2) + fuzz `mcp_determinism` | P2 | Planned | ARCHITECT §11, §15; `mcp-cli` в CI |
| PH-S4-A06 | Pagination cursor-based + session auth (TTL 15 мин) | P2 | Planned | ADR-PH-0004 |
| PH-S4-A07 | ACP wire-семейство + persisted lifecycle state machine (AI-5) | P2 | Planned | [ADR-PH-0005](../docs/ADR/ADR-PH-0005-acp-v2.md); ARCHITECT §12 |
| PH-S4-A08 | Escrow класса n=64: таймаут-возврат + timeout-sweep + witness-проверка txid (AI-4) | P2 | Planned | ADR-PH-0005 |
| PH-S4-A09 | Replay protection `agent_nonce` + rate limit + peer-ban | P2 | Planned | ADR-PH-0005; V-ACP-01/03 |
| PH-S4-A10 | Operator/AgentKeystore split (compile-time) + session keys | P2 | Planned | [ADR-PH-0009](../docs/ADR/ADR-PH-0009-agent-key-isolation.md); AI-3 |
| PH-S4-I11 | Кошелёк CLI, indexer (GraphQL), SDK v1 (Rust) | P2 | Planned | ARCHITECT §4 |
| PH-S4-S12 | e2e: two-agent сессия negotiate → task → settle (replay/timeout-чеки) | P2 | Planned | ROADMAP §3 (Stage 4, приёмка) |

## Stage 4A — A2A поверх ACP (ROADMAP §3, новое в 2.1)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S4A-A01 | Agent Card: формат, подпись, DHT-публикация `a2a/card/{agent_id}`, TTL 24 ч; MCP resource `chain://card/{agent_id}` | P2 | Planned | [ADR-PH-0006](../docs/ADR/ADR-PH-0006-a2a-over-acp.md); ARCHITECT §11, §13 |
| PH-S4A-A02 | `A2A_DISCOVER`: Kademlia-поиск по capability-ключам | P2 | Planned | ADR-PH-0006; KPI §6.1 |
| PH-S4A-A03 | `A2A_DELEGATE` / `A2A_REPORT` / `A2A_REJECT` | P2 | Planned | ADR-PH-0006 |
| PH-S4A-A04 | Multi-hop escrow: погашение строго в порядке хопов | P2 | Planned | AI-6; ARCHITECT §13 |
| PH-S4A-A05 | Depth ≤ 3 + ацикличность графа делегирования | P2 | Planned | AI-6; V-A2A-01 |
| PH-S4A-A06 | `A2A_ENDORSE` verifiable reputation (валиден только при реальном settle) | P2 | Planned | AI-7; V-A2A-02 |
| PH-S4A-A07 | Anti-spam: rate limits, лимит открытых escrow, лимит карточек per /16 | P2 | Planned | V-A2A-03 |
| PH-S4A-A08 | e2e 3-агентная цепочка A→B→C + property-тесты (циклы/фейк-ENDORSE/replay → 100% reject) | P2 | Planned | ROADMAP §3 (Stage 4A, приёмка) |

## Stage 4B — Суперсовременный UI (ROADMAP §3, новое в 2.1)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S4B-U01 | `tools/design/tokens.toml` v1 + codegen `tokens.css`/`tokens.rs` + CI-check | P2 | Done — v1 аддитивно к v0: data-state/skeleton, motion, 7 компонентных групп, ссылки на токены; `gen_tokens --check` идемпотентен, `check_contrast` зелёный на 76 парах ≥ 4.5:1 (мин. 4.88:1, `light/state-offline-surface`); `ui-qa-baseline.md` использует фактическое число пар | [ADR-PH-0007](../docs/ADR/ADR-PH-0007-ui-design-system.md); ARCHITECT §14; [`tokens.toml`](../tools/design/tokens.toml); [`ph_design`](../crates/ph_design); [`design-system-v0.md` §6](../docs/SPEC/design-system-v0.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U02 | Dark-first + light; контраст ≥ 4.5:1 во всех темах | P2 | Done — `[data-theme]` dark-first + light, FOUC-защита (`tools/design/theme/bootstrap.js`), провайдер `PHTheme` (localStorage, дефолт `prefers-color-scheme`); блокирующий линт `check_color_literals` (запрет литеральных цветов вне токенов); `check_contrast` регенерирует отчёт по всем 76 парам и состояниям (≥ 4.5:1, мин. 4.88:1; отдельные правила WCAG для disabled и декоративного skeleton); HTML-фикстура обеих тем + манифест для screenshot-diff; PNG-базлайны — `Planned` (PH-S4B-S10, после U11/U12); `fmt`/`clippy`/`test --workspace` и все гейты `generated-files-check` зелёные | ADR-PH-0007; ARCHITECT §14; V-UI-01; [`design-theme-v1.md`](../docs/SPEC/design-theme-v1.md); [`design-contrast-report.md`](../docs/SPEC/design-contrast-report.md); [`design-theme-fixtures.json`](../docs/SPEC/design-theme-fixtures.json); [`theme/`](../tools/design/theme); `crates/ph_design`; [`ci.md` v1.4](../docs/SPEC/ci.md) |
| PH-S4B-U03 | Состояния данных + unavailable-бейдж (honesty) | P2 | Done — стек-независимо (по образцу U01/U02; U11 не закрыт, U12 ещё не реализован): крейт `crates/ph_ui_states` с `DataState<T>` (Loading/Empty/Partial/Error/Offline/Unavailable/Ready), `ValueWithSource<T>` и `Provenance` (обязательный источник, type-level запрет рендера без состояния), `UiError`, тултипом-источником `UnavailableSource` и локализованным `unavailable`-маркером en/ru/zh; HTML/CSS-каталог всех 7 состояний × 16 блоков в обеих темах, `docs/SPEC/ui-states-v0.md`, манифест `docs/SPEC/ui-states-fixtures.json`, блокирующий гейт `gen_states_catalog --check` и линт цветов; SPA/Storybook-интеграция и PNG-базлайны — `Planned` (U11/U12/S10) | AI-8; V-UI-02; ADR-PH-0007; [`ph_ui_states`](../crates/ph_ui_states); [`ui-states-v0.md`](../docs/SPEC/ui-states-v0.md); [`states-catalog.html`](../tools/design/states/states-catalog.html); [`ui-states-fixtures.json`](../docs/SPEC/ui-states-fixtures.json); [`ci.md` v1.5](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U04 | Экран Explorer: карта DHT, source chain браузер, witness-раунды, якоря, tx detail | P2 | Done — стек-независимо (по образцу U01–U03; триггер U11 не закрыт, U12 не реализован): крейт `crates/ph_ui_explorer` с типизированными моделями и контрактом `ExplorerAdapter` (все методы возвращают только `DataState<T>`, `Provenance` обязателен, `Unavailable` без поля значения), генератор `gen_explorer` (`--check` идемпотентен); экран `tools/design/explorer/explorer.html` (5 блоков, canvas DHT с zoom/pan/выделением и клавиатурой, source chain, witness-раунды, якоря BTC/ETH, tx/agent detail, hash-роутинг, drill-down, темы, en/ru/zh из `ph_i18n`, встроенные шаблоны 3 локалей × 7 состояний), `explorer.css` (только `var(--ph-*)`), `explorer.js` (ванильный JS, проверка provenance, подписки с переходом в Offline), витрина `explorer-states.html`, `docs/SPEC/ui-explorer-v0.md`, манифест 210 скриншот-фикстур `docs/SPEC/ui-explorer-fixtures.json`; без адаптера все блоки `Unavailable`, ни одного фиктивного значения; блокирующие гейты `gen_explorer --check` и `check_color_literals`; SPA-интеграция, data-adapter и живые SSE/WebSocket — `Planned` (U11/U12) | AI-8; V-UI-02; ARCHITECT §14; ADR-PH-0007/0008; [`ph_ui_explorer`](../crates/ph_ui_explorer); [`ui-explorer-v0.md`](../docs/SPEC/ui-explorer-v0.md); [`explorer.html`](../tools/design/explorer/explorer.html); [`explorer-states.html`](../tools/design/explorer/explorer-states.html); [`ui-explorer-fixtures.json`](../docs/SPEC/ui-explorer-fixtures.json); [`ui-screens-v0.md`](../docs/SPEC/ui-screens-v0.md); [`ci.md` v1.6](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U05 | Экран Agent console: ACP inspector, A2A delegation graph (DAG), escrow timeline, MCP playground | P2 | Done — стек-независимо (по образцу U01–U04; триггер U11 не закрыт, U12 не реализован): крейт `crates/ph_ui_agent_console` с типизированными моделями ACP (`AcpPhase::can_transition_to`, `TypedReject` AI-5), A2A DAG (`validate_delegation_graph`: ацикличность + depth ≤ 3, AI-6), escrow (`n=64`, beacon-раунды), MCP (`verify_mcp_response`, подпись `node_id` AI-2) и контрактом `AgentConsoleAdapter` (только `DataState<T>`, `Provenance` обязателен); генератор `gen_agent_console` (`--check` идемпотентен); экран `tools/design/agent-console/agent-console.html` (4 блока, ACP lifecycle + reject-события, переиспользуемый DAG из `dag.js`/`dag.css` с фильтрами agent/capability/status, подсветкой depth, drill-down до escrow txid и keyboard-навигацией, escrow timeline, MCP playground, hash-роутинг, темы, en/ru/zh из `ph_i18n`, шаблоны 3 локали × 7 состояний), витрина `agent-console-states.html`, `docs/SPEC/ui-agent-console-v0.md`, манифест 168 скриншот-фикстур `docs/SPEC/ui-agent-console-fixtures.json`; без адаптера все блоки `Unavailable`, ни одного фиктивного значения; блокирующие гейты `gen_agent_console --check` и `check_color_literals`; SPA-интеграция, data-adapter и живые WebSocket/SSE — `Planned` (U11/U12) | AI-2/AI-4/AI-5/AI-6/AI-8; V-UI-02; ARCHITECT §12, §13, §14, §15; [ADR-PH-0005](../docs/ADR/ADR-PH-0005-acp-v2.md); [ADR-PH-0006](../docs/ADR/ADR-PH-0006-a2a-over-acp.md); [ADR-PH-0008](../docs/ADR/ADR-PH-0008-ui-stack-deferred.md); [`ph_ui_agent_console`](../crates/ph_ui_agent_console); [`ui-agent-console-v0.md`](../docs/SPEC/ui-agent-console-v0.md); [`ui-agent-console-fixtures.json`](../docs/SPEC/ui-agent-console-fixtures.json); [`ci.md` v1.7](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U06 | Экран Wallet: балансы, witness-fee отчёт, agent-ключи | P2 | Done — стек-независимо (по образцу U01–U05/U12; триггер U11 не закрыт): крейт `crates/ph_ui_wallet` с моделью классов комитета (`n=16/t=11`, `n=64/t=43`), трёх уровней финальности, fee-split 50/30/20 (свидетели/maintenance/сжигание), статусов `unwitnessed` с возвратом fee (G2), истории транзакций с `estimate_fee` и типизированными ошибками `submit_tx` (коды `ph_ui_states::ERROR_CODES`, локализация из i18n без утечки деталей); **compile-time изоляция ключей по ADR-PH-0009 (AI-3)**: закрытый `KeystoreScope`, `OperatorKeystore` ≠ `AgentKeystore`, `UiSigningScope` только для `AgentKeystore` (`compile_fail` doctest), приватные ключи отсутствуют в моделях/DOM/JS; контракт `WalletView` поверх `WalletAdapter` (PH-S4B-U12), все чтения — только `DataState<T>` + `Provenance`; генератор `gen_wallet` (`--check` идемпотентен); экран `tools/design/wallet/wallet.html` (3 блока из `ui-screens-v0.md` §2.3, все 7 состояний, SSE `finalized` с переходом в Offline, темы, en/ru/zh из `ph_i18n`, подтверждение + `estimate_fee` до подписи), `wallet.css` (только `var(--ph-*)`), `wallet.js` (provenance-гейт, keystore-защита), витрина `wallet-states.html`, `docs/SPEC/ui-wallet-v0.md`, манифест 126 скриншот-фикстур `docs/SPEC/ui-wallet-fixtures.json`; без адаптера все блоки `Unavailable`, ни одного фиктивного значения; блокирующие гейты `validate_wallet_gates` (`gen_wallet --check`, `check_color_literals`) и «no mock in prod build»; реальный keystore/MCP, SPA-интеграция и живые SSE-подписки — `Planned` (U11/Stage 4), PNG-базлайны — `Planned` (S10) | AI-3/AI-8; V-UI-02; ARCHITECT §14, §15; [ADR-PH-0009](../docs/ADR/ADR-PH-0009-agent-key-isolation.md); [ADR-PH-0008](../docs/ADR/ADR-PH-0008-ui-stack-deferred.md); [`ph_ui_wallet`](../crates/ph_ui_wallet); [`ui-wallet-v0.md`](../docs/SPEC/ui-wallet-v0.md); [`ui-wallet-fixtures.json`](../docs/SPEC/ui-wallet-fixtures.json); [`ui-screens-v0.md`](../docs/SPEC/ui-screens-v0.md); [`ci.md` v1.9](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U07 | Экран Network health: гистограммы VRF, доля раундов с порогом с 1-й попытки, лаг якорей, /16 | P2 | Done — стек-независимо (по образцу U01–U06; триггер U11 не закрыт): крейт `crates/ph_ui_network_health` с типизированными рядами и чистыми функциями алертов на целочисленной основе (`> 25%` враждебных слотов за эпоху SLO §7, `> 99%` раундов с 1-й попытки §10, лаг `≤ 600 с` и алерт при `≥ 2` пропусках подряд §7/§10), сортировкой /16 и контрактом `NetworkHealthView` поверх `NetworkHealthAdapter` (PH-S4B-U12); все значения — только `DataState<T>` + `ValueWithSource` с `prometheus_metric` (proposal), без адаптера блоки `Unavailable`, ни одного фиктивного значения; генератор `gen_network_health` (`--check` идемпотентен); экран `tools/design/network-health/network-health.html` (4 блока, 7 состояний, темы, en/ru/zh из `ph_i18n`, hash-роутинг), `network-health.css` (только `var(--ph-*)`, motion/цвета токенов v1, `prefers-reduced-motion`), `network-health.js` (provenance-гейт, 4 диаграммы с пороговыми линиями и табличной альтернативой `<table>` + `<caption>`/`<th scope="col">` для screen readers), витрина `network-health-states.html`, `docs/SPEC/ui-network-health-v0.md`, манифест 168 скриншот-фикстур `docs/SPEC/ui-network-health-fixtures.json`; блокирующие гейты `validate_network_health_gates` (`gen_network_health --check`, `check_color_literals`) и «no mock in prod build»; реальный Prometheus-транспорт (PH-S6-O03), SPA-интеграция и PNG-базлайны — `Planned` (U11/Stage 4/S10) | AI-8; V-UI-02; ARCHITECT §6, §7, §10, §14; [ADR-PH-0008](../docs/ADR/ADR-PH-0008-ui-stack-deferred.md); [`ph_ui_network_health`](../crates/ph_ui_network_health); [`ui-network-health-v0.md`](../docs/SPEC/ui-network-health-v0.md); [`ui-network-health-fixtures.json`](../docs/SPEC/ui-network-health-fixtures.json); [`ui-screens-v0.md`](../docs/SPEC/ui-screens-v0.md); [`ci.md` v1.10](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U08 | Командная палитра (⌘K), keyboard-first, live-обновления SSE/WebSocket | P2 | Done — стек-независимо (по образцу U01–U07/U12; триггер U11 не закрыт): крейт `crates/ph_ui_interactivity` с 23 пунктами палитры (4 экрана, 12 команд из `ph_ui_screens` §4, поиск tx/agent/anchor через адаптер с `DataState` + `Provenance`, смена темы/локали, repeat last command, легенда `?`), 15 hotkeys, `FocusManager` (порядок фокуса, ловушка, restore, skip-links, токен focus-ring), `LiveUpdateLayer` (`finalized`/`witness_round`/`anchor`, backoff 500→30000 мс, `Offline` всех подписанных блоков, штамп последнего обновления только с `Provenance`, коалесцинг и деградация ≤ 8 патчей за сброс без полной перерисовки); генератор `gen_interactivity` (`--check` идемпотентен), `tools/design/interactivity/{palette.css,palette.js,live.js,interactivity.html,interactivity-states.html}` (только `var(--ph-*)`, `role="dialog"`/`aria-modal`/combobox/listbox/`aria-live`, en/ru/zh из одного источника с parity-гейтом), `docs/SPEC/ui-interactivity-v0.md`, манифест 210 скриншот-фикстур `docs/SPEC/ui-interactivity-fixtures.json`; без адаптера палитра и все 16 блоков `Unavailable`, ни одного фиктивного значения; блокирующие гейты `validate_interactivity_gates` (`gen_interactivity --check`, `check_color_literals`); SPA-интеграция после U11, реальные SSE/WebSocket-транспорты (Stage 4), перенос ключей в `ph_i18n` (U09), axe-core/Lighthouse/PNG-базлайны — `Planned` (S10) | AI-8; V-UI-02; ARCHITECT §14, §15; ADR-PH-0007/0008; [`ph_ui_interactivity`](../crates/ph_ui_interactivity); [`ui-interactivity-v0.md`](../docs/SPEC/ui-interactivity-v0.md); [`ui-interactivity-fixtures.json`](../docs/SPEC/ui-interactivity-fixtures.json); [`interactivity.html`](../tools/design/interactivity/interactivity.html); [`ui-qa-baseline.md`](../docs/SPEC/ui-qa-baseline.md) (`keyboard-first`); [`ci.md` v1.11](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U09 | i18n en/ru/zh из одного источника, паритет строк — CI-gate | P2 | Done — стек-независимо (по прецеденту U01–U08; триггер U11 не закрыт): единый источник `tools/design/i18n/{en,ru,zh}/*.toml` (18 файлов, 191 ключ на локаль: 112 экранов + 77 `ui.*` + 2 `network.connection`), `include_str!`-каталог в `ph_i18n::text` без IO; перенесены 68 ключей из `ph_ui_interactivity::i18n::ENTRIES`, подписи `ph_ui_states::ComponentLabels`, 5 кодов `UiError` и хром всех экранов (заголовки, навигация, темы, язык, `adapter: disconnected`); расширенный глоссарий en/ru/zh (16 терминов) со ссылками из строк и проверкой в `check_i18n_parity`; детерминированный целочисленный форматтер чисел/сумм/UTC-дат/байтов (`ph_i18n::format`, `tools/design/i18n/format.js`, золотые векторы `docs/SPEC/vectors/ui-i18n-format.json`), provenance не переводится; блокирующий линт `check_i18n_hardcode`, джоба `i18n-parity-check` и валидатор `ph_ci::validate_i18n_gates`; `fmt`/`clippy`/`test --workspace`, все гейты `generated-files-check`, parity и hardcode зелёные; интеграция в web-SPA по выбранному в U11 стеку — `Planned` | ADR-PH-0007 §6; ARCHITECT §14; AI-8; V-UI-02; [`ph_i18n`](../crates/ph_i18n); [`i18n/`](../tools/design/i18n); [`ui-i18n-v1.md`](../docs/SPEC/ui-i18n-v1.md); [`ui-i18n-format.json`](../docs/SPEC/vectors/ui-i18n-format.json); [`ci.md` v1.12](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-S10 | QA-гейты: axe-core (WCAG AA), Lighthouse ≥ 90, screenshot-diff | P2 | Done — стек-независимо (по прецеденту U01–U09/U12; U11 не закрыт): единая модель `tools/qa/qa-config.json` (генерируется `ph_ui_qa::gen_qa_config --check`) фиксирует эталонный раннер `ubuntu-latest` / Node 22.19.0 / Rust 1.97.1 / Chromium Playwright 1.66.1, viewport 1280×800, base-locale `en`, обе темы, axe-core 4.14.1 (`wcag2a`/`wcag2aa`/`wcag21a`/`wcag21aa`, 0 violations, 14 целей), Lighthouse 13.9.1 (desktop preset: formFactor=desktop, screenEmulation 1280×800, throttlingMethod=simulate; 3 прогона, медиана ≥ 90/90, 8 целей), pixelmatch 8.0.0 (4 экрана × 6 состояний × 2 темы + палитра/каталог/темы = 54 цели, порог 100/10 bps), honesty DOM-проверки (unavailable-бейдж, provenance, 0 фиктивных значений, 0 приватных ключей); раннер `tools/qa/{server.mjs,run-qa.mjs}` с закреплёнными зависимостями `package.json`/`package-lock.json`; блокирующая джоба `ui-qa-gates` (плюс `check_no_mock_in_prod`, `cargo check -p ph_ui_adapter --release`, `check_i18n_parity`, `check_i18n_hardcode`), валидатор `ph_ci::validate_qa_gates`, `check_qa_results` и `gen_qa_report` → `docs/SPEC/ui-qa-report.md` (до первого прогона — `Awaiting first reference-runner CI run`, без выдуманных чисел); `docs/SPEC/ui-qa-baseline.md` обновлён (4 `unknown`-параметра закрыты); PNG-базлайны `docs/SPEC/qa-baselines/` и фактические цифры публикуются первым прогоном `ui-qa-gates` на `main`; `fmt`/`clippy`/`test --workspace` и все гейты `generated-files-check` зелёные | AI-8; V-UI-01; V-UI-02; KPI §6.1; [`ui-qa-gates`](../../.github/workflows/ci.yml); [`tools/qa/`](../tools/qa); [`qa-config.json`](../tools/qa/qa-config.json); [`ui-qa-report.md`](../docs/SPEC/ui-qa-report.md); [`ui-qa-baseline.md`](../docs/SPEC/ui-qa-baseline.md); [`ph_ui_qa`](../crates/ph_ui_qa); [`ci.md` v1.13](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |
| PH-S4B-U11 | ADR-PH-0008 amendment: выбор rendering-стека (триггер: закрытие 4A + tokens v1) | P1 | Planned — триггер НЕ выполнен на 2026-12-24: `tokens.toml` v1 (PH-S4B-U01) закрыт, но Stage 4A (PH-S4-A01..A10, PH-S4-I11, PH-S4-S12) в статусе Planned; по п.1 промпта решение не принято, ADR-PH-0008 amendment не оформлялся; матрица обновлена свежими официальными фактами (v0.1), `ph_ui_stack` и `--check` зелёные | [ADR-PH-0008](../docs/ADR/ADR-PH-0008-ui-stack-deferred.md); [ui-stack-criteria-matrix.md v0.1](../docs/SPEC/ui-stack-criteria-matrix.md); `crates/ph_ui_stack`; [prompt-stage1.md §3](prompt-stage1.md) |
| PH-S4B-U12 | Каркас web-SPA + data-adapter real/dev-mock | P2 | Done — стек-независимое ядро (по прецеденту U01–U05, §0 п.7 `prompt-stage1.md`; U11 не закрыт, триггер не выполнен): крейт `crates/ph_ui_adapter` с контрактом `DataSource<Q,T>` по всем 16 блокам `ui-screens-v0.md`, `DataState<T>`/`Provenance` из `ph_ui_states`, real-транспортом (MCP/GraphQL/SSE/WebSocket, без транспорта → `Unavailable`, ошибка → типизированный `UiError`), dev-mock под `#[cfg(feature = "dev-mock")]` (`default = []`) с обязательной пометкой `mock://` на каждом значении и без вымышленных чисел, `SubscriptionManager` с детерминированным reconnect и переходом в `Offline`, реализациями `ExplorerAdapter`/`AgentConsoleAdapter`/`WalletAdapter`/`NetworkHealthAdapter` и статуса хедера; сгенерированы `docs/SPEC/ui-adapter-v0.md` и `docs/SPEC/ui-adapter-fixtures.json` (`gen_adapter_spec --check` идемпотентен); блокирующий CI-гейт «no mock in prod build» (`check_no_mock_in_prod` + `cargo check -p ph_ui_adapter --release`) и валидатор `ph_ci::validate_no_mock_gate`; `fmt`/`clippy`/`test --workspace`, тесты с `--features dev-mock` и все гейты `generated-files-check` зелёные; web-SPA-рендеринг (роутинг/layout/keyboard-first) и реальные live-подписки — `Planned` до PH-S4B-U11/Stage 4, PNG-базлайны — `Planned` (PH-S4B-S10) | ARCHITECT §14; ADR-PH-0007/0008; [`ui-screens-v0.md`](../docs/SPEC/ui-screens-v0.md); [`ui-adapter-v0.md`](../docs/SPEC/ui-adapter-v0.md); [`ph_ui_adapter`](../crates/ph_ui_adapter); [`ci.md` v1.8](../docs/SPEC/ci.md); [`prompt-stage1.md` §3](prompt-stage1.md) |

## Stage 5 — Экономика и якорный мост (ROADMAP §3)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S5-E01 | Bonds/slashing: DKG bonds, авто-slashing, оспаривание | P1 | Planned | G3, G8; наследие UFC ADR-0018 |
| PH-S5-E02 | Fee market: адаптивный fee, бесплатный коридор, fee-split 50/30/20 | P1 | Planned | G6; наследие UFC ADR-0019 |
| PH-S5-N03 | Якорный мост: чекпоинт → BTC OP_RETURN / ETH calldata каждые 10 мин | P1 | Planned | ARCHITECT §3 (L5) |
| PH-S5-E04 | PHP-механика: on-chain сигналинг, epoch-активация (G7) | P1 | Planned | наследие UFC ADR-0012 |
| PH-S5-S05 | Полный цикл slashing в тесте (эквивокация → доказательство → slash) | P1 | Planned | ROADMAP §3 (Stage 5, приёмка) |

## Stage 6 — Харднинг (ROADMAP §3)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S6-S01 | TLA+ спека Horizon Consensus, model checking (сценарии >⅓ Sybil) | P0 | Planned | G9 |
| PH-S6-S02 | Внешний аудит ph_crypto и ph_consensus + bug bounty | P0 | Planned | наследие UFC ADR-0024 |
| PH-S6-O03 | Мониторинг здоровья (Prometheus): VRF-гистограммы, лаг якорей, /16 | P1 | Planned | ARCHITECT §10 |
| PH-S6-S04 | Fuzz агентского стека: `mcp_determinism`, ACP-codec, A2A lifecycle — при закрытых 4A/4B | P2 | Planned | ROADMAP §3 (Stage 6) |
| PH-S6-S05 | UI-audit: расширенный a11y + нагрузочное explorer backend — при закрытом 4B | P2 | Planned | ROADMAP §3 (Stage 6) |
| PH-S6-D06 | Erasure coding DHT (критерий возврата — ROADMAP §7) | P3 | Deferred | ROADMAP §7 |

## Stage 7 — Mainnet gate (ROADMAP §3)

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-S7-G01 | PHP-решение об активации mainnet (финальный аудит + регламент + план инцидентов) | P0 | Planned | G10 |
| PH-S7-G02 | Сжигание genesis key, генезис mainnet | P0 | Planned | наследие SCIP-0001 |
| PH-S7-G03 | Публичный отчёт готовности | P0 | Planned | ROADMAP §3 (Stage 7, приёмка) |

## Сквозные треки

| ID | Work item | P | Статус | Links |
|---|---|---|---|---|
| PH-T-SEC01 | THREAT_MODEL.md: сопровождение STRIDE + агентский контур | P1 | Planned | ARCHITECT §16; PH-S0-S07; [`THREAT_MODEL.md`](THREAT_MODEL.md); [`ph_threat`](../crates/ph_threat) |
| PH-T-DOC02 | ADR-дисциплина: архитектурное решение до кода; Supersedes-цепочки | P1 | Done | [docs/ADR/README.md](../docs/ADR/README.md) |
| PH-T-OPS03 | CI/CD, reproducible builds, кроссплатформенные артефакты | P1 | Planned | PH-S0-O08; [`ci.yml`](../.github/workflows/ci.yml); [`ci.md`](../docs/SPEC/ci.md) |
| PH-T-OPS04 | Метрики Prometheus в devnet/testnet (наследие strangecoin) | P2 | Planned | ARCHITECT §10 |

---

## Definition of Done по стейджам (критерии приёмки из ROADMAP §3)

**Stage 0:**
- [x] Спеки ревьюированы (ADR-PH-0001/0002/0003 + reviews)
- [x] Вероятностные оценки воспроизводимы скриптом (PH-S0-S06: `crates/ph_prob`)
- [x] Wire-формат заморожен (PH-S0-S04: `docs/SPEC/wire-format-v1.md`, векторы, `crates/ph_chain`)
- [x] UI-контур: `tokens.toml` v0 + идемпотентный Rust codegen + CI-гейт контраста (PH-S0-U01: `tools/design`, `crates/ph_design`)
- [x] UI-контур: карта экранов с источниками данных и состояниями (PH-S0-U02: `docs/SPEC/ui-screens-v0.md`, `crates/ph_ui_screens`)
- [x] UI-контур: i18n en/ru/zh с паритет-гейтом (PH-S0-U03: `tools/design/i18n`, `crates/ph_i18n`, `docs/SPEC/ui-i18n-v0.md`)
- [x] UI-контур: матрица критериев ADR-PH-0008 (PH-S0-U04: `crates/ph_ui_stack`, `docs/SPEC/ui-stack-criteria-matrix.md`)
- [x] UI-контур: QA/a11y/honesty-базлайн и гейты (PH-S0-U05: `crates/ph_ui_qa`, `docs/SPEC/ui-qa-baseline.md`)

**Stage 1:**
- [x] 100% property-тесты зелёные (PH-S1-C01: `crates/ph_crypto/tests/threshold_properties.rs`)
- [x] Бенчмарки уложены в SLO (ARCHITECT §7) — эталонный CI-раннер (`windows-latest`, MSVC 1.97.1, `bench-stage1-ci.json`): C01 1.1513 мс, C02 0.1854 мс, C04 n=16 1.5106 мс / n=64 2.6587 мс, см. `docs/SPEC/bench-stage1.md` v0.8
- [x] G8 (пересчёт агрегата из долей) покрыт тестом (PH-S1-C01: `tests/g8_aggregate_recompute.rs`)
- [x] ECC-аккумулятор: batch non-membership proof (PH-S1-C04)
- [x] Fuzz десериализации (PH-S1-S05, контур CI — PH-S0-O08)

**Stage 2:**
- [ ] Симуляция 100 узлов / 20% враждебных: атака на валидацию не воспроизводится
- [ ] Отключение drand: горизонт свидетелей из fallback без ручного вмешательства

**Stage 3:**
- [ ] Double-spend отвергается аккумулятором в 100% симуляций
- [ ] Snapshot sync < 60 с

**Stage 4:**
- [ ] LLM-агент: escrow → задача → settle только MCP-tools, без кастомного кода
- [ ] MCP: 3 узла — byte-identical `get_tx`; подпись верифицируется `mcp-cli`
- [ ] ACP: двойной settle / replay / timeout — reject по спецификации в property-тестах

**Stage 4A:**
- [ ] 3-агентная delegation-цепочка settle'ится e2e на devnet (50 узлов)
- [ ] Discovery по capability: p50 ≤ 2 с
- [ ] Replay / циклы / фейковые ENDORSE — reject 100%

**Stage 4B:**
- [ ] Все экраны проходят axe-core (WCAG AA); фиктивных значений нет (чек-лист AI-8)
- [ ] Delegation graph drill-down до escrow txid
- [ ] Lighthouse ≥ 90 (perf, a11y); i18n-паритет строк

**Stage 5:**
- [ ] Полный цикл slashing воспроизводится в тесте
- [ ] Якорь подтверждается мостом; промах > 2 подряд — алерт

**Stage 6:**
- [ ] Отчёт аудита без critical/high в консенсус-ядре
- [ ] TLA+: deadlock-состояний не найдено

**Stage 7:**
- [ ] Кворум PHP
- [ ] Публичный отчёт готовности

## Связь с документами

- [ROADMAP.md](ROADMAP.md) — план v2.1 (стейджи, KPI §6.1, deferred §7)
- [ARCHITECT.md](ARCHITECT.md) — архитектура v2.1 (§11–§16 — агентский стек; §15 — инварианты AI-1..AI-8)
- [../docs/ADR/](../docs/ADR/) — каталог решений ADR-PH-0001..0011 и amendments (ADR-PH-0010-amendment, -vrf, -ed25519; ADR-PH-0011 — WASM DNA)
