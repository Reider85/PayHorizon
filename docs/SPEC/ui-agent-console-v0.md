# PayHorizon — экран Agent console v0 (PH-S4B-U05)

> **Версия:** v0. **Статус:** стек-независимый экран, переиспользуемый DAG-компонент и витрина состояний реализованы (PH-S4B-U05); SPA-интеграция, data-adapter и реальные live-подписки — `Planned` до PH-S4B-U11/U12.
> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §12, §13, §14, §15; [ui-screens-v0.md](ui-screens-v0.md) §2.2, §3, §4; [ui-states-v0.md](ui-states-v0.md); [ui-i18n-v0.md](ui-i18n-v0.md); [tokens.toml v1](../../tools/design/tokens.toml); [ADR-PH-0005](../../docs/ADR/ADR-PH-0005-acp-v2.md), [ADR-PH-0006](../../docs/ADR/ADR-PH-0006-a2a-over-acp.md), [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md).
> **Honesty (AI-8, V-UI-02):** стек рендеринга не выбран (триггер PH-S4B-U11 не закрыт), PH-S4B-U12 не реализован. В автономном режиме все 4 блока находятся в `Unavailable` с тултипом-источником; в фикстурах нет ни одного числового значения — только плейсхолдеры источников.

## 1. Артефакты и кодген

Единый источник — [`crates/ph_ui_agent_console`](../../crates/ph_ui_agent_console). Генерация: `cargo run -p ph_ui_agent_console --bin gen_agent_console`; сверка: `-- --check` (блокирующий CI-гейт).

| Файл | Роль |
|---|---|
| [`tools/design/agent-console/agent-console.html`](../../tools/design/agent-console/agent-console.html) | экран: 4 блока, hash-роутинг, темы `?theme=dark\|light`, локали `?lang=en\|ru\|zh`, фикстуры `?state=<block>:<state>`, шаблоны всех 3 локалей × 7 состояний |
| [`tools/design/agent-console/agent-console.css`](../../tools/design/agent-console/agent-console.css) | только `var(--ph-*)`, линт `check_color_literals` |
| [`tools/design/agent-console/agent-console.js`](../../tools/design/agent-console/agent-console.js) | ванильный JS: DataState-рендер, ACP inspector, escrow timeline, MCP playground, проверка provenance и подписи `node_id`, подписки |
| [`tools/design/agent-console/dag.css`](../../tools/design/agent-console/dag.css), [`dag.js`](../../tools/design/agent-console/dag.js) | **переиспользуемый компонент A2A delegation DAG** (`window.PHDelegationDag`): фильтры agent/capability/status, подсветка depth ≤ 3, различие settle/timeout/reject, drill-down до `escrow_txid`, табличная альтернатива, keyboard-first |
| [`tools/design/agent-console/agent-console-states.html`](../../tools/design/agent-console/agent-console-states.html) | витрина 4 блоков × 7 состояний, обе темы |
| [`docs/SPEC/ui-agent-console-fixtures.json`](ui-agent-console-fixtures.json) | детерминированный манифест 168 скриншот-фикстур (PH-S4B-S10) |

## 2. Блоки, источники и интерактив

| Блок | Источник (PH-S0-U02) | Интерактив и honesty |
|---|---|---|
| `acp-inspector` | `txid`: `escrow_txid / settle_txid (ARCHITECT §12)`; `round`: `round подтверждения witness-ами` | диаграмма переходов `NEGOTIATED → TASKED → SETTLED \| REVOKED \| TIMEOUT` по ARCHITECT §12, история событий сессии с txid и round, фильтр по статусу, переход к `escrow_txid`; двойной `SETTLE` (AI-5) показывается как `REJECT / DOUBLE_SETTLE` (типизированный reject), не как ошибка интерфейса; неподтверждённый settle — `unavailable` |
| `delegation-graph` | `dht_key`: `a2a/card/{agent_id} (ARCHITECT §13)`; `txid`: `escrow_txid каждого хопа` | интерактивный DAG: фильтры agent/capability/status, подсветка `depth ≤ 3` (AI-6), визуальное различие `settle`/`timeout`/`reject`, drill-down узла до `escrow_txid` с provenance (критерий приёмки Stage 4B ROADMAP §3), табличная альтернатива; ацикличность и depth ≤ 3 проверяются до рендера; отсутствующая карточка — `unavailable`, не вымышленный агент |
| `escrow-timeline` | `txid`: `escrow_txid / settle_txid`; `round`: `round погашения хопа` | события создания (класс комитета `n=64`), witness-подтверждения, settle / timeout-возврата с txid и beacon-раундами; зум по хопам, фильтр по агенту, переход к witness-раунду; непогашенный хоп — `unavailable`, не нулевая сумма |
| `mcp-playground` | `txid`: `результаты get_tx / get_witness_proof (ARCHITECT §11)`; `dht_key`: `chain://tip \| chain://tx/{txid}` | выбор tool (`get_balance`, `get_nonce`, `get_tx`, `get_witness_proof`, `get_anchor_status`, `estimate_fee`, `call_dna`), ввод аргументов, вызов через адаптер; каждое значение с provenance и подписью `node_id` (AI-2 верифицируется клиентом); неподписанный или недоступный MCP — `UnavailableBadge`, не демонстрационные числа |

