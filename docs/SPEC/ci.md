# PayHorizon — CI-контур (PH-S0-O08)

> **Версия:** 1.14. **Статус:** Stage 0 — реализован (PH-S0-O08); добавлен релизный контур
> (`release.yml`: автоматические SemVer-теги и GitHub Releases на каждый зелёный пуш в `main`);
> fuzz-контур переведён в
> блокирующий режим PH-S1-S05; добавлен эталонный раннер бенчмарков C01–C04 (PH-S1-S05);
> добавлен блокирующий гейт детерминизма WASM DNA (PH-S1-D06); добавлены гейты темизации
> PH-S4B-U02 (отчёт контраста, линт цветов, манифест фикстур); добавлены гейты состояний
> данных PH-S4B-U03 (кодген каталога, спеки и манифеста); добавлены гейты экрана Explorer
> PH-S4B-U04 (кодген экрана, витрины состояний, спеки и манифеста фикстур); добавлены гейты
> экрана Agent console PH-S4B-U05 (кодген экрана, DAG-компонента, витрины состояний, спеки
> и манифеста фикстур); добавлены гейты экрана Wallet PH-S4B-U06 (кодген экрана, витрины
> состояний, спеки и манифеста фикстур, линт цветов); добавлены гейты экрана Network health
> PH-S4B-U07 (кодген экрана, витрины состояний, спеки и манифеста фикстур, линт цветов);
> добавлены гейты data-adapter PH-S4B-U12 (кодген спеки и манифеста,
> «no mock in prod build», сборка без `dev-mock`); добавлены гейты слоя интерактивности
> PH-S4B-U08 (кодген палитры ⌘K, hotkey-слоя и live-подписок, спеки и манифеста фикстур,
> линт цветов); добавлен блокирующий гейт i18n PH-S4B-U09 (`i18n-parity-check`: паритет 191 ключа
> en/ru/zh, глоссарий, линт хардкода строк, форматтер и золотые векторы); добавлены
> блокирующие QA-гейты PH-S4B-S10 (`ui-qa-gates`: axe-core WCAG AA, Lighthouse ≥ 90/90,
> screenshot-diff, honesty DOM, `tools/qa/qa-config.json` и `docs/SPEC/ui-qa-report.md`);
> сопровождение — PH-T-OPS03.
> **Артефакты:** [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml),
> [`.github/workflows/release.yml`](../../.github/workflows/release.yml),
> [`rust-toolchain.toml`](../../rust-toolchain.toml), валидатор [`ph_ci`](../../crates/ph_ci/src/lib.rs).
>
> **Honesty:** локально проверены те же команды, что и в CI (`fmt`, `clippy`, `build`, `test`,
> `cargo check` fuzz-скелета). Кроссплатформенная зелёность подтверждается только реальным
> прогоном GitHub Actions в первом PR; до него кроссплатформенный результат не заявляется.

## 1. Матрица и тулчейн

| Платформа | Runner | Приоритет | Блокирует PR |
|---|---|---|---|
| linux x86_64 | `ubuntu-latest` | P0 | да |
| linux aarch64 | `ubuntu-24.04-arm` | P0 | да |
| macOS | `macos-26-intel` | P0 | да |
| windows x86_64 | `windows-latest` | P3 | нет (`continue-on-error`) |

Тулчейн закреплён в `rust-toolchain.toml` (`channel = "1.97.1"`, компоненты `rustfmt`/`clippy`,
`profile = "minimal"`). Шаг `dtolnay/rust-toolchain` пиннится на ветку `@1.97.1`, где версия
захардкожена в самом action'е; input `toolchain:` не передаётся (на этой ветке он не объявлен и
даёт warning). Floating-реф (`@master`) требует обязательный вход `toolchain` и запрещён
валидатором `ph_ci`, который также сверяет ref шага с `rust-toolchain.toml`. Кеш Cargo —
`Swatinem/rust-cache@v2`.
Таймаут каждой джобы — 10 минут (для `fuzz-check` и `ui-qa-gates` — 14 минут), т.е. строго < 15 минут по требованию промпта.
Для джобы `fuzz-check` задаётся `env: RUSTUP_TOOLCHAIN: nightly`: `cargo-fuzz` собирает
таргеты с `-Zsanitizer=address`, что требует nightly и переопределяет `rust-toolchain.toml`;
остальные джобы работают на закреплённом 1.97.1.
macOS-джоба использует Intel-runner `macos-26-intel`, а не `macos-latest` (arm64): у arm64
macOS runner'ов периодически возникает дефицит capacity, из-за чего джоба 15 минут стоит в очереди
и отменяется с ошибкой `The job was not acquired by Runner of type hosted`.
Эталонный раннер бенчмарков PH-S1-S05 — `windows-latest` (Windows x86_64, MSVC, Rust 1.97.1,
criterion 0.5.1; параметры `--warm-up-time 0.5 --measurement-time 1 --sample-size 10`),
сопоставимый с замерами `libs-selection.md` §5; локальные GNU-раннеры эталонными не считаются.

