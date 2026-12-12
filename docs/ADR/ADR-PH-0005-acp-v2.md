# ADR-PH-0005: ACP v2 — lifecycle, escrow, replay protection

- **Статус:** Accepted
- **Дата:** 2026-12-13 (v2.1)
- **Область:** агентский слой (L6)
- **Связанные:** ARCHITECT.md §12; ROADMAP.md §3 (Stage 4); ADR-PH-0004, ADR-PH-0006; инварианты AI-4/AI-5; угрозы V-ACP-01..03
- **Наследие:** strangecoin ADR-0030 (ACP)

## Контекст

v2.0 описал ACP тремя сообщениями и escrow класса n=64, но не определил: состояния сессии, поведение при рестарте узла, двойном settle, replay, и откуда берётся валидность txid. Без этого property-тесты невозможны, а споры между агентами неразрешимы доказуемо.

## Решение

1. **Wire-семейство поверх Noise-P2P:** `ACP_NEGOTIATE` / `ACP_TASK` / `ACP_SETTLE` / `ACP_REVOKE`.
2. **Persisted lifecycle state machine:** `NEGOTIATED → TASKED → SETTLED | REVOKED | TIMEOUT`; восстановление после рестарта; двойной `SETTLE` — typed reject (AI-5).
3. **`ACP_SETTLE` обязан ссылаться реальный txid, witness-подтверждённый до accept** (AI-4): handler вызывает `get_witness_proof` до перехода состояния.
4. **Escrow — транзакция класса n=64 с таймаут-возвратом;** timeout-sweep — фоновый процесс узла.
5. **Replay protection:** монотонный `agent_nonce` per `(agent_id, counterparty)`; хранение — локальный KV узла (meta-пространство); reject при `nonce ≤ last_seen`.
6. **Rate limit — reuse L2 token-bucket;** нарушение → peer-ban.

## Альтернативы

- Escrow полностью off-chain (HTLC-подобный): отклонено — нет публичной верифицируемости споров.
- Каждое ACP-сообщение — on-chain транзакция: отклонено — дорого, ломает принцип «чтение бесплатно».
- Stateless-реализация: отклонено — двойной settle неразличим без persisted-состояния.

## Последствия

- **Плюсы:** споры решаются доказуемо (txid + lifecycle); property-тесты формализуемы; replay закрыт.
- **Минусы:** persisted-состояние сессий на узле; сложность тестов lifecycle (окупается инвариантами AI-4/AI-5).
