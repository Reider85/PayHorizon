# PayHorizon — карта экранов v0 (PH-S0-U02)

> **Версия:** v0. **Статус:** Stage 0 — реализовано (PH-S0-U02).
> **Сгенерировано:** `cargo run -p ph_ui_screens` из [`crates/ph_ui_screens`](../../crates/ph_ui_screens). Не редактировать вручную.
> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §10, §11, §12, §13, §14, §15; [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md), [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), [ADR-PH-0009](../../docs/ADR/ADR-PH-0009-agent-key-isolation.md); [промпт PH-S0-U02](../../analytics/prompt-stage0.md).
> **Honesty:** это карта данных, а не макеты; стек рендеринга не выбран (ADR-PH-0008 отложен). Имена метрик Prometheus и шаблоны DHT-ключей, не зафиксированные в ARCHITECT/ADR, помечены `proposal`.
> **AI-8:** каждое значение несёт источник (`txid` / `round` / `anchor_id` / метрика Prometheus / DHT-ключ); недоступные данные — `unavailable`-бейдж, не заглушка и не «0».

## 1. Единый источник и модель

| Артефакт | Роль | Правило |
|---|---|---|
| [`crates/ph_ui_screens`](../../crates/ph_ui_screens) | типизированная модель экранов, блоков, источников и команд | редактируется вручную |
| [`ui-screens-v0.md`](ui-screens-v0.md) | детерминированная проекция модели | генерируется, ручные правки запрещены; `--check` в CI |
| [`tools/design/tokens.toml`](../../tools/design/tokens.toml) | дизайн-токены (PH-S0-U01) | состояние данных `unavailable` определено в `color.*.data_state` |

**Типы источников** (промпт PH-S0-U02):

| Тип | Что идентифицирует | Пример |
|---|---|---|
| `txid` | транзакцию или запись source chain | `get_tx(txid)` (ARCHITECT §11) |
| `round` | witness/beacon-раунд | `get_anchor_status(round)` (ARCHITECT §11) |
| `anchor_id` | якорь в BTC OP_RETURN / ETH calldata | `anchor_id` (ARCHITECT §3 L5) |
| `prometheus_metric` | метрику здоровья сети | `ph_anchor_lag_seconds` (proposal, ARCHITECT §10) |
| `dht_key` | запись в DHT | `a2a/card/{agent_id}` (ARCHITECT §13) |

**Состояния данных** (все обязательны для каждого блока):

| Состояние | Отображение |
|---|---|
| `loading` | skeleton |
| `empty` | явное сообщение «нет данных» |
| `partial` | загруженная часть + unavailable-бейдж на остатке |
| `error` | сообщение об ошибке и повтор запроса |
| `offline` | баннер офлайна, последнее значение с источником |
| `unavailable` | бейдж «unavailable», никакого значения и никакой заглушки |

## 2. Экран → блок → источник → состояния

### 2.1 Explorer (`explorer`)

Назначение: карта DHT, source chain, witness-раунды, якоря BTC/ETH, tx/agent detail.

| Блок | Источник значения | Состояния | Интерактив | Live | Honesty |
|---|---|---|---|---|---|
| Карта DHT (`dht-map`) | `dht_key`: `dht://buckets/{prefix}/peers` (proposal) | empty · error · loading · offline · partial · unavailable | зум/панорама; фильтр по /16; drill-down до узла | — | недоступные ведра — unavailable-бейдж, не пустая карта и не нулевой счётчик |
| Source chain браузер (`source-chain-browser`) | `dht_key`: `chain://agent/{addr}`; `txid`: `txid каждой записи цепочки` | empty · error · loading · offline · partial · unavailable | выбор агента; переход к записи; проверка подписи | SSE: finalized | непроиндексированная цепочка — unavailable-бейдж, а не пустая цепочка |
| Witness-раунды (`witness-rounds`) | `round`: `round + get_witness_proof(txid) (ARCHITECT §11)` | empty · error · loading · offline · partial · unavailable | фильтр по классу комитета; переход к txid; просмотр BLS-агрегата | SSE: witness_round | отсутствующий proof — unavailable-бейдж, не «0 подписей» |
| Якоря BTC/ETH (`anchors`) | `anchor_id`: `anchor_id (BTC OP_RETURN / ETH calldata)`; `round`: `get_anchor_status(round) (ARCHITECT §11)` | empty · error · loading · offline · partial · unavailable | фильтр по сети; merkle-путь; переход к чекпоинту | SSE: anchor | незаякоренный чекпоинт — unavailable-бейдж, не фиктивный anchor_id |
| Tx / agent detail (`tx-agent-detail`) | `txid`: `get_tx(txid) (ARCHITECT §11)`; `dht_key`: `chain://agent/{addr}` | empty · error · loading · offline · partial · unavailable | копировать txid; открыть агента; перейти к якорю | SSE: finalized | неизвестный txid — unavailable-бейдж, не заглушка с нулями |

