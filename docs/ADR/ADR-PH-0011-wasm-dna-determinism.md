# ADR-PH-0011: Детерминизм WASM DNA — статический линт и политика wasmi

- **Статус:** Accepted
- **Дата:** v2.2 (PH-S1-D06, 2026-12-23)
- **Область:** слой данных (L2), WASM-рантайм правил DNA
- **Связанные:** [ARCHITECT.md](../..//analytics/ARCHITECT.md) §3 (L2), §4 (`ph_dna`); [ROADMAP.md](../../analytics/ROADMAP.md) §3 (Stage 1); [THREAT_MODEL.md](../../analytics/THREAT_MODEL.md) (STRIDE E — недетерминированный DNA-код меняет правила валидации); [ADR-PH-0010](ADR-PH-0010-crypto-libraries.md) п.4–5 (лицензии и пиннинг); [libs-selection.md](../SPEC/libs-selection.md); [dna-determinism-lint.md](../SPEC/dna-determinism-lint.md)
- **Work-item:** PH-S1-D06 (BACKLOG Stage 1, P2)

## Контекст

Валидационный вердикт WASM DNA — вход Horizon Consensus (ARCHITECT §3 L2, §3 L3): разные узлы обязаны получить один и тот же результат из одного и того же входа. ARCHITECT §3 L2/§4 и THREAT_MODEL (STRIDE E) фиксируют требование: WASM-модули на `wasmi`, детерминированные — никаких float, wall-clock и случайности внутри валидации. `CONTRIBUTING.md` («Determinism rules») и `SECURITY.md` дополняют: без map-order зависимости, время входит только через явные поля (`beacon_round`).

Существующие ADR-PH-0001..0010 и amendments не определяют:
- набор запрещённых WASM-опкодов и способ атрибуции нарушений к экспортам;
- замкнутый перечень разрешённых хостовых (host) функций;
- критерий разделения валидационных экспортов (строгий режим) и вспомогательных (предупреждение);
- конфигурацию интерпретатора `wasmi` как второго слоя защиты.

Промпт PH-S1-D06 (`analytics/prompt-stage1.md` §2) требует: запрет float-инструкций (упомянута группа `0x92..0xA6`), запрет импортов времени/случайности в валидационных экспортах, allowlist импортов, политику `wasmi`, golden-фикстуры в CI. Архитектурные решения ниже принимаются **до кода** по правилу «ADR до кода» (§0.5 промпта, docs/ADR/README.md).

Факты по библиотекам (crates.io, опрос 2026-12-23):
- `wasmparser` 0.264.0 — `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`, rust-version 1.88.0, событийный парсер WASM-бинари с `Parser::parse_all`, `OperatorsReader::read_with_offset` и типизированным `Operator`.
- `wasmi` 2.0.6 — `MIT/Apache-2.0`, rust-version 1.86, интерпретатор WASM с `Config::floats(bool)`, `Config::consume_fuel(bool)`, `Config::allow_start_fn(bool)`, `Config::enforced_limits`, feature `deterministic` (`wasmi_core/deterministic`), замкнутым `Linker` (`instantiate_and_start` отклоняет неопределённые импорты).

## Решение

1. **Размещение:** новый крейт `crates/ph_dna` в workspace (`Cargo.toml`), как определено ARCHITECT §4: `lint/` (статический анализ), `policy/` (конфигурация `wasmi` и allowlist хостовых функций), `error.rs`, CLI `dna_lint` для CI. `#![forbid(unsafe_code)]`; без float, wall-clock и случайности в самом линте.

2. **Два слоя защиты (fail-closed):**
   - **Слой 1 — статический линт** (`wasmparser = "=0.264.0"`) — блокирующий гейт перед загрузкой DNA. Разбирает секции `Version`, `Import`, `Function`, `Export`, `Element`, `Code` (внутренние функции), отслеживает индексирование функций и замыкание достижимости от экспортов (`call`, `call_indirect`/`return_call_indirect`, `ref.func`); любой компонентный WASM (не core module) отклоняется.
   - **Слой 2 — политика рантайма `wasmi`** (`wasmi = "=2.0.6"`, `default-features = false`, features `std`, `validate`, `deterministic`): `Config` с `floats(false)`, отключёнными ALL опциональных предложений (bulk-memory, reference-types, multi-value, multi-memory, tail-call, extended-const, mutable-global, sign-extension, saturating-float-to-int, custom-page-sizes), `allow_start_fn(false)`, `consume_fuel(true)` + детерминированный лимит топлива и `set_max_stack_height` / `set_max_recursion_depth`. SIMD и memory64 не включены фичами сборки → недоступны интерпретатору. **Wall-clock таймауты запрещены**: остановка только по детерминированному счётчику инструкций (fuel). `Linker` регистрирует строго allowlist; любой другой импорт приводит к типизированной ошибке при инстанцировании (`instantiate_and_start`).

3. **Критерий разделения экспортов (fail-closed):** по умолчанию **все** экспорты считаются валидационными (строгий режим); warning-режим получают только экспорты, явно перечисленные в `DnaLintPolicy.auxiliary_exports`. Имена `validate` / `validate_*` всегда строгие, даже если ошибочно указаны в `auxiliary_exports`. Валидационный экспорт не может достичь функции с нарушением ни прямо, ни через `call`/`call_indirect`/`start`. Критерий исключает обход гейта переименованием валидационной функции.

4. **Полный набор float-опкодов:** запрещаются не только байты `0x92..0xA6` из промпта (арифметика/конверсии `f32`/`f64`), но **все** float-инструкции core WASM и SIMD: `0x2A..0x39` (load/store `f32`/`f64`), `0x43/0x44` (`f32.const`, `f64.const`), `0x45..0x50`, `0x51..0x66`, `0x67..0x78`, `0xB2..0xBD`, а также SIMD `F32x4*`/`F64x2*` и relax-SIMD float-операции. Классификация по `wasmparser::Operator` (не только по диапазону байт) с указанием `export`, `opcode`, `offset` в `DnaLintError::FloatInstruction`. Типы `f32`/`f64` в сигнатурах тоже reject.

5. **Allowlist импортов (версия 1):** только детерминированные чистые хостовые функции модуля `ph_host` с зафиксированными сигнатурами (полный перечень — в `docs/SPEC/dna-determinism-lint.md`). Всё прочее — `env.*`, `wasi_*`, любые источники `now`/`clock`/`random`/`time`/`entropy`, а также импорты с несовпадающей сигнатурой — reject (`DnaLintError::DisallowedImport`). Расширение allowlist — только через новый amendment ADR (хостовая функция обязана быть чистой функцией от chain state с provenance, без wall-clock/random/map-order).

6. **Таксономия ошибок:** `DnaLintError` — `MalformedWasm`, `FloatInstruction`, `DisallowedImport`, `InvalidPolicy`, `RuntimePolicyViolation`. Произвольные байты и повреждённый WASM → только типизированная ошибка, без паники.

7. **Golden-векторы и CI:** `docs/SPEC/vectors/dna-determinism-lint.json` (по образцу wire-форматов: `wasm_hex`, политика, ожидаемый вердикт и вариант ошибки), генератор фикстур на чистом Rust без внешних зависимостей; блокирующий джоб `dna-determinism-check` в `.github/workflows/ci.yml` и валидатор в `crates/ph_ci`.

## Альтернативы

- **Только статический линт без политики wasmi:** отклонена — при ошибке линта или обходе парсера интерпретатор способен выполнить недетерминированный код; промпт требует второй слой.
- **Таймаут выполнения по wall-clock:** отклонена — сам по себе источник недетерминизма (разные узлы прерывают выполнение на разных инструкциях); используется детерминированный fuel.
- **Разделение экспортов по префиксу имени (`validate*`):** отклонена — DNA может назвать валидационную функцию `helper` и обойти строгий режим.
- **Проверка только диапазона `0x92..0xA6`:** отклонена — пропускает load/store (`0x2A..0x39`), `f32.const`/`f64.const` (`0x43/0x44`), сравнения и конверсии `0x45..0x78`, `0xB2..0xBD`.
- **Собственный парсер WASM без `wasmparser`:** отклонена — дублирование разбора бинарного формата повышает риск расхождений с `wasmi`; внешняя зависимость лицензионно совместима и зафиксирована точной версией.

## Последствия

- `crates/ph_dna` добавляет две зафиксированные внешние зависимости (п.5 ADR-PH-0010: точные версии `=x.y.z` + `Cargo.lock`); обе `MIT/Apache-2.0`, совместимы с `LICENSE` (Apache-2.0).
- Линт PH-S1-D06 становится обязательным гейтом загрузки DNA; ADR-PH-0010-amendment-threshold-bls (п.4) и ADR-PH-0010-amendment-ed25519 (п.5) получают кросс-ссылку на этот ADR без изменения своей сути.
- Расширение allowlist хостовых функций, включение SIMD/float или отказ от fail-closed требуют нового ADR/amendment до кода.
- Honesty: `wasmparser 0.264.0` и `wasmi 2.0.6` установлены; `ph_dna` проверен локально на rustc 1.97.1 (`build`, `test`, `clippy -D warnings`, golden-CLI), полный workspace на MSVC (`windows-latest`) проверяется блокирующим CI-джобом.

## Соответствие правилам

- «ADR до кода»: решение зафиксировано до появления кода `crates/ph_dna`.
- ADR не редактируется по сути: существующие ADR получают только кросс-ссылки.
- Детерминизм: в линте и политике нет float, wall-clock, случайности и map-order зависимости; остановка интерпретатора — по счётчику инструкций.
