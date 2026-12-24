# PayHorizon — QA-план и a11y/honesty baseline v0 (PH-S0-U05)

> **Версия:** v0. **Статус:** Stage 0 — гейты зафиксированы; внедрение в Stage 4B (PH-S4B-S10).
> **Сгенерировано:** `cargo run -p ph_ui_qa` из [`crates/ph_ui_qa`](../../crates/ph_ui_qa). Не редактировать вручную.
> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14, §15 (AI-8), §16 (V-UI-01/02); [ROADMAP.md](../../analytics/ROADMAP.md) §3, §6.1; [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md); [промпт PH-S0-U05](../../analytics/prompt-stage0.md); [карта экранов v0](ui-screens-v0.md) (PH-S0-U02); [design-system-v0.md](design-system-v0.md) (PH-S0-U01).
> **Honesty:** гейты, требующие работающего UI (axe-core, Lighthouse, screenshot-diff), помечены `Planned` и внедряются в Stage 4B; единственный действующий CI-гейт Stage 0 — контраст ≥ 4.5:1 (`ph_design`). Параметры раннера, зависящие от отложенного решения ADR-PH-0008, помечены `unknown`, а не выдуманными числами.
> **AI-8:** каждое значение несёт источник (`txid` / `round` / `anchor_id` / метрика Prometheus / DHT-ключ); недоступные данные — `unavailable`-бейдж, не заглушка и не «0».

## 1. Реестр QA-гейтов

| ID | Гейт | Требование | Enforcement | Статус | Источник |
|---|---|---|---|---|---|
| `a11y-axe` | axe-core audit каждого экрана (WCAG AA) | axe-core на каждом из 4 экранов; 100% экранов без critical-нарушений WCAG AA | CI-джоба axe-core на каждый экран с появлением кода; внедрение — PH-S4B-S10 | Planned (Stage 4B) | ARCHITECT §14, §15 (AI-8), §16 (V-UI-01); ROADMAP §6.1; PH-S0-U02 |
| `contrast` | Контраст ≥ 4.5:1 в dark и light | все пары «фон/текст» обеих тем ≥ 4.5:1 (число пар — из tools/design/tokens.toml) | `cargo run -p ph_design --bin check_contrast` — блокирующий CI-гейт Stage 0 | Implemented (CI Stage 0) | ADR-PH-0007; ARCHITECT §15 (AI-8); PH-S0-U01; crates/ph_design |
| `no-hardcoded-colors` | Запрет литеральных цветов вне токенов | все цвета компонентов только через var(--ph-*) / константы tokens.rs | `cargo run -p ph_design --bin check_color_literals` — блокирующий CI-гейт PH-S4B-U02 | Implemented (CI Stage 0) | ADR-PH-0007; ARCHITECT §14; PH-S4B-U02; crates/ph_design |
| `keyboard-first` | Keyboard-first и командная палитра (⌘K) | навигация с клавиатуры и командная палитра — требование, а не улучшение | 12 команд ⌘K с резолвимыми целями в crates/ph_ui_screens; проверка в ревью Stage 4B | Specified (Stage 0) | ARCHITECT §14; ROADMAP §3; PH-S0-U02 |
| `lighthouse` | Lighthouse ≥ 90 (performance / a11y) | ≥ 90 performance и ≥ 90 a11y на эталонном CI-раннере | CI-джоба Lighthouse на эталонном раннере; внедрение — PH-S4B-S10 | Planned (Stage 4B) | ROADMAP §6.1; ARCHITECT §14 (QA-гейты); PH-S0-U04; PH-S4B-U11 |
| `screenshot-diff` | Визуальная регрессия screenshot-diff | снимки 4 экранов × 6 состояний (loading/empty/partial/error/offline/unavailable) | CI screenshot-diff по ключевым экранам и состояниям; внедрение — PH-S4B-S10 | Planned (Stage 4B) | PH-S0-U02 (SCREENS, STATE_IDS); ROADMAP §3; PH-S4B-S10 |
| `honesty-ai8` | Honesty-чек-лист (AI-8) код-ревью Stage 4B | источник у каждого значения, unavailable-бейдж вместо заглушки/«0», без фиктивных чисел | ревью-чек-лист Stage 4B (раздел 5); внедрение — PH-S4B-S10 | Specified (Stage 0) | ARCHITECT §15 (AI-8), §16 (V-UI-02); PH-S0-U02, PH-S0-U03 |

`Implemented` — блокирующий гейт уже действует в Stage 0; `Specified` — требование зафиксировано и проверяется в ревью; `Planned` — проверка появится вместе с кодом экранов (PH-S4B-S10).

## 2. A11y-базлайн (WCAG AA)

- `a11y-axe`: axe-core-аудит каждого из 4 экранов в CI, WCAG AA; KPI — 100% экранов без critical-нарушений. Угроза V-UI-01 (a11y-регрессия), инвариант AI-8. В Stage 0 объём экранов и состояний задан картой `ph_ui_screens`; сама проверка — Stage 4B (PH-S4B-S10).
- `contrast`: порог ≥ 4.5:1 в обеих темах (dark-first + light); единственный действующий гейт Stage 0 — `cargo run -p ph_design --bin check_contrast` из PH-S0-U01/PH-S4B-U01, 76 пар «фон/текст» в `tools/design/tokens.toml`.
- `keyboard-first`: keyboard-first-навигация и командная палитра ⌘K — требование, а не улучшение. 12 команд с резолвимыми целями описаны в PH-S0-U02; реализация и проверка фокуса/announcements — Stage 4B.