### 2.2 Agent console (`agent-console`)

Назначение: ACP inspector, A2A delegation graph, escrow timeline, MCP playground.

| Блок | Источник значения | Состояния | Интерактив | Live | Honesty |
|---|---|---|---|---|---|
| ACP inspector (`acp-inspector`) | `txid`: `escrow_txid / settle_txid (ARCHITECT §12)`; `round`: `round подтверждения witness-ами` | empty · error · loading · offline · partial · unavailable | lifecycle NEGOTIATED → TASKED → SETTLED | REVOKED | TIMEOUT; фильтр по статусу; переход к escrow txid; показать typed reject | WebSocket: finalized | неподтверждённый settle — unavailable-бейдж, не SETTLED по умолчанию |
| A2A delegation graph (`delegation-graph`) | `dht_key`: `a2a/card/{agent_id} (ARCHITECT §13)`; `txid`: `escrow_txid каждого хопа` | empty · error · loading · offline · partial · unavailable | интерактивный DAG; фильтры agent/capability/status; drill-down до escrow txid; контроль depth ≤ 3 | WebSocket: finalized | отсутствующая карточка — unavailable-бейдж, не вымышленный агент |
| Escrow timeline (`escrow-timeline`) | `txid`: `escrow_txid / settle_txid`; `round`: `round погашения хопа` | empty · error · loading · offline · partial · unavailable | зум по хопам; переход к witness-раунду; фильтр по агенту | SSE: finalized, witness_round | непогашенный хоп — unavailable-бейдж, не нулевая сумма |
| MCP playground (`mcp-playground`) | `txid`: `результаты get_tx / get_witness_proof (ARCHITECT §11)`; `dht_key`: `chain://tip | chain://tx/{txid}` | empty · error · loading · offline · partial · unavailable | выбор tool; ввод аргументов; проверка подписи node_id | — | неподписанный или недоступный ответ — unavailable-бейдж, не демонстрационные числа |

### 2.3 Wallet (`wallet`)

Назначение: балансы, witness-fee отчёт, agent-ключи (создание/ротация).

| Блок | Источник значения | Состояния | Интерактив | Live | Honesty |
|---|---|---|---|---|---|
| Балансы (`balances`) | `txid`: `записи source chain агента`; `round`: `round snapshot-чекпоинта` | empty · error · loading · offline · partial · unavailable | выбор агента; переход к записи; обновление snapshot | SSE: finalized | несинхронизированный баланс — unavailable-бейдж, не «0» |
| Witness-fee отчёт (`witness-fee-report`) | `txid`: `txid операций с fee`; `round`: `round списания fee-split 50/30/20` | empty · error · loading · offline · partial · unavailable | фильтр по периоду; детализация fee-split; экспорт txid | — | незагруженный отчёт — unavailable-бейдж, не фиктивная сумма fee |
| Agent-ключи (создание/ротация) (`agent-keys`) | `dht_key`: `a2a/card/{agent_id} после ротации (ADR-PH-0009)` | empty · error · loading · offline · partial · unavailable | создать ключ; ротировать ключ; сравнить карточку | — | недоступный keystore — unavailable-бейдж, не «ключ по умолчанию» |

### 2.4 Network health (`network-health`)

Назначение: гистограммы VRF, порог с 1-й попытки, лаг якорей, концентрация /16 (ARCHITECT §10).

| Блок | Источник значения | Состояния | Интерактив | Live | Honesty |
|---|---|---|---|---|---|
| Гистограммы VRF (ARCHITECT §10) (`vrf-histograms`) | `prometheus_metric`: `ph_vrf_output_histogram{epoch}` (proposal) | empty · error · loading · offline · partial · unavailable | выбор эпохи; подсветка аномальной концентрации | — | нет метрики — unavailable-бейдж, не нулевая гистограмма |
| Доля раундов с порогом с 1-й попытки (`first-attempt-threshold`) | `prometheus_metric`: `ph_witness_round_first_attempt_ratio` (proposal) | empty · error · loading · offline · partial · unavailable | выбор эпохи; порог цели > 99% (ARCHITECT §10) | — | нет метрики — unavailable-бейдж, не «100%» по умолчанию |
| Лаг якорей BTC/ETH (`anchor-lag`) | `prometheus_metric`: `ph_anchor_lag_seconds` (proposal) | empty · error · loading · offline · partial · unavailable | выбор сети; алерт при 2 пропусках подряд | — | нет метрики — unavailable-бейдж, не «0 секунд» |
| Концентрация слотов по /16-подсетям (`slot-concentration-16`) | `prometheus_metric`: `ph_witness_slot_per16_concentration` (proposal) | empty · error · loading · offline · partial · unavailable | сортировка по доле; drill-down до узлов | — | нет метрики — unavailable-бейдж, не пустой список подсетей |