## 2. Блокирующие джобы (Stage 0)

| Джоба | Команда | Назначение |
|---|---|---|
| `check` (matrix) | `cargo fmt --all -- --check` | форматирование |
| `check` (matrix) | `cargo clippy --workspace --all-targets -- -D warnings` | линты без предупреждений |
| `check` (matrix) | `cargo build --workspace --all-targets` | сборка всех таргетов |
| `check` (matrix) | `cargo test --workspace` | тесты, включая `ph_ci` |
| `generated-files-check` | `cargo run -p ph_design --bin gen_tokens`, `cargo run -p ph_design --bin check_contrast -- --report docs/SPEC/design-contrast-report.md`, `cargo run -p ph_design --bin check_color_literals`, `cargo run -p ph_design --bin gen_theme_fixtures -- --check`, `cargo run -p ph_ui_screens`, `cargo run -p ph_ui_screens -- --check`, `cargo run -p ph_i18n`, `cargo run -p ph_i18n -- --check`, `cargo run -p ph_i18n --bin check_i18n_parity`, `cargo run -p ph_i18n --bin check_i18n_hardcode`, `cargo run -p ph_ui_stack`, `cargo run -p ph_ui_stack -- --check`, `cargo run -p ph_ui_qa`, `cargo run -p ph_ui_qa -- --check`, `cargo run -p ph_ui_states --bin gen_states_catalog`, `cargo run -p ph_ui_states --bin gen_states_catalog -- --check`, `cargo run -p ph_ui_explorer --bin gen_explorer`, `cargo run -p ph_ui_explorer --bin gen_explorer -- --check`, `cargo run -p ph_ui_agent_console --bin gen_agent_console`, `cargo run -p ph_ui_agent_console --bin gen_agent_console -- --check`, `cargo run -p ph_ui_wallet --bin gen_wallet`, `cargo run -p ph_ui_wallet --bin gen_wallet -- --check`, `cargo run -p ph_ui_network_health --bin gen_network_health`, `cargo run -p ph_ui_network_health --bin gen_network_health -- --check`, `cargo run -p ph_ui_adapter --bin gen_adapter_spec`, `cargo run -p ph_ui_adapter --bin gen_adapter_spec -- --check`, `cargo run -p ph_ui_adapter --bin check_no_mock_in_prod`, `cargo check -p ph_ui_adapter --release`, `cargo run -p ph_ui_interactivity --bin gen_interactivity`, `cargo run -p ph_ui_interactivity --bin gen_interactivity -- --check`, `git diff --exit-code -- tools/design/tokens.css tools/design/tokens.rs docs/SPEC/design-contrast-report.md docs/SPEC/design-theme-fixtures.json docs/SPEC/ui-screens-v0.md docs/SPEC/ui-i18n-v0.md docs/SPEC/ui-i18n-v1.md tools/design/i18n/format.js docs/SPEC/vectors/ui-i18n-format.json docs/SPEC/ui-stack-criteria-matrix.md docs/SPEC/ui-qa-baseline.md tools/design/states/states.css tools/design/states/states-catalog.html docs/SPEC/ui-states-v0.md docs/SPEC/ui-states-fixtures.json tools/design/explorer/explorer.css tools/design/explorer/explorer.html tools/design/explorer/explorer.js tools/design/explorer/explorer-states.html docs/SPEC/ui-explorer-v0.md docs/SPEC/ui-explorer-fixtures.json tools/design/agent-console/agent-console.css tools/design/agent-console/agent-console.html tools/design/agent-console/agent-console.js tools/design/agent-console/dag.css tools/design/agent-console/dag.js tools/design/agent-console/agent-console-states.html docs/SPEC/ui-agent-console-v0.md docs/SPEC/ui-agent-console-fixtures.json tools/design/wallet/wallet.css tools/design/wallet/wallet.html tools/design/wallet/wallet.js tools/design/wallet/wallet-states.html docs/SPEC/ui-wallet-v0.md docs/SPEC/ui-wallet-fixtures.json tools/design/network-health/network-health.css tools/design/network-health/network-health.html tools/design/network-health/network-health.js tools/design/network-health/network-health-states.html docs/SPEC/ui-network-health-v0.md docs/SPEC/ui-network-health-fixtures.json docs/SPEC/ui-adapter-v0.md docs/SPEC/ui-adapter-fixtures.json tools/design/interactivity/palette.css tools/design/interactivity/palette.js tools/design/interactivity/live.js tools/design/interactivity/interactivity.html tools/design/interactivity/interactivity-states.html docs/SPEC/ui-interactivity-v0.md docs/SPEC/ui-interactivity-fixtures.json` | запрет ручных правок сгенерированных файлов, контраст ≥ 4.5:1 + отчёт по состояниям (PH-S0-U01, PH-S4B-U02), линт запрета хардкода цветов и манифест фикстур тем (PH-S4B-U02), карта экранов по модели (PH-S0-U02), i18n-паритет en/ru/zh и линт хардкода строк (PH-S0-U03, PH-S4B-U09), матрица критериев стека (PH-S0-U04), QA/a11y/honesty-базлайн (PH-S0-U05), каталог состояний + спека + манифест фикстур (PH-S4B-U03), экран Explorer + витрина состояний + спека + манифест фикстур (PH-S4B-U04), экран Agent console + DAG-компонент + витрина состояний + спека + манифест фикстур (PH-S4B-U05), экран Wallet + витрина состояний + спека + манифест фикстур (PH-S4B-U06), экран Network health + витрина состояний + спека + манифест фикстур (PH-S4B-U07), спека + манифест data-adapter, «no mock in prod build» и сборка без `dev-mock` (PH-S4B-U12), палитра ⌘K + hotkey-слой + live-подписки + спека + манифест фикстур (PH-S4B-U08) |
| `i18n-parity-check` | `cargo test -p ph_i18n`, `cargo run -p ph_i18n -- --check`, `cargo run -p ph_i18n --bin check_i18n_parity`, `cargo run -p ph_i18n --bin check_i18n_hardcode` | блокирующий гейт PH-S4B-U09: 18 файлов локалей × 191 ключ en/ru/zh, ссылки на глоссарий, маркеры `unavailable` (AI-8), запрет хардкода строк, детерминированный форматтер и золотые векторы |
| `ui-qa-gates` | `npm ci`, `npx playwright install --with-deps chromium`, `node tools/qa/run-qa.mjs` (axe-core 4.14.1, Lighthouse 13.9.1, pixelmatch 8.0.0, honesty DOM), `cargo run -p ph_ui_qa --bin check_qa_results`, `cargo run -p ph_ui_qa --bin gen_qa_report`, `check_no_mock_in_prod`, `cargo check -p ph_ui_adapter --release`, `check_i18n_parity`, `check_i18n_hardcode` | блокирующий гейт PH-S4B-S10 на эталонном `ubuntu-latest` (Node 22.19.0, Rust 1.97.1): axe-core WCAG AA 100% экранов + палитры + каталога состояний в обеих темах, Lighthouse ≥ 90/90 (медиана 3 прогонов), screenshot-diff 4 × 6 × 2 в обеих темах + палитра/каталог/темы, honesty AI-8; доставка артефактов `ui-qa-results`, на `main` — публикация `docs/SPEC/qa-baselines/`, `docs/SPEC/qa-results/latest.json` и `docs/SPEC/ui-qa-report.md` |
| `dna-determinism-check` | `cargo test -p ph_dna`, `cargo run -p ph_dna --bin dna_lint -- --check docs/SPEC/vectors/dna-determinism-lint.json` | блокирующий гейт PH-S1-D06: golden-векторы статического линта (`wasmparser`) и политики `wasmi`, ADR-PH-0011, `docs/SPEC/dna-determinism-lint.md` |
| `bench-stage1` | `cargo bench -p ph_crypto --bench libs_selection\|ecvrf\|accumulator -- --warm-up-time 0.5 --measurement-time 1 --sample-size 10`, загрузка артефакта `bench-stage1-results` (`*.txt` + `target/criterion/**/new/estimates.json`), однократная публикация медиан в `docs/SPEC/bench-stage1-ci.json` (если файл отсутствует, `[skip ci]`) | measurement C01–C04 на эталонном `windows-latest` (MSVC 1.97.1) для сверки с SLO ARCHITECT §7; латентность не тестовый гейт, пороговых assert'ов нет |
| `fuzz-check` | `cargo check --manifest-path fuzz/Cargo.toml`, `cargo fuzz build`, копирование `fuzz/seeds/<target>/` в `fuzz/corpus/<target>/`, `cargo fuzz run <target> -- -max_total_time=60` для пяти таргетов | блокирующий fuzz-прогон PH-S1-S05: десериализация wire v1 (tx + witness), algId, VRF-proof, accumulator-proof, G8-пересчёт; отслеживаемые сиды в `fuzz/seeds/<target>/` (`fuzz/corpus/` в `.gitignore`) |

