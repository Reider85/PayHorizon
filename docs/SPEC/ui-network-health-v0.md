# PayHorizon — экран Network health v0 (PH-S4B-U07)

> **Версия:** v0. **Статус:** стек-независимый экран реализован (PH-S4B-U07); SPA-интеграция, реальный Prometheus-транспорт и метрики PH-S6-O03 — `Planned` до PH-S4B-U11/Stage 4/Stage 6.
> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §6, §7, §10, §14, §15 (AI-8); [ui-screens-v0.md](ui-screens-v0.md) §2.4, §4; [ui-states-v0.md](ui-states-v0.md); [ui-i18n-v0.md](ui-i18n-v0.md); [tokens.toml v1](../../tools/design/tokens.toml); [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md).
> **Honesty (AI-8, V-UI-02):** стек рендеринга не выбран (триггер PH-S4B-U11 не закрыт). Все имена метрик Prometheus помечены `proposal` (не зафиксированы в ARCHITECT/ADR). В автономном режиме все 4 блока находятся в `Unavailable` с тултипом-источником; в фикстурах нет ни одного числового значения — только плейсхолдеры источников. Недоступный мониторинг — `UnavailableBadge`, а не «0» / «100%» / «0 секунд».

## 1. Артефакты и кодген

Единый источник — [`crates/ph_ui_network_health`](../../crates/ph_ui_network_health). Генерация: `cargo run -p ph_ui_network_health --bin gen_network_health`; сверка: `-- --check` (блокирующий CI-гейт).

| Файл | Роль |
|---|---|
| [`tools/design/network-health/network-health.html`](../../tools/design/network-health/network-health.html) | экран: 4 блока, hash-роутинг, темы `?theme=dark\|light`, локали `?lang=en\|ru\|zh`, фикстуры `?state=<block>:<state>`, шаблоны всех 3 локалей × 7 состояний |
| [`tools/design/network-health/network-health.css`](../../tools/design/network-health/network-health.css) | только `var(--ph-*)` (цвета и motion токенов v1), линт `check_color_literals` |
| [`tools/design/network-health/network-health.js`](../../tools/design/network-health/network-health.js) | ванильный JS: DataState-рендер, provenance `prometheus_metric` + `proposal`, 4 диаграммы с пороговыми линиями и табличной альтернативой каждой диаграммы |
| [`tools/design/network-health/network-health-states.html`](../../tools/design/network-health/network-health-states.html) | витрина 4 блоков × 7 состояний, обе темы |
| [`docs/SPEC/ui-network-health-fixtures.json`](ui-network-health-fixtures.json) | детерминированный манифест 168 скриншот-фикстур (PH-S4B-S10) |

## 2. Блоки, источники, пороги и интерактив

| Блок | Источник (PH-S0-U02, proposal) | Интерактив, порог и honesty |
|---|---|---|
| `vrf-histograms` | `prometheus_metric`: `ph_vrf_output_histogram{epoch}` (proposal) | гистограмма VRF-выходов по узлам за эпоху (сигнал Sybil-концентрации, G9) с визуальной границей алерта `> 25%` враждебных слотов за эпоху (SLO §7); выбор эпохи, подсветка аномальных узлов; табличная альтернатива (узел / доля / алерт / источник); нет метрики — `unavailable`, не нулевая гистограмма |
| `first-attempt-threshold` | `prometheus_metric`: `ph_witness_round_first_attempt_ratio` (proposal) | график доли раундов, собравших порог `t` с первой попытки, с целевой линией `> 99%` (ARCHITECT §10, G2); выбор эпохи; табличная альтернатива (эпоха / доля / цель / источник); нет метрики — `unavailable`, не «100%» по умолчанию |
| `anchor-lag` | `prometheus_metric`: `ph_anchor_lag_seconds` (proposal) | график лага BTC/ETH с SLO `<= 600 с` (≤ 10 мин) и алертом при `>= 2` пропусках подряд (ARCHITECT §7, §10); фильтр сети; табличная альтернатива (сеть / лаг / пропуски / алерт / источник); нет метрики — `unavailable`, не «0 секунд» |
| `slot-concentration-16` | `prometheus_metric`: `ph_witness_slot_per16_concentration` (proposal) | концентрация witness-слотов по /16-подсетям: сортировка по доле, фильтр префикса, клавиатурный drill-down до узлов (`Enter`/`Space`); табличная альтернатива (/16 / доля / узлы / источник); нет метрики — `unavailable`, не пустой список подсетей |

