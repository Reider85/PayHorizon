# ADR-PH-0004: MCP-сервер PayHorizon

- **Статус:** Accepted
- **Дата:** 2026-12-13 (v2.1)
- **Область:** агентский слой (L6)
- **Связанные:** ARCHITECT.md §11; ROADMAP.md §3 (Stage 4); ADR-PH-0009; инварианты AI-1/AI-2; угрозы V-MCP-01/02
- **Наследие:** strangecoin ADR-0029 (MCP server design)

## Контекст

v2.0 зафиксировал MCP-сервер пятью tools без транспорта, аутентификации и требований к детерминизму. Но mainnet-gate требует, чтобы LLM управлял кошельком без кастомного кода, а ответ LLM-каналу должен быть верифицируем — агент не может слепо доверять узлу (угроза tool poisoning: подменённый ответ LLM принимает как истину).

## Решение

1. **MCP-сервер — тонкая оболочка над pure-ядром:** сам ничего не вычисляет; output — чистая функция от chain state (AI-1) без local time / network jitter / счётчиков запросов; каждое значение несёт источник (`txid` / `round` / `anchor_id`).
2. **Tools v1:** `get_balance`, `get_nonce`, `get_tx`, `submit_tx`, `get_witness_proof`, `get_anchor_status`, `call_dna`, `estimate_fee` + SSE-подписка `subscribe_events` (`finalized`, `anchor`, `witness_round`).
3. **Resources:** `chain://tip`, `chain://tx/{txid}`, `chain://agent/{addr}`, `chain://anchor/{round}`, (с Stage 4A) `chain://card/{agent_id}`.
4. **Транспорты:** stdio — только локально; HTTP+SSE — remote с Noise-XX по ключу агента.
5. **Ответы подписаны node_id Ed25519 (AI-2);** reference-клиент `mcp-cli` верифицирует; версия MCP-спеки пинуется.
6. **Pagination cursor-based (лимит 100), session auth challenge-response (TTL 15 мин).**
7. **CI fuzz-target `mcp_determinism`:** `get_tx(txid)` byte-identical на N узлах.

## Альтернативы

- Кастомный протокол для LLM-плагинов: отклонено — MCP уже стандарт, наследие strangecoin.
- MCP поверх plain HTTP без Noise: отклонено — кража ключей (V-MCP-02).
- Полное RPC-зеркало в стиле eth_*: отклонено — не соответствует Holochain-модели данных, избыточный вес.

## Последствия

- **Плюсы:** один протокол для всех MCP-совместимых LLM; верифицируемость ответов; детерминизм фаззится в CI.
- **Минусы:** сопровождение пина версии спеки; +96 байт подписи на ответ; нужен поддерживаемый `mcp-cli` в CI.
