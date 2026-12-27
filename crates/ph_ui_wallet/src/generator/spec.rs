//! Спека экрана `docs/SPEC/ui-wallet-v0.md` и манифест скриншот-фикстур.

use std::fmt::Write as _;

use crate::fixtures::wallet_blocks;
use crate::generator::json_string;
use crate::{
    BLOCK_IDS, DOC_VERSION, GENERATED_NOTICE, LOCALES, ROUTES, SCREEN_ID, STATE_IDS, THEMES,
    WALLET_DIR,
};

/// Спека экрана `docs/SPEC/ui-wallet-v0.md`.
pub fn spec_markdown() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# PayHorizon — экран Wallet v0 (PH-S4B-U06)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** стек-независимый экран и изоляция keystore реализованы (PH-S4B-U06); SPA-интеграция, реальный keystore-бэкенд и живые SSE-подписки — `Planned` до PH-S4B-U11/Stage 4."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14, §15 (AI-3, AI-8); [ui-screens-v0.md](ui-screens-v0.md) §2.3, §3, §4; [ui-states-v0.md](ui-states-v0.md); [ui-i18n-v0.md](ui-i18n-v0.md); [tokens.toml v1](../../tools/design/tokens.toml); [ADR-PH-0009](../../docs/ADR/ADR-PH-0009-agent-key-isolation.md), [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), [ADR-PH-0001](../../docs/ADR/ADR-PH-0001-horizon-consensus.md)."
    );
    let _ = writeln!(
        out,
        "> **Honesty (AI-8, V-UI-02):** стек рендеринга не выбран (триггер PH-S4B-U11 не закрыт). В автономном режиме все 3 блока находятся в `Unavailable` с тултипом-источником; в фикстурах нет ни одного числового значения — только плейсхолдеры источников. Приватные ключи не отображаются и не копируются (AI-3)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 1. Артефакты и кодген");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Единый источник — [`crates/ph_ui_wallet`](../../crates/ph_ui_wallet). Генерация: `cargo run -p ph_ui_wallet --bin gen_wallet`; сверка: `-- --check` (блокирующий CI-гейт)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Файл | Роль |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(
        out,
        "| [`tools/design/wallet/wallet.html`](../../tools/design/wallet/wallet.html) | экран: 3 блока, hash-роутинг, темы `?theme=dark\\|light`, локали `?lang=en\\|ru\\|zh`, фикстуры `?state=<block>:<state>`, шаблоны всех 3 локалей × 7 состояний |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/wallet/wallet.css`](../../tools/design/wallet/wallet.css) | только `var(--ph-*)`, линт `check_color_literals` |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/wallet/wallet.js`](../../tools/design/wallet/wallet.js) | ванильный JS: DataState-рендер, provenance, разделение `OperatorKeystore`/`AgentKeystore`, подтверждение + `estimate_fee` до подписи, типизированные ошибки `submit_tx`, подписки |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/wallet/wallet-states.html`](../../tools/design/wallet/wallet-states.html) | витрина 3 блоков × 7 состояний, обе темы |"
    );
    let _ = writeln!(
        out,
        "| [`docs/SPEC/ui-wallet-fixtures.json`](ui-wallet-fixtures.json) | детерминированный манифест 126 скриншот-фикстур (PH-S4B-S10) |"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 2. Блоки, источники и интерактив");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "| Блок | Источник (PH-S0-U02) | Интерактив и honesty |"
    );
    let _ = writeln!(out, "|---|---|---|");
    let _ = writeln!(
        out,
        "| `balances` | `txid`: `записи source chain агента`; `round`: `round snapshot-чекпоинта` | балансы по адресам агентов с provenance (source chain txid), обновление snapshot / live SSE `finalized`; история транзакций по классам комитета `n=16` / `n=64` (фильтр) и трём уровням финальности (`local` / `probabilistic` / `deterministic`), drill-down до `txid`; несинхронизированный баланс — `unavailable`, не «0» |"
    );
    let _ = writeln!(
        out,
        "| `witness-fee-report` | `txid`: `txid операций с fee`; `round`: `round списания fee-split 50/30/20` | фильтр по периоду/статусу, детализация fee-split 50/30/20 (свидетели / maintenance / сжигание, ADR-PH-0001 §6), статусы `unwitnessed` с возвратом fee (G2), экспорт `txid`; незагруженный отчёт — `unavailable`, не фиктивная сумма fee |"
    );
    let _ = writeln!(
        out,
        "| `agent-keys` | `dht_key`: `a2a/card/{{agent_id}} после ротации (ADR-PH-0009)` | создание и ротация агентских ключей строго через keystore-API адаптера; UI явно разделяет `OperatorKeystore` (подпись запрещена на уровне типа и разметки) и `AgentKeystore`; приватные ключи никогда не отображаются и не копируются (`data-private-key-exposed=\"false\"`); перед подписью — подтверждение и явный `estimate_fee`; ошибки `submit_tx` — типизированные (`ph_ui_states::ERROR_CODES`), локализованные без утечки внутренних деталей; недоступный keystore — `UnavailableBadge`, не «ключ по умолчанию» |"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 3. Роутинг, подписки и изоляция ключей");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Hash-маршрут | Фокус блока |");
    let _ = writeln!(out, "|---|---|");
    for (route, target) in ROUTES {
        let _ = writeln!(out, "| `{route}` | `{target}` |");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Live-события из `ui-screens-v0.md` §3: `finalized` (`balances`, SSE). Подписка задаётся контрактом [`WalletView`](../../crates/ph_ui_wallet/src/lib.rs) через `window.__PH_WALLET_ADAPTER__.subscribe`; при потере соединения блоки переходят в `Offline` (`data-stale=\"true\"`). В автономном режиме подписок нет, события не эмулируются."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Контракт [`WalletAdapter`](../../crates/ph_ui_adapter/src/wallet.rs) (PH-S4B-U12) возвращает только `DataState<T>`; `Unavailable` не имеет поля значения на уровне типа. `WalletView` добавляет историю по классам комитета, `estimate_fee`, `submit_tx` и SSE. Compile-time split `OperatorKeystore` ≠ `AgentKeystore` (ADR-PH-0009, AI-3) enforced через закрытый маркер `KeystoreScope` и ограничение `UiSigningScope` только для `AgentKeystore` (доказательство — `compile_fail` doctest в `crates/ph_ui_wallet/src/lib.rs`). `prepare_signing` отклоняет неподтверждённую операцию и `submit_tx` без `estimate_fee`. JS дополнительно отклоняет любое значение без `source.kind` / `source.ref` и запрещает подпись без подтверждённой оценки fee."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 4. i18n и доступность");
    let _ = writeln!(
        out,
        "Все локализуемые строки берутся из `tools/design/i18n/{{en,ru,zh}}/wallet.toml` (21 ключ на локаль, грамматика `screen.block.element.state`) и встроены в шаблоны генератором; технические идентификаторы (`txid`, `round`, `n=16`, `n=64`, `local`, `probabilistic`, `deterministic`, `unwitnessed`, `fee_returned`, `OperatorKeystore`, `AgentKeystore`, `estimate_fee`, `submit_tx`, `fee-split 50/30/20`) не переводятся. Паритет проверяется `check_i18n_parity`."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Skip-link, видимый focus-ring через токен, `aria-current`, `aria-busy` на скелетоне, `role=\"alert\"` на `ErrorBanner` и на типизированной ошибке `submit_tx`, `tabindex=\"0\"` + `aria-describedby` на `unavailable`-бейдже; `aria-label` на всех фильтрах, `data-private-key-exposed=\"false\"` на карточках keystore и панели подтверждения, сохранение/восстановление фокуса при hash-роутинге (фундамент PH-S4B-U08). Контраст ≥ 4.5:1 обеспечивается токенами v1 (`check_contrast`)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 5. Definition of Done (PH-S4B-U06)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] Три блока из `ui-screens-v0.md` §2.3, все 7 состояний через `DataState` + `ValueWithSource`, provenance у каждого значения."
    );
    let _ = writeln!(
        out,
        "- [x] Балансы по агентам с provenance source chain txid, live SSE `finalized`, история по классам комитета (`n=16` / `n=64`) и трём уровням финальности."
    );
    let _ = writeln!(
        out,
        "- [x] Witness-fee отчёт: fee-split 50/30/20, статусы `unwitnessed` с возвратом fee (G2), фильтр по периоду и экспорт txid."
    );
    let _ = writeln!(
        out,
        "- [x] Agent-ключи: compile-time разделение `OperatorKeystore`/`AgentKeystore` (AI-3), приватные ключи не отображаются и не копируются, подпись только через keystore-API адаптера."
    );
    let _ = writeln!(
        out,
        "- [x] Подтверждение и явный `estimate_fee` до подписи; типизированные, человекочитаемые ошибки `submit_tx` (i18n) без утечки внутренних деталей."
    );
    let _ = writeln!(
        out,
        "- [x] i18n en/ru/zh из одного контура; скриншот-фикстуры 126 комбинаций и манифест для PH-S4B-S10."
    );
    let _ = writeln!(
        out,
        "- [x] Блокирующие CI-гейты `gen_wallet --check`, `check_color_literals` и «no mock in prod build»."
    );
    let _ = writeln!(
        out,
        "- [ ] SPA-интеграция по выбранному в U11 стеку, реальный keystore/MCP-бэкенд и живые SSE-события — `Planned`."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Каталог фикстур: `tools/design/wallet/wallet.html?theme={{theme}}&lang={{locale}}&state={{block}}:{{state}}` ( `{{theme}}` ∈ dark/light, `{{locale}}` ∈ en/ru/zh )."
    );
    out
}