## 3. Advisory (не блокируют PR на Stage 0)

- `windows-latest` (P3) — включается в матрицу, но `continue-on-error: ${{ matrix.optional }}`.
- `fuzz-check` на Stage 0 был advisory (`continue-on-error: true`) и проверял только
  компилируемость `fuzz/fuzz_targets/deserialization.rs`. PH-S1-S05 снял advisory-статус:
  джоба блокирующая и запускает все пять таргетов с ограничением времени.
- `generated-files-check` с PH-S0-U01/U02/U03/U04/U05 блокирующая: кодген `ph_design`, гейт контраста,
  генератор карты экранов с `--check`, parity-гейт `ph_i18n`, генератор матрицы критериев
  `ph_ui_stack` и генератор QA-базлайна `ph_ui_qa` с `--check` запускаются на каждой PR;
  `SKIP`-ветки удалены.
- axe-core, Lighthouse и screenshot-diff из PH-S0-U05 переведены в блокирующую джобу
  `ui-qa-gates` в PH-S4B-S10 (принцип 80/20 соблюдался в Stage 0, до появления кода экранов).

## 4. Инварианты и проверки

Валидатор `ph_ci` читает три конфигурационных файла и проверяет: наличие трёх основных платформ
и P3-пометки windows, обязательные команды и `-D warnings`, таймауты < 15 минут, наличие кеша,
`git diff --exit-code` и Rust-команды `ph_design` (кодген/контраст), `ph_ui_screens` (генератор
карты экранов и `--check`), `ph_i18n` (генератор, `--check`, parity-гейт), `ph_ui_stack`
(генератор матрицы критериев и `--check`) и `ph_ui_qa` (генератор QA-базлайна и `--check`)
в generated-files-check, pinned тулчейн с `rustfmt`/`clippy` и закреплённый на `@1.97.1`
шаг `dtolnay/rust-toolchain` без входа `toolchain`, связи PH-T-OPS03 /
PH-S0-U01 / PH-S0-U02 / PH-S0-U03 / PH-S0-U04 / PH-S0-U05 / PH-S1-S05 в этой спеке,
наличие fuzz-таргетов и отслеживаемого seed-набора в `fuzz/seeds/`, отсутствие advisory-статуса у `fuzz-check`
(блокирующий `cargo fuzz run`), наличие крейта `ph_dna`, golden-векторов и полноту джобы `dna-determinism-check` (`validate_dna_lint`: pinned 1.97.1, кеш, `cargo test -p ph_dna`, `dna_lint --check`, без advisory), а также полноту джобы `bench-stage1` (`validate_bench_stage1`:
эталонный `windows-latest`, pinned 1.97.1, кеш, три criterion-бенча с фиксированными параметрами и артефакт замеров), а также полноту гейтов темизации `validate_theme_gates` (`check_contrast` с регенерацией отчёта, `check_color_literals`, `gen_theme_fixtures -- --check`, артефакты `tools/design/theme/`, без advisory), а также гейты состояний данных `validate_states_gates` (`gen_states_catalog` и `--check`, `check_color_literals`, артефакты `tools/design/states/`, `docs/SPEC/ui-states-v0.md`, `docs/SPEC/ui-states-fixtures.json`, без advisory), а также гейты экрана Explorer `validate_explorer_gates` (`gen_explorer` и `--check`, `check_color_literals`, артефакты `tools/design/explorer/`, `docs/SPEC/ui-explorer-v0.md`, `docs/SPEC/ui-explorer-fixtures.json`, без advisory), а также гейты экрана Agent console `validate_agent_console_gates` (`gen_agent_console` и `--check`, `check_color_literals`, артефакты `tools/design/agent-console/` incl. `dag.css`/`dag.js`, `docs/SPEC/ui-agent-console-v0.md`, `docs/SPEC/ui-agent-console-fixtures.json`, без advisory), а также гейты экрана Wallet `validate_wallet_gates` (`gen_wallet` и `--check`, `check_color_literals`, артефакты `tools/design/wallet/`, `docs/SPEC/ui-wallet-v0.md`, `docs/SPEC/ui-wallet-fixtures.json`, без advisory), а также гейты экрана Network health `validate_network_health_gates` (`gen_network_health` и `--check`, `check_color_literals`, артефакты `tools/design/network-health/`, `docs/SPEC/ui-network-health-v0.md`, `docs/SPEC/ui-network-health-fixtures.json`, без advisory), а также гейт data-adapter `validate_no_mock_gate` (`gen_adapter_spec` и `--check`, `check_no_mock_in_prod`, `cargo check -p ph_ui_adapter --release`, артефакты `docs/SPEC/ui-adapter-v0.md`, `docs/SPEC/ui-adapter-fixtures.json`, без advisory), а также гейты слоя интерактивности `validate_interactivity_gates` (`gen_interactivity` и `--check`, `check_color_literals`, артефакты `tools/design/interactivity/`, `docs/SPEC/ui-interactivity-v0.md`, `docs/SPEC/ui-interactivity-fixtures.json`, без advisory) и гейты i18n `validate_i18n_gates` (18 файлов локалей, `ui-i18n-v1.md`, `format.js`, `ui-i18n-format.json`, блокирующая джоба `i18n-parity-check` с `check_i18n_parity` и `check_i18n_hardcode`, без advisory).
Тесты: `cargo test --workspace`, включая proptest-шаблон
`crates/ph_ci/tests/property_template.rs`.

