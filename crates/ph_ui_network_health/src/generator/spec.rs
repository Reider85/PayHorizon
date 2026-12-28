//! Спека экрана `docs/SPEC/ui-network-health-v0.md` и манифест скриншот-фикстур.

use std::fmt::Write as _;

use crate::fixtures::network_health_blocks;
use crate::generator::json_string;
use crate::{
    ANCHOR_LAG_TARGET_SECONDS, ANCHOR_SKIP_ALERT_COUNT, BLOCK_IDS, DOC_VERSION,
    FIRST_ATTEMPT_TARGET_PERCENT, GENERATED_NOTICE, HOSTILE_SLOT_ALERT_PERCENT, LOCALES,
    NETWORK_HEALTH_DIR, ROUTES, SCREEN_ID, STATE_IDS, THEMES,
};

/// Спека экрана `docs/SPEC/ui-network-health-v0.md`.
pub fn spec_markdown() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# PayHorizon — экран Network health v0 (PH-S4B-U07)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** стек-независимый экран реализован (PH-S4B-U07); SPA-интеграция, реальный Prometheus-транспорт и метрики PH-S6-O03 — `Planned` до PH-S4B-U11/Stage 4/Stage 6."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §6, §7, §10, §14, §15 (AI-8); [ui-screens-v0.md](ui-screens-v0.md) §2.4, §4; [ui-states-v0.md](ui-states-v0.md); [ui-i18n-v0.md](ui-i18n-v0.md); [tokens.toml v1](../../tools/design/tokens.toml); [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md)."
    );
    let _ = writeln!(
        out,
        "> **Honesty (AI-8, V-UI-02):** стек рендеринга не выбран (триггер PH-S4B-U11 не закрыт). Все имена метрик Prometheus помечены `proposal` (не зафиксированы в ARCHITECT/ADR). В автономном режиме все 4 блока находятся в `Unavailable` с тултипом-источником; в фикстурах нет ни одного числового значения — только плейсхолдеры источников. Недоступный мониторинг — `UnavailableBadge`, а не «0» / «100%» / «0 секунд»."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 1. Артефакты и кодген");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Единый источник — [`crates/ph_ui_network_health`](../../crates/ph_ui_network_health). Генерация: `cargo run -p ph_ui_network_health --bin gen_network_health`; сверка: `-- --check` (блокирующий CI-гейт)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Файл | Роль |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(
        out,
        "| [`tools/design/network-health/network-health.html`](../../tools/design/network-health/network-health.html) | экран: 4 блока, hash-роутинг, темы `?theme=dark\\|light`, локали `?lang=en\\|ru\\|zh`, фикстуры `?state=<block>:<state>`, шаблоны всех 3 локалей × 7 состояний |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/network-health/network-health.css`](../../tools/design/network-health/network-health.css) | только `var(--ph-*)` (цвета и motion токенов v1), линт `check_color_literals` |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/network-health/network-health.js`](../../tools/design/network-health/network-health.js) | ванильный JS: DataState-рендер, provenance `prometheus_metric` + `proposal`, 4 диаграммы с пороговыми линиями и табличной альтернативой каждой диаграммы |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/network-health/network-health-states.html`](../../tools/design/network-health/network-health-states.html) | витрина 4 блоков × 7 состояний, обе темы |"
    );
    let _ = writeln!(
        out,
        "| [`docs/SPEC/ui-network-health-fixtures.json`](ui-network-health-fixtures.json) | детерминированный манифест 168 скриншот-фикстур (PH-S4B-S10) |"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 2. Блоки, источники, пороги и интерактив");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "| Блок | Источник (PH-S0-U02, proposal) | Интерактив, порог и honesty |"
    );
    let _ = writeln!(out, "|---|---|---|");
    let _ = writeln!(
        out,
        "| `vrf-histograms` | `prometheus_metric`: `ph_vrf_output_histogram{{epoch}}` (proposal) | гистограмма VRF-выходов по узлам за эпоху (сигнал Sybil-концентрации, G9) с визуальной границей алерта `> {HOSTILE_SLOT_ALERT_PERCENT}%` враждебных слотов за эпоху (SLO §7); выбор эпохи, подсветка аномальных узлов; табличная альтернатива (узел / доля / алерт / источник); нет метрики — `unavailable`, не нулевая гистограмма |"
    );
    let _ = writeln!(
        out,
        "| `first-attempt-threshold` | `prometheus_metric`: `ph_witness_round_first_attempt_ratio` (proposal) | график доли раундов, собравших порог `t` с первой попытки, с целевой линией `> {FIRST_ATTEMPT_TARGET_PERCENT}%` (ARCHITECT §10, G2); выбор эпохи; табличная альтернатива (эпоха / доля / цель / источник); нет метрики — `unavailable`, не «100%» по умолчанию |"
    );
    let _ = writeln!(
        out,
        "| `anchor-lag` | `prometheus_metric`: `ph_anchor_lag_seconds` (proposal) | график лага BTC/ETH с SLO `<= {ANCHOR_LAG_TARGET_SECONDS} с` (≤ 10 мин) и алертом при `>= {ANCHOR_SKIP_ALERT_COUNT}` пропусках подряд (ARCHITECT §7, §10); фильтр сети; табличная альтернатива (сеть / лаг / пропуски / алерт / источник); нет метрики — `unavailable`, не «0 секунд» |"
    );
    let _ = writeln!(
        out,
        "| `slot-concentration-16` | `prometheus_metric`: `ph_witness_slot_per16_concentration` (proposal) | концентрация witness-слотов по /16-подсетям: сортировка по доле, фильтр префикса, клавиатурный drill-down до узлов (`Enter`/`Space`); табличная альтернатива (/16 / доля / узлы / источник); нет метрики — `unavailable`, не пустой список подсетей |"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 3. Роутинг, адаптер и источники");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Hash-маршрут | Фокус блока |");
    let _ = writeln!(out, "|---|---|");
    for (route, target) in ROUTES {
        let _ = writeln!(out, "| `{route}` | `{target}` |");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Live-события для экрана не определены (`ui-screens-v0.md` §3, `live: NO_LIVE`). Контракт [`NetworkHealthAdapter`](../../crates/ph_ui_adapter/src/network_health.rs) (PH-S4B-U12) возвращает только `DataState<T>`; `Unavailable` не имеет поля значения на уровне типа. [`NetworkHealthView`](../../crates/ph_ui_network_health/src/lib.rs) добавляет типизированные ряды и чистые функции алертов (`vrf_alert`, `first_attempt_alert`, `anchor_lag_alert`) на целочисленной основе без float. Пороги из ARCHITECT — дизайн-границы, а не измеренные значения. JS отклоняет любое значение без `source.kind = prometheus_metric`, непустого `source.ref` и явного `proposal`; при отсутствии данных или невалидном источнике блок переходит в `Unavailable`."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 4. i18n и доступность");
    let _ = writeln!(
        out,
        "Все локализуемые строки берутся из `tools/design/i18n/{{en,ru,zh}}/network-health.toml` (28 ключей на локаль, грамматика `screen.block.element.state`) и встроены в шаблоны генератором; технические идентификаторы (`prometheus_metric`, proposal-имена метрик, `BTC`, `ETH`, `/16`, `> 25%`, `> 99%`, `600s`, `2 skips`) не переводятся. Паритет проверяется `check_i18n_parity`."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "**Табличная альтернатива:** каждая из 4 диаграмм рендерит видимую `<table data-h-extra=\"table-alternative\">` с `<caption>`, `<th scope=\"col\">` и колонкой источника; визуальная часть помечена `role=\"img\"` + `aria-label` + `aria-describedby` на таблицу. Кнопка `table_alternative` (`aria-expanded`) убирает визуальный граф, оставляя таблицу доступной. Skip-link, видимый focus-ring через токен, `aria-current`, `aria-busy` на скелетоне, `role=\"alert\"` на `ErrorBanner`, `tabindex=\"0\"` + `aria-describedby` на `unavailable`-бейдже, сохранение/восстановление фокуса при hash-роутинге. Motion (`--ph-duration-*`, `--ph-easing-*`) отключается при `prefers-reduced-motion: reduce`. Контраст ≥ 4.5:1 обеспечивается токенами v1 (`check_contrast`)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 5. Definition of Done (PH-S4B-U07)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] Четыре блока из `ui-screens-v0.md` §2.4, все 7 состояний через `DataState` + `ValueWithSource`, источник `prometheus_metric` (proposal) у каждого значения."
    );
    let _ = writeln!(
        out,
        "- [x] Гистограмма VRF по узлам за эпоху с визуальной границей алерта `> {HOSTILE_SLOT_ALERT_PERCENT}%` (SLO §7)."
    );
    let _ = writeln!(
        out,
        "- [x] Доля раундов с порогом с 1-й попытки с целевой линией `> {FIRST_ATTEMPT_TARGET_PERCENT}%` (ARCHITECT §10)."
    );
    let _ = writeln!(
        out,
        "- [x] Лаг якорей BTC/ETH: SLO `<= {ANCHOR_LAG_TARGET_SECONDS} с`, алерт при `>= {ANCHOR_SKIP_ALERT_COUNT}` пропусках подряд."
    );
    let _ = writeln!(
        out,
        "- [x] Концентрация witness-слотов по /16: сортировка по доле, drill-down до узлов с клавиатуры."
    );
    let _ = writeln!(
        out,
        "- [x] Все метрики из мониторинга через data-adapter; недоступный мониторинг — `UnavailableBadge`, не «0»."
    );
    let _ = writeln!(
        out,
        "- [x] Графики на motion/цветовых токенах v1; у каждой диаграммы табличная альтернатива для screen readers (вклад в axe-core гейт PH-S4B-S10)."
    );
    let _ = writeln!(
        out,
        "- [x] i18n en/ru/zh из одного контура; скриншот-фикстуры 168 комбинаций и манифест для PH-S4B-S10."
    );
    let _ = writeln!(
        out,
        "- [x] Блокирующие CI-гейты `gen_network_health --check`, `check_color_literals` и «no mock in prod build»."
    );
    let _ = writeln!(
        out,
        "- [ ] SPA-интеграция по выбранному в U11 стеку, реальный Prometheus-транспорт (PH-S6-O03) и PNG-базлайны — `Planned`."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Каталог фикстур: `tools/design/network-health/network-health.html?theme={{theme}}&lang={{locale}}&state={{block}}:{{state}}` ( `{{theme}}` ∈ dark/light, `{{locale}}` ∈ en/ru/zh )."
    );
    out
}