/// Детерминированный манифест скриншот-фикстур (3 × 7 × 2 × 3 = 126).
pub fn fixtures_manifest() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"work_item\": \"PH-S4B-U06\",");
    let _ = writeln!(out, "  \"generated_by\": \"ph_ui_wallet\",");
    let _ = writeln!(out, "  \"notice\": {},", json_string(GENERATED_NOTICE));
    let _ = writeln!(out, "  \"screen\": \"{}\",", SCREEN_ID);
    let _ = writeln!(out, "  \"directory\": \"{}\",", WALLET_DIR);
    let _ = writeln!(
        out,
        "  \"screen_page\": \"tools/design/wallet/wallet.html?theme={{theme}}&lang={{locale}}\","
    );
    let _ = writeln!(
        out,
        "  \"states_page\": \"tools/design/wallet/wallet-states.html?theme={{theme}}\","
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
    let _ = writeln!(out, "  \"png_baselines\": \"Planned (PH-S4B-S10)\",");
    let _ = writeln!(
        out,
        "  \"honesty\": \"no fake values; value requires provenance; private keys never rendered (ADR-PH-0009 / AI-3)\","
    );
    let _ = writeln!(out, "  \"fixtures\": [");
    let mut first = true;
    let blocks = wallet_blocks();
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
                            "tools/design/wallet/wallet.html?theme={theme}&lang={locale}&state={}:{state}",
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
