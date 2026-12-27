# PayHorizon — экран Wallet v0 (PH-S4B-U06)

> **Версия:** v0. **Статус:** стек-независимый экран и изоляция keystore реализованы (PH-S4B-U06); SPA-интеграция, реальный keystore-бэкенд и живые SSE-подписки — `Planned` до PH-S4B-U11/Stage 4.
> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14, §15 (AI-3, AI-8); [ui-screens-v0.md](ui-screens-v0.md) §2.3, §3, §4; [ui-states-v0.md](ui-states-v0.md); [ui-i18n-v0.md](ui-i18n-v0.md); [tokens.toml v1](../../tools/design/tokens.toml); [ADR-PH-0009](../../docs/ADR/ADR-PH-0009-agent-key-isolation.md), [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), [ADR-PH-0001](../../docs/ADR/ADR-PH-0001-horizon-consensus.md).
> **Honesty (AI-8, V-UI-02):** стек рендеринга не выбран (триггер PH-S4B-U11 не закрыт). В автономном режиме все 3 блока находятся в `Unavailable` с тултипом-источником; в фикстурах нет ни одного числового значения — только плейсхолдеры источников. Приватные ключи не отображаются и не копируются (AI-3).

## 1. Артефакты и кодген

Единый источник — [`crates/ph_ui_wallet`](../../crates/ph_ui_wallet). Генерация: `cargo run -p ph_ui_wallet --bin gen_wallet`; сверка: `-- --check` (блокирующий CI-гейт).

| Файл | Роль |
|---|---|
| [`tools/design/wallet/wallet.html`](../../tools/design/wallet/wallet.html) | экран: 3 блока, hash-роутинг, темы `?theme=dark\|light`, локали `?lang=en\|ru\|zh`, фикстуры `?state=<block>:<state>`, шаблоны всех 3 локалей × 7 состояний |
| [`tools/design/wallet/wallet.css`](../../tools/design/wallet/wallet.css) | только `var(--ph-*)`, линт `check_color_literals` |
| [`tools/design/wallet/wallet.js`](../../tools/design/wallet/wallet.js) | ванильный JS: DataState-рендер, provenance, разделение `OperatorKeystore`/`AgentKeystore`, подтверждение + `estimate_fee` до подписи, типизированные ошибки `submit_tx`, подписки |
| [`tools/design/wallet/wallet-states.html`](../../tools/design/wallet/wallet-states.html) | витрина 3 блоков × 7 состояний, обе темы |
| [`docs/SPEC/ui-wallet-fixtures.json`](ui-wallet-fixtures.json) | детерминированный манифест 126 скриншот-фикстур (PH-S4B-S10) |

## 2. Блоки, источники и интерактив

| Блок | Источник (PH-S0-U02) | Интерактив и honesty |
|---|---|---|
| `balances` | `txid`: `записи source chain агента`; `round`: `round snapshot-чекпоинта` | балансы по адресам агентов с provenance (source chain txid), обновление snapshot / live SSE `finalized`; история транзакций по классам комитета `n=16` / `n=64` (фильтр) и трём уровням финальности (`local` / `probabilistic` / `deterministic`), drill-down до `txid`; несинхронизированный баланс — `unavailable`, не «0» |
| `witness-fee-report` | `txid`: `txid операций с fee`; `round`: `round списания fee-split 50/30/20` | фильтр по периоду/статусу, детализация fee-split 50/30/20 (свидетели / maintenance / сжигание, ADR-PH-0001 §6), статусы `unwitnessed` с возвратом fee (G2), экспорт `txid`; незагруженный отчёт — `unavailable`, не фиктивная сумма fee |
| `agent-keys` | `dht_key`: `a2a/card/{agent_id} после ротации (ADR-PH-0009)` | создание и ротация агентских ключей строго через keystore-API адаптера; UI явно разделяет `OperatorKeystore` (подпись запрещена на уровне типа и разметки) и `AgentKeystore`; приватные ключи никогда не отображаются и не копируются (`data-private-key-exposed="false"`); перед подписью — подтверждение и явный `estimate_fee`; ошибки `submit_tx` — типизированные (`ph_ui_states::ERROR_CODES`), локализованные без утечки внутренних деталей; недоступный keystore — `UnavailableBadge`, не «ключ по умолчанию» |

## 3. Роутинг, подписки и изоляция ключей

