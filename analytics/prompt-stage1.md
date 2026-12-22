# PayHorizon — Промпты Stage 1

> **Файл:** готовые промпты для AI-агентов (Claude Code, Codex, Cursor и др.) на Stage 1 «ph_crypto» (ROADMAP §3, 4–6 нед) + UI-трек «Профессиональный UI клиент» (Stage 4B, запускается параллельно).
> **Основание:** [ARCHITECT.md](ARCHITECT.md) v2.1 (L1 — §3, SLO — §7, G8 — §8, UI — §14, инварианты AI-1..AI-8 — §15, угрозы — §16), [ROADMAP.md](ROADMAP.md) §3 Stage 1 и Stage 4B, [BACKLOG.md](BACKLOG.md) Stage 1 + Stage 4B + сквозные треки, [docs/ADR/](../docs/ADR/) ADR-PH-0002/0007/0008/0009 + ADR-PH-0010 и amendments (threshold-bls, vrf, ed25519, accumulator v2.2), спеки Stage 0 (`docs/SPEC/wire-format-v1.md`, `docs/SPEC/design-system-v0.md`, `docs/SPEC/ui-screens-v0.md`, `docs/SPEC/ui-qa-baseline.md`).
> **Версия:** 1.3. Статус: Stage 1 — In Progress (Stage 0 закрыт; C01/C03/C04 — Done, C02/S05 — In Progress, D06 — Planned).
> **Изменения 1.1** (выравнивание с фактом; промпты v1.0 сохранены): статусы C01/C02/C03 синхронизированы с BACKLOG; решения Stage 1 зафиксированы ADR-PH-0010 и amendments; предусловие PH-S0-S05 закрыто; несуществующие `scripts/design/*.py` заменены ссылками на фактические Rust-гейты `ph_design`/`ph_i18n`.
> **Изменения 1.2** (закрытие PH-S1-C01 по факту): `recompute_aggregate` принимает ровно `t`, изоляция энтропии — только соглашение модулей, G8-расхождение — структура + SHA-256, латентность — константа SLO + criterion-бенч (не тестовый гейт), property-тесты на n=4/t=3; DoD C01 переформулирован, повтор замера на эталонном CI-раннере — follow-up PH-S1-S05.
> **Изменения 1.3** (закрытие PH-S1-C04 по факту): п.1 промпта («аккумулятор на билинейных парах») заменён фактической схемой ADR-PH-0010-amendment-accumulator v2.2 — аутентифицированный набор с пороговыми BLS-аттестациями; добавлены `slice_root`, Merkle-чекпоинт slice-корней + BLS-аттестация (`PHAC‖CHECKPOINT`), детерминированная сериализация чекпоинта; O(1) подтверждён criterion-бенчем по размеру набора и структурным инвариантом (O(1) от записей, O(t) от подписавших); все ветви `AccumulatorError` покрыты тестами.
> **Ключевая особенность:** UI-трек продолжается и в Stage 1 (§3) — после закрытия дизайн-контурa Stage 0 (tokens v0, карта экранов, i18n-контур, QA-базлайн) можно параллельно с крипто-ядром строить каркас профессионального UI-клиента и экраны против data-adapter'а. UI — только надстройка (принцип 6 ROADMAP §1): консенсус, wire-формат v1 и классы комитетов не затрагиваются. До готовности MCP/indexer (Stage 4) экраны работают против dev-mock адаптера, который исключён из production-сборки (honesty AI-8).

---

## 0. Правила использования

1. **Один промпт = один work-item = один PR.** В PR обязательно входят артефакт и обновление строки BACKLOG (commit-linked; orphan-items запрещены).
2. Перед запуском промпта вставьте **контекстный префикс §1** — сами промпты его не повторяют.
3. Промпты самодостаточны относительно репозитория: агент обязан сначала прочитать актуальные версии ARCHITECT/ROADMAP/BACKLOG/ADR и спек Stage 0, и только потом исполнять.
4. **Honesty (наследие strangecoin):** нереализованное — `Planned`; «почти готово» без ссылки на коммит запрещено. В UI это же правило работает на уровне данных: ни одного фиктивного значения на экране (AI-8, V-UI-02).
5. **ADR до кода:** если промпт вскрывает архитектурное решение, не покрытое ADR — остановиться и оформить ADR, а не расширять scope.
6. Для UI-треков §3: первым шагом агент убеждается, что строка work-item есть в таблице Stage 4B BACKLOG (PH-S4B-U01..U11, PH-S4B-U12); если work-item новый (U12) — добавляет строку в том же PR.
7. UI-промпты, требующие стека рендеринга, запускаются **только после закрытия PH-S4B-U11** (ADR-PH-0008 amendment). Промпты фундамента (tokens v1, темы, adapter) от стека не зависят и могут идти раньше.

## 1. Общий контекстный префикс (вставлять перед каждым промптом)

```text
Ты — инженер проекта PayHorizon (github.com/Reider85/PayHorizon).

PayHorizon — криптовалюта на Holochain-архитектуре (agent-centric, без глобальной цепочки
блоков): у каждого агента своя подписанная source chain, валидация — случайные свидетели в
DHT. Гарантии даёт Horizon Consensus: пороговые BLS-подписи свидетелей (t = floor(2n/3)+1),
ECVRF-детерминированный выбор свидетелей, внешний beacon drand с fallback (пороговый
BLS-beacon commit-reveal), ECC-аккумулятор потраченных nonce (countereign), чекпоинт корня
аккумулятора в BTC OP_RETURN / ETH calldata каждые 10 минут, bonds/slashing за эквивокацию.
Классы комитетов: n=16/t=11 обычные переводы, n=64/t=43 финансовые, escrow, DNA-обновления.
Динамический n = max(16, min(64, ceil(k*sqrt(N)))). Слои L1–L6 (ARCHITECT.md §3), крейты
ph_crypto/ph_dna/ph_chain/ph_dht/ph_consensus/ph_econ/ph_agent/ph_a2a/ph_ui/ph_node и др.

Проект testnet-only до PHP-gate (genesis key сжигается). Правила:
- ADR до кода (docs/ADR/, каталог ADR-PH-0001..0010 и amendments).
- Детерминизм валидации: без float, wall-clock, случайности.
- 80/20: P2/P3 не блокируют переход стейджа; всё вне ядра — deferred с критерием возврата.
- Orphan-items запрещены: результат привязывается к строке BACKLOG.md.
- Wire-формат транзакции и witness-подтверждения v1 заморожен (docs/SPEC/wire-format-v1.md).

Перед исполнением прочитай: analytics/ARCHITECT.md, analytics/ROADMAP.md,
analytics/BACKLOG.md, analytics/prompt-stage0.md (разделы UI-контура Stage 0),
релевантные ADR из docs/ADR/ и спеки docs/SPEC/.

Результат: артефакт по спецификации промпта + обновление строки work-item в
analytics/BACKLOG.md (статус/ссылка) в том же PR. Не выдумывай факты: каждое число —
либо из документов, либо помечено как предположение.
```

