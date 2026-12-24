# PayHorizon — отчёт контраста дизайн-системы (PH-S4B-U02)

> **Сгенерировано `ph_design` из `tools/design/tokens.toml` — НЕ редактировать вручную**
> **Основание:** ADR-PH-0007; ARCHITECT §14, §15 (AI-8); V-UI-01; PH-S4B-U01/U02.
> **Порог:** ≥ 4.50:1 (WCAG AA) для всех текстовых пар в обеих темах;
> **Итог:** 76 из 76 пар прошли, минимум 4.88:1, отказов: 0.

## 1. Состояния (п.3 PH-S4B-U02)

| Тема | Пара | Контраст | Порог | Статус |
|---|---|---|---|---|
| dark | state-loading-surface | 7.56:1 | 4.50:1 | OK |
| dark | state-empty-surface | 5.95:1 | 4.50:1 | OK |
| dark | state-partial-surface | 7.91:1 | 4.50:1 | OK |
| dark | state-error-surface | 5.45:1 | 4.50:1 | OK |
| dark | state-offline-surface | 4.95:1 | 4.50:1 | OK |
| dark | state-unavailable-surface | 6.19:1 | 4.50:1 | OK |
| dark | button-disabled | 5.40:1 | 4.50:1 | OK |
| dark | input-disabled | 7.04:1 | 4.50:1 | OK |
| dark | badge-unavailable | 6.19:1 | 4.50:1 | OK |
| dark | badge-partial | 7.91:1 | 4.50:1 | OK |
| dark | badge-error | 5.45:1 | 4.50:1 | OK |
| light | state-loading-surface | 6.41:1 | 4.50:1 | OK |
| light | state-empty-surface | 6.15:1 | 4.50:1 | OK |
| light | state-partial-surface | 5.28:1 | 4.50:1 | OK |
| light | state-error-surface | 5.54:1 | 4.50:1 | OK |
| light | state-offline-surface | 4.88:1 | 4.50:1 | OK |
| light | state-unavailable-surface | 6.27:1 | 4.50:1 | OK |
| light | button-disabled | 5.78:1 | 4.50:1 | OK |
| light | input-disabled | 6.15:1 | 4.50:1 | OK |
| light | badge-unavailable | 6.27:1 | 4.50:1 | OK |
| light | badge-partial | 5.28:1 | 4.50:1 | OK |
| light | badge-error | 5.54:1 | 4.50:1 | OK |

## 2. Правило WCAG для disabled-контролов

WCAG 2.1 §1.4.3 исключает неактивные (disabled) компоненты из требования ≥ 4.5:1.
PayHorizon фиксирует **более строгое правило**: disabled-текст (`button-disabled`,
`input-disabled`) сохраняет читаемость ≥ 4.5:1 в обеих темах; ослабление контраста
для состояния disabled запрещено.

## 3. Декоративные элементы (skeleton)

`skeleton` / `skeleton_highlight` — декоративная заливка без текста; порог ≥ 4.5:1
к ним **не применяется** (WCAG 1.4.11 нетекстовый контраст фиксируется при реализации
компонента в PH-S4B-U03). Фактические значения приведены для прозрачности, без
пометки «pass» по текстовому гейту:

| Тема | Пара | Контраст | Класс |
|---|---|---|---|
| dark | `skeleton` / `bg` | 1.48:1 | декоративный (без текста) |
| dark | `skeleton_highlight` / `bg` | 1.94:1 | декоративный (без текста) |
| dark | `skeleton_highlight` / `skeleton` | 1.31:1 | декоративный (без текста) |
| light | `skeleton` / `bg` | 1.21:1 | декоративный (без текста) |
| light | `skeleton_highlight` / `bg` | 1.08:1 | декоративный (без текста) |
| light | `skeleton_highlight` / `skeleton` | 1.11:1 | декоративный (без текста) |

## 4. Все текстовые пары

