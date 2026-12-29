# PayHorizon — слой интерактивности v0 (PH-S4B-U08)

> **Версия:** v0. **Статус:** стек-независимый слой реализован (PH-S4B-U08); интеграция в web-SPA по выбранному в PH-S4B-U11 стеку, реальные SSE/WebSocket-транспорты (Stage 4) и PNG-базлайны / axe-core / Lighthouse (PH-S4B-S10) — `Planned`.
> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14, §15 (AI-8); [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md); [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md); [ui-screens-v0.md](ui-screens-v0.md) §3, §4; [ui-states-v0.md](ui-states-v0.md); [ui-adapter-v0.md](ui-adapter-v0.md) §6, §7; [ui-qa-baseline.md](ui-qa-baseline.md); [tokens.toml v1](../../tools/design/tokens.toml).
> **Honesty (AI-8, V-UI-02):** без адаптера палитра, поиск и live-статус находятся в `Unavailable` с обязательным источником (`txid` / `round` / `anchor_id` / `dht_key` / `network.connection`); ни одного фиктивного значения, «0» или «стухшей» даты. Штамп последнего обновления формируется только из `Provenance` события адаптера, без wall-clock в чистом ядре.

## 1. Артефакты и кодген

Единый источник — [`crates/ph_ui_interactivity`](../../crates/ph_ui_interactivity). Генерация: `cargo run -p ph_ui_interactivity --bin gen_interactivity`; сверка: `-- --check` (блокирующий CI-гейт).

| Файл | Роль |
|---|---|
| [`tools/design/interactivity/palette.css`](../../tools/design/interactivity/palette.css) | только `var(--ph-*)` из tokens v1: оверлей, палитра, легенда, live-статус, видимый focus-ring `--ph-color-component-button-focus-ring`, `prefers-reduced-motion` |
| [`tools/design/interactivity/palette.js`](../../tools/design/interactivity/palette.js) | ванильный JS: `Mod+K`, focus trap/restore, legend `?`, repeat last, тема/локаль, поиск через адаптер с рендером всех 7 `DataState` |
| [`tools/design/interactivity/live.js`](../../tools/design/interactivity/live.js) | подписки `finalized` / `anchor` / `witness_round`, reconnect с экспоненциальной задержкой, `OfflineBanner`, инкрементальные патчи, деградация частоты, штамп с provenance |
| [`tools/design/interactivity/interactivity.html`](../../tools/design/interactivity/interactivity.html) | хост-страница: 4 экрана, 16 блоков из `ui-screens-v0.md`, палитра, легенда, live-статус; без адаптера всё `Unavailable` |
| [`tools/design/interactivity/interactivity-states.html`](../../tools/design/interactivity/interactivity-states.html) | витрина состояний палитры и live-статуса в обеих темах |
| [`docs/SPEC/ui-interactivity-v0.md`](docs/SPEC/ui-interactivity-v0.md) | эта спека |
| [`docs/SPEC/ui-interactivity-fixtures.json`](ui-interactivity-fixtures.json) | детерминированный манифест скриншот-фикстур (PH-S4B-S10) |

## 2. Командная палитра (`Mod+K`)

23 пункта из единой модели: 4 экрана (`Alt+1..4`), 12 команд из `ph_ui_screens` §4 (цели резолвятся через `resolve_target`), 3 поисковые цели (`tx:` → `explorer.tx-agent-detail` / `txid`, `agent:` → `explorer.source-chain-browser` / `dht_key`, `anchor:` → `explorer.anchors` / `anchor_id`), 4 действия (смена темы, смена локали, repeat last command, легенда `?`). Фильтрация детерминирована по локализованному заголовку, id, цели, группе и shortcut.

Поиск выполняется **только через адаптер** (`DataSource<&str, String>` / `PayHorizonAdapter::fetch_string`) и возвращает `DataState<T>` из `ph_ui_states`; каждый результат проверяется на `Provenance` (непустые `kind`/`ref`, разрешённый для блока тип источника и согласованность метки `mock://`). При отсутствии адаптера, ошибке или невалидной provenance палитра показывает `UnavailableBadge` с тултипом-источником — без подстановки «0» или прошлого значения.