---

## 2. Промпты по work-items Stage 1 (BACKLOG Stage 1 — ph_crypto)

Крейт `crates/ph_crypto` — крипто-ядро L1 (ARCHITECT §3): пороговая BLS, ECVRF, гибридные подписи, ECC-аккумулятор. Все API — чистые функции без float/wall-clock/random в валидационных путях (WASM-детерминизм), все бенчмарки сверяются с SLO ARCHITECT §7.

### PH-S1-C01 — Пороговая BLS: DKG, агрегация, пороговая верификация (статус: Done)

```text
Реализуй пороговую BLS-подпись (BLS12-381, библиотека blst — выбор зафиксирован
PH-S0-S05 / ADR-PH-0002) в crates/ph_crypto. Требования (ARCHITECT §3 L1, §5 ТП-2, §8 G8):

1. DKG (distributed key generation): распределённая генерация долей мастера-ключа комитета
   t-of-n без доверенного дилера (Pedersen VSS / Gennaro-style; конкретную схему зафиксируй
   в модуле docs и тестах; если схема требует архитектурного решения сверх ADR-PH-0002 —
   оформи ADR amendment, не расширяй scope).
2. Подпись доли: каждый свидетель подписывает сообщение своим секретным долем;
   агрегация: лидер собирает >= t долей и интерполирует (Лагранж) из ровно t долей
   в пороговую подпись 96 байт (G2, сжатая форма); `recompute_aggregate` принимает ровно t.
3. Верификация агрегата: одна проверка против публичного мастер-ключа комитета
   (одно умножение для проверяющего — ТП-2 «локальное качество»), целевая латентность
   ~1–2 мс (константа SLO ARCHITECT §1/§7, тестом не проверяется); бенчмарк
   (criterion) обязателен.
4. G8 (ARCHITECT §8): публичная функция пересчёта агрегата из индивидуальных долей —
   любой узел перепроверяет лидера; расхождение двух агрегатов на одном сообщении —
   типизированная структура `AggregateDiscrepancy` с `shares_digest` SHA-256
   (вход будущего slashing, Stage 5), не криптоподпись.
5. Классы комитета: API параметризуется (n=16/t=11, n=64/t=43) — конфигурация порога
   без изменения кода.
6. Требования детерминизма: в валидационных путях никаких float, wall-clock, random;
   DKG/подпись (пути с энтропией) изолированы от верификации (чистые функции) на уровне
   модулей — это соглашение модулей, не crate/feature-граница; правило будет проверяться
   линтом PH-S1-D06 (Planned).

Property-тесты (proptest) обязательны (на малом комитете n=4/t=3):
- любые подмножества ровно t корректных долей дают байт-одинаковый агрегат;
- любые < t долей не восстанавливают подпись (агрегация отклоняется типизированной
  ошибкой, а не паникой);
- подмена одной доли -> агрегат не проходит верификацию;
- G8: пересчёт из долей у «чужого» узла даёт идентичный агрегат (вход fuzz в PH-S1-S05).

Артефакт: crates/ph_crypto/src/threshold/ (dkg, share, aggregate, verify), benches/,
интеграция с существующими proptest-харнесами. DoD (v1.2): property-тесты на n=4/t=3
зелёные, бенчмарк верификации выполнен (латентность не тестовый гейт, только константа
SLO + criterion), строка PH-S1-C01 в BACKLOG.md обновлена: Done при зелёном CI.
```

> **Примечание (1.2):** решение зафиксировано [ADR-PH-0010-amendment](../docs/ADR/ADR-PH-0010-amendment-threshold-bls.md) v2.2: Gennaro-style DKG + safe-сериализация `bls12_381` для пороговой BLS (вместо «библиотека blst» из промпта). Статус в BACKLOG — Done по артефактам и зелёному CI; расхождение локального бенча 2.84 мс с целью 1–2 мс (GNU-раннер) зафиксировано как measurement, повтор на эталонном CI-раннере — follow-up PH-S1-S05 (`docs/SPEC/bench-stage1.md`). G8-расхождение (`AggregateDiscrepancy`) — типизированная структура с `shares_digest` SHA-256, не криптоподпись.

### PH-S1-C02 — ECVRF-доказательства; бенчмарк проверки < 1 мс (статус: In Progress)