Валидатор `ph_ci::validate_qa_gates` дополнительно проверяет артефакты `tools/qa/` (`package.json`, `package-lock.json`, `qa-config.json`, `run-qa.mjs`, `server.mjs`), отчёт `docs/SPEC/ui-qa-report.md`, блокирующую джобу `ui-qa-gates` (закреплённый Node 22.19.0, `npm ci`, Playwright Chromium, axe-core/Lighthouse/screenshot-diff, `check_qa_results`, `gen_qa_report`, `check_no_mock_in_prod`, `i18n-parity-check`, без advisory) и сверку `gen_qa_config`/`gen_qa_report` в `generated-files-check`.

Детерминизм: валидатор — чистая функция от содержимого файлов; без wall-clock, случайности и float.

## 5. Релизный контур

`.github/workflows/release.yml` запускается по `workflow_run` после завершения `CI` на ветке `main`
и только при `conclusion == 'success'` и `event == 'push'`: красный `main` тегов и релизов не получает,
PR-прогоны релиз не запускают. Права — `contents: write` только у джобы `release`, токен —
штатный `GITHUB_TOKEN` (без дополнительных секретов); `concurrency: release-main` с
`cancel-in-progress: false` сериализует релизы. Чекаут — на протестированный
`github.event.workflow_run.head_sha` с полной историей и тегами.