## 3. Live-обновления (SSE/WebSocket)

События — из `subscribe_events` ARCHITECT §11: `finalized`, `anchor`, `witness_round`. Транспорт выбирается на входе в Stage 4B (ADR-PH-0008); здесь зафиксированы только подписки блоков.

| Экран | Блок | Транспорт | События |
|---|---|---|---|
| Explorer | `source-chain-browser` | SSE | finalized |
| Explorer | `witness-rounds` | SSE | witness_round |
| Explorer | `anchors` | SSE | anchor |
| Explorer | `tx-agent-detail` | SSE | finalized |
| Agent console | `acp-inspector` | WebSocket | finalized |
| Agent console | `delegation-graph` | WebSocket | finalized |
| Agent console | `escrow-timeline` | SSE | finalized, witness_round |
| Wallet | `balances` | SSE | finalized |

## 4. Командная палитра (⌘K) и keyboard-first

Все команды доступны из палитры ⌘K; каждая имеет клавиатурный путь и цель — экран или блок экрана. Навигация keyboard-first — требование, а не улучшение (ARCHITECT §14).

### Explorer (`explorer`)

| Команда | Цель | Клавиатурный путь |
|---|---|---|
| Открыть txid (`explorer.open-tx`) | `explorer.tx-agent-detail` | ⌘K → Explorer → Открыть txid |
| Открыть агента (`explorer.open-agent`) | `explorer.source-chain-browser` | ⌘K → Explorer → Открыть агента |
| Показать якоря (`explorer.anchors`) | `explorer.anchors` | ⌘K → Explorer → Показать якоря |

### Agent console (`agent-console`)

| Команда | Цель | Клавиатурный путь |
|---|---|---|
| Открыть ACP-сессию (`agent.inspector`) | `agent-console.acp-inspector` | ⌘K → Agent console → Открыть ACP-сессию |
| Показать delegation graph (`agent.graph`) | `agent-console.delegation-graph` | ⌘K → Agent console → Показать delegation graph |
| Перейти к escrow txid (`agent.escrow`) | `agent-console.escrow-timeline` | ⌘K → Agent console → Перейти к escrow txid |

### Wallet (`wallet`)

| Команда | Цель | Клавиатурный путь |
|---|---|---|
| Балансы (`wallet.balances`) | `wallet.balances` | ⌘K → Wallet → Балансы |
| Witness-fee отчёт (`wallet.fee`) | `wallet.witness-fee-report` | ⌘K → Wallet → Witness-fee отчёт |
| Ротировать agent-ключ (`wallet.rotate-key`) | `wallet.agent-keys` | ⌘K → Wallet → Ротировать agent-ключ |

### Network health (`network-health`)

| Команда | Цель | Клавиатурный путь |
|---|---|---|
| VRF-гистограммы (`health.vrf`) | `network-health.vrf-histograms` | ⌘K → Network health → VRF-гистограммы |
| Порог с 1-й попытки (`health.threshold`) | `network-health.first-attempt-threshold` | ⌘K → Network health → Порог с 1-й попытки |
| Лаг якорей (`health.anchor-lag`) | `network-health.anchor-lag` | ⌘K → Network health → Лаг якорей |

## 5. Honesty-чек-лист (AI-8, V-UI-02)

- [ ] Каждое числовое значение несёт источник: `txid`, `round`, `anchor_id`, метрику Prometheus или DHT-ключ.
- [ ] Недоступные данные показаны `unavailable`-бейджем, не заглушкой и не «0».
- [ ] Фиктивных значений нет (V-UI-02); proposal-метрики помечены как proposal.
- [ ] Каждый блок реализует все шесть состояний: loading, empty, partial, error, offline, unavailable.
- [ ] A11y-гейт axe-core (V-UI-01) и контраст ≥ 4.5:1 — по PH-S0-U01/U05.

## 6. Внеscope и связи

- Вне scope: макеты и выбор rendering-стека (ADR-PH-0008), реальные ключи и живые значения, i18n-строки (PH-S0-U03), QA-гейты (PH-S0-U05).
- PH-S0-U01 — токены и состояния данных; PH-S0-U03 — i18n en/ru/zh по блокам этой карты; PH-S0-U04 — матрица критериев стека; PH-S0-U05 — QA/a11y-базлайн.
- PH-S4B-U04..U08 — реализация экранов после выбора стека; PH-S0-O08 — CI-гейт сгенерированных файлов.