| Тема | Имя | Foreground | Background | Контраст | Мин. | Статус |
|---|---|---|---|---|---|---|
| dark | body | `text` | `bg` | 15.96:1 | 4.50:1 | OK |
| dark | surface | `text` | `surface` | 14.44:1 | 4.50:1 | OK |
| dark | surface-alt | `text` | `surface_alt` | 12.52:1 | 4.50:1 | OK |
| dark | muted | `text_muted` | `bg` | 7.78:1 | 4.50:1 | OK |
| dark | accent | `accent_text` | `accent` | 5.92:1 | 4.50:1 | OK |
| dark | success | `success` | `bg` | 9.55:1 | 4.50:1 | OK |
| dark | warning | `warning` | `bg` | 10.60:1 | 4.50:1 | OK |
| dark | error | `error` | `bg` | 6.82:1 | 4.50:1 | OK |
| dark | info | `info` | `bg` | 9.79:1 | 4.50:1 | OK |
| dark | state-loading | `loading` | `surface` | 8.86:1 | 4.50:1 | OK |
| dark | state-empty | `empty` | `surface` | 7.04:1 | 4.50:1 | OK |
| dark | state-partial | `partial` | `surface` | 9.59:1 | 4.50:1 | OK |
| dark | state-error | `error` | `surface` | 6.17:1 | 4.50:1 | OK |
| dark | state-offline | `offline` | `surface` | 5.55:1 | 4.50:1 | OK |
| dark | state-unavailable | `unavailable` | `surface` | 7.11:1 | 4.50:1 | OK |
| dark | state-loading-surface | `loading` | `surface_loading` | 7.56:1 | 4.50:1 | OK |
| dark | state-empty-surface | `empty` | `surface_empty` | 5.95:1 | 4.50:1 | OK |
| dark | state-partial-surface | `partial` | `surface_partial` | 7.91:1 | 4.50:1 | OK |
| dark | state-error-surface | `error` | `surface_error` | 5.45:1 | 4.50:1 | OK |
| dark | state-offline-surface | `offline` | `surface_offline` | 4.95:1 | 4.50:1 | OK |
| dark | state-unavailable-surface | `unavailable` | `surface_unavailable` | 6.19:1 | 4.50:1 | OK |
| dark | button-primary | `component.button.text` | `component.button.bg` | 5.92:1 | 4.50:1 | OK |
| dark | button-disabled | `component.button.disabled_text` | `component.button.disabled_bg` | 5.40:1 | 4.50:1 | OK |
| dark | input-text | `component.input.text` | `component.input.bg` | 12.52:1 | 4.50:1 | OK |
| dark | input-placeholder | `component.input.placeholder` | `component.input.bg` | 6.10:1 | 4.50:1 | OK |
| dark | input-disabled | `component.input.disabled_text` | `component.input.disabled_bg` | 7.04:1 | 4.50:1 | OK |
| dark | table-text | `component.table.text` | `component.table.bg` | 14.44:1 | 4.50:1 | OK |
| dark | table-text-alt | `component.table.text` | `component.table.bg_alt` | 12.52:1 | 4.50:1 | OK |
| dark | table-header | `component.table.header_text` | `component.table.bg` | 7.04:1 | 4.50:1 | OK |
| dark | badge-text | `component.badge.text` | `component.badge.bg` | 12.52:1 | 4.50:1 | OK |
| dark | badge-unavailable | `component.badge.unavailable_text` | `component.badge.unavailable_bg` | 6.19:1 | 4.50:1 | OK |
| dark | badge-partial | `component.badge.partial_text` | `component.badge.partial_bg` | 7.91:1 | 4.50:1 | OK |
| dark | badge-error | `component.badge.error_text` | `component.badge.error_bg` | 5.45:1 | 4.50:1 | OK |
| dark | tooltip-text | `component.tooltip.text` | `component.tooltip.bg` | 10.91:1 | 4.50:1 | OK |
| dark | chart-axis | `component.chart.axis_text` | `bg` | 7.78:1 | 4.50:1 | OK |
| dark | palette-text | `component.command_palette.text` | `component.command_palette.bg` | 13.48:1 | 4.50:1 | OK |
| dark | palette-selected | `component.command_palette.selected_text` | `component.command_palette.selected_bg` | 9.50:1 | 4.50:1 | OK |
| dark | palette-muted | `component.command_palette.muted_text` | `component.command_palette.bg` | 6.57:1 | 4.50:1 | OK |
| light | body | `text` | `bg` | 16.48:1 | 4.50:1 | OK |
| light | surface | `text` | `surface` | 17.37:1 | 4.50:1 | OK |
| light | surface-alt | `text` | `surface_alt` | 15.33:1 | 4.50:1 | OK |
| light | muted | `text_muted` | `bg` | 6.61:1 | 4.50:1 | OK |
| light | accent | `accent_text` | `accent` | 5.47:1 | 4.50:1 | OK |
| light | success | `success` | `bg` | 5.08:1 | 4.50:1 | OK |
| light | warning | `warning` | `bg` | 5.62:1 | 4.50:1 | OK |
| light | error | `error` | `bg` | 6.20:1 | 4.50:1 | OK |
| light | info | `info` | `bg` | 6.93:1 | 4.50:1 | OK |
| light | state-loading | `loading` | `surface` | 7.31:1 | 4.50:1 | OK |
| light | state-empty | `empty` | `surface` | 6.97:1 | 4.50:1 | OK |
| light | state-partial | `partial` | `surface` | 5.92:1 | 4.50:1 | OK |
| light | state-error | `error` | `surface` | 6.53:1 | 4.50:1 | OK |
| light | state-offline | `offline` | `surface` | 5.43:1 | 4.50:1 | OK |
| light | state-unavailable | `unavailable` | `surface` | 7.41:1 | 4.50:1 | OK |
| light | state-loading-surface | `loading` | `surface_loading` | 6.41:1 | 4.50:1 | OK |
| light | state-empty-surface | `empty` | `surface_empty` | 6.15:1 | 4.50:1 | OK |
| light | state-partial-surface | `partial` | `surface_partial` | 5.28:1 | 4.50:1 | OK |
| light | state-error-surface | `error` | `surface_error` | 5.54:1 | 4.50:1 | OK |
| light | state-offline-surface | `offline` | `surface_offline` | 4.88:1 | 4.50:1 | OK |
| light | state-unavailable-surface | `unavailable` | `surface_unavailable` | 6.27:1 | 4.50:1 | OK |
| light | button-primary | `component.button.text` | `component.button.bg` | 5.47:1 | 4.50:1 | OK |
| light | button-disabled | `component.button.disabled_text` | `component.button.disabled_bg` | 5.78:1 | 4.50:1 | OK |
| light | input-text | `component.input.text` | `component.input.bg` | 17.37:1 | 4.50:1 | OK |
| light | input-placeholder | `component.input.placeholder` | `component.input.bg` | 6.97:1 | 4.50:1 | OK |
| light | input-disabled | `component.input.disabled_text` | `component.input.disabled_bg` | 6.15:1 | 4.50:1 | OK |
| light | table-text | `component.table.text` | `component.table.bg` | 17.37:1 | 4.50:1 | OK |
| light | table-text-alt | `component.table.text` | `component.table.bg_alt` | 15.33:1 | 4.50:1 | OK |
| light | table-header | `component.table.header_text` | `component.table.bg` | 6.97:1 | 4.50:1 | OK |
| light | badge-text | `component.badge.text` | `component.badge.bg` | 15.33:1 | 4.50:1 | OK |
| light | badge-unavailable | `component.badge.unavailable_text` | `component.badge.unavailable_bg` | 6.27:1 | 4.50:1 | OK |
| light | badge-partial | `component.badge.partial_text` | `component.badge.partial_bg` | 5.28:1 | 4.50:1 | OK |
| light | badge-error | `component.badge.error_text` | `component.badge.error_bg` | 5.54:1 | 4.50:1 | OK |
| light | tooltip-text | `component.tooltip.text` | `component.tooltip.bg` | 17.37:1 | 4.50:1 | OK |
| light | chart-axis | `component.chart.axis_text` | `bg` | 6.61:1 | 4.50:1 | OK |
| light | palette-text | `component.command_palette.text` | `component.command_palette.bg` | 17.37:1 | 4.50:1 | OK |
| light | palette-selected | `component.command_palette.selected_text` | `component.command_palette.selected_bg` | 14.25:1 | 4.50:1 | OK |
| light | palette-muted | `component.command_palette.muted_text` | `component.command_palette.bg` | 6.97:1 | 4.50:1 | OK |