Версионирование — SemVer по Conventional Commits: первый релиз (тегов `v*` ещё нет) — `v0.1.0`;
далее диапазон от последнего достижимого тега `v*` до `HEAD`: `type!:` или футер
`BREAKING CHANGE:`/`BREAKING-CHANGE:` → minor пока мажор `0.x` и major начиная с `1.0.0`;
`feat:` → minor; все остальные коммиты (`fix:`, `docs:`, `ci:`, `chore:`, `metrics:`,
неконвенциональные сообщения) → patch. Релиз выпускается на каждый зелёный пуш в `main`.
Тег аннотированный (`vX.Y.Z`), релиз публикуется через `gh release create --generate-notes`
(заметки формирует GitHub; бинарные артефакты не собираются — в воркспейсе нет runtime-бинаря,
доступны source-архивы GitHub).

Идемпотентность: если на `HEAD` уже стоит тег `v*` и релиз для него существует (ручной re-run
workflow), job завершается успешно без дубля; если тег есть, а релиза нет — релиз создаётся.
Если вычисленный тег уже существует на другом коммите, job падает с ошибкой и не двигает тег.
Коммиты бота из `ci.yml` (`[skip ci]`, пуш через `GITHUB_TOKEN`) и пуш самого тега новые
прогоны `CI`/`Release` не запускают.

