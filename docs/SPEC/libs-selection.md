# libs-selection.md — Выбор криптобиблиотек Stage 1 (PH-S0-S05)

- **Work-item:** PH-S0-S05 (BACKLOG Stage 0, P0) — [промпт](../../analytics/prompt-stage0.md)
- **Статус:** Done; артефакт и строка BACKLOG commit-linked в одном PR
- **Версия:** 1.0 (2026-12-13). Выбор заморожен для Stage 1; смена — только через новый ADR с `Supersedes`
- **Основание:** [ADR-PH-0002](../ADR/ADR-PH-0002-crypto-contour.md), [ADR-PH-0010](../ADR/ADR-PH-0010-crypto-libraries.md) (amendment, п.1), [ARCHITECT.md](../../analytics/ARCHITECT.md) §1, §3 (L1), §7, [ROADMAP.md](../../analytics/ROADMAP.md) §3
- **Rust-харнесс:** [`crates/ph_crypto`](../../crates/ph_crypto), бенчи `crates/ph_crypto/benches/libs_selection.rs`
- **Происхождение чисел:** SLO — ARCHITECT §1/§7; версии и лицензии — crates.io API, опрос 2026-12-13; замеры времени — локальный benchmark harness (Windows x86_64, rustc/cargo 1.97.1, criterion 0.5.1, 10 samples, warm-up 0.5 s, measurement 1 s). Замеры помечены как **measurement**, а не как SLO-факты.

## 0. Итоговый выбор

| Компонент | Выбрано | Версия (pin) | Лицензия | Роль | Отклонённые кандидаты |
|---|---|---|---|---|---|
| BLS12-381 | `blst` | `=0.3.17` | Apache-2.0 | пороговая BLS (96 байт), аккумулятор, верификация drand | `ark-bls12-381` 0.6.0 — вторая BLS-поверхность; `fastcrypto` — неизбыточная поверхность |
| ECVRF | `vrf-rfc9381`, feature `edwards25519` | `=0.0.7` | MIT OR Apache-2.0 | `ECVRF-EDWARDS25519-SHA512-TAI`, proof 80 байт | `ecvrf` 0.4.4 — GPL-3.0-or-later при Apache-2.0 репозитория; `vrf-r255` 0.1.0 — резерв |
| drand client | `drand`, features `reqwest`+`rustls`, без `bls12-381` | `=0.6.0` | MIT OR Apache-2.0 | получение chain-info/раунда; верификация — через `blst` | `drand_core` 0.0.19 (резерв, blocking); `drand-verify` 0.6.2 (только верификация, 2023) |

Решение меняет ADR-PH-0002 только в части «BLS12-381 и для ECVRF» — оформлено [ADR-PH-0010](../ADR/ADR-PH-0010-crypto-libraries.md) в том же PR. Остальные пункты ADR-PH-0002 (ed25519, `algId`, ECC-аккумулятор, Noise-XX, PQ-стратегия) не меняются.

## 1. BLS12-381: `blst` против альтернатив

| Критерий (из промпта) | `blst` 0.3.17 | `ark-bls12-381` 0.6.0 | `fastcrypto` 0.1.12 |
|---|---|---|---|
| Аудит и история уязвимостей | audited Ethereum-стек — утверждение ADR-PH-0002 / ARCHITECT §3 L1; конкретные CVE в этом анализе не зафиксированы, мониторинг RUSTSEC — ниже | unknown (публичный аудит в рамках анализа не найден) | unknown |
| Кроссплатформенность CI (3 платформы) | C/ASM + Rust-биндинги, `build.rs` с C-компилятором; linux x86_64 / linux aarch64 / macOS — цель матрицы PH-S0-O08; windows — P3 | чистый Rust, target-ограничений не заявлено | unknown |
| Отсутствие float / non-determinism в валидации | не использует float в проверке; наш крейт `#![forbid(unsafe_code)]`, без wall-clock/random | то же требование к вызывающему коду | unknown |
| Производительность (ARCHITECT §1: ~1–2 мс, 96 байт) | агрегат 96 байт; measurement 2.32–2.45 мс (n=64, t=43, см. §5) | бенчмарк в этом PR не проводился | бенчмарк в этом PR не проводился |
| Поддержка aggregation | `AggregateSignature::aggregate` + `fast_aggregate_verify` | примитивы кривой есть, готовый пороговый API — unknown | unknown |
| Лицензия / активность | Apache-2.0, релиз 2026-07-24, ~41.4M загрузок | MIT OR Apache-2.0, релиз 2026-04-26 | лицензия в анализе не проверена — unknown |

