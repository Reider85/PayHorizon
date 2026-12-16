# PayHorizon — Design system v0 (PH-S0-U01)

> **Версия:** 0. **Статус:** Stage 0 — реализовано (PH-S0-U01).
> **Основание:** [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md), ARCHITECT §14, AI-8.
> **Honesty:** стек рендеринга не выбран (ADR-PH-0008 отложен); конкретные значения палитры и
> метрик — **proposal**, т.к. в ADR/ARCHITECT чисел нет. Контраст посчитан `ph_design` и
> зафиксирован комментариями в `tokens.toml`; кроссплатформенность CI заявляется только после
> реального прогона GitHub Actions.

## 1. Единый источник и артефакты

| Файл | Роль | Правило |
|---|---|---|
| [`tools/design/tokens.toml`](../../tools/design/tokens.toml) | единственный источник | редактируется вручную |
| [`tools/design/tokens.css`](../../tools/design/tokens.css) | web: CSS custom properties, dark/light через `[data-theme]` | генерируется, ручные правки запрещены |
| [`tools/design/tokens.rs`](../../tools/design/tokens.rs) | задел desktop-клиента: простые `pub const` | генерируется, ручные правки запрещены |
| [`crates/ph_design`](../../crates/ph_design) | Rust-парсер, рендеры и WCAG-гейт | без внешних зависимостей, `#![forbid(unsafe_code)]` |

Парсер поддерживает ограниченное подмножество TOML: секции `[a.b]`, массивы таблиц
`[[contrast.pairs]]`, строки, целые, комментарии. Float, wall-clock и случайность в модели
запрещены: порог контраста хранится как `min_centi` (сотые доли, `450` = 4.50:1).

## 2. Структура токенов

| Секция | Содержимое |
|---|---|
| `meta` | `version = "0"`, пометка `palette_note` (proposal) |
| `color.dark`, `color.light` | dark-first базовая палитра: `bg`, `surface`, `surface_alt`, `text`, `text_muted`, `border`, `accent`, `accent_text`, `success`, `warning`, `error`, `info` |
| `color.{theme}.data_state` | состояния данных: `loading`, `empty`, `partial`, `error`, `offline`, `unavailable` (AI-8: недоступные данные — бейдж, не «0») |
| `typography` | `font_family`, `font_mono`, размеры `xs..xl`, веса, `line_height_normal` |
| `spacing` | `space_0..space_8` |
| `radius` | `radius_none/sm/md/lg/full` |
| `motion` | `duration_instant/fast/normal/slow`, `easing_standard/enter/exit` |
| `z_index` | `z_base/dropdown/sticky/modal/toast/overlay` |
| `breakpoints` | `bp_sm/md/lg/xl` |
| `[[contrast.pairs]]` | 30 пар: `theme`, `name`, `foreground`, `background`, `min_centi` |

Контраст текста ≥ 4.5:1 (WCAG AA) в обеих темах проверяется для всех 30 пар; минимальный
фактический запас — 5.08:1 (`light/success`), т.е. гейт не на грани порога.

## 3. Процесс правки токенов

1. Править **только** `tools/design/tokens.toml`; новые значения палитры остаются proposal до ADR.
2. Перегенерировать артефакты:
   ```bash
   cargo run -p ph_design --bin gen_tokens
   cargo run -p ph_design --bin gen_tokens -- --check
   cargo run -p ph_design --bin check_contrast
   ```
3. Коммитить `.toml` и оба сгенерированных файла в одном коммите; CI-джоба
   `generated-files-check` делает регенерацию и `git diff --exit-code` (PH-S0-O08).
4. Менять шестнадцатеричные значения или порог только с пересчётом комментариев контраста
   в `tokens.toml`: `check_contrast` печатает фактические значения.

## 4. Definition of Done для будущих итераций

- [ ] Все обязательные секции/ключи presence-валидируются `ph_design::Tokens::validate()`.
- [ ] Рендеры детерминированы: повторный запуск даёт пустой `git diff`.
- [ ] `cargo run -p ph_design --bin check_contrast` завершается кодом 0; все пары ≥ 4.5:1.
- [ ] Token-правка не заглубляет стек рендеринга: ни одного импорта UI-фреймворка в артефактах.
- [ ] Новые состояния данных проходят через `data_state` и получают контраст-пару.
- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` зелёные.

## 5. Связи

- PH-S0-U01 — этот work-item; PH-S0-O08 — CI-джоба `generated-files-check`.
- PH-S0-U02..U05 — карта экранов, i18n, матрица стека, QA-базлайн (используют v0 как вход).
- PH-S4B-U01/U02 — будущие tokens v1 и экранная интеграция после выбора стека (ADR-PH-0008).