## 6. Связи

- PH-S0-O08 — этот work-item (BACKLOG Stage 0).
- PH-T-OPS03 — сопровождение CI/CD и reproducible builds.
- PH-S0-U01 — источник `tokens.css`/`tokens.rs` и кодгена для generated files check.
- PH-S0-U02 — источник `docs/SPEC/ui-screens-v0.md` и гейта `--check` для generated files check.
- PH-S0-U03 — источник `docs/SPEC/ui-i18n-v0.md`, parity-гейта и ключей по блокам карты экранов.
- PH-S0-U04 — источник `docs/SPEC/ui-stack-criteria-matrix.md` и гейта `--check` (`ph_ui_stack`).
- PH-S0-U05 — источник `docs/SPEC/ui-qa-baseline.md` и гейта `--check` (`ph_ui_qa`); гейты
  axe-core/Lighthouse/screenshot-diff переходят в блокирующие в Stage 4B (PH-S4B-S10).
- PH-S1-S05 — активация proptest/fuzz после заморозки wire-формата: 6 proptest-харнессов
  (`crates/ph_crypto/tests/*_properties.rs`, сиды в `crates/ph_crypto/regressions/`), 5
  блокирующих fuzz-таргетов (`fuzz/fuzz_targets/`, сиды в `fuzz/seeds/`), G8-тест
   `crates/ph_crypto/tests/g8_aggregate_recompute.rs`, SLO-сводка `docs/SPEC/bench-stage1.md`
   (медианы с эталонного CI-раннера `bench-stage1`, артефакт `bench-stage1-results`).
- PH-S1-D06 — блокирующий гейт `dna-determinism-check` (`crates/ph_dna`, CLI `dna_lint`,
   `docs/SPEC/vectors/dna-determinism-lint.json`); решение — [ADR-PH-0011](../ADR/ADR-PH-0011-wasm-dna-determinism.md),
   спецификация — [dna-determinism-lint.md](dna-determinism-lint.md).
