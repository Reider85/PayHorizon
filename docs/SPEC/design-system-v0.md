# PayHorizon — Design system v0 / v1 (PH-S0-U01, PH-S4B-U01)

> **Версия:** 0 (§1–§5, реализовано в PH-S0-U01) + 1 (§6, PH-S4B-U01) + темизация (§7, PH-S4B-U02). **Статус:** `tokens.toml` v1 и темы dark/light — реализованы; стек рендеринга по-прежнему не выбран.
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
- PH-S4B-U01/U02 — tokens v1 (§6, закрыт) и экранная интеграция после выбора стека (ADR-PH-0008).

---

## 6. Design system v1 (PH-S4B-U01)

> **Основание:** [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md), ARCHITECT §14, AI-8.
> **Honesty:** все новые значения палитры и метрик — **proposal** (в ADR/ARCHITECT чисел нет);
> стек рендеринга не выбран (ADR-PH-0008 отложен); `tokens.toml` v1 — аддитивное расширение v0,
> ни один ключ, CSS-переменная или константа v0 не переименована и не удалена.

### 6.1 Changelog v0 → v1

| Область | Изменение (только добавление) | Потребитель |
|---|---|---|
| `meta` | `version = "1"`, `changelog_v1` | `ph_design` |
| `color.{dark,light}.data_state` | `skeleton`, `skeleton_highlight` (декоративная заливка скелетона, без текста), `surface_{loading,empty,partial,error,offline,unavailable}` (тонированные фоны), `border_{error,offline,unavailable}` | PH-S4B-U02, PH-S4B-U03 |
| `motion` | `duration_{skeleton,dag_expand,palette,tooltip}`, `easing_{skeleton,dag,palette}` | PH-S4B-U03 (скелетоны), PH-S4B-U05 (DAG), PH-S4B-U08 (палитра) |
| `component.{button,input,table,badge,tooltip,chart,command_palette}` | метрики: высоты, отступы, радиусы, толщины линий/гистограмм/DAG-рёбер | PH-S4B-U03..U08 |
| `color.{dark,light}.component.*` | цвета тех же 7 компонентов отдельно для dark и light | PH-S4B-U02..U08 |
| `[[contrast.pairs]]` | 30 → 76 пар (по 38 на тему): добавлены состояния на `surface_*` и все новые пары «текст/фон» компонентов | `check_contrast` |

### 6.2 Структура и резолвинг ссылок

- Цветовые значения в секциях `color.{theme}*` — hex (`#RRGGBB`) **или ссылка** на другой токен:
  короткое имя ключа (`bg = "surface"`, `error_text = "error"`) либо явный путь
  (`foreground = "component.button.text"`).
- `ph_design::resolve_color` разрешает цепочки ссылок с защитой от циклов; неизвестный токен
  или цикл → ошибка валидации (без паники). В сгенерированные `tokens.css`/`tokens.rs`
  попадают разрезолвленные hex, поэтому потребители не зависят от синтаксиса ссылок.
- CSS-переменные v1: `--ph-color-state-*`, `--ph-color-component-<component>-*`,
  `--ph-component-<component>-*`, новые `--ph-duration-*`/`--ph-easing-*` (имена v0-переменных
  сохранены, включая `--ph-font-size_lg`).
- Константы `tokens.rs` v1: `COLOR_{THEME}_STATE_*`, `COLOR_{THEME}_COMPONENT_{COMPONENT}_*`,
  `COMPONENT_{COMPONENT}_*`, `MOTION_*`.

### 6.3 Контраст и состояния

- Все 76 пар «текст/фон» в обеих темах проходят `check_contrast` с порогом `min_centi = 450`
  (≥ 4.50:1, WCAG AA); минимальный фактический запас — **4.88:1** (`light/state-offline-surface`).
- Disabled-текст проверяется тем же порогом ≥ 4.5:1 (более читаемый вариант, без ослабления
  контраста); отдельное правило WCAG для disabled закрепляется в PH-S4B-U02.
- `skeleton` / `skeleton_highlight` не несут текста и не входят в текстовые контрастные пары;
  порог нетекстового контраста (WCAG 1.4.11) фиксируется при реализации компонента в PH-S4B-U03.

### 6.4 Процесс правки v1