## 3. Performance-гейт и эталонный CI-раннер

Гейт `lighthouse`: Lighthouse ≥ 90 по performance и ≥ 90 по a11y. Цифры из KPI ROADMAP §6.1 сравнимы только при неизменной конфигурации раннера. Известные параметры зафиксированы ниже; неизвестные помечены `unknown` и должны быть зафиксированы до первого замера (иначе результаты несравнимы).

| Параметр | Значение | Статус | Источник |
|---|---|---|---|
| `runner-os` | ubuntu-latest (generated-files-check) | fixed | .github/workflows/ci.yml; PH-S0-O08 |
| `toolchain` | rust-toolchain.toml, channel 1.97.1 | fixed | rust-toolchain.toml; PH-S0-O08 |
| `themes` | dark + light (аудируются обе темы) | fixed | ADR-PH-0007; tools/design/tokens.toml (PH-S0-U01) |
| `min-contrast` | ≥ 4.5:1 (ph_design::DEFAULT_MIN_CONTRAST_CENTI = 450) | fixed | crates/ph_design; PH-S0-U01 |
| `base-locale` | unknown — en/ru/zh равноправны; базовую локаль зафиксировать в ADR-PH-0008 amendment | unknown | ADR-PH-0007 §6; PH-S0-U03 |
| `viewport` | unknown — параметры зависят от выбранного rendering-стека | unknown | ADR-PH-0008 (отложен); PH-S0-U04 |
| `lighthouse-cli` | unknown — версию CLI и throttling-пресет зафиксировать при внедрении гейта | unknown | PH-S4B-S10; ROADMAP §6.1 |
| `build-and-runs` | unknown — команда сборки/сервиса и число прогонов с агрегацией зависят от ADR-PH-0008 amendment | unknown | PH-S4B-U11; PH-S4B-S10 |

Неизвестные параметры закрываются до первого блокирующего прогона: базовая локаль и viewport — в ADR-PH-0008 amendment (PH-S4B-U11), версия Lighthouse CLI, throttling, команда сборки и число прогонов — в PH-S4B-S10. Пока они `unknown`, замер Lighthouse не является приёмкой.

## 4. Визуальная регрессия: экран × состояние

Гейт `screenshot-diff`: снимки ключевых экранов во всех шести состояниях. Набор из 4 экранов и 6 состояний взят из [`ph_ui_screens`](../../crates/ph_ui_screens) (PH-S0-U02), а не выдуман заново: 24 комбинаций.

| Экран | empty | error | loading | offline | partial | unavailable |
|---|---|---|---|---|---|---|
| `explorer` | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff |
| `agent-console` | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff |
| `wallet` | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff |
| `network-health` | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff | screenshot-diff |

Состояния `unavailable` обязаны показывать бейдж из PH-S0-U03, а не заглушку; `partial` не показывает выдуманные значения (AI-8).

## 5. Honesty-чек-лист (AI-8) для код-ревью Stage 4B

Каждый пункт — обязательная проверка ревью экранов; нарушение блока PR. Фиктивные значения — угроза V-UI-02.

1. [ ] Каждое числовое значение на экране несёт источник: txid / round / anchor_id / метрика Prometheus / DHT-ключ. _(источник: ARCHITECT §15 (AI-8); PH-S0-U02)_
2. [ ] Недоступные данные показаны явным unavailable-бейджем, никогда не заглушкой и не «0». _(источник: ARCHITECT §15 (AI-8); PH-S0-U02)_
3. [ ] Фиктивные значения запрещены (V-UI-02): ни демо-чисел, ни правдоподобных заглушек. _(источник: ARCHITECT §16 (V-UI-02); THREAT_MODEL.md)_
4. [ ] unavailable-бейдж локализован (en/ru/zh) и не содержит чисел. _(источник: ADR-PH-0007 §6; PH-S0-U03)_
5. [ ] Состояния loading/partial не подменяют отсутствующие данные выдуманными значениями. _(источник: PH-S0-U02; ARCHITECT §14)_
6. [ ] Пороги и KPI в UI сопровождаются ссылкой на документ-источник (ARCHITECT §7, ROADMAP §6.1). _(источник: ROADMAP §6.1; ARCHITECT §7)_

## 6. KPI Stage 4B как измеримые гейты

| KPI | Stage 4B | Источник |
|---|---|---|
| UI: axe-core WCAG AA (все экраны) | 100% | ROADMAP.md §6.1 |
| UI: Lighthouse performance / a11y | ≥ 90 / ≥ 90 | ROADMAP.md §6.1 |

KPI перенесены из ROADMAP §6.1 без изменения значений; это гейты приёмки Stage 4B, а не метрики Stage 0.

## 7. Definition of Done

- [x] 6 гейтов с требованиями, enforcement-механизмами и источниками.
- [x] Конфигурация эталонного раннера зафиксирована; неизвестное помечено `unknown`.
- [x] Матрица 4 экрана × 6 состояний выведена из модели `ph_ui_screens`.
- [x] KPI ROADMAP §6.1 перенесены без изменения значений.
- [x] Документ генерируется из модели и проверяется `--check`.
- [ ] axe-core 100%, Lighthouse ≥ 90/90 и screenshot-diff внедрены в CI Stage 4B (PH-S4B-S10).
- [ ] Неизвестные параметры раннера зафиксированы до первого блокирующего замера.