/// Детерминированный манифест скриншот-фикстур (3 × 7 × 2 × 4 = 168).
pub fn fixtures_manifest() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"work_item\": \"PH-S4B-U07\",");
    let _ = writeln!(out, "  \"generated_by\": \"ph_ui_network_health\",");
    let _ = writeln!(out, "  \"notice\": {},", json_string(GENERATED_NOTICE));
    let _ = writeln!(out, "  \"screen\": \"{}\",", SCREEN_ID);
    let _ = writeln!(out, "  \"directory\": \"{}\",", NETWORK_HEALTH_DIR);
    let _ = writeln!(
        out,
        "  \"screen_page\": \"tools/design/network-health/network-health.html?theme={{theme}}&lang={{locale}}\","
    );
    let _ = writeln!(
        out,
        "  \"states_page\": \"tools/design/network-health/network-health-states.html?theme={{theme}}\","
    );
    let _ = writeln!(out, "  \"blocks\": [");
    for (index, block) in BLOCK_IDS.iter().enumerate() {
        let comma = if index + 1 == BLOCK_IDS.len() {
            ""
        } else {
            ","
        };
        let _ = writeln!(out, "    {}{comma}", json_string(block));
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
    let _ = writeln!(out, "  \"themes\": [\"dark\", \"light\"],");
    let _ = writeln!(out, "  \"locales\": [\"en\", \"ru\", \"zh\"],");
    let _ = writeln!(out, "  \"routes\": [");
    for (index, (route, target)) in ROUTES.iter().enumerate() {
        let comma = if index + 1 == ROUTES.len() { "" } else { "," };
        let _ = writeln!(
            out,
            "    {{\"route\": {}, \"target\": {}}}{comma}",
            json_string(route),
            json_string(target)
        );
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(
        out,
        "  \"thresholds\": {{\"hostile_slot_alert_percent\": {HOSTILE_SLOT_ALERT_PERCENT}, \"first_attempt_target_percent\": {FIRST_ATTEMPT_TARGET_PERCENT}, \"anchor_lag_target_seconds\": {ANCHOR_LAG_TARGET_SECONDS}, \"anchor_skip_alert_count\": {ANCHOR_SKIP_ALERT_COUNT}}},"
    );
    let _ = writeln!(out, "  \"png_baselines\": \"Planned (PH-S4B-S10)\",");
    let _ = writeln!(
        out,
        "  \"honesty\": \"Prometheus metrics are proposal; no fake values; every value requires prometheus_metric provenance; table alternative per chart (a11y)\","
    );
    let _ = writeln!(out, "  \"fixtures\": [");
    let mut first = true;
    let blocks = network_health_blocks();
    for theme in THEMES {
        for locale in LOCALES {
            for block in &blocks {
                let geometry = ph_ui_states::skeleton_geometry(block);
                for state in STATE_IDS {
                    if !first {
                        out.push_str(",\n");
                    }
                    first = false;
                    let _ = writeln!(
                        out,
                        "    {{\"block\": \"{}\", \"state\": \"{}\", \"theme\": {}, \"locale\": {}, \"skeleton_variant\": \"{}\", \"url\": {}}}",
                        block.id,
                        state,
                        json_string(theme),
                        json_string(locale),
                        geometry.variant.as_str(),
                        json_string(&format!(
                            "tools/design/network-health/network-health.html?theme={theme}&lang={locale}&state={}:{state}",
                            block.id
                        )),
                    );
                }
            }
        }
    }
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "}}");
    out
}