1. Править **только** `tools/design/tokens.toml`; новые ключи добавлять аддитивно, не переименовывая v0.
2. Перегенерировать и проверить:
   ```bash
   cargo run -p ph_design --bin gen_tokens
   cargo run -p ph_design --bin gen_tokens -- --check
   cargo run -p ph_design --bin check_contrast
   cargo run -p ph_ui_qa
   cargo run -p ph_ui_qa -- --check
   ```
3. Коммитить `.toml` и сгенерированные файлы в одном коммите; CI-джоба
   `generated-files-check` делает регенерацию и `git diff --exit-code`.
4. При изменении hex/порога пересчитать комментарии контраста в `tokens.toml`
   (`check_contrast` печатает фактические значения).

### 6.5 Definition of Done v1 (PH-S4B-U01)

- [x] `meta.version = "1"`, ключи и имена v0 сохранены (`git diff` содержит только добавления).
- [x] data-state, motion и компонентные токены покрывают обе темы; `ph_design::Tokens::validate()` зелёный.
- [x] Codegen идемпотентен (`gen_tokens --check`, пустой `git diff` при повторном запуске).
- [x] `check_contrast` зелёный на всех 76 парах ≥ 4.5:1.
- [x] Сгенерированный `docs/SPEC/ui-qa-baseline.md` использует фактическое число пар (без хардкода «30»).
- [x] Токены стек-независимы: ни одного импорта UI-фреймворка; `cargo fmt`/`clippy`/`test --workspace` зелёные.

---

## 7. Темизация: dark-first + light (PH-S4B-U02)

> **Основание:** [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md), ARCHITECT §14, §15 (AI-8), §16 (V-UI-01).
> **Honesty:** стек рендеринга не выбран (ADR-PH-0008; триггер не закрыт), поэтому реализация стек-независима (plain JS/CSS), а PNG-скриншот-базлайны отложены до PH-S4B-U11/U12/S10. Полный контракт — в [design-theme-v1.md](design-theme-v1.md).

| Артефакт | Роль |
|---|---|
| [`tools/design/theme/bootstrap.js`](../../tools/design/theme/bootstrap.js) | синхронный FOUC-бутстрап в `<head>` до `tokens.css` |
| [`tools/design/theme/theme-provider.js`](../../tools/design/theme/theme-provider.js) | `PHTheme`: выбор/сохранение темы, дефолт `prefers-color-scheme`, подписки |
| [`tools/design/theme/theme-fixtures.html`](../../tools/design/theme/theme-fixtures.html) | витрина обеих тем и состояний, только `var(--ph-*)` |
| [`docs/SPEC/design-contrast-report.md`](design-contrast-report.md) | регенерируемый отчёт `check_contrast` по всем 76 парам + состояния |
| [`docs/SPEC/design-theme-fixtures.json`](design-theme-fixtures.json) | манифест фикстур для screenshot-diff PH-S4B-S10 |

**Правила:**
1. Цвета компонентов — только через токены (`var(--ph-*)` / `tokens.rs`); блокирующий линт `cargo run -p ph_design --bin check_color_literals` в `generated-files-check`. Разрешены литералы только в `tokens.toml` и сгенерированных `tokens.css`/`tokens.rs`.
2. Контраст ≥ 4.5:1 (WCAG AA) проверяется на всех 76 текстовых парах, включая состояния error-баннера, unavailable-бейджа и disabled-контролов; disabled закреплён по более строгому правилу (≥ 4.5:1 без исключения WCAG 1.4.3); `skeleton` — декоративная заливка, фактические ratios честно выводятся в отчёте без пометки «pass» по текстовому гейту.
3. Регенерация отчёта и манифеста — часть `generated-files-check` (`git diff --exit-code`).

### 7.1 Definition of Done (PH-S4B-U02)

- [x] Dark-first + light через `[data-theme]`, FOUC-защита, сохранение выбора, дефолт `prefers-color-scheme`.
- [x] Линт цветов и отчёт контраста в блокирующих CI-гейтах.
- [x] HTML-фикстура обеих тем + манифест (PNG-базлайны — `Planned`, PH-S4B-S10).
- [x] `gen_tokens --check`, `check_contrast`, `check_color_literals`, `gen_theme_fixtures --check`, `cargo fmt`/`clippy`/`test --workspace` зелёные.