Почему `blst`: единственный кандидат, который одновременно покрывает пороговую подпись 96 байт, агрегацию и ту же самую BLS-поверхность для beacon. Arkworks-верификатор вводит вторую криптографическую поверхность, что прямо противоречит ADR-PH-0002 («одна аудируемая поверхность»). `fastcrypto` не даёт выигрыша по критериям Stage 1 и увеличивает дерево зависимостей.

## 2. ECVRF: реализации draft-irtf-cfrg-vrf / RFC 9381

| Кандидат | Ciphersuite / proof | Лицензия | Активность | Verdict |
|---|---|---|---|---|
| `vrf-rfc9381` 0.0.7 | `ECVRF-EDWARDS25519-SHA512-TAI`, proof 80 байт (32+16+32), есть `ELL2` и P256 | MIT OR Apache-2.0 | релиз 2026-07-07, rust-version 1.85, wasm | **выбран** |
| `vrf-r255` 0.1.0 | ristretto255, RFC 9496, proof 80 байт | MIT OR Apache-2.0 | последний релиз 2024-03-26 | резервный кандидат |
| `ecvrf` 0.4.4 | curve25519+SHA3, формат proof в анализе не проверен | **GPL-3.0-or-later** | последний релиз 2023-02-09 | отклонён: несовместим с Apache-2.0 репозитория |
| `ark-vrf` 0.7.0 | ECVRF с дополнительными данными, размер proof для нужного ciphersuite — unknown | unknown | релиз 2026-11-30 | не выбран: не закрывает требование 80 байт без дополнительного анализа |

Выбор ciphersuite обусловлен SLO ARCHITECT §1 «proof 80 байт, проверка < 1 мс»; BLS12-381-подобный VRF не укладывается в 80 байт (вывод из размеров точек, зафиксирован в ADR-PH-0010). `vrf-rfc9381` проходит тестовые векторы спецификации, но автор прямо помечает библиотеку как **не аудированную** — риск переносится в Stage 6 (PH-S6-S02); харнесс Stage 0 проверяет RFC-совместимый ciphersuite на детерминированных сидах, а RFC-векторы и property-тесты — работы Stage 1/2.

## 3. Drand client

| Критерий | `drand` 0.6.0 (выбран) | `drand_core` 0.0.19 | `drand-verify` 0.6.2 |
|---|---|---|---|
| Роль | async multi-relay клиент + no_std ядро; в этом PR используется только для типов/парсинга и chain-info | blocking-клиент (ureq), резервный вариант | только верификация, клиента нет |
| Лицензия | MIT OR Apache-2.0 | MIT | Apache-2.0 |
| Активность / MSRV | релиз 2026-11-18, rust-version 1.92 | релиз 2026-07-12 | последний релиз 2023-12-05 |
| Публичность и локальность верификации раунда | встроенный верификатор локальный, но через `ark-bls12-381`; в нашем контуре отключён (`default-features = false`) | встроенный верификатор через arkworks | локальный верификатор, arkworks-зависимый |
| Обработка недоступности | hedged failover между relay; при недоступности/SLO — `BeaconSource::FallbackG1` (ADR-PH-0003, G1) | тот же принцип, но нужен свой адаптер | не применимо |

Наш контур: `ChainInfo` + `Beacon` из `drand`; верификация через `blst` (`DrandVerifier::verify_round`). Для `pedersen-bls-chained` (основной chain, раунд 30 с по ARCHITECT §3): ключ G1 48 байт, подпись G2 96 байт, `DST = BLS_SIG_BLS12381G2_XMD:SHA-256_SSWU_RO_NUL_`, сообщение `sha256(previous_signature ‖ round_be)`, случайность `sha256(signature)`. Сам верификатор не читает часы; решение о переходе на fallback принимает `select_beacon(health, slo)` по injected-состоянию (доступность, результат верификации, latency). Числовое значение SLO beacon в ARCHITECT не задано — порог задаётся конфигурацией узла, а не константой документа.

## 4. Пиннинг, лицензии, CVE

