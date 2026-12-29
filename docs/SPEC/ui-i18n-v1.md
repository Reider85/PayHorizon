# PayHorizon — i18n-контур v1 (PH-S0-U03, PH-S4B-U09)

> **Версия:** v1. **Статус:** Stage 4B — реализовано стек-независимо (PH-S4B-U09); v0 ([`ui-i18n-v0.md`](ui-i18n-v0.md)) остаётся снимком Stage 0.
> **Сгенерировано:** `cargo run -p ph_i18n` из [`crates/ph_i18n`](../../crates/ph_i18n). Не редактировать вручную.
> **Основание:** [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md) §6; [ARCHITECT.md](../../analytics/ARCHITECT.md) §14; [карта экранов v0](ui-screens-v0.md) (PH-S0-U02); [промпты Stage 1 §3](../../analytics/prompt-stage1.md).
> **Honesty:** стек рендеринга не выбран (ADR-PH-0008 отложен, триггер PH-S4B-U11 не закрыт); глоссарий — proposal, т.к. ADR фиксирует только требование en/ru/zh и паритет.
> **AI-8:** `unavailable` / `недоступно` / `不可用` — явный локализованный бейдж, без чисел и заглушек; provenance (`txid`, `round`, `anchor_id`, метрики) не переводится и не форматируется.

## 1. Единый источник и формат ключей

| Артефакт | Роль | Правило |
|---|---|---|
| [`tools/design/i18n/{en,ru,zh}/`](../../tools/design/i18n) | 18 плоских TOML-файлов: 4 экрана + `ui.toml` + `network.toml` на локаль | редактируются вручную, единственный источник строк |
| [`crates/ph_i18n`](../../crates/ph_i18n) | парсер, `include_str!`-каталог, валидатор, форматтер, parity-гейт, линт хардкода, генератор | редактируется вручную |
| [`tools/design/i18n/format.js`](../../tools/design/i18n/format.js) | детерминированный JS-форматтер чисел/сумм/дат/байтов | генерируется, `--check` в CI |
| [`ui-i18n-v1.md`](ui-i18n-v1.md) | детерминированная проекция модели | генерируется, ручные правки запрещены; `--check` в CI |
| [`ui-screens-v0.md`](ui-screens-v0.md) | источник идентификаторов экранов и блоков (PH-S0-U02) | редактируется только через `ph_ui_screens` |

Формат файла — `key = "value"`, комментарии `#`, плоские ключи без секций. Float, целые, wall-clock и случайность в модели запрещены.

**Грамматика ключа** — 4 сегмента, разделённые точкой: `screen.block.element.state` (экраны U04–U07) или `ui.<group>.<element>.default` (общие подписи, состояния, `DataState`, `UiError`, палитра ⌘K, hotkeys, live-слой, a11y).

| Сегмент | Допустимые значения |
|---|---|
| `screen` | `explorer`, `agent-console`, `wallet`, `network-health` (ARCHITECT §14) |
| `block` | идентификатор блока из `ph_ui_screens` |
| `element` | `title` / `message` для `screen`; имя элемента для `ui` |
| `state` | `default` только для `title` и `ui.*`; для `message` — `empty`, `error`, `loading`, `offline`, `partial`, `unavailable` |

Примеры: `explorer.witness-rounds.message.unavailable = "Witness rounds unavailable"`; `ui.palette.title.default = "Command palette"`; `ui.error.TIMEOUT.default = "Request timed out"`.

**Инвентарь ключей** (на локаль):

| Источник | Ключей на локаль |
|---|---:|
| Explorer (`explorer`) | 35 |
| Agent console (`agent-console`) | 28 |
| Wallet (`wallet`) | 21 |
| Network health (`network-health`) | 28 |
| Общие строки (`ui.toml`) | 77 |
| Статус соединения (`network.toml`) | 2 |
| **Итого** | **191** |

## 2. Локали, глоссарий и ссылки из строк

Локали: `en`, `ru`, `zh` — из одного источника (ADR-PH-0007 §6). Паритет проверяется по множеству ключей, а не по тексту: переводы обязаны существовать во всех трёх локалях.

| Термин | en | ru | zh |
|---|---|---|---|
| `witness` | witness | свидетель | 见证人 |
| `witness-round` | witness round | witness-раунд | 见证人轮次 |
| `anchor` | anchor | якор (якорь) | 锚点 |
| `source chain` | source chain | source chain | 源链 |
| `beacon` | beacon | маяк | 信标 |
| `round` | round | раунд | 轮次 |
| `fee` | fee | fee (комиссия) | 手续费 |
| `escrow` | escrow | escrow | 托管 |
| `delegation` | delegation | делегирован (делегирование) | 委托 |
| `agent` | agent | агент | 智能体 |
| `threshold-bls` | threshold BLS | пороговая BLS | 门限 BLS |
| `accumulator` | accumulator | аккумулятор | 累加器 |
| `finality` | finality | финальность | 最终性 |
| `palette` | command palette | командная палитра | 命令面板 |
| `provenance` | source | источник | 来源 |
| `unavailable` | unavailable | недоступно | 不可用 |

