# PayHorizon — экран Explorer v0 (PH-S4B-U04)

> **Версия:** v0. **Статус:** стек-независимый экран и витрина состояний реализованы (PH-S4B-U04); SPA-интеграция, data-adapter и реальные live-подписки — `Planned` до PH-S4B-U11/U12.
> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14; [ui-screens-v0.md](ui-screens-v0.md) §2.1, §3, §4; [ui-states-v0.md](ui-states-v0.md); [ui-i18n-v0.md](ui-i18n-v0.md); [tokens.toml v1](../../tools/design/tokens.toml); [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md).
> **Honesty (AI-8, V-UI-02):** стек рендеринга не выбран (триггер PH-S4B-U11 не закрыт), PH-S4B-U12 не реализован. В автономном режиме все 5 блоков находятся в `Unavailable` с тултипом-источником; в фикстурах нет ни одного числового значения — только плейсхолдеры источников.

## 1. Артефакты и кодген

Единый источник — [`crates/ph_ui_explorer`](../../crates/ph_ui_explorer). Генерация: `cargo run -p ph_ui_explorer --bin gen_explorer`; сверка: `-- --check` (блокирующий CI-гейт).

| Файл | Роль |
|---|---|
| [`tools/design/explorer/explorer.html`](../../tools/design/explorer/explorer.html) | экран: 5 блоков, hash-роутинг, темы `?theme=dark\|light`, локали `?lang=en\|ru\|zh`, фикстуры `?state=<block>:<state>`, шаблоны всех 3 локалей × 7 состояний |
| [`tools/design/explorer/explorer.css`](../../tools/design/explorer/explorer.css) | только `var(--ph-*)`, линт `check_color_literals` |
| [`tools/design/explorer/explorer.js`](../../tools/design/explorer/explorer.js) | ванильный JS (не выбор стека): роутинг, keyboard-first, canvas DHT, рендер по `DataState`, проверка provenance, подписки |
| [`tools/design/explorer/explorer-states.html`](../../tools/design/explorer/explorer-states.html) | витрина 5 блоков × 7 состояний, обе темы |
| [`docs/SPEC/ui-explorer-fixtures.json`](ui-explorer-fixtures.json) | детерминированный манифест 210 скриншот-фикстур (PH-S4B-S10) |

## 2. Блоки, источники и интерактив

| Блок | Источник (PH-S0-U02) | Интерактив и honesty |
|---|---|---|
| `dht-map` | `dht_key`: `dht://buckets/{prefix}/peers` (proposal) | canvas 2D: zoom/pan, выделение узла, фильтр /16, клавиатура (стрелки/`+`/`-`/Enter); недоступные ведра — `unavailable` + перечень источников, не пустая карта и не «0 узлов» |
| `source-chain-browser` | `dht_key`: `chain://agent/{addr}`; `txid` записей | линейный список подписанных записей, навигация по записям, проверка подписи, признак форка/эквивокации только от источника; непроиндексированная цепочка — `unavailable` |
| `witness-rounds` | `round`: `round + get_witness_proof(txid)` | beacon-источник (`drand round` / `fallback`), число долей, статус порога `t = floor(2n/3)+1`, фильтр по классу n=16/64, drill-down к txid и BLS-агрегату; нет proof — `unavailable`, не «0 подписей» |
| `anchors` | `anchor_id` (BTC OP_RETURN / ETH calldata); `round`: `get_anchor_status(round)` | последние чекпоинты (round, внешний txid/anchor_id, lag), фильтр BTC/ETH, merkle-путь, ссылка на внешний эксплорер по реальному `anchor_id`; нет якоря — `unavailable` |
| `tx-agent-detail` | `txid`: `get_tx(txid)`; `dht_key`: `chain://agent/{addr}` | tx detail: три уровня финальности (локальная / вероятностная по агрегату / детерминированная по якорю), BLS-агрегат, класс комитета (n=16/64), witness-комитет; agent detail: source chain, балансы, карточка A2A (Stage 4A); неизвестный txid — `unavailable` |

## 3. Роутинг и подписки

| Hash-маршрут | Фокус блока |
|---|---|
| `#/explorer` | `explorer` |
| `#/explorer/tx/{txid}` | `explorer.tx-agent-detail` |
| `#/explorer/agent/{addr}` | `explorer.source-chain-browser` |
| `#/explorer/round/{round}` | `explorer.witness-rounds` |
| `#/explorer/anchor/{anchor_id}` | `explorer.anchors` |

Live-события из `ui-screens-v0.md` §3: `finalized` (`source-chain-browser`, `tx-agent-detail`), `witness_round` (`witness-rounds`), `anchor` (`anchors`); `dht-map` — без live. Подписка задаётся контрактом [`ExplorerAdapter`](../../crates/ph_ui_explorer/src/lib.rs) через `window.__PH_EXPLORER_ADAPTER__.subscribe`; при потере соединения блоки переходят в `Offline` (`data-stale="true"`). В автономном режиме подписок нет, события не эмулируются.

Контракт адаптера возвращает только `DataState<T>` из `ph_ui_states`; `Unavailable` не имеет поля значения на уровне типа. JS-рендер дополнительно отклоняет любое значение без `source.kind` / `source.ref`.

## 4. i18n и доступность

Все локализуемые строки берутся из `tools/design/i18n/{en,ru,zh}/explorer.toml` (35 ключей на локаль, грамматика `screen.block.element.state`) и встроены в шаблоны генератором; технические идентификаторы (txid, round, anchor_id, `n=16/64`, `drand`, `BTC`/`ETH`, `BLS`) не переводятся. Паритет проверяется `check_i18n_parity`.

Skip-link, видимый focus-ring через токен, `aria-current`, `aria-busy` на скелетоне, `role="alert"` на `ErrorBanner`, `tabindex="0"` + `aria-describedby` на `unavailable`-бейдже, клавиатурный доступ к canvas и строкам drill-down. Контраст ≥ 4.5:1 обеспечивается токенами v1 (`check_contrast`).

## 5. Definition of Done (PH-S4B-U04)

- [x] Пять блоков из `ui-screens-v0.md` §2.1, все 7 состояний через `DataState` + `ValueWithSource`, provenance у каждого значения.
- [x] Интерактив: canvas DHT (zoom/pan/выделение), source chain, witness-раунды, якоря BTC/ETH, tx/agent detail, hash-роутинг и drill-down.
- [x] i18n en/ru/zh из одного контура; скриншот-фикстуры 210 комбинаций и манифест для PH-S4B-S10.
- [x] Блокирующий CI-гейт `gen_explorer --check` и линт литеральных цветов.
- [ ] SPA-интеграция по выбранному в U11 стеку, реальный data-adapter U12 и живые SSE/WebSocket-события — `Planned`.

Каталог фикстур: `tools/design/explorer/explorer.html?theme={theme}&lang={locale}&state={block}:{state}` ( `{theme}` ∈ dark/light, `{locale}` ∈ en/ru/zh ).