```text
Реализуй ECVRF по draft-irtf-cfrg-vrf в crates/ph_crypto. Требования (ADR-PH-0002,
ARCHITECT §1, §3 L1/L3, §7):

1. Назначение: детерминированный выбор свидетелей ECVRF(pk, H(tx), beacon_round) —
   выход VRF ниже порога и в шард-зоне (семантика выбора — Stage 2, здесь только
   крипто-примитив: proof генерация + верификация + hash-to-output).
2. Cipher suite — на кривой из ADR-PH-0002. ВАЖНО: если в draft-irtf-cfrg-vrf нет
   стандартизованного сюита для этой кривой — НЕ изобретай свой сюит молча: оформи
   ADR-PH-0002 amendment с обоснованием и зафиксируй отклонение в changelog спеки.
3. Параметры: proof 80 байт, проверка < 1 мс (SLO §7). Бенчмарк (criterion): proof
   generation и verification раздельно, на эталонном CI-раннере, с выводом в таблицу
   docs/SPEC/bench-stage1.md.
4. Тест-векторы: возьми официальные векторы draft'а для поддерживаемых сюитов; для
   выбранного сюита зафиксируй собственные векторы (JSON в crates/ph_crypto/tests/vectors/)
   с пометкой «структурные векторы, без живых ключей».
5. Интеграция с beacon-раундом: входная строка VRF = домен-тег || H(tx) || round_id
   (drand или fallback — Stage 2 подставит источник); домен-теги зафиксируй, чтобы
   исключить cross-protocol replay подписей.

Property-тесты: proof детерминирован (одинаковые входы -> одинаковый proof); чужой
proof/чужой pk/чужой round -> reject; malformed proof (fuzz-вход) -> типизированная
ошибка, без паники.

Артефакт: crates/ph_crypto/src/vrf/, benches/, тест-векторы. DoD: бенчмарк < 1 мс,
property-тесты зелёные, строка PH-S1-C02 в BACKLOG.md обновлена.
```

> **Примечание (1.1):** отклонение по п.2 оформлено [ADR-PH-0010-amendment-vrf](../docs/ADR/ADR-PH-0010-amendment-vrf.md): ciphersuite `ECVRF-EDWARDS25519-SHA512-TAI` (curve25519, RFC 9381) вместо кривой BLS12-381 из ADR-PH-0002 §1; домен-тег `PHV1`. Статус в BACKLOG — In Progress: бенч 1.20–1.67 мс вне SLO, нужен повтор на эталонном CI-раннере.

### PH-S1-C03 — Гибридные подписи ed25519 + слот `algId` (Dilithium) (статус: Done — коммиты 7e35a10, b0f4c16)

```text
Реализуй гибридный подписной контур в crates/ph_crypto (ADR-PH-0002, ТП-7, ARCHITECT
§3 L1). Требования:

1. Идентичность агента: ed25519 — генерация, подпись, верификация, детерминированное
   кодирование публичного ключа.
2. Слоты алгоритмов: enum algId строго по wire-формату v1 (docs/SPEC/wire-format-v1.md):
   сейчас реализован ed25519; Dilithium/ML-DSA — ТОЛЬКО зарезервированный слот + trait
   SignatureScheme (feature-gated), без «живой» реализации (полная PQ-миграция — deferred,
   ROADMAP §7). Не добавляй третью реализацию — слот расширяется только через ADR.
3. Верификация подписи транзакции: разбор algId из wire-формата (эталонный кодировщик
   уже в crates/ph_chain — переиспользуй его типы, не дублируй сериализацию), неизвестный/
   нереализованный algId -> типизированный reject (никогда не «пропуск»).
4. ТРИЗ-принцип 40 («композит»): API допускает будущую комбинированную подпись
   (ed25519+ML-DSA) без изменения форматов вызовов — заложи сигнатуру трейта, задокументируй.

Тесты: круговая подпись/верификация ed25519; reject при неизвестном algId; property:
любой байтовый мусор в поле подписи -> типизированная ошибка (без паники) — харнес для
PH-S1-S05. Кросс-проверка с тестовыми векторами wire-формата из docs/SPEC/wire-format-v1.md.

Артефакт: crates/ph_crypto/src/sign/ (ed25519, algId, trait), тесты. Обнови строку
PH-S1-C03 в BACKLOG.md.
```