**Ссылки строк на глоссарий** (проверяются `check_i18n_parity` на совпадение термина во всех локалях):

| Ключ | Термин глоссария |
|---|---|
| `explorer.witness-rounds.title.default` | `witness-round` |
| `explorer.witness-rounds.message.unavailable` | `witness-round` |
| `explorer.anchors.title.default` | `anchor` |
| `explorer.anchors.message.unavailable` | `anchor` |
| `explorer.source-chain-browser.title.default` | `source chain` |
| `wallet.witness-fee-report.title.default` | `fee` |
| `agent-console.delegation-graph.title.default` | `delegation` |
| `agent-console.escrow-timeline.title.default` | `escrow` |
| `ui.palette.title.default` | `palette` |
| `ui.command.wallet.fee.default` | `fee` |

Правила: ru использует терминологию ARCHITECT/ADR (свидетель, witness-раунд, якорь, source chain); zh использует устоявшуюся криптотерминологию (见证人, 见证人轮次, 锚点, 源链). Числа и идентификаторы в строках не подставляются — значения приходят из источников PH-S0-U02 (AI-8), строки описывают только состояние.

## 3. Запрет хардкода строк

Ни один компонент не содержит локализуемых текстовых констант: каждая отображаемая строка берётся по ключу `screen.block.element.state` или `ui.<group>.<element>.default` из [`ph_i18n::text`](../../crates/ph_i18n/src/lib.rs) (компиляторно встроенный каталог `include_str!`).
Блокирующий линт `cargo run -p ph_i18n --bin check_i18n_hardcode` сканирует HTML/JS/Rust в `tools/design/` и `crates/ph_ui_*`. Исключения (не переводятся по спеке v0 §3): технические идентификаторы `txid`, `anchor_id`, `dht_key`, `prometheus_metric`, `dht://`/`chain://`/`mock://`, `var(--ph-*)`, CSS-классы/атрибуты, коды локалей/тем/экранов, `PH-S4B-*`, `ERROR_CODES` и имена метрик/команд.

## 4. Форматирование значений

Общий детерминированный форматтер (`ph_i18n::format` и [`format.js`](../../tools/design/i18n/format.js)): только целочисленные входы, без float, wall-clock и `Intl`. Числа: разделитель разрядов `,` (en), U+00A0 (ru), `,` (zh); десятичный разделитель `.` / `,` / `.`. Суммы — из младших единиц (`minor_units`), даты/времена — из UTC ISO-8601 (`YYYY-MM-DD HH:MM:SS` для en/zh, `DD.MM.YYYY HH:MM:SS` для ru), байты — целочисленное деление по 1024 с локализованными единицами. Золотые векторы: [`ui-i18n-format.json`](vectors/ui-i18n-format.json). **Provenance не форматируется и не переводится.**

## 5. Паритет-гейт и состояния DataState

| Команда | Назначение |
|---|---|
| `cargo run -p ph_i18n` | регенерация документа и `format.js` |
| `cargo run -p ph_i18n -- --check` | сверка документа и `format.js` (exit 2 при расхождении) |
| `cargo run -p ph_i18n --bin check_i18n_parity` | паритет всех 191 ключей en/ru/zh, маркеры `unavailable`, термины глоссария (exit 2) |
| `cargo run -p ph_i18n --bin check_i18n_hardcode` | запрет хардкода отображаемых строк (exit 2) |

Все 7 состояний `DataState` (`loading`, `empty`, `partial`, `error`, `offline`, `unavailable`, `ready`) и 5 кодов `UiError` (`DATA_SOURCE`, `DECODE`, `TIMEOUT`, `TRANSPORT`, `VALIDATION`) локализованы в трёх локалях. Гейт отвергает отсутствующие и лишние ключи, дубликаты, пустые значения, ключи вне грамматики, сообщения `unavailable` без локализованного маркера и с цифрами (фиктивные значения, AI-8 / V-UI-02). Вывод детерминирован: множества проецируются через `BTreeSet`.

## 6. Definition of Done и связи

- [x] 18 файлов локалей, 191 ключей на локаль: 112 экранов + 77 общих + 2 статуса соединения.
- [x] Паритет en/ru/zh и глоссарий — блокирующий CI-gate.
- [x] Линт запрета хардкода строк — блокирующий CI-gate.
- [x] Форматтер чисел/сумм/дат/байтов + золотые векторы.
- [x] Документ генерируется и проверяется `--check`.

- PH-S0-U01 — токены; PH-S0-U02 — карта экранов; PH-S0-U03 — контур v0; PH-S0-U04/U05 — матрица стека и QA-базлайн; PH-S4B-U01..U08 — компоненты и экраны; PH-S4B-U09 — этот work-item; PH-S4B-S10 — QA-гейты.
- PH-S0-O08 / PH-T-OPS03 — CI-джоба `i18n-parity-check` и `generated-files-check`.
