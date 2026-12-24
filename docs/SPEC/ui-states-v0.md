# PayHorizon — состояния данных v0 (PH-S4B-U03)

> **Версия:** v0. **Статус:** стек-независимый контракт и каталог реализованы (PH-S4B-U03); SPA/Storybook-интеграция — `Planned` до PH-S4B-U11/U12.
> **Основание:** AI-8, V-UI-02, ADR-PH-0007; [tokens.toml v1](../../tools/design/tokens.toml) (PH-S4B-U01), [design-theme-v1.md](design-theme-v1.md) (PH-S4B-U02), [ui-screens-v0.md](ui-screens-v0.md) (PH-S0-U02), [ui-i18n-v0.md](ui-i18n-v0.md) (PH-S0-U03).
> **Honesty:** стек рендеринга не выбран (ADR-PH-0008, триггер PH-S4B-U11 не закрыт); в каталоге нет ни одного числового значения — только плейсхолдеры источников. PNG-базлайны и Storybook-интеграция не выдаются за реализованные (PH-S4B-S10).

## 1. Контракт `DataState<T>`

Единый источник — [`crates/ph_ui_states`](../../crates/ph_ui_states); PH-S4B-U12 переиспользует этот тип в data-adapter, не дублируя его.

| Вариант | Компонент | Правило (AI-8) |
|---|---|---|
| `Loading { geometry }` | `Skeleton` | геометрия выводится из блока `ph_ui_screens::SCREENS`, motion — токены `--ph-duration-skeleton` / `--ph-easing-skeleton`; `prefers-reduced-motion` отключает анимацию |
| `Empty { explanation_key, action_key }` | `EmptyState` | объяснение из `ph_i18n`, явное действие (refresh) |
| `Partial { values, unavailable }` | `PartialBadge` + `ValueWithSource` | перечислены все недоступные DataSource/метрики; доступные значения только с provenance |
| `Error { error: UiError }` | `ErrorBanner` | типизированный код (`DATA_SOURCE`, `TRANSPORT`, `DECODE`, `VALIDATION`, `TIMEOUT`), retry по `retryable` |
| `Offline { last, source }` | `OfflineBanner` | последнее значение только с источником и явной пометкой `data-stale="true"`; без пометки «стухшие» данные не показываются |
| `Unavailable { source }` | `UnavailableBadge` | тултип-источник (какой DataSource/метрика не ответила); **нет поля значения на уровне типа** — ноль, заглушка и прошлое значение невозможны |
| `Ready(ValueWithSource<T>)` | `ValueWithSource` | единственный путь отображения фактического значения |

**Type-level запрет:** поля `ValueWithSource<T>` и `Provenance` приватные, `Default` не реализован; рендер блока возможен только через `render_block(&DataState<T>, ...)` — перегрузки «просто `T`» не существует. `UnavailableSource::new` требует ключ `*.message.unavailable` из паритетного i18n-контура, гарантирующего локализованный маркер `unavailable` / `недоступно` / `不可用`.

## 2. Правило источников (ValueWithSource)

Каждое числовое/статусное значение отображается парой «значение + источник» (`data-source-kind`, `data-source-ref`, `data-proposal`); допустимые типы источников — `anchor_id`, `dht_key`, `prometheus_metric`, `round`, `txid` из PH-S0-U02. Источник обязателен при конструировании, пустая ссылка отклоняется.

## 3. Каталог состояний и базлайн screenshot-diff

- Витрина: [`tools/design/states/states-catalog.html`](../../tools/design/states/states-catalog.html) — 4 экрана × 16 блоков × 7 состояний (6 + `ready`) на [tokens v1](../../tools/design/tokens.css) в обеих темах (`?theme=dark` / `?theme=light`), с FOUC-бутстрапом и переключателем `PHTheme`.
- Стили: [`tools/design/states/states.css`](../../tools/design/states/states.css) — только `var(--ph-*)`; блокирующий линт `check_color_literals` покрывает каталог и крейт `ph_ui_states`.
- Манифест: [`docs/SPEC/ui-states-fixtures.json`](ui-states-fixtures.json) — детерминированный вход для screenshot-diff (PH-S4B-S10); генерируется `cargo run -p ph_ui_states --bin gen_states_catalog`.
- Storybook/эквивалент по выбранному стеку, SPA-интеграция и PNG-базлайны: `Planned` (PH-S4B-U11/U12/S10).

## 4. Доступность (WCAG AA)

Контраст всех текстовых пар из токенов v1 ≥ 4.5:1 (76 пар, `check_contrast`, PH-S4B-U01/U02). Бейдж `unavailable` имеет `tabindex="0"`, `aria-describedby` и тултип с источником; `ErrorBanner` — `role="alert"`, `Skeleton` — `aria-busy="true"`; видимый focus-ring через токен; анимация скелетона отключается при `prefers-reduced-motion`.

## 5. Definition of Done (PH-S4B-U03)

- [x] Компоненты `Skeleton`, `EmptyState`, `PartialBadge`, `ErrorBanner`, `OfflineBanner`, `UnavailableBadge`, `ValueWithSource`.
- [x] Honesty-правило `unavailable` закреплено type-level: без значения, с тултипом-источником.
- [x] Паттерн «значение + источник» (`ValueWithSource`) обязателен для всех значений.
- [x] Каталог состояний обеих тем + манифест для screenshot-diff (`docs/SPEC/ui-states-fixtures.json`).
- [x] Блокирующий CI-гейт кодгена и линта цветов (`gen_states_catalog --check`, `check_color_literals`).
- [ ] SPA/Storybook-интеграция, axe-core и PNG-базлайны — `Planned` (PH-S4B-U11/U12/S10).
