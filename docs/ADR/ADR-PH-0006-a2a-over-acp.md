# ADR-PH-0006: A2A поверх ACP

- **Статус:** Accepted
- **Дата:** 2026-12-13 (v2.1)
- **Область:** агентский слой (L6)
- **Связанные:** ARCHITECT.md §13; ROADMAP.md §3 (Stage 4A); ADR-PH-0005; инварианты AI-6/AI-7; угрозы V-A2A-01..03
- **Наследие:** strangecoin §19 (agent orientation)

## Контекст

Для агентской экономики нужен agent-to-agent-слой: поиск подрядчиков, делегирование задач, цепочки субподряда, репутация. Внешние A2A-протоколы (Google A2A: HTTP/JSON-RPC, Agent Card в `/.well-known/`, центральный task-lifecycle) предполагают внешние endpoints и HTTP-инфраструктуру; PayHorizon — p2p-сеть на Noise с DHT. Противоречие: координация агентов ↔ отсутствие центра.

## Решение

**Собственный A2A-слой поверх ACP/Noise** (ТРИЗ: принципы 5 «объединение», 24 «посредник» — посредник это сам DHT, а не сервис):

1. **Agent Card** — подписанный JSON-профиль (`agent_id`, capabilities, fee schedule, endpoints, `issued_at`) в DHT под ключом `a2a/card/{agent_id}`, TTL 24 ч; смена ключа = новая карточка.
2. **Discovery:** `A2A_DISCOVER {capability_filter}` — Kademlia-поиск по capability-ключам; ответ: карточки + расстояние DHT.
3. **Делегирование:** `A2A_DELEGATE {task_spec, budget, deadline, escrow_txid}` → `A2A_REPORT {task_id, result_hash, proof}` → `ACP_SETTLE`; цепочки A→B→C, каждый хоп — свой escrow; погашение строго в порядке хопов; **depth ≤ 3, ацикличность графа** (AI-6).
4. **Verifiable reputation:** `A2A_ENDORSE {task_id, settle_txid, score}` — валиден только при реальном settle (AI-7); хранение в DHT, агрегация локальная у опрашивающего.
5. **Лимиты:** rate limit per-peer, лимит открытых escrow per agent, лимит карточек per /16, глубина ≤ 3.

**Anti-goals:** on-chain реестр агентов/репутации (консенсус не знает про агентов); полная Google A2A HTTP-совместимость — deferred с критерием возврата (≥1 внешняя интеграция из A2A-экосистемы → PHP на gateway).

## Альтернативы

- **Полная совместимость с Google A2A:** отклонено — внешний HTTP-стек, центральный task-lifecycle и требование public endpoints противоречат p2p-принципу PayHorizon; совместимость — deferred.
- **On-chain реестр задач и рейтингов:** отклонено — дорого и консенсус не должен знать про агентов (anti-goal).
- **Без A2A вообще (только парные ACP-сессии):** отклонено — делегирование и субподряд — ядро агентской экономики (80/20: impact 8 при effort 3).

## Последствия

- **Плюсы:** p2p без внешних зависимостей; дешёвый discovery через существующий DHT; репутация верифицируема без глобального реестра.
- **Минусы/риски:** собственная экосистема (интероп извне PayHorizon требует deferred-gateway); A2A-спам (закрыт лимитами и V-A2A-01..03); экономика ENDORSE — открытый вопрос (amendment).
