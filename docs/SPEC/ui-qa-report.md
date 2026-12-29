# PayHorizon — QA-отчёт Stage 4B v0 (PH-S4B-S10)

> **Версия:** v0. **Статус:** сгенерирован из `docs/SPEC/qa-results/latest.json` джобой `ui-qa-gates` на эталонном `ubuntu-latest` (Node 22.19.0, Rust 1.97.1).
> **Сгенерировано:** `cargo run -p ph_ui_qa --bin gen_qa_report` из [`crates/ph_ui_qa`](../../crates/ph_ui_qa). Не редактировать вручную.
> **Конфигурация:** [`tools/qa/qa-config.json`](../../tools/qa/qa-config.json) — единственный источник целей, версий и порогов; базлайн требований — [`ui-qa-baseline.md`](ui-qa-baseline.md).
> **Honesty (AI-8):** аудируются стек-независимые HTML-фикстуры (`PH-S4B-U11` не закрыт); ни одного фиктивного значения; prod-сборка без `dev-mock` и i18n-паритет подтверждены блокирующими джобами.

## Статус: Awaiting first reference-runner CI run

Прогон на эталонном раннере `ubuntu-latest` ещё не публиковал `docs/SPEC/qa-results/latest.json` и PNG-базлайны. Числовых значений и снимков здесь нет по правилу honesty: замеры и базлайны публикуются первым blocking-прогоном `ui-qa-gates` при push в `main`.

## Зафиксированные гейты до первого прогона

| Гейт | Порог | Цели | Источник |
|---|---|---|---|
| `a11y-axe` | WCAG AA, 0 violations, 100% экранов | 14 | ROADMAP §6.1; ARCHITECT §14–§16 |
| `lighthouse` | performance ≥ 90 / accessibility ≥ 90, 3 прогона, медиана | 8 | ROADMAP §6.1 |
| `screenshot-diff` | pixelmatch 100 bps, макс. доля расхождения 10 bps | 54 | PH-S0-U02; PH-S4B-U03; PH-S4B-S10 |
| `honesty-ai8` | 0 фиктивных значений, 0 приватных ключей, unavailable-бейдж + provenance | 54 | ARCHITECT §15 (AI-8), §16 (V-UI-02) |

