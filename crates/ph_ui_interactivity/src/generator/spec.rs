//! Спека `docs/SPEC/ui-interactivity-v0.md` и манифест скриншот-фикстур.

use std::fmt::Write as _;

use crate::generator::json_string;
use crate::{
    DOC_VERSION, FOCUS_RING_TOKEN, GENERATED_NOTICE, HELP_SHORTCUT, INTERACTIVITY_DIR,
    INTERACTIVITY_HTML_PATH, INTERACTIVITY_STATES_HTML_PATH, LIVE_JS_PATH, LOCALES,
    MAX_BACKOFF_ATTEMPTS, MAX_DEFERRED_PATCHES, MAX_PATCHES_PER_FLUSH, PALETTE_CSS_PATH,
    PALETTE_EVENTS, PALETTE_JS_PATH, PALETTE_SHORTCUT, SPEC_PATH, STATE_IDS, THEMES, WORK_ITEM,
};

/// Спека слоя интерактивности `docs/SPEC/ui-interactivity-v0.md`.
pub fn spec_markdown() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# PayHorizon — слой интерактивности v0 ({WORK_ITEM})");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** стек-независимый слой реализован ({WORK_ITEM}); интеграция в web-SPA по выбранному в PH-S4B-U11 стеку, реальные SSE/WebSocket-транспорты (Stage 4) и PNG-базлайны / axe-core / Lighthouse (PH-S4B-S10) — `Planned`."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14, §15 (AI-8); [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md); [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md); [ui-screens-v0.md](ui-screens-v0.md) §3, §4; [ui-states-v0.md](ui-states-v0.md); [ui-adapter-v0.md](ui-adapter-v0.md) §6, §7; [ui-qa-baseline.md](ui-qa-baseline.md); [tokens.toml v1](../../tools/design/tokens.toml)."
    );
    let _ = writeln!(
        out,
        "> **Honesty (AI-8, V-UI-02):** без адаптера палитра, поиск и live-статус находятся в `Unavailable` с обязательным источником (`txid` / `round` / `anchor_id` / `dht_key` / `network.connection`); ни одного фиктивного значения, «0» или «стухшей» даты. Штамп последнего обновления формируется только из `Provenance` события адаптера, без wall-clock в чистом ядре."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 1. Артефакты и кодген");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Единый источник — [`crates/ph_ui_interactivity`](../../crates/ph_ui_interactivity). Генерация: `cargo run -p ph_ui_interactivity --bin gen_interactivity`; сверка: `-- --check` (блокирующий CI-гейт)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Файл | Роль |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(
        out,
        "| [`{PALETTE_CSS_PATH}`](../../{PALETTE_CSS_PATH}) | только `var(--ph-*)` из tokens v1: оверлей, палитра, легенда, live-статус, видимый focus-ring `{FOCUS_RING_TOKEN}`, `prefers-reduced-motion` |"
    );
    let _ = writeln!(
        out,
        "| [`{PALETTE_JS_PATH}`](../../{PALETTE_JS_PATH}) | ванильный JS: `{PALETTE_SHORTCUT}`, focus trap/restore, legend `{HELP_SHORTCUT}`, repeat last, тема/локаль, поиск через адаптер с рендером всех 7 `DataState` |"
    );
    let _ = writeln!(
        out,
        "| [`{LIVE_JS_PATH}`](../../{LIVE_JS_PATH}) | подписки `finalized` / `anchor` / `witness_round`, reconnect с экспоненциальной задержкой, `OfflineBanner`, инкрементальные патчи, деградация частоты, штамп с provenance |"
    );
    let _ = writeln!(
        out,
        "| [`{INTERACTIVITY_HTML_PATH}`](../../{INTERACTIVITY_HTML_PATH}) | хост-страница: 4 экрана, 16 блоков из `ui-screens-v0.md`, палитра, легенда, live-статус; без адаптера всё `Unavailable` |"
    );
    let _ = writeln!(
        out,
        "| [`{INTERACTIVITY_STATES_HTML_PATH}`](../../{INTERACTIVITY_STATES_HTML_PATH}) | витрина состояний палитры и live-статуса в обеих темах |"
    );
    let _ = writeln!(out, "| [`{SPEC_PATH}`]({SPEC_PATH}) | эта спека |");
    let _ = writeln!(
        out,
        "| [`docs/SPEC/ui-interactivity-fixtures.json`](ui-interactivity-fixtures.json) | детерминированный манифест скриншот-фикстур (PH-S4B-S10) |"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 2. Командная палитра (`{PALETTE_SHORTCUT}`)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "23 пункта из единой модели: 4 экрана (`Alt+1..4`), 12 команд из `ph_ui_screens` §4 (цели резолвятся через `resolve_target`), 3 поисковые цели (`tx:` → `explorer.tx-agent-detail` / `txid`, `agent:` → `explorer.source-chain-browser` / `dht_key`, `anchor:` → `explorer.anchors` / `anchor_id`), 4 действия (смена темы, смена локали, repeat last command, легенда `{HELP_SHORTCUT}`). Фильтрация детерминирована по локализованному заголовку, id, цели, группе и shortcut."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Поиск выполняется **только через адаптер** (`DataSource<&str, String>` / `PayHorizonAdapter::fetch_string`) и возвращает `DataState<T>` из `ph_ui_states`; каждый результат проверяется на `Provenance` (непустые `kind`/`ref`, разрешённый для блока тип источника и согласованность метки `mock://`). При отсутствии адаптера, ошибке или невалидной provenance палитра показывает `UnavailableBadge` с тултипом-источником — без подстановки «0» или прошлого значения."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 3. Keyboard-first и a11y");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Полная навигация без мыши на всех 4 экранах: видимый focus-ring через `{FOCUS_RING_TOKEN}`, skip-links `#explorer-main`, `#agent-console-main`, `#wallet-main`, `#network-health-main`, порядок фокуса, `Tab`/`Shift+Tab` с циклической ловушкой внутри оверлеев, restore фокуса на элемент-триггер после `Escape`/закрытия, легенда горячих клавиш по `{HELP_SHORTCUT}`. Палитра — `role=\"dialog\"` + `aria-modal=\"true\"` + `aria-labelledby`, поле — `role=\"combobox\"` + `aria-controls` + `aria-activedescendant`, пункты — `role=\"listbox\"`/`role=\"option\"` с `aria-selected`, announcements через `aria-live=\"polite\"`; легенда — таблица `<th scope=\"col\">`. DAG (`dag.js`) и canvas DHT (`explorer.js`) из U04/U05 уже управляются с клавиатуры и не конфликтуют с hotkeys слоя. Технические идентификаторы (`⌘K`, `txid`, `SSE`, имена хостов) не переводятся; все локализуемые строки — из единственного источника `tools/design/i18n/{{en,ru,zh}}/ui.toml` (`ph_i18n`, паритет проверяется `check_i18n_parity` и `i18n::validate`, PH-S4B-U09). axe-core (WCAG AA) и Lighthouse ≥ 90 — блокирующие гейты PH-S4B-S10 (`Planned`)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 4. Live-обновления, reconnect и инкрементальность");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Подписки адаптера на `{}` (строго `ALLOWED_EVENTS` из `ph_ui_screens` §3) через `SubscriptionManager`. При обрыве: `OfflineBanner`, затронутые блоки переходят в `DataState::Offline`, штамп последнего обновления помечается как `stale` (никогда — «стухшие» данные без пометки). Reconnect с детерминированным экспоненциальным backoff `500 → 1000 → … → 30000 мс` ({} попыток, без wall-clock и float в чистом ядре); после восстановления блоки получают действие `reload`, а не молчаливое продолжение. Штамп последнего обновления обязательно несёт `Provenance` события (`txid`/`round`/`anchor_id`/`dht_key`/`prometheus_metric`); без события — `unavailable`.",
        PALETTE_EVENTS.join(", "),
        MAX_BACKOFF_ATTEMPTS
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "**Инкрементальность и деградация:** патч адресуется конкретному `DataSourceId` (`[data-block-slot]`), полная перерисовка экрана не выполняется; `coalesce` оставляет по одному патчу на блок, `flush` ограничивает сброс {MAX_PATCHES_PER_FLUSH} патчами (деградация частоты на слабом железе, не блокировка UI). Переполнение не теряется молча: до {MAX_DEFERRED_PATCHES} блоков помечаются `data-live-deferred=\"true\"` / `partial`, остальное остаётся в `offline` с источником. Реальные SSE/WebSocket-транспорты — `Planned` (Stage 4, `ph_ui_adapter::Transport`)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 5. Definition of Done ({WORK_ITEM})");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] Командная палитра `{PALETTE_SHORTCUT}`: 4 экрана, 12 команд, поиск tx/agent/anchor через адаптер с `DataState`, смена темы/локали, repeat last command; a11y-инварианты `role=\"dialog\"`/`aria-modal`/listbox/focus trap/restore."
    );
    let _ = writeln!(
        out,
        "- [x] Keyboard-first: порядок фокуса, видимый focus-ring токена, легенда `{HELP_SHORTCUT}`, skip-links на все 4 экрана, клавиатурный контроль DAG и DHT-карты (из U04/U05), возврат фокуса после оверлеев."
    );
    let _ = writeln!(
        out,
        "- [x] Live-подписки на `{}`, reconnect с экспоненциальной задержкой, `OfflineBanner` + переход блоков в `Offline`, штамп последнего обновления с provenance.",
        PALETTE_EVENTS.join(", ")
    );
    let _ = writeln!(
        out,
        "- [x] Инкрементальные апдейты без полной перерисовки, коалесцинг и деградация частоты (≤ {MAX_PATCHES_PER_FLUSH} патчей за сброс)."
    );
    let _ = writeln!(
        out,
        "- [x] Блокирующие CI-гейты `gen_interactivity --check`, `check_color_literals`, `ph_ci::validate_interactivity_gates`; манифест фикстур для PH-S4B-S10."
    );
    let _ = writeln!(
        out,
        "- [ ] Интеграция палитры и hotkey-слоя в web-SPA выбранного стека (PH-S4B-U11), реальные SSE/WebSocket (Stage 4), axe-core/Lighthouse/PNG-базлайны (PH-S4B-S10) — `Planned`."
    );
    let _ = writeln!(out);
    out
}