## 3. Роутинг и подписки

| Hash-маршрут | Фокус блока |
|---|---|
| `#/agent-console` | `agent-console` |
| `#/agent-console/session/{session_id}` | `agent-console.acp-inspector` |
| `#/agent-console/graph/{agent_id}` | `agent-console.delegation-graph` |
| `#/agent-console/escrow/{txid}` | `agent-console.escrow-timeline` |
| `#/agent-console/round/{round}` | `agent-console.escrow-timeline` |
| `#/agent-console/mcp/{tool}` | `agent-console.mcp-playground` |

Live-события из `ui-screens-v0.md` §3: `finalized` (`acp-inspector`, `delegation-graph`, WebSocket), `finalized`/`witness_round` (`escrow-timeline`, SSE); `mcp-playground` — без live. Подписка задаётся контрактом [`AgentConsoleAdapter`](../../crates/ph_ui_agent_console/src/lib.rs) через `window.__PH_AGENT_CONSOLE_ADAPTER__.subscribe`; при потере соединения блоки переходят в `Offline` (`data-stale="true"`). В автономном режиме подписок нет, события не эмулируются.

Контракт адаптера возвращает только `DataState<T>` из `ph_ui_states`; `Unavailable` не имеет поля значения на уровне типа. Модели `AcpPhase::can_transition_to`, `TypedReject`, `validate_delegation_graph` (AI-6) и `verify_mcp_response` (AI-2) задают типизированные инварианты клиента. JS-рендер дополнительно отклоняет любое значение без `source.kind` / `source.ref` и любой MCP-ответ без верифицированной подписи `node_id`.

## 4. i18n и доступность

Все локализуемые строки берутся из `tools/design/i18n/{en,ru,zh}/agent-console.toml` (28 ключей на локаль, грамматика `screen.block.element.state`) и встроены в шаблоны генератором; технические идентификаторы (`txid`, `round`, `n=64`, `ACP_NEGOTIATE`, `REJECT / DOUBLE_SETTLE`, `settle`/`timeout`/`reject`, `node_id`, имена MCP tools) не переводятся. Паритет проверяется `check_i18n_parity`.

Skip-link, видимый focus-ring через токен, `aria-current`, `aria-busy` на скелетоне, `role="alert"` на `ErrorBanner`, `tabindex="0"` + `aria-describedby` на `unavailable`-бейдже; интерактив DAG не ломает keyboard-навигацию: нативные `<select>` для фильтров, фокусируемые узлы SVG (`Tab`, стрелки, `Enter`/`Space` для drill-down до `escrow_txid`), сохранение/восстановление фокуса при hash-роутинге, табличная альтернатива графа для screen readers (фундамент PH-S4B-U08). Контраст ≥ 4.5:1 обеспечивается токенами v1 (`check_contrast`).

## 5. Definition of Done (PH-S4B-U05)

- [x] Четыре блока из `ui-screens-v0.md` §2.2, все 7 состояний через `DataState` + `ValueWithSource`, provenance у каждого значения.
- [x] ACP inspector: lifecycle-диаграмма ARCHITECT §12, история событий с txid, typed reject (`DOUBLE_SETTLE` / AI-5) как reject-событие, не UI-ошибка.
- [x] Переиспользуемый DAG-компонент: фильтры agent/capability/status, depth ≤ 3, различие settle/timeout/reject, drill-down до `escrow_txid`, keyboard-навигация.
- [x] Escrow timeline: создание n=64, witness-подтверждение, settle/timeout-возврат с txid и beacon-раундами.
- [x] MCP playground: выбор tool/аргументы через адаптер, provenance каждого значения, проверка подписи `node_id` (AI-2), `UnavailableBadge` при недоступном MCP.
- [x] i18n en/ru/zh из одного контура; скриншот-фикстуры 168 комбинаций и манифест для PH-S4B-S10.
- [x] Блокирующие CI-гейты `gen_agent_console --check` и линт литеральных цветов.
- [ ] SPA-интеграция по выбранному в U11 стеку, реальный data-adapter U12 и живые WebSocket/SSE-события — `Planned`.

Каталог фикстур: `tools/design/agent-console/agent-console.html?theme={theme}&lang={locale}&state={block}:{state}` ( `{theme}` ∈ dark/light, `{locale}` ∈ en/ru/zh ).