| Hash-маршрут | Фокус блока |
|---|---|
| `#/wallet` | `wallet` |
| `#/wallet/balances/{agent}` | `wallet.balances` |
| `#/wallet/fee/{period}` | `wallet.witness-fee-report` |
| `#/wallet/keys/{agent}` | `wallet.agent-keys` |
| `#/wallet/tx/{txid}` | `wallet.balances` |

Live-события из `ui-screens-v0.md` §3: `finalized` (`balances`, SSE). Подписка задаётся контрактом [`WalletView`](../../crates/ph_ui_wallet/src/lib.rs) через `window.__PH_WALLET_ADAPTER__.subscribe`; при потере соединения блоки переходят в `Offline` (`data-stale="true"`). В автономном режиме подписок нет, события не эмулируются.

Контракт [`WalletAdapter`](../../crates/ph_ui_adapter/src/wallet.rs) (PH-S4B-U12) возвращает только `DataState<T>`; `Unavailable` не имеет поля значения на уровне типа. `WalletView` добавляет историю по классам комитета, `estimate_fee`, `submit_tx` и SSE. Compile-time split `OperatorKeystore` ≠ `AgentKeystore` (ADR-PH-0009, AI-3) enforced через закрытый маркер `KeystoreScope` и ограничение `UiSigningScope` только для `AgentKeystore` (доказательство — `compile_fail` doctest в `crates/ph_ui_wallet/src/lib.rs`). `prepare_signing` отклоняет неподтверждённую операцию и `submit_tx` без `estimate_fee`. JS дополнительно отклоняет любое значение без `source.kind` / `source.ref` и запрещает подпись без подтверждённой оценки fee.

## 4. i18n и доступность
Все локализуемые строки берутся из `tools/design/i18n/{en,ru,zh}/wallet.toml` (21 ключ на локаль, грамматика `screen.block.element.state`) и встроены в шаблоны генератором; технические идентификаторы (`txid`, `round`, `n=16`, `n=64`, `local`, `probabilistic`, `deterministic`, `unwitnessed`, `fee_returned`, `OperatorKeystore`, `AgentKeystore`, `estimate_fee`, `submit_tx`, `fee-split 50/30/20`) не переводятся. Паритет проверяется `check_i18n_parity`.

Skip-link, видимый focus-ring через токен, `aria-current`, `aria-busy` на скелетоне, `role="alert"` на `ErrorBanner` и на типизированной ошибке `submit_tx`, `tabindex="0"` + `aria-describedby` на `unavailable`-бейдже; `aria-label` на всех фильтрах, `data-private-key-exposed="false"` на карточках keystore и панели подтверждения, сохранение/восстановление фокуса при hash-роутинге (фундамент PH-S4B-U08). Контраст ≥ 4.5:1 обеспечивается токенами v1 (`check_contrast`).

## 5. Definition of Done (PH-S4B-U06)

- [x] Три блока из `ui-screens-v0.md` §2.3, все 7 состояний через `DataState` + `ValueWithSource`, provenance у каждого значения.
- [x] Балансы по агентам с provenance source chain txid, live SSE `finalized`, история по классам комитета (`n=16` / `n=64`) и трём уровням финальности.
- [x] Witness-fee отчёт: fee-split 50/30/20, статусы `unwitnessed` с возвратом fee (G2), фильтр по периоду и экспорт txid.
- [x] Agent-ключи: compile-time разделение `OperatorKeystore`/`AgentKeystore` (AI-3), приватные ключи не отображаются и не копируются, подпись только через keystore-API адаптера.
- [x] Подтверждение и явный `estimate_fee` до подписи; типизированные, человекочитаемые ошибки `submit_tx` (i18n) без утечки внутренних деталей.
- [x] i18n en/ru/zh из одного контура; скриншот-фикстуры 126 комбинаций и манифест для PH-S4B-S10.
- [x] Блокирующие CI-гейты `gen_wallet --check`, `check_color_literals` и «no mock in prod build».
- [ ] SPA-интеграция по выбранному в U11 стеку, реальный keystore/MCP-бэкенд и живые SSE-события — `Planned`.

Каталог фикстур: `tools/design/wallet/wallet.html?theme={theme}&lang={locale}&state={block}:{state}` ( `{theme}` ∈ dark/light, `{locale}` ∈ en/ru/zh ).