/// Детерминированный манифест скриншот-фикстур для PH-S4B-S10.
pub fn fixtures_manifest() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"work_item\": \"{WORK_ITEM}\",");
    let _ = writeln!(out, "  \"generated_by\": \"ph_ui_interactivity\",");
    let _ = writeln!(out, "  \"notice\": {},", json_string(GENERATED_NOTICE));
    let _ = writeln!(out, "  \"directory\": \"{}\",", INTERACTIVITY_DIR);
    let _ = writeln!(
        out,
        "  \"host_page\": \"{INTERACTIVITY_HTML_PATH}?theme={{theme}}&lang={{locale}}\","
    );
    let _ = writeln!(
        out,
        "  \"states_page\": \"{INTERACTIVITY_STATES_HTML_PATH}?theme={{theme}}\","
    );
    let _ = writeln!(out, "  \"screens\": [");
    for (index, screen) in ph_ui_screens::SCREENS.iter().enumerate() {
        let comma = if index + 1 == ph_ui_screens::SCREENS.len() {
            ""
        } else {
            ","
        };
        let _ = writeln!(out, "    {}{comma}", json_string(screen.id));
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out, "  \"states\": [");
    for (index, state) in STATE_IDS.iter().enumerate() {
        let comma = if index + 1 == STATE_IDS.len() {
            ""
        } else {
            ","
        };
        let _ = writeln!(out, "    {}{comma}", json_string(state));
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(
        out,
        "  \"live_states\": [\"connected\", \"offline\", \"unavailable\", \"partial\"],"
    );
    let _ = writeln!(
        out,
        "  \"overlays\": [\"closed\", \"palette\", \"legend\"],"
    );
    let _ = writeln!(out, "  \"themes\": [\"dark\", \"light\"],");
    let _ = writeln!(out, "  \"locales\": [\"en\", \"ru\", \"zh\"],");
    let _ = writeln!(
        out,
        "  \"shortcuts\": {{\"palette\": {}, \"help\": {}}},",
        json_string(PALETTE_SHORTCUT),
        json_string(HELP_SHORTCUT)
    );
    let _ = writeln!(
        out,
        "  \"events\": [\"anchor\", \"finalized\", \"witness_round\"],"
    );
    let _ = writeln!(
        out,
        "  \"incremental\": {{\"max_patches_per_flush\": {MAX_PATCHES_PER_FLUSH}, \"max_deferred_patches\": {MAX_DEFERRED_PATCHES}, \"backoff_initial_ms\": {}, \"backoff_max_ms\": {}, \"max_backoff_attempts\": {MAX_BACKOFF_ATTEMPTS}}},",
        ph_ui_adapter::INITIAL_RECONNECT_BACKOFF_MS,
        ph_ui_adapter::MAX_RECONNECT_BACKOFF_MS
    );
    let _ = writeln!(
        out,
        "  \"honesty\": \"no fake values; DataState search via adapter only; provenance required for every value and last-update stamp; disconnect marks stale blocks offline\","
    );
    let _ = writeln!(
        out,
        "  \"a11y\": \"role=dialog, aria-modal, combobox/listbox, focus trap and restore, visible focus-ring token, skip-links, aria-live announcements, legend table\","
    );
    let _ = writeln!(out, "  \"png_baselines\": \"Planned (PH-S4B-S10)\",");
    let _ = writeln!(out, "  \"fixtures\": [");
    let mut first = true;
    for theme in THEMES {
        for locale in LOCALES {
            for screen in ph_ui_screens::SCREENS {
                for state in STATE_IDS {
                    if !first {
                        out.push_str(",\n");
                    }
                    first = false;
                    let _ = writeln!(
                        out,
                        "    {{\"kind\": \"palette_state\", \"screen\": {}, \"state\": {}, \"theme\": {}, \"locale\": {}, \"url\": {}}}",
                        json_string(screen.id),
                        json_string(state),
                        json_string(theme),
                        json_string(locale),
                        json_string(&format!(
                            "{INTERACTIVITY_HTML_PATH}?theme={theme}&lang={locale}&screen={}&state={state}&overlay=palette",
                            screen.id
                        ))
                    );
                }
            }
            for live_state in ["connected", "offline", "unavailable", "partial"] {
                if !first {
                    out.push_str(",\n");
                }
                first = false;
                let _ = writeln!(
                    out,
                    "    {{\"kind\": \"live_state\", \"state\": {}, \"theme\": {}, \"locale\": {}, \"url\": {}}}",
                    json_string(live_state),
                    json_string(theme),
                    json_string(locale),
                    json_string(&format!(
                        "{INTERACTIVITY_HTML_PATH}?theme={theme}&lang={locale}&live={live_state}"
                    ))
                );
            }
            for overlay in ["closed", "palette", "legend"] {
                if !first {
                    out.push_str(",\n");
                }
                first = false;
                let _ = writeln!(
                    out,
                    "    {{\"kind\": \"overlay\", \"overlay\": {}, \"theme\": {}, \"locale\": {}, \"url\": {}}}",
                    json_string(overlay),
                    json_string(theme),
                    json_string(locale),
                    json_string(&format!(
                        "{INTERACTIVITY_HTML_PATH}?theme={theme}&lang={locale}&overlay={overlay}"
                    ))
                );
            }
        }
    }
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "}}");
    out
}