**Стратегия пиннинга:** точные версии `=x.y.z` в `Cargo.toml` + закоммиченный `Cargo.lock`; обновление — отдельным PR с обязательным прогоном `cargo test` и бенчей.

| Зависимость | Pin в `Cargo.toml` | Лицензия | Target / MSRV |
|---|---|---|---|
| `blst` | `=0.3.17` | Apache-2.0 | C/ASM, linux x86_64 / aarch64 / macOS, wasm-сборка через clang/emcc; MSRV библиотеки — см. README crates |
| `vrf-rfc9381` | `=0.0.7` (feature `edwards25519`) | MIT OR Apache-2.0 | wasm32-unknown-unknown, rust-version 1.85 |
| `drand` | `=0.6.0` (`default-features = false`, `reqwest`, `rustls`) | MIT OR Apache-2.0 | no_std ядро + native/wasm клиент, rust-version 1.92 |
| `sha2` | `=0.10.9` | MIT OR Apache-2.0 | любой target |
| `criterion` (dev) | `=0.5.1` | MIT OR Apache-2.0 | dev/bench только |

Лицензионный гейт: в ядро допускаются Apache-2.0 / MIT OR Apache-2.0 / MIT. GPL-3.0-or-later (`ecvrf` 0.4.4) отклонён; обход гейта — только новый ADR.

**План при CVE:**
1. Мониторинг `RUSTSEC/advisory-db` (`cargo audit`) и security-advisories crates в CI (PH-S0-O08); алерт — в трек PH-T-OPS03.
2. Поднять патч-версию в `Cargo.toml` и `Cargo.lock`, прогнать `cargo test`, `cargo clippy -- -D warnings` и бенчи; зафиксировать дельту SLO.
3. Если уязвимость затрагивает BLS/ECVRF/beacon-верификацию — временно переключить beacon на `BeaconSource::FallbackG1` и заморозить Stage 1 до фикса.
4. Если фикс меняет криптографическое решение или лицензию — новый ADR (`Supersedes`), не правка по факту.

## 5. SLO и бенчмарк-требования

| Метрика | Цель (ARCHITECT) | Источник | Измерение на текущем раннере |
|---|---|---|---|
| Проверка пороговой BLS | ~1–2 мс, подпись 96 байт | ARCHITECT §1 | 2.32–2.45 мс (median 2.37 мс), n=64/t=43 |
| Проверка ECVRF | < 1 мс, proof 80 байт | ARCHITECT §1 | 0.252–0.268 мс (median 0.261 мс) |
| Локальная верификация drand-раунда | отдельного SLO в ARCHITECT нет; раунд 30 с | ARCHITECT §3 | 1.51–1.56 мс (median 1.53 мс) |
| Оверхед подписи/proof в tx | ≤ 300 байт | ARCHITECT §7 | 96 + 80 = 176 байт (производное сложение, не новое SLO) |
| Проверка валидации (мобильный класс) | ≤ 5 мс CPU | ARCHITECT §7 | сумма трёх замеров ≈ 4.16 мс; не является замером на мобильном классе |

**Расхождение зафиксировано, не подогнано:** BLS-замер 2.37 мс превышает верхнюю границу 1–2 мс из ARCHITECT §1 на этом раннере. Причина (гипотеза, не факт документа): бенч пересчитывает агрегат публичных ключей на каждой итерации (`fast_aggregate_verify`), тогда как валидатор Stage 1 будет кэшировать агрегированный ключ комитета. Требуется повторный замер на целевом мобильном классе и с кэшированным ключом; SLO ARCHITECT не меняется.

Запуск: `cargo bench --bench libs_selection` (или с короткими параметрами `-- --warm-up-time 0.5 --measurement-time 1 --sample-size 10`). Бенч детерминирован: фиксированные сиды, без живых ключей и без сети. Локальные проверки PR: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo check --benches --workspace`.

## 6. Changelog

| Версия | Дата | Изменение |
|---|---|---|
| 1.0 | 2026-12-13 | Первая фиксация выбора для Stage 1: `blst` 0.3.17, `vrf-rfc9381` 0.0.7 (edwards25519), `drand` 0.6.0 fetch-only + blst-верификация; ADR-PH-0010; Rust-харнесс и SLO-таблица. Формат объявлен замороженным. |
