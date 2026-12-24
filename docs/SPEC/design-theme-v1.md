# PayHorizon — Темизация UI v1 (PH-S4B-U02)

> **Версия:** v1. **Статус:** реализовано (PH-S4B-U02); интеграция в SPA — PH-S4B-U12 после ADR-PH-0008 amendment.
> **Основание:** [ADR-PH-0007](../ADR/ADR-PH-0007-ui-design-system.md), ARCHITECT §14, §15 (AI-8), §16 (V-UI-01); [design-system-v0.md](design-system-v0.md) §6; [tokens.toml](../../tools/design/tokens.toml) v1.
> **Honesty:** стек рендеринга не выбран (ADR-PH-0008, триггер не закрыт), поэтому провайдер темизации стек-независим (plain JS/CSS), а PNG-скриншот-базлайны помечены `Planned` до PH-S4B-U11/U12/S10.

## 1. Контракт `[data-theme]`

| Аспект | Решение |
|---|---|
| Атрибут | `document.documentElement.dataset.theme` = `dark` \| `light` |
| Dark-first | `:root, [data-theme="dark"]` в сгенерированном `tokens.css`; `light` — явный opt-in |
| Дефолт | `prefers-color-scheme: light` → `light`, иначе (dark / no-preference / нет API) → `dark` |
| Сохранение | `localStorage['ph-theme']` = `dark` \| `light`; невалидное значение игнорируется; при недоступном storage тема работает на текущую сессию |
| Системная реакция | `matchMedia` change применяется, **только если** пользователь явно не сохранял выбор (`useSystemTheme()` сбрасывает сохранение) |
| Побочный эффект | `root.style.colorScheme = theme` (синхронно с атрибутом, без цветовых литералов) |

Источники: [`tools/design/theme/bootstrap.js`](../../tools/design/theme/bootstrap.js) (синхронный FOUC-бутстрап) и [`tools/design/theme/theme-provider.js`](../../tools/design/theme/theme-provider.js) (`PHTheme.getTheme`, `setTheme`, `useSystemTheme`, `subscribe`).

### FOUC-защита

`bootstrap.js` подключается **синхронно в `<head>` до `<link rel="stylesheet" href=".../tokens.css">`**, применяя `data-theme` до первого рендера. При строгом CSP допустимо инлайнить тот же код с `hash`/`nonce` (в U12 при настройке заголовков). Проверка на витрине: [`theme-fixtures.html`](../../tools/design/theme/theme-fixtures.html) поддерживает `?theme=dark` / `?theme=light` для детерминированных снимков обеих тем.

## 2. Запрет хардкода цветов

Правило: **все цвета компонентов — только через токены** (`var(--ph-*)` из `tokens.css` либо константы `tokens.rs`).

- Единственный источник литералов: `tools/design/tokens.toml`; разрешённые сгенерированные файлы: `tools/design/tokens.css`, `tools/design/tokens.rs`.
- Блокирующий линт: `cargo run -p ph_design --bin check_color_literals` (шаг `generated-files-check` в [ci.yml](../../.github/workflows/ci.yml)).
- Область сканирования: `tools/design/theme/`, `src/ui/`, `crates/ph_ui*` (файлы `.css`, `.html`, `.js`, `.rs`, `.ts`, `.tsx`); комментарии исключены; детектируются `#RGB[A]`, `#RRGGBB[A]`, `rgb()/rgba()/hsl()/hsla()`, базовые именованные CSS-цвета; выход `file:line` + exit 2 при нарушениях.

## 3. Контраст по состояниям (≥ 4.5:1)

Гейт `cargo run -p ph_design --bin check_contrast` проверяет все 76 текстовых пар обеих тем и регенерирует [design-contrast-report.md](design-contrast-report.md) (включён в `git diff --exit-code` CI). Отчёт отдельно выделяет состояния: error-баннер (`state-error-surface`), unavailable-бейдж (`badge-unavailable`), disabled-контролы (`button-disabled`, `input-disabled`), а также остальные `surface_*`/`badge-*`/`state-*` пары.

**Правило WCAG для disabled:** WCAG 2.1 §1.4.3 исключает неактивные контролы из требования 4.5:1, но PayHorizon фиксирует более строгое правило — disabled-текст остаётся ≥ 4.5:1 (более читаемый вариант); ослабление контраста для disabled запрещено.

**Декоративный skeleton:** `skeleton` / `skeleton_highlight` не несут текста и не входят в текстовые контрастные пары. Фактические отношения к фону (dark ~1.48:1, light ~1.21:1) честно напечатаны в отчёте без пометки «pass» по 4.5:1; требование нетекстового контраста (WCAG 1.4.11) фиксируется при реализации компонента в PH-S4B-U03.

## 4. Скриншот-фикстуры обеих тем

- Витрина: [`tools/design/theme/theme-fixtures.html`](../../tools/design/theme/theme-fixtures.html) — `base`, `error-banner`, `unavailable-badge`, `disabled-button`, `disabled-input`, `skeleton` в обеих темах; только `var(--ph-*)`, без внешних зависимостей, с FOUC-бутстрапом и переключателем `PHTheme`.
- Манифест: [`docs/SPEC/design-theme-fixtures.json`](design-theme-fixtures.json) — генерируется `cargo run -p ph_design --bin gen_theme_fixtures` (`--check` в CI); содержит контракт темы и ожидаемые пары/контрасты по каждому состоянию.
- **PNG-базлайны и screenshot-diff CI:** `Planned` (PH-S4B-S10; требуют выбранного стека U11 и каркаса SPA U12). Фикстурная разметка не выдаётся за реальные снимки экранов (AI-8).

## 5. Definition of Done (PH-S4B-U02)

- [x] Dark-first + light через `[data-theme]`, FOUC-защита, сохранение выбора, дефолт `prefers-color-scheme`.
- [x] Линт запрета литеральных цветов в блокирующем CI-гейте рядом с generated files check.
- [x] Контраст ≥ 4.5:1 на всех 76 текстовых парах, включая состояния; отчёт регенерируется гейтом; зафиксированы отдельные правила WCAG для disabled и декоративного skeleton.
- [x] HTML-фикстура обеих тем + детерминированный манифест для screenshot-diff (PNG — Planned до U11/U12/S10).
- [x] `gen_tokens --check`, `check_contrast`, `check_color_literals`, `gen_theme_fixtures --check`, `cargo fmt`/`clippy`/`test --workspace` зелёные.