## 3. Роутинг, адаптер и источники

| Hash-маршрут | Фокус блока |
|---|---|
| `#/network-health` | `network-health` |
| `#/network-health/vrf/{epoch}` | `network-health.vrf-histograms` |
| `#/network-health/threshold/{epoch}` | `network-health.first-attempt-threshold` |
| `#/network-health/anchor-lag/{network}` | `network-health.anchor-lag` |
| `#/network-health/16/{prefix16}` | `network-health.slot-concentration-16` |

Live-события для экрана не определены (`ui-screens-v0.md` §3, `live: NO_LIVE`). Контракт [`NetworkHealthAdapter`](../../crates/ph_ui_adapter/src/network_health.rs) (PH-S4B-U12) возвращает только `DataState<T>`; `Unavailable` не имеет поля значения на уровне типа. [`NetworkHealthView`](../../crates/ph_ui_network_health/src/lib.rs) добавляет типизированные ряды и чистые функции алертов (`vrf_alert`, `first_attempt_alert`, `anchor_lag_alert`) на целочисленной основе без float. Пороги из ARCHITECT — дизайн-границы, а не измеренные значения. JS отклоняет любое значение без `source.kind = prometheus_metric`, непустого `source.ref` и явного `proposal`; при отсутствии данных или невалидном источнике блок переходит в `Unavailable`.

## 4. i18n и доступность
Все локализуемые строки берутся из `tools/design/i18n/{en,ru,zh}/network-health.toml` (28 ключей на локаль, грамматика `screen.block.element.state`) и встроены в шаблоны генератором; технические идентификаторы (`prometheus_metric`, proposal-имена метрик, `BTC`, `ETH`, `/16`, `> 25%`, `> 99%`, `600s`, `2 skips`) не переводятся. Паритет проверяется `check_i18n_parity`.

**Табличная альтернатива:** каждая из 4 диаграмм рендерит видимую `<table data-h-extra="table-alternative">` с `<caption>`, `<th scope="col">` и колонкой источника; визуальная часть помечена `role="img"` + `aria-label` + `aria-describedby` на таблицу. Кнопка `table_alternative` (`aria-expanded`) убирает визуальный граф, оставляя таблицу доступной. Skip-link, видимый focus-ring через токен, `aria-current`, `aria-busy` на скелетоне, `role="alert"` на `ErrorBanner`, `tabindex="0"` + `aria-describedby` на `unavailable`-бейдже, сохранение/восстановление фокуса при hash-роутинге. Motion (`--ph-duration-*`, `--ph-easing-*`) отключается при `prefers-reduced-motion: reduce`. Контраст ≥ 4.5:1 обеспечивается токенами v1 (`check_contrast`).

## 5. Definition of Done (PH-S4B-U07)

- [x] Четыре блока из `ui-screens-v0.md` §2.4, все 7 состояний через `DataState` + `ValueWithSource`, источник `prometheus_metric` (proposal) у каждого значения.
- [x] Гистограмма VRF по узлам за эпоху с визуальной границей алерта `> 25%` (SLO §7).
- [x] Доля раундов с порогом с 1-й попытки с целевой линией `> 99%` (ARCHITECT §10).
- [x] Лаг якорей BTC/ETH: SLO `<= 600 с`, алерт при `>= 2` пропусках подряд.
- [x] Концентрация witness-слотов по /16: сортировка по доле, drill-down до узлов с клавиатуры.
- [x] Все метрики из мониторинга через data-adapter; недоступный мониторинг — `UnavailableBadge`, не «0».
- [x] Графики на motion/цветовых токенах v1; у каждой диаграммы табличная альтернатива для screen readers (вклад в axe-core гейт PH-S4B-S10).
- [x] i18n en/ru/zh из одного контура; скриншот-фикстуры 168 комбинаций и манифест для PH-S4B-S10.
- [x] Блокирующие CI-гейты `gen_network_health --check`, `check_color_literals` и «no mock in prod build».
- [ ] SPA-интеграция по выбранному в U11 стеку, реальный Prometheus-транспорт (PH-S6-O03) и PNG-базлайны — `Planned`.

Каталог фикстур: `tools/design/network-health/network-health.html?theme={theme}&lang={locale}&state={block}:{state}` ( `{theme}` ∈ dark/light, `{locale}` ∈ en/ru/zh ).
