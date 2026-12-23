# ADR — Architecture Decision Records PayHorizon

> Каталог архитектурных решений PayHorizon. Формат — наследие UltraFasterCoin; дисциплина — «решение до кода» (ROADMAP.md §1, принцип 2). Каждый ADR: Статус / Контекст / Решение / Альтернативы / Последствия.

## Индекс

| ADR | Тема | Статус | Введён | Стейдж | Cross-links |
|---|---|---|---|---|---|
| [ADR-PH-0001](ADR-PH-0001-horizon-consensus.md) | Horizon Consensus: пороговые BLS + ECVRF-выбор + beacon + countereign | Accepted | v2.0 | Stage 0 | ARCHITECT §1, §3 (L3), §5 ТП-1/ТП-2 |
| [ADR-PH-0002](ADR-PH-0002-crypto-contour.md) | Криптоконтур: BLS12-381, ECVRF, `algId`-слот гибридных подписей | Accepted | v2.0 | Stage 0 | ARCHITECT §3 (L1), §5 ТП-7 |
| [ADR-PH-0003](ADR-PH-0003-degradation-model.md) | Модель деградации G1–G10 | Accepted | v2.0 | Stage 0 | ARCHITECT §8; ROADMAP §1 (принцип 5) |
| [ADR-PH-0004](ADR-PH-0004-mcp-server.md) | MCP-сервер: tools/resources, транспорты, детерминизм, подпись ответов | Accepted | v2.1 | Stage 4 | ARCHITECT §11; инварианты AI-1/AI-2 |
| [ADR-PH-0005](ADR-PH-0005-acp-v2.md) | ACP v2: lifecycle, escrow класса n=64, replay protection | Accepted | v2.1 | Stage 4 | ARCHITECT §12; инварианты AI-4/AI-5 |
| [ADR-PH-0006](ADR-PH-0006-a2a-over-acp.md) | A2A поверх ACP: Agent Card в DHT, discovery, делегирование, verifiable reputation | Accepted | v2.1 | Stage 4A | ARCHITECT §13; инварианты AI-6/AI-7 |
| [ADR-PH-0007](ADR-PH-0007-ui-design-system.md) | UI design system: tokens.toml, dark-first, WCAG AA, honesty-состояния | Accepted | v2.1 | Stage 4B | ARCHITECT §14; инвариант AI-8 |
| [ADR-PH-0008](ADR-PH-0008-ui-stack-deferred.md) | UI rendering stack — отложенное решение с зафиксированными критериями | Deferred | v2.1 | Stage 4B | ARCHITECT §14; ROADMAP §3 (Stage 4B) |
| [ADR-PH-0009](ADR-PH-0009-agent-key-isolation.md) | Изоляция ключей: OperatorKeystore ≠ AgentKeystore, session keys | Accepted | v2.1 | Stage 4 | ARCHITECT §15; инвариант AI-3 |
| [ADR-PH-0010](ADR-PH-0010-crypto-libraries.md) | Криптобиблиотеки Stage 1: blst, RFC 9381 ECVRF, drand client (amendment ADR-PH-0002 п.1) | Accepted | v2.1 | Stage 0 | ARCHITECT §1, §7; ADR-PH-0002 (Supersedes частично); PH-S0-S05 |
| [ADR-PH-0010-amendment](ADR-PH-0010-amendment-threshold-bls.md) | Пороговая BLS Stage 1: Gennaro-style DKG + bls12_381-safe-арифметика (amendment ADR-PH-0010/0002) | Accepted | v2.1 | Stage 1 | ARCHITECT §3 (L1), §5 ТП-2, §8 G8; PH-S1-C01 |
| [ADR-PH-0010-amendment-vrf](ADR-PH-0010-amendment-vrf.md) | ECVRF Stage 1: доменный разделитель `PHV1` для входа `PHV1‖tx_id‖round` (amendment ADR-PH-0010 п.2) | Accepted | v2.1 | Stage 1 | ARCHITECT §1, §3 (L1/L3), §7; wire-format-v1 §2.2/§4.3; PH-S1-C02 |
| [ADR-PH-0010-amendment-ed25519](ADR-PH-0010-amendment-ed25519.md) | ed25519 Stage 1: `ed25519-dalek 2.0.0` и лицензия BSD-3-Clause для `algId`-слота (amendment ADR-PH-0010 п.4) | Accepted | v2.1 | Stage 1 | ADR-PH-0002 п.2/п.3; ARCHITECT §3 (L1), §5 ТП-7; wire-format-v1 §3.3; PH-S1-C03 |
| [ADR-PH-0010-amendment-accumulator](ADR-PH-0010-amendment-accumulator.md) | ECC-аккумулятор nonce: аутентифицированный набор с пороговыми BLS-аттестациями, slice-корни и Merkle-чекпоинт (amendment ADR-PH-0010/0002) | Accepted | v2.2 | Stage 1 | ARCHITECT §3 (L1/L5), §7, §8 (G4/G5); ADR-PH-0001 п.3/п.4; wire-format-v1 §2.2; PH-S1-C04 |
| [ADR-PH-0011](ADR-PH-0011-wasm-dna-determinism.md) | Детерминизм WASM DNA: статический линт (wasmparser) + политика wasmi, fail-closed allowlist хостовых функций | Accepted | v2.2 | Stage 1 | ARCHITECT §3 (L2), §4; THREAT_MODEL (STRIDE E); PH-S1-D06; `dna-determinism-lint.md` |

## Правила

- ADR не удаляется и не редактируется по сути; смена решения — новый ADR со ссылкой на заменяемый (наследие UltraFasterCoin: `Supersedes`).
- Статусы: `Proposed` → `Accepted` | `Rejected` | `Deferred` | `Superseded`.
- Каждое решение до реализации кода; BACKLOG-item без ADR-ссылки для архитектурных решений не принимается.
