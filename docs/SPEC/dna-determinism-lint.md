# PayHorizon — Спека линта детерминизма WASM DNA (PH-S1-D06)

> **Версия:** 1.0. **Статус:** Stage 1 — реализовано в `crates/ph_dna` по [ADR-PH-0011](../ADR/ADR-PH-0011-wasm-dna-determinism.md).
> **Основание:** ARCHITECT §3 (L2), §4 (`ph_dna`); THREAT_MODEL (STRIDE E); ROADMAP §3 (Stage 1); CONTRIBUTING «Determinism rules»; `analytics/prompt-stage1.md` §2 PH-S1-D06.
> **Артефакты:** `crates/ph_dna` (`src/lint/`, `src/policy/`, `src/error.rs`, `src/bin/dna_lint.rs`), golden-векторы [`vectors/dna-determinism-lint.json`](vectors/dna-determinism-lint.json), CI-джоб `dna-determinism-check` ([`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)).

## 1. Назначение и область

Линт проверяет core WASM-модуль DNA до передачи интерпретатору `wasmi`: валидационный вердикт модуля является входом консенсуса Horizon (ARCHITECT §3 L2/L3), поэтому разные узлы обязаны получить byte-identical результат. Линт запрещает источники недетерминизма: float-арифметику, wall-clock, случайность и произвольные хостовые вызовы.

Два слоя защиты (fail-closed):
1. **Статический линт** (`wasmparser = "=0.264.0"`) — блокирующий гейт загрузки DNA; отчёт `LintReport` (pass / warnings / reject).
2. **Политика `wasmi`** (`wasmi = "=2.0.6"`, features `std`, `validate`, `deterministic`) — конфигурация интерпретатора и замкнутый `Linker`, отклоняющий любой импорт вне allowlist при инстанцировании.

Сам линт и политика детерминированы: без float, wall-clock, случайности, map-order зависимости; `#![forbid(unsafe_code)]`.

## 2. Критерий разделения экспортов (п.2 промпта)

Политика задаётся структурой `DnaLintPolicy`:

| Поле | Семантика |
|---|---|
| `schema_version: u8` | Версия политики; сейчас `1`. Неизвестная версия → `InvalidPolicy`. |
| `auxiliary_exports: BTreeSet<String>` | Явно объявленные вспомогательные экспорты (warning-режим). |
| `allowed_imports: BTreeSet<HostImport>` | Замкнутый allowlist импортов `(module, name, signature)`. |

**Критерий (fail-closed):** по умолчанию строгий режим применяется ко **всем** функциям-экспортам и ко всем достижимым из них функциям. Warning-режим получает только экспорт, явно перечисленный в `auxiliary_exports`, при условии что его имя не начинается с `validate` и не равно `validate`. `validate*` всегда строгие, даже если ошибочно попали в `auxiliary_exports`.

**Замыкание достижимости:** для каждого строгого экспорта строится граф вызовов по инструкциям `call`, `return_call`, `call_indirect`, `return_call_indirect`, `ref.func` (с учётом секции `Element`). `Element`/`start` с неразрешимой целью → fail-closed: нарушения во всех функциях модуля считаются нарушениями строгого экспорта. `Import`-функции атрибутируются по индексу импорта.

Нарушения в функциях, достижимых только из auxiliary-экспортов, дают `LintWarning`, но не отклоняют модуль. Любое нарушение в замыкании строгого экспорта → `Err(DnaLintError)`.

## 3. Запрет float-инструкций (п.1 промпта)

Промпт называет группу `0x92..0xA6`, но полный набор float-опкодов шире. Линт отклоняет **все** операторы `wasmparser::Operator`, связанные с `f32`/`f64`, включая:

| Диапазон / группа | Операции |
|---|---|
| `0x2A..0x39` | `f32.load`, `f64.load`, `f32.store`, `f64.store` и варианты загрузки/сохранения |
| `0x43`, `0x44` | `f32.const`, `f64.const` |
| `0x45..0x50` | сравнения `f32.eq..f64.ge` |
| `0x51..0x66` | унарные/бинарные `f32.abs..f64.copysign` |
| `0x67..0x78` | conversions `i32.trunc_f32_s..i64.trunc_f64_u` |
| `0x92..0xA6` | арифметика и конверсии `f32.add..f64.convert_i64_u` (группа из промпта) |
| `0xB2..0xBD` | дополнительные конверсии/reinterpret `f32/f64` |
| saturating trunc | `i32.trunc_sat_f32_s..i64.trunc_sat_f64_u` |
| reinterpret | `i32.reinterpret_f32`, `i64.reinterpret_f64` |
| SIMD / relax-SIMD | `F32x4*`, `F64x2*`, `I32x4RelaxedTruncF*`, `I32x4TruncSatF*` |

Классификация выполняется по типизированному `Operator` (перечисление `wasmparser::Operator`, а не сырой байтовый скан), с сохранением имени оператора, смещения `offset` и имени экспорта в `DnaLintError::FloatInstruction`. Типы `f32`/`f64` в сигнатурах (тип секции, signatures импортов/функций) тоже отклоняются.

## 4. Allowlist импортов (п.1 промпта, версия 1)

Разрешены **только** чистые детерминированные хостовые функции модуля `ph_host` с точно совпадающей сигнатурой (`TypeRef::Func(type_index)` → `(params) -> (results)`):

| `module` | `name` | WASM-сигнатура | Смысл (реализация — Stage 2+) |
|---|---|---|---|
| `ph_host` | `blake3_256` | `(i32, i32) -> i32` | детерминированный BLAKE3 по `(ptr, len)` в линейной памяти; статус |
| `ph_host` | `verify_ed25519` | `(i32, i32, i32, i32, i32, i32) -> i32` | чистая проверка ed25519 по `(pk, msg, sig)` в памяти; 1/0/2 |
| `ph_host` | `read_chain_state` | `(i32, i32, i32) -> i32` | чтение состояния цепочки по явному ключу (round/txid), без локального времени |

Всё остальное → `DnaLintError::DisallowedImport { module, name, export, reason }`, включая:
- `env.*`, `wasi_snapshot_preview1.*`, `wasi_unstable.*` и любой другой модуль;
- имена с `now`, `clock`, `time`, `random`, `rand`, `entropy`, `getrandom`, `wall` (даже при совпадении сигнатуры);
- импорты памяти/таблиц/глобалов извне;
- несовпадение сигнатуры с allowlist.

**Honesty:** `RuntimePolicy::linker()` в D06 регистрирует для allowlist только детерминированные guard-заглушки с точными сигнатурами; при вызове они возвращают типизированную ошибку (`"host function implementation pending Stage 2"`). Реальные реализации хостовых функций появятся вместе с рантаймом `ph_dna`; фиктивных криптографических значений не существует.

Расширение allowlist или изменение сигнатуры — только через новый ADR/amendment до кода.

## 5. Политика wasmi (п.3 промпта)

`RuntimePolicy::engine()` возвращает `wasmi::Engine`, созданный из `Config`:

| Настройка | Значение | Причина |
|---|---|---|
| `floats(false)` | float-типы и инструкции отклонены валидатором | слой 2 против float |
| `consume_fuel(true)` + `Store::set_fuel(FUEL_BUDGET)` | детерминированная остановка по счётчику инструкций | вместо wall-clock таймаута |
| `allow_start_fn(false)` | `start`-секция запрещена | скрытый код при инстанцировании |
| `wasm_*` proposals | все опциональные предложения отключены (`bulk_memory`, `reference_types`, `multi_value`, `multi_memory`, `tail_call`, `extended_const`, `mutable_global`, `sign_extension`, `saturating_float_to_int`, `custom_page_sizes`) | фиксированный профиль WASM MVP; SIMD/memory64 не включены фичами сборки |
| `set_max_stack_height`, `set_max_recursion_depth` | фиксированные константы | детерминированный предел ресурсов |
| feature `deterministic` | `wasmi_core/deterministic` | детерминированная семантика даже при будущем включении float |

`RuntimePolicy::linker(&engine)` создаёт `Linker` и регистрирует **исключительно** `allowed_imports` (сверка с `DnaLintPolicy::default()`), `allow_shadowing(false)`. Инстанцирование через `instantiate_and_start` при любом чужом импорте возвращает `DnaLintError::RuntimePolicyViolation`.

## 6. Типизированные ошибки и предупреждения

| Вариант `DnaLintError` | Условие |
|---|---|
| `MalformedWasm { reason, offset }` | повреждённый WASM, не core module, ошибка секции/оператора |
| `FloatInstruction { export, opcode, offset }` | float-опкод или float-тип в замыкании строгого экспорта |
| `DisallowedImport { module, name, export, reason }` | импорт вне allowlist / неверная сигнатура |
| `InvalidPolicy { reason }` | неизвестная версия политики, пустой/противоречивый allowlist |
| `RuntimePolicyViolation { reason }` | отказ `wasmi` (валидация, инстанцирование, лимит топлива) |

`LintWarning` (только для auxiliary-экспортов): `FloatInstruction`, `DisallowedImport`. Предупреждения не делают модуль валидационным: consensus вызывает только строгие экспорты.

## 7. Golden-векторы и формат фикстур

`docs/SPEC/vectors/dna-determinism-lint.json` (по образцу `vectors/wire-format-v1.json`):
```json
{
  "format": "PH dna-determinism-lint-v1",
  "format_version": 1,
  "note": "Минимальные core WASM-модули, детерминированно собранные из примитивов; без живых ключей.",
  "vectors": [
    { "name": "...", "wasm_hex": "...", "auxiliary_exports": [], "expect": "pass|warn|reject", "error_variant": "..." }
  ]
}
```
Генератор фикстур `crates/ph_dna/tests/fixtures.rs` собирает байты вручную (magic `00 61 73 6d`, version `01 00 00 00`, секции type/import/function/code/export) без внешних зависимостей; hex-значения зафиксированы в JSON. Обязательные кейсы:
1. `valid_deterministic` — allowlisted импорт `ph_host.blake3_256` + `i32.add` → `pass`;
2. `float_const_and_group` — `f32.const` (`0x43`) и `f32.add` / `f32.load` (`0x92`) → `reject` / `FloatInstruction`;
3. `random_import` — `env.random_get` → `reject` / `DisallowedImport`;
4. `clock_import` — `env.now` → `reject` / `DisallowedImport`;
5. `malformed_wasm` — усечённый заголовок → `reject` / `MalformedWasm`;
6. `auxiliary_float_warn` — auxiliary-экспорт с float → `warn`;
7. `auxiliary_float_hidden_in_strict` — auxiliary-функция вызывается строгим экспортом → `reject` / `FloatInstruction`;
8. `component_encoding_rejected` — компонентный WASM → `reject` / `MalformedWasm`.

Дополнительно: `wasmi`-интеграционные тесты (модуль с allowlisted импортом инстанцируется; модуль с чужим импортом → `RuntimePolicyViolation`; модуль с float → отказ валидации интерпретатора), тест на произвольные байты без паники, покрытие всех вариантов `DnaLintError`.

## 8. CLI и CI

```
cargo run -p ph_dna --bin dna_lint -- --check docs/SPEC/vectors/dna-determinism-lint.json
```
CLI читает JSON, проверяет каждый вектор (статический линт + политика wasmi для pass-кейсов), печатает детерминированный отчёт и возвращает код 0 при полном совпадении, 1 при расхождении. Джоб `dna-determinism-check` в `.github/workflows/ci.yml` — блокирующий, `ubuntu-latest`, pinned `dtolnay/rust-toolchain@1.97.1`, `Swatinem/rust-cache@v2`, `timeout-minutes: 10`; дополнительно `cargo test -p ph_dna`. Валидатор `ph_ci` проверяет наличие джобы и обязательных строк (см. `ci.md` §4).

## 9. Связи

- PH-S1-D06 — этот work-item (BACKLOG Stage 1, P2; в шапке `prompt-stage1.md` — P3, расхождение зафиксировано).
- [ADR-PH-0011](../ADR/ADR-PH-0011-wasm-dna-determinism.md) — архитектурное решение.
- PH-S0-O08 / PH-T-OPS03 — CI-контур; PH-S1-C01/C03 — модули `ph_crypto`, попадающие под правило детерминизма.