- PH-S4B-U02 — темизация dark-first + light: отчёт контраста [design-contrast-report.md](design-contrast-report.md),
   линт `check_color_literals`, манифест [design-theme-fixtures.json](design-theme-fixtures.json);
   спецификация — [design-theme-v1.md](design-theme-v1.md), провайдер — `tools/design/theme/`.
 - PH-S4B-U03 — состояния данных и unavailable-бейдж: [ui-states-v0.md](ui-states-v0.md),
   каталог [states-catalog.html](../tools/design/states/states-catalog.html),
   манифест [ui-states-fixtures.json](ui-states-fixtures.json), крейт `crates/ph_ui_states`,
   кодген `gen_states_catalog`; SPA/Storybook-интеграция и PNG-базлайны — `Planned` (U11/U12/S10).
 - PH-S4B-U04 — экран Explorer (стек-независимо): [ui-explorer-v0.md](ui-explorer-v0.md),
    экран [explorer.html](../tools/design/explorer/explorer.html), витрина
    [explorer-states.html](../tools/design/explorer/explorer-states.html),
    манифест [ui-explorer-fixtures.json](ui-explorer-fixtures.json), крейт `crates/ph_ui_explorer`,
    кодген `gen_explorer`; SPA-интеграция, data-adapter и live-подписки — `Planned` (U11/U12).
  - PH-S4B-U05 — экран Agent console (стек-независимо): [ui-agent-console-v0.md](ui-agent-console-v0.md),
    экран [agent-console.html](../tools/design/agent-console/agent-console.html), переиспользуемый DAG
    (`dag.css`/`dag.js`), витрина [agent-console-states.html](../tools/design/agent-console/agent-console-states.html),
    манифест [ui-agent-console-fixtures.json](ui-agent-console-fixtures.json), крейт `crates/ph_ui_agent_console`,
    кодген `gen_agent_console`; SPA-интеграция и живые подписки — `Planned` (U11/U12).
  - PH-S4B-U06 — экран Wallet (стек-независимо): [ui-wallet-v0.md](ui-wallet-v0.md),
    экран [wallet.html](../tools/design/wallet/wallet.html), витрина
    [wallet-states.html](../tools/design/wallet/wallet-states.html),
    манифест [ui-wallet-fixtures.json](ui-wallet-fixtures.json), крейт `crates/ph_ui_wallet`,
    кодген `gen_wallet`, гейт `validate_wallet_gates`; реальный keystore/MCP и SPA — `Planned` (U11/Stage 4).
  - PH-S4B-U07 — экран Network health (стек-независимо): [ui-network-health-v0.md](ui-network-health-v0.md),
    экран [network-health.html](../tools/design/network-health/network-health.html), витрина
    [network-health-states.html](../tools/design/network-health/network-health-states.html),
    манифест [ui-network-health-fixtures.json](ui-network-health-fixtures.json), крейт
    `crates/ph_ui_network_health`, кодген `gen_network_health`, гейт `validate_network_health_gates`;
    реальный Prometheus-транспорт (PH-S6-O03) и SPA — `Planned` (U11/Stage 4/Stage 6).
 - PH-S4B-U12 — data-adapter real/dev-mock (стек-независимо): [ui-adapter-v0.md](ui-adapter-v0.md),
   манифест [ui-adapter-fixtures.json](ui-adapter-fixtures.json), крейт `crates/ph_ui_adapter`,
   кодген `gen_adapter_spec`, блокирующий гейт `check_no_mock_in_prod` и сборка без `dev-mock`;
   web-SPA-рендеринг — `Planned` (PH-S4B-U11).
 - PH-S4B-U08 — командная палитра (⌘K), keyboard-first и live-подписки (стек-независимо):
   [ui-interactivity-v0.md](ui-interactivity-v0.md),
   [palette.css](../tools/design/interactivity/palette.css),
   [palette.js](../tools/design/interactivity/palette.js),
   [live.js](../tools/design/interactivity/live.js),
   [interactivity.html](../tools/design/interactivity/interactivity.html),
   [interactivity-states.html](../tools/design/interactivity/interactivity-states.html),
   манифест [ui-interactivity-fixtures.json](ui-interactivity-fixtures.json), крейт
   `crates/ph_ui_interactivity`, кодген `gen_interactivity`, гейт
   `validate_interactivity_gates`; SPA-интеграция (U11), реальные SSE/WebSocket (Stage 4)
   и axe-core/Lighthouse/PNG-базлайны (S10) — `Planned`.
 - PH-S4B-U09 — i18n en/ru/zh из одного источника: 18 TOML-файлов
   [tools/design/i18n/](../tools/design/i18n), [ui-i18n-v1.md](ui-i18n-v1.md),
   [format.js](../tools/design/i18n/format.js),
   [ui-i18n-format.json](vectors/ui-i18n-format.json), крейт `crates/ph_i18n` (модули
   `format`/`lint`, бин `check_i18n_hardcode`), блокирующая джоба `i18n-parity-check` и
   `ph_ci::validate_i18n_gates`; стек-независимо (U11 не закрыт).
  - PH-S4B-S10 — блокирующие QA-гейты: [qa-config.json](../../tools/qa/qa-config.json)
    (генерируется `cargo run -p ph_ui_qa --bin gen_qa_config -- --check`), раннер
    [tools/qa/](../../tools/qa), отчёт [ui-qa-report.md](ui-qa-report.md),
    базлайны `docs/SPEC/qa-baselines/`, артефакт `docs/SPEC/qa-results/qa-results.json`;
    на `main` первым прогоном `ui-qa-gates` публикуются PNG-базлайны,
    `docs/SPEC/qa-results/latest.json` и отчёт с фактическими цифрами.
    Валидатор `ph_ci::validate_qa_gates` проверяет полноту и блокирующий статус джобы.