## 3. Keyboard-first и a11y

Полная навигация без мыши на всех 4 экранах: видимый focus-ring через `--ph-color-component-button-focus-ring`, skip-links `#explorer-main`, `#agent-console-main`, `#wallet-main`, `#network-health-main`, порядок фокуса, `Tab`/`Shift+Tab` с циклической ловушкой внутри оверлеев, restore фокуса на элемент-триггер после `Escape`/закрытия, легенда горячих клавиш по `?`. Палитра — `role="dialog"` + `aria-modal="true"` + `aria-labelledby`, поле — `role="combobox"` + `aria-controls` + `aria-activedescendant`, пункты — `role="listbox"`/`role="option"` с `aria-selected`, announcements через `aria-live="polite"`; легенда — таблица `<th scope="col">`. DAG (`dag.js`) и canvas DHT (`explorer.js`) из U04/U05 уже управляются с клавиатуры и не конфликтуют с hotkeys слоя. Технические идентификаторы (`⌘K`, `txid`, `SSE`, имена хостов) не переводятся; все локализуемые строки — из единственного источника `tools/design/i18n/{en,ru,zh}/ui.toml` (`ph_i18n`, паритет проверяется `check_i18n_parity` и `i18n::validate`, PH-S4B-U09). axe-core (WCAG AA) и Lighthouse ≥ 90 — блокирующие гейты PH-S4B-S10 (`Planned`).

## 4. Live-обновления, reconnect и инкрементальность

Подписки адаптера на `anchor, finalized, witness_round` (строго `ALLOWED_EVENTS` из `ph_ui_screens` §3) через `SubscriptionManager`. При обрыве: `OfflineBanner`, затронутые блоки переходят в `DataState::Offline`, штамп последнего обновления помечается как `stale` (никогда — «стухшие» данные без пометки). Reconnect с детерминированным экспоненциальным backoff `500 → 1000 → … → 30000 мс` (6 попыток, без wall-clock и float в чистом ядре); после восстановления блоки получают действие `reload`, а не молчаливое продолжение. Штамп последнего обновления обязательно несёт `Provenance` события (`txid`/`round`/`anchor_id`/`dht_key`/`prometheus_metric`); без события — `unavailable`.

**Инкрементальность и деградация:** патч адресуется конкретному `DataSourceId` (`[data-block-slot]`), полная перерисовка экрана не выполняется; `coalesce` оставляет по одному патчу на блок, `flush` ограничивает сброс 8 патчами (деградация частоты на слабом железе, не блокировка UI). Переполнение не теряется молча: до 32 блоков помечаются `data-live-deferred="true"` / `partial`, остальное остаётся в `offline` с источником. Реальные SSE/WebSocket-транспорты — `Planned` (Stage 4, `ph_ui_adapter::Transport`).

## 5. Definition of Done (PH-S4B-U08)

- [x] Командная палитра `Mod+K`: 4 экрана, 12 команд, поиск tx/agent/anchor через адаптер с `DataState`, смена темы/локали, repeat last command; a11y-инварианты `role="dialog"`/`aria-modal`/listbox/focus trap/restore.
- [x] Keyboard-first: порядок фокуса, видимый focus-ring токена, легенда `?`, skip-links на все 4 экрана, клавиатурный контроль DAG и DHT-карты (из U04/U05), возврат фокуса после оверлеев.
- [x] Live-подписки на `anchor, finalized, witness_round`, reconnect с экспоненциальной задержкой, `OfflineBanner` + переход блоков в `Offline`, штамп последнего обновления с provenance.
- [x] Инкрементальные апдейты без полной перерисовки, коалесцинг и деградация частоты (≤ 8 патчей за сброс).
- [x] Блокирующие CI-гейты `gen_interactivity --check`, `check_color_literals`, `ph_ci::validate_interactivity_gates`; манифест фикстур для PH-S4B-S10.
- [ ] Интеграция палитры и hotkey-слоя в web-SPA выбранного стека (PH-S4B-U11), реальные SSE/WebSocket (Stage 4), axe-core/Lighthouse/PNG-базлайны (PH-S4B-S10) — `Planned`.