> **Примечание (1.1):** реализовано (коммиты [7e35a10](https://github.com/Reider85/PayHorizon/commit/7e35a10), [b0f4c16](https://github.com/Reider85/PayHorizon/commit/b0f4c16)); библиотека — `ed25519-dalek 2.0.0` ([ADR-PH-0010-amendment-ed25519](../docs/ADR/ADR-PH-0010-amendment-ed25519.md)).

### PH-S1-C04 — ECC-аккумулятор: batch non-membership proof (статус: Done)

```text
Реализуй аккумулятор потраченных nonce (countereign) в crates/ph_crypto (ADR-PH-0001/
0002, ADR-PH-0010-amendment-accumulator v2.2, ARCHITECT §1, §3 L1/L5, §8 G4). Требования:

1. Аутентифицированный набор с пороговыми BLS-аттестациями (без билинейной ECC-алгебры,
   зафиксировано amendment v2.2): накопление канонически отсортированного множества nonce
   (add, batch-add), корень и non-membership proof O(1) для проверяющего (вместо списка O(n)).
   Сложность: O(1) от числа записей набора, O(t) от числа подписавших комитета.
2. Ключевая операция witness-валидации: batch non-membership proof — транзакция тратит
   nonce только если доказано отсутствие в аккумуляторе. API: prove_non_membership(set_delta,
   nonce, ...) / verify_non_membership(acc_root, proof) — обе чистые, детерминированные.
3. Задел G4 (рост состояния): структура поддерживает батч-аккумуляторы и ротацию
   witness-набора (slice'ы с собственным корнем `slice_root`); snapshot несёт чекпоинт корня
   (`AccumulatorCheckpoint`: Merkle-корень slice-корней + пороговая BLS-аттестация над
   `PHAC‖CHECKPOINT‖epoch_be‖merkle_root`), сериализация чекпоинта детерминированная,
   length-prefixed, совместима с будущим snapshot sync Stage 3.
4. Контроль стоимости: бенчмарк verify_non_membership — вклад в общий бюджет проверки
   валидации <= 5 мс CPU на мобильном классе (SLO §7); фактическая цифра и замер O(1) по
   размеру набора зафиксированы в docs/SPEC/bench-stage1.md.

Property-тесты (это ядро анти-double-spend, приёмка Stage 3): повторная трата nonce,
уже присутствующего в аккумуляторе -> non-membership proof не генерируется / не
верифицируется, 100% reject; независимые аккумуляторы не «просачиваются» друг в друга;
порядок добавления не влияет на корень (коммутативность, зафиксировано); roundtrip
slice-корней и чекпоинта, произвольные байты -> типизированная ошибка без паники;
все ветви AccumulatorError покрыты тестами.

Артефакт: crates/ph_crypto/src/accumulator/ (state, proof, checkpoint, error), benches/,
тесты. Обнови строку PH-S1-C04 в BACKLOG.md.
```

> **Примечание (1.3):** решение зафиксировано [ADR-PH-0010-amendment-accumulator v2.2](../docs/ADR/ADR-PH-0010-amendment-accumulator.md): буквальное требование п.1 «аккумулятор на билинейных парах» **не реализовано** — билинейный non-membership proof в prime-order группе несостоятелен, поэтому используется аутентифицированный набор с пороговыми BLS-аттестациями (доверие к комитету, testnet-only до аудита Stage 6). Статус в BACKLOG — Done по артефактам и зелёному CI; расхождение локального бенча с целью ≤ 5 мс зафиксировано как measurement, повтор на эталонном CI-раннере — follow-up PH-S1-S05 (`docs/SPEC/bench-stage1.md v0.6`).

### PH-S1-S05 — Property-тесты (proptest) + fuzz десериализации (статус: Planned)

```text
Сведи тестовый контур Stage 1 в систематический набор (наследие PH-S0-O08: каркасы
proptest и fuzz уже в репозитории). Требования:

1. Proptest-харнессы на всех публичных API crates/ph_crypto: threshold (PH-S1-C01),
   vrf (PH-S1-C02), sign/algId (PH-S1-C03), accumulator (PH-S1-C04). Каждое свойство —
   со ссылкой на источник требования (раздел ARCHITECT / пункт ADR / G-разрыв) в docstring.
2. Fuzz-targets (cargo-fuzz): десериализация wire-формата v1 (tx + witness-подтверждение),
   разбор algId, разбор VRF-proof, разбор аккумуляторных proof. Инвариант общий:
   произвольные байты -> типизированная ошибка или успех, НИКОГДА паника/UB.
3. CI: fuzz-джобы переводятся из advisory (Stage 0) в блокирующие для ph_crypto;
   proptest регрессии сохраняются в crates/ph_crypto/regressions/ (seed-файлы).
4. G8-покрытие: сквозной тест «пересчёт агрегата из долей» (ARCHITECT §8 G8) —
   это пункт DoD Stage 1 (ROADMAP §3), оформи его отдельным интеграционным тестом
   tests/g8_aggregate_recompute.rs.
5. SLO-сводка: собери бенчмарки C01–C04 в docs/SPEC/bench-stage1.md со сравнением
   против целей ARCHITECT §7 (проверка валидации <= 5 мс CPU мобильного класса;
   верификация агрегата ~1–2 мс; VRF < 1 мс).

DoD (совпадает с приёмкой Stage 1 в ROADMAP §3): 100% property-тестов зелёные;
бенчмарки уложены в SLO §7; G8 покрыт тестом. Обнови строку PH-S1-S05 в BACKLOG.md.
```

### PH-S1-D06 — WASM-детерминизм: линт-правила DNA (статус: Planned)

```text
Реализуй линт детерминизма WASM-модулей DNA (ARCHITECT §3 L2, приоритет P3 — не
блокирует Stage 1, но должен быть готов к Stage 2). Требования:

1. Новый модуль (crates/ph_dna/src/lint/ или tools/dna_lint/ — выбери по структуре
   репозитория и отрази в BACKLOG-строке): проверка WASM-модуля на детерминизм:
   - запрет float-инструкций (все opcodes 0x92..0xA6 группы);
   - запрет импортов времени/случайности (wall-clock, random, env-источники) в
     валидационных экспортах;
   - allowlist импортов: только детерминированные host-функции; всё вне allowlist — reject.
2. Валидационные экспорты vs прочие: линт различает функции валидации (строгий режим) и
   вспомогательные (предупреждение) — критерий разделения зафиксируй в спеке.
3. Политика wasmi: конфигурация рантайма, запрещающая недетерминированные вызовы на
   уровне интерпретатора (второй слой защиты после статического линта).
4. CI: тест-фикстуры (валидный детерминированный WASM -> pass; с float -> reject;
   с random-импортом -> reject; повреждённый WASM -> типизированная ошибка) — golden-тесты.

Артефакт: модуль линта + docs/SPEC/dna-determinism-lint.md + CI-фикстуры. Обнови строку
PH-S1-D06 в BACKLOG.md.
```

---

## 3. UI-трек: профессиональный UI клиент (Stage 4B, параллельно Stage 1)

**Обоснование.** ROADMAP §4: Stage 4B параллелится с продуктовым путём и зависит только от indexer/MCP API Stage 4. ARCHITECT §14: UI — потребитель `ph_explorer`/`ph_indexer`/MCP и никогда не компонент консенсуса. Дизайн-контур уже закрыт в Stage 0 (tokens v0 + codegen, карта экранов `ui-screens-v0.md`, i18n-контур `ph_i18n`, QA-базлайн `ui-qa-baseline.md` — BACKLOG PH-S0-U01..U05, статус Done). Значит, фундамент UI-клиента (tokens v1, темы, data-adapter, компоненты состояний) и сами экраны можно строить уже в Stage 1 параллельно крипто-ядру: интерфейсы адаптера берутся из `ui-screens-v0.md`, а до готовности MCP/indexer (Stage 4) данные поступают от **dev-mock адаптера**, который исключён из production-сборки — на экране ни одного фиктивного значения в проде (AI-8, V-UI-02). Это снимает риск «Churn UI-фреймворка» (ROADMAP §5) и приближает продуктовый критерий приёмки mainnet-gate.

**Новые work-items для добавления в таблицу Stage 4B BACKLOG (первым шагом соответствующего PR, anti-orphan):** PH-S4B-U12 «Каркас web-SPA + data-adapter (real/dev-mock)» — P2, Links: ARCHITECT §14; ADR-PH-0007/0008; `ui-screens-v0.md`.

**Порядок внутри UI-трека:** U11 (стек) → U01 → U02, U12 → U03 → экраны U04–U07 → U08, U09 → S10. Промпты U04–U10 требуют закрытого U11; промпты U01–U03 и U12 — нет.

### PH-S4B-U11 — ADR-PH-0008 amendment: выбор rendering-стека (статус: Planned)

```text
Материализуй отложенное решение ADR-PH-0008 (выбор UI rendering stack) на основе
матрицы критериев docs/SPEC/ui-stack-criteria-matrix.md (артефакт PH-S0-U04).

1. Проверь триггер решения (ROADMAP §7 / BACKLOG PH-S4B-U11): закрытие Stage 4A + tokens
   v1. Если триггер НЕ выполнен — остановись: обнови матрицу критериев свежими фактами
   (версии кандидатов, регрессии, новые данные) и верни строку в Planned с комментарием.
   Решение раньше триггера запрещено.
2. Если триггер выполнен: обнови матрицу фактами из официальной документации (никаких
   оценок «на слух»; неизвестное — «unknown»), выбери стек по критериям
   ui-qa-baseline.md: live SSE/WebSocket, интерактивный DAG, keyboard-first/⌘K,
   axe-core/WCAG AA, Lighthouse >= 90, i18n en/ru/zh, churn-риск, размер бандла.
3. Оформи ADR-PH-0008-amendment: выбранная технология, сравнение финалистов по матрице,
   явные trade-offs, миграционный план каркаса (вход PH-S4B-U12), критерии пересмотра.
4. В том же PR обнови docs/SPEC/ui-stack-criteria-matrix.md шапкой «Решение принято,
   см. ADR».

Артефакт: docs/ADR/ADR-PH-0008-amendment-*.md + обновлённая матрица. Обнови строку
PH-S4B-U11 в BACKLOG.md (Done при смерженном amendment).
```

### PH-S4B-U01 — `tokens.toml` v1 + codegen (статус: Planned)

```text
Расширь дизайн-систему с v0 до v1 (ADR-PH-0007, ARCHITECT §14; базис — tools/design/
tokens.toml v0 и codegen из Stage 0, PH-S0-U01).

1. Расширение токенов до v1 (не ломая ключи v0 — только добавление, changelog
   обязателен):
   - data-state палитры: loading (skeleton), empty, partial, error, offline,
     unavailable — отдельные токены для обеих тем (вход для PH-S4B-U03);
   - motion: длительности и easing для переходов, скелетонов, раскрытия DAG/графов;
   - компонентные токены: кнопки, поля ввода, таблицы, бейджи, тултипы, графики
     (линии/гистограммы/DAG-рёбра), командная палитра.
2. Codegen: tokens.css (CSS custom properties, [data-theme]) и tokens.rs — регенерация
   идемпотентна (пустой git diff), ручные правки запрещены (существующая CI-джоба
   «generated files check» должна оставаться зелёной).
3. Контраст: Rust-гейт контраста (`crates/ph_design`, бин `check_contrast`) зелёный на ВСЕХ новых парах «фон/текст»
   в обеих темах, включая состояния error/offline/unavailable (>= 4.5:1, WCAG AA).
4. Обнови docs/SPEC/design-system-v0.md -> добавь раздел v1 (структура, процесс правки).

Артефакт: tools/design/tokens.toml (v1), сгенерированные tokens.css/tokens.rs,
дополненная спека. Обнови строку PH-S4B-U01 в BACKLOG.md.
```

### PH-S4B-U02 — Dark-first + light; контраст ≥ 4.5:1 во всех темах (статус: Planned)

```text
Реализуй темизацию UI-клиента (ADR-PH-0007, V-UI-01; вход — tokens v1 из PH-S4B-U01).

1. Dark-first + light: переключение темы через [data-theme] без вспышки при загрузке
   (FOUC-защита: тема применяется до первого рендера), сохранение выбора пользователя,
   дефолт — prefers-color-scheme.
2. Правило для всех компонентов: цвета ТОЛЬКО через токены; хардкод цветов запрещён —
   добавь lint-правило (запрет литеральных color-значений вне сгенерированных файлов)
   в CI рядом с «generated files check».
3. Контраст >= 4.5:1 проверяется не только на статичных парах, но и на состояниях:
   skeleton на фоне, текст error-баннера, unavailable-бейдж, disabled-контролы
   (для disabled зафиксируй отдельное правило WCAG — не менее читаемый вариант).
4. Скриншот-фикстуры обеих тем (базлайн для visual regression PH-S4B-S10).

Артефакт: провайдер темизации + lint-правило + отчёт Rust-гейта контраста
(`crates/ph_design`, бин `check_contrast`) по всем парам в репозитории
(docs/SPEC/design-contrast-report.md, регенерируется гейтом).
Обнови строку PH-S4B-U02 в BACKLOG.md.
```

### PH-S4B-U12 — Каркас web-SPA + data-adapter real/dev-mock (новый work-item, статус: Planned)

```text
Построй каркас профессионального UI-клиента PayHorizon по стеку, выбранному в
ADR-PH-0008 amendment (PH-S4B-U11 должен быть закрыт). Первым шагом добавь work-item
PH-S4B-U12 в таблицу Stage 4B в analytics/BACKLOG.md (Work item: «Каркас web-SPA +
data-adapter real/dev-mock»; P: P2; Status: In Progress; Links: ARCHITECT §14;
ADR-PH-0007/0008; ui-screens-v0.md).

1. Приложение: роутинг 4 экранов (Explorer, Agent console, Wallet, Network health —
   блоки данных строго из docs/SPEC/ui-screens-v0.md), общий layout: навигация,
   хедер со статусом сети (tip height / последний anchor round — источник обязателен),
   статус-бар соединения.
2. Data-adapter слой (ядро архитектуры клиента): интерфейсы DataSource по каждому блоку
   данных из ui-screens-v0.md; две реализации:
   - real: MCP tools + GraphQL indexer (Stage 4) + SSE-подписки — за интерфейсом;
   - dev-mock: структурно корректные данные с ЯВНОЙ пометкой «mock» на каждом значении;
     включается только флагом dev-сборки, из production-бандла исключён (CI-check
     «no mock in prod build» — добавь джобу/шаг в существующий CI-контур).
3. Состояния данных (AI-8): контракт адаптера возвращает тип DataState<T> = Loading |
   Empty | Partial | Error | Offline | Unavailable | Ready(T) — ни один блок не может
   обойти состояния (type-level enforcement). Live-обновления: абстракция подписок
   (SSE/WebSocket) с reconnect и переходом блока в Offline.
4. Keyboard-first базовость: фокус-менеджмент, restore фокуса, skip-links — фундамент
   для PH-S4B-U08.
5. Каждый источник данных в адаптере возвращает источник значения (txid / round /
   anchor_id / метрика) рядом со значением — поле provenance обязательное (AI-8).

Артефакт: дерево приложения (src/ui/…), контракты адаптера в docs/SPEC/ui-adapter-v0.md,
CI-шаг «no mock in prod build». Обнови строку PH-S4B-U12 в BACKLOG.md.
```

### PH-S4B-U03 — Состояния данных + unavailable-бейдж (honesty) (статус: Planned)

```text
Реализуй компонентную библиотеку состояний данных (AI-8, V-UI-02, ADR-PH-0007; вход —
DataState-контракт PH-S4B-U12 и data-state токены PH-S4B-U01).

1. Компоненты: Skeleton (по фактической геометрии блока, motion-токены), EmptyState
   (с объяснением и действием), PartialBadge (часть источников недоступна — перечислены
   какие), ErrorBanner (типизированная ошибка + retry), OfflineBanner, UnavailableBadge.
2. Honesty-правило unavailable: недоступные данные — явный бейдж «unavailable» с
   тултипом-источником (какой DataSource/метрика не ответила); НИКОГДА заглушка,
   ноль или прошлое значение без пометки. Правило закрепи type-level запретом рендера
   блока без указанного состояния.
3. Правило источников: каждое числовое/статусное значение отображается с provenance
   (txid / round / anchor_id / метрика) — паттерн «значение + источник» в общем
   компоненте ValueWithSource.
4. Каталог состояний: страница-каталог (storybook или эквивалент по выбранному стеку)
   со всеми компонентами во всех состояниях обеих тем — базлайн для screenshot-diff
   (PH-S4B-S10).

Артефакт: компоненты + каталог состояний + раздел в docs/SPEC/ui-states-v0.md.
Обнови строку PH-S4B-U03 в BACKLOG.md.
```

### PH-S4B-U04 — Экран Explorer (статус: Planned)

```text
Реализуй экран Explorer web-SPA (ARCHITECT §14; блоки и источники — ui-screens-v0.md;
стек — ADR-PH-0008; данные — data-adapter PH-S4B-U12).

1. Карта DHT: граф узлов/шард-зон (canvas/WebGL по возможностям стека), zoom/pan,
   выделение узлов; «unavailable» при отсутствии данных топологии — не пустая карта.
2. Source chain браузер: линейная цепочка подписанных записей выбранного агента,
   навигация по записям, признак форка/эквивокации (если источник отдаёт).
3. Witness-раунды: лента раундов с beacon-источником (drand round / fallback), числом
   собранных долей, статусом порога.
4. Якоря BTC/ETH: последние чекпоинты (round, txid внешней цепи, lag), ссылка на
   внешний эксплорер.
5. Detail-страницы: tx detail — три уровня финальности (локальная / вероятностная по
   агрегату / детерминированная по якорю), агрегат BLS, класс комитета (n=16/64),
   witness-комитет; agent detail — source chain, балансы, карточка A2A (с Stage 4A).
6. Все блоки через DataState + ValueWithSource (provenance: txid / round / anchor_id);
   live-обновления подписками адаптера; drill-down из любого списка в detail.
7. i18n: все строки из контура PH-S0-U03 (ключи screen.block.element.state), en/ru/zh.

Артефакт: экран + routing-интеграция + скриншот-фикстуры состояний. Обнови строку
PH-S4B-U04 в BACKLOG.md.
```

### PH-S4B-U05 — Экран Agent console (статус: Planned)

```text
Реализуй экран Agent console (ARCHITECT §14; ui-screens-v0.md; ADR-PH-0005/0006 для
семантики). Требования:

1. ACP inspector: визуализация lifecycle NEGOTIATED -> TASKED -> SETTLED | REVOKED |
   TIMEOUT (диаграмма переходов из ARCHITECT §12), история событий сессии с txid;
   терминальные статусы (double settle -> typed reject) показываются как reject-события,
   не как ошибки интерфейса.
2. A2A delegation graph: интерактивный DAG делегирований — фильтры agent/capability/
   status, drill-down узла до escrow txid (критерий приёмки Stage 4B в ROADMAP §3),
   подсветка глубины цепочки (depth <= 3), визуальное различие settle/timeout/reject.
3. Escrow timeline: создание (n=64), witness-подтверждение, settle/timeout-возврат —
   события с txid и beacon-раундами.
4. MCP playground: вызов tools (get_balance, get_tx, get_witness_proof, estimate_fee...)
   через адаптер; каждое значение ответа показывается с provenance и подписью node_id
   (AI-2 верифицируется клиентом); недоступный MCP — UnavailableBadge на панели.
5. Данные через DataState-контракт; интерактив DAG не ломает keyboard-навигацию
   (управление с клавиатуры для фильтров и drill-down — фундамент PH-S4B-U08).

Артефакт: экран + компонент DAG-графа (переиспользуемый) + скриншот-фикстуры. Обнови
строку PH-S4B-U05 в BACKLOG.md.
```

### PH-S4B-U06 — Экран Wallet (статус: Planned)

```text
Реализуй экран Wallet (ARCHITECT §14; ui-screens-v0.md; UX ротации ключей — ADR-PH-0009).
Требования:

1. Балансы: по адресам агентов, с provenance (source chain txid); изменения — live.
2. Witness-fee отчёт: fees по транзакциям/эпохам, статусы unwitnessed с возвратом fee (G2).
3. Agent-ключи: создание/ротация agent-ключей строго по модели ADR-PH-0009: UI явно
   разделяет OperatorKeystore и AgentKeystore (AI-3); приватные ключи НИКОГДА не
   отображаются и не копируются; операции подписи — только через keystore-API адаптера.
4. История транзакций по классам комитета (n=16 обычные / n=64 финансовые, escrow),
   статусы финальности трёх уровней.
5. Все операции с подтверждением и явным отображением fee (estimate_fee) до подписи;
   ошибки submit_tx — типизированные, человекочитаемые (i18n), без утечки внутренних
   деталей.

Артефакт: экран + скриншот-фикстуры. Обнови строку PH-S4B-U06 в BACKLOG.md.
```

### PH-S4B-U07 — Экран Network health (статус: Planned)

```text
Реализуй экран Network health (ARCHITECT §10, §14; ui-screens-v0.md). Требования:

1. Гистограмма VRF-выходов по узлам за эпоху (сигнал Sybil-концентрации) + порог алерта
   (> 25% враждебных слотов за эпоху — SLO §7) как визуальная граница.
2. Доля раундов, собравших порог t с первой попытки, — целевая линия > 99% (KPI §6).
3. Лаг якорей BTC/ETH: график lag, алерт-порог 2 пропуска подряд.
4. Концентрация witness-слотов по /16-подсетям.
5. Все метрики — из мониторинга (Prometheus, ARCHITECT §10) через data-adapter;
   источник каждой метрики обязателен; недоступный мониторинг — UnavailableBadge
   на соответствующих панелях, не «0».
6. Графики на motion/цветовых токенах v1; доступность: у каждой диаграммы табличная
   альтернатива (данные таблицей) для screen readers — вклад в axe-core гейт.

Артефакт: экран + скриншот-фикстуры. Обнови строку PH-S4B-U07 в BACKLOG.md.
```

### PH-S4B-U08 — Командная палитра (⌘K), keyboard-first, live-обновления (статус: Planned)

```text
Реализуй слой интерактивности UI-клиента (ARCHITECT §14). Требования:

1. Командная палитра (Cmd/Ctrl+K): переход по экранам, поиск tx/agent/anchor (по
   адаптеру, с DataState-состояниями), смена темы и локали, повтор последней команды;
   палитра тоже проходит a11y-гейт.
2. Keyboard-first: полная навигация без мыши на всех 4 экранах — порядок фокуса,
   видимый focus-ring (токен), горячие клавиши (легенда по «?»), возврат фокуса после
   закрытия оверлеев; DAG и карты управляются с клавиатуры.
3. Live-обновления: подписки адаптера (SSE/WebSocket) на события finalized / anchor /
   witness_round; reconnect с экспоненциальной задержкой; при обрыве — OfflineBanner
   и переход затронутых блоков в Offline (никогда — «стухшие» данные без пометки);
   отметка времени последнего обновления с provenance.
4. Производительность: live-обновления не вызывают полную перерисовку экрана
   (инкрементальные апдейты); на слабом железе — деградация частоты, а не блокировка UI.

Артефакт: палитра + hotkey-слой + слой live-подписок в адаптере + раздел в
docs/SPEC/ui-interactivity-v0.md. Обнови строку PH-S4B-U08 в BACKLOG.md.
```

### PH-S4B-U09 — i18n en/ru/zh из одного источника, паритет — CI-gate (статус: Planned)

```text
Подключи i18n-контур Stage 0 (tools/design/i18n, crates/ph_i18n, спека ui-i18n-v0.md)
ко всем компонентам UI-клиента. Требования:

1. Все строки компонентов — ТОЛЬКО из единственного источника (ключи
   screen.block.element.state); хардкод строк запрещён — lint-правило в CI.
2. Паритет en/ru/zh: Rust-гейт `crates/ph_i18n` (бин `check_i18n_parity`) —
   блокирующая CI-джоба; экраны U04–U08 добавляют свои ключи во все три локали в том же PR.
3. Терминология: ru — глоссарий PayHorizon (свидетели, якорь, source chain, witness-раунд),
   zh — корректная крипто-терминология; глоссарий заведи в спеке и ссылайся из строк.
4. Форматирование значений: числа, суммы, даты/времена, байты — локале-зависимое
   форматирование через общий форматтер (детерминированный; provenance не переводится).
5. Состояния и ошибки адаптера (DataState) также локализованы — Unavailable/Error
   тексты для трёх локалей.

Артефакт: строки трёх локалей для всех экранов + lint-правило + обновлённый
глоссарий в docs/SPEC/ui-i18n-v0.md. Обнови строку PH-S4B-U09 в BACKLOG.md.
```

### PH-S4B-S10 — QA-гейты: axe-core (WCAG AA), Lighthouse ≥ 90, screenshot-diff (статус: Planned)

```text
Сведи QA-контур UI в блокирующие гейты CI (AI-8; KPI §6.1; базлайн —
docs/SPEC/ui-qa-baseline.md из PH-S0-U05).

1. axe-core: автоматический аудит КАЖДОГО экрана (4 экрана + командная палитра +
   каталог состояний) в CI на обеих темах; WCAG AA; violations — блокирующие.
2. Lighthouse >= 90 (performance и accessibility) на эталонном CI-раннере — конфигурация
   раннера строго из ui-qa-baseline.md (сравнимость цифр).
3. Visual regression: screenshot-diff на ключевые экраны и ВСЕ состояния данных
   (loading/empty/partial/error/offline/unavailable) в обеих темах; базлайны —
   из каталога состояний PH-S4B-U03 и скриншот-фикстур экранов.
4. Honesty-ревью (AI-8/V-UI-02): чек-лист код-ревью — каждое значение с provenance,
   ноль фиктивных данных; prod-сборка без dev-mock (джоба из PH-S4B-U12) — блокирующая.
5. KPI Stage 4B (ROADMAP §6.1): axe-core 100% экранов, Lighthouse >= 90/90 —
   зафиксируй как измеримые гейты в ci.yml и сведи таблицу фактических цифр в
   docs/SPEC/ui-qa-report.md (регенерируется CI).

DoD (совпадает с приёмкой Stage 4B в ROADMAP §3): все экраны проходят axe-core;
фиктивных значений нет; Lighthouse >= 90; i18n-паритет строк. Обнови строку
PH-S4B-S10 в BACKLOG.md.
```

---

## 4. Порядок запуска и зависимости

```text
Крипто-ядро Stage 1 (критический путь 1 -> 2 не блокируется UI):
  C01 (пороговая BLS) ─┬─> S05 (property + fuzz + G8 + SLO-сводка)
  C02 (ECVRF)          ─┤
  C03 (ed25519/algId)  ─┤
  C04 (аккумулятор)    ─┘
  D06 (WASM-линт)       — независим, к Stage 2; P3, не блокирует Stage 1
  Предусловие: PH-S0-S05 (выбор библиотек) — Done (ADR-PH-0010).

UI-трек (полностью параллелен крипто-пути; консенсус не затрагивает):
  U11 (стек, ADR-PH-0008 amendment; проверка триггера) ─┐
  U01 (tokens v1 + codegen)                             ├─> U02 (темы) ─┐
  U12 (каркас SPA + data-adapter real/dev-mock)         ┘               ├─> U03 (состояния)
                                                                        ┘      │
  U04 Explorer ─ U05 Agent console ─ U06 Wallet ─ U07 Network health  <── экраны (нужны U11+U12+U03)
  U08 (⌘K + keyboard-first + live) ─┬─> S10 (QA-гейты: axe/Lighthouse/diff)
  U09 (i18n)                        ─┘
```

Рекомендуемая последовательность недельно (при параллельной работе двух агентов — крипто + UI):
- неделя 1: крипто — S05-предусловие (PH-S0-S05), C01, C02; UI — U11 (при выполненном триггере) либо обновление матрицы, U01, U12;
- неделя 2: крипто — C03, C04, D06; UI — U02, U03, начало U04/U05;
- неделя 3: крипто — S05 (сведение тестов, бенчмарки, G8); UI — U06, U07, U08, U09, S10, финальная приёмка DoD.

## 5. Definition of Done Stage 1 (контрольный список)

Крипто-ядро (совпадает с приёмкой Stage 1 в ROADMAP §3 и BACKLOG DoD):
- [x] 100% property-тестов зелёные (C01: threshold_properties; C03: sign_properties)
- [ ] Бенчмарки уложены в SLO ARCHITECT §7: верификация агрегата ~1–2 мс, VRF < 1 мс,
      вклад аккумулятора в проверку валидации <= 5 мс CPU (mobile class) — C01 2.84 мс,
      C02 1.20–1.67 мс вне SLO (локальный GNU-раннер), нужен повтор на эталонном
      CI-раннере (docs/SPEC/bench-stage1.md)
- [x] G8 (пересчёт агрегата из долей) покрыт интеграционным тестом (tests/g8_aggregate_recompute.rs)
- [ ] WASM-линт детерминизма готов к Stage 2 (D06; P3 — не блокирует)
- [ ] BACKLOG.md: строки PH-S1-C01..C04, PH-S1-S05, PH-S1-D06 обновлены commit-linked

UI-трек (выполняется параллельно; каждый пункт — при закрытии соответствующего промпта):
- [ ] Стек рендеринга выбран по триггеру и зафиксирован ADR-PH-0008 amendment (U11)
- [ ] tokens.toml v1 + идемпотентный codegen + контраст-гейт на всех состояниях (U01, U02)
- [ ] Каркас SPA + data-adapter real/dev-mock; dev-mock исключён из prod-сборки (U12)
- [ ] Компоненты состояний + unavailable-бейдж + ValueWithSource (U03)
- [ ] Экраны Explorer / Agent console / Wallet / Network health против адаптера (U04–U07)
- [ ] ⌘K-палитра, keyboard-first, live-подписки с reconnect и Offline-состояниями (U08)
- [ ] i18n en/ru/zh: паритет-гейт зелёный, хардкод строк запрещён (U09)
- [ ] QA-гейты: axe-core 100% экранов (WCAG AA), Lighthouse >= 90/90, screenshot-diff,
      honesty-чек-лист AI-8 (S10)
- [ ] BACKLOG.md: строка PH-S4B-U12 добавлена; PH-S4B-U01..U11, PH-S4B-S10 обновлены

## 6. Связь с документами

- [ARCHITECT.md](ARCHITECT.md) — архитектура v2.1 (§3 L1 — криптослой, §7 — SLO, §8 — G1–G10,
  §10 — мониторинг, §14 — UI, §15 — инварианты AI-1..AI-8, §16 — угрозы V-UI-01/02)
- [ROADMAP.md](ROADMAP.md) — план v2.1 (§3 Stage 1 и Stage 4B, §4 — параллельность 4B, §6.1 — KPI, §7 — deferred)
- [BACKLOG.md](BACKLOG.md) — сквозной бэклог (Stage 1: PH-S1-*; Stage 4B: PH-S4B-U01..U11 + предлагаемый PH-S4B-U12)
- [prompt-stage0.md](prompt-stage0.md) — UI-контур Stage 0 (tokens v0, карта экранов, i18n, QA-базлайн — вход UI-трека Stage 1)
- [../docs/ADR/](../docs/ADR/) — ADR-PH-0002 (крипто-контур), ADR-PH-0007 (design system),
  ADR-PH-0008 (отложенный стек → amendment U11), ADR-PH-0009 (изоляция ключей),
  ADR-PH-0010 (выбор библиотек Stage 1) + amendments (threshold-bls, vrf, ed25519)
- [../docs/SPEC/](../docs/SPEC/) — wire-format-v1.md, design-system-v0.md, ui-screens-v0.md,
  ui-i18n-v0.md, ui-qa-baseline.md, ui-stack-criteria-matrix.md
