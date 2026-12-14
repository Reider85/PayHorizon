#![forbid(unsafe_code)]

//! # PH-S0-S07 — THREAT_MODEL.md v1 (STRIDE + агентский контур)
//!
//! **README / метаданные артефакта.**
//!
//! Промпт (`analytics/prompt-stage0.md`, PH-S0-S07) требует документ
//! `analytics/THREAT_MODEL.md`. Здесь документ не пишется вручную: он является
//! детерминированной проекцией типизированной модели угроз в этом крейте.
//! Источник истины — данные `LAYERS`, `AGENT_THREATS`, `GAPS`, `OUT_OF_SCOPE`;
//! генератор `format_threat_model()` и валидатор `validate()` гарантируют полноту
//! покрытия и то, что каждая митигация ссылается на существующий механизм
//! (ARCHITECT/ADR), а не на «будущие улучшения».
//!
//! Запуск одной командой: `cargo run -p ph_threat`.
//! Exit: `analytics/THREAT_MODEL.md`. Use `--check` to verify that the file matches the generator.
//!
//! Источники: `analytics/ARCHITECT.md` §1, §3, §4, §5, §7, §11–§16;
//! `docs/ADR/ADR-PH-0001..0009`; `docs/ADR/review/ADR-PH-0003-review.md` §3;
//! `analytics/BACKLOG.md` (статусы покрытия тестами). Отдельный ADR не оформляется:
//! выбор аналитического инструмента не меняет решений L1–L6.
//!
//! Честность: нереализованное помечено `Planned` со ссылкой на work-item BACKLOG;
//! где в ARCHITECT §15 нет прямого AI-*, поле инварианта явно оставлено пустым.
//! Детерминизм: без RNG, без wall-clock, без сортировки по хеш-таблицам.

use std::collections::HashSet;
use std::fmt::Write;

pub const OUTPUT_PATH: &str = "analytics/THREAT_MODEL.md";
/// Версия документа.
pub const DOC_VERSION: &str = "v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StrideCategory {
    Spoofing,
    Tampering,
    Repudiation,
    InformationDisclosure,
    DenialOfService,
    ElevationOfPrivilege,
}

impl StrideCategory {
    pub const ALL: [StrideCategory; 6] = [
        StrideCategory::Spoofing,
        StrideCategory::Tampering,
        StrideCategory::Repudiation,
        StrideCategory::InformationDisclosure,
        StrideCategory::DenialOfService,
        StrideCategory::ElevationOfPrivilege,
    ];

    pub fn code(self) -> &'static str {
        match self {
            StrideCategory::Spoofing => "S",
            StrideCategory::Tampering => "T",
            StrideCategory::Repudiation => "R",
            StrideCategory::InformationDisclosure => "I",
            StrideCategory::DenialOfService => "D",
            StrideCategory::ElevationOfPrivilege => "E",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            StrideCategory::Spoofing => "Spoofing (подмена)",
            StrideCategory::Tampering => "Tampering (изменение данных)",
            StrideCategory::Repudiation => "Repudiation (отказ от авторства)",
            StrideCategory::InformationDisclosure => "Information disclosure (раскрытие)",
            StrideCategory::DenialOfService => "Denial of service (отказ в обслуживании)",
            StrideCategory::ElevationOfPrivilege => "Elevation of privilege (повышение привилегий)",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Mitigation {
    pub mechanism: &'static str,
    pub reference: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct LayerThreat {
    pub stride: StrideCategory,
    pub vector: &'static str,
    pub mitigation: Mitigation,
}

#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub id: &'static str,
    pub name: &'static str,
    pub assets: &'static [&'static str],
    pub boundaries: &'static [&'static str],
    pub threats: &'static [LayerThreat],
}

pub const LAYERS: [Layer; 6] = [
    Layer {
        id: "L1",
        name: "Криптослой",
        assets: &[
            "BLS12-381 пороговые доли и 96-байт агрегат свидетелей",
            "ECVRF-ключи и 80-байт proof выбора свидетелей",
            "идентичность агента ed25519 + слот algId",
            "ECC-аккумулятор потраченных nonce (countereign)",
            "Noise-XX сессионные ключи узлов",
        ],
        boundaries: &[
            "L1 → L2: подписи и proof проверяются до записи в source chain",
            "L1 → L3: BLS-агрегат и VRF-выборка как вход комитета",
            "внешний drand-beacon: публичный источник случайности, локальная верификация",
        ],
        threats: &[
            LayerThreat {
                stride: StrideCategory::Spoofing,
                vector: "подмена идентичности агента или подделка доли BLS без порога",
                mitigation: Mitigation {
                    mechanism: "порог BLS12-381 t = ⌊2n/3⌋+1 (blst); ed25519 + algId-слот гибрида",
                    reference: "ARCHITECT §1, §3 L1; ADR-PH-0002",
                },
            },
            LayerThreat {
                stride: StrideCategory::Tampering,
                vector: "подмена корня ECC-аккумулятора или повторная трата nonce",
                mitigation: Mitigation {
                    mechanism: "batch non-membership proof, proof O(1); проверка witness до записи",
                    reference: "ARCHITECT §1, §3 L1, §3 L3; ADR-PH-0002",
                },
            },
            LayerThreat {
                stride: StrideCategory::Repudiation,
                vector: "witness отказывается от своей подписи/доли",
                mitigation: Mitigation {
                    mechanism: "эквивокация доказуема двумя подписями одного ключа → slashing",
                    reference: "ARCHITECT §1, §4 L4; ADR-PH-0001",
                },
            },
            LayerThreat {
                stride: StrideCategory::InformationDisclosure,
                vector: "раскрытие приватных долей или привязка узла к IP",
                mitigation: Mitigation {
                    mechanism: "Noise-XX поверх TCP; идентификатор узла — ключ подписи, не IP",
                    reference: "ARCHITECT §3 L1; ADR-PH-0002",
                },
            },
            LayerThreat {
                stride: StrideCategory::DenialOfService,
                vector: "недоступность beacon делает выборку предсказуемой (attack preparation)",
                mitigation: Mitigation {
                    mechanism: "drand 30 с + fallback: пороговый BLS-beacon commit-reveal (G1)",
                    reference: "ARCHITECT §3 L3, §8; ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::ElevationOfPrivilege,
                vector: "откат/подмена algId гибридной подписи",
                mitigation: Mitigation {
                    mechanism: "algId зафиксирован в wire-формате v1 с первого дня без хардфорка id",
                    reference: "ADR-PH-0002; ADR-PH-0004",
                },
            },
        ],
    },
    Layer {
        id: "L2",
        name: "Слой данных",
        assets: &[
            "source chains агентов (линейные цепочки подписанных записей)",
            "DHT Kademlia + hardening (/16, redundancy 8/32)",
            "WASM DNA на wasmi (детерминированный verdict)",
            "snapshot sync до genesis",
        ],
        boundaries: &[
            "source chain ↔ DHT: публикация подписанных записей",
            "DHT ↔ L3: выбор witness-набора и поиск карточек",
            "WASM DNA ↔ валидация: verdict без float, wall-clock, случайности",
        ],
        threats: &[
            LayerThreat {
                stride: StrideCategory::Tampering,
                vector: "форк source chain (эквивокация)",
                mitigation: Mitigation {
                    mechanism: "две подписи одним ключом = proof → slashing; каноническая ветка по наибольшему BLS-агрегату",
                    reference: "ARCHITECT §3 L2, §8 (G3); ADR-PH-0001",
                },
            },
            LayerThreat {
                stride: StrideCategory::Spoofing,
                vector: "Sybil-карточки и подмена узла в Kademlia",
                mitigation: Mitigation {
                    mechanism: "hardening DHT: лимит ведёр per /16, redundancy 8/32, node id = ключ подписи",
                    reference: "ARCHITECT §3 L2; ADR-PH-0006",
                },
            },
            LayerThreat {
                stride: StrideCategory::InformationDisclosure,
                vector: "неполный или подменённый snapshot при синхронизации",
                mitigation: Mitigation {
                    mechanism: "snapshot = source chain + accumulator checkpoint + anchor, верификация до genesis",
                    reference: "ARCHITECT §3 L2, §8 (G5); ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::DenialOfService,
                vector: "рост состояния DHT/аккумулятора и DHT-флуд",
                mitigation: Mitigation {
                    mechanism: "батчи аккумулятора + ротация witness-набора; snapshot несёт чекпоинт, не историю",
                    reference: "ARCHITECT §3 L2, §8 (G4); ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::ElevationOfPrivilege,
                vector: "недетерминированный DNA-код меняет правила валидации",
                mitigation: Mitigation {
                    mechanism: "WASM на wasmi, детерминизм; verdict — вход Horizon Consensus",
                    reference: "ARCHITECT §3 L2",
                },
            },
            LayerThreat {
                stride: StrideCategory::Repudiation,
                vector: "отказ агента от факта записи в цепочке",
                mitigation: Mitigation {
                    mechanism: "линейная source chain подписанных записей; форк = эквивокация",
                    reference: "ARCHITECT §3 L2",
                },
            },
        ],
    },
    Layer {
        id: "L3",
        name: "Horizon Consensus",
        assets: &[
            "пороговый BLS-агрегат комитета",
            "ECVRF-выборка свидетелей и beacon round",
            "ECC-аккумулятор nonce и его чекпоинт",
            "fee-split 50/30/20 и три уровня финальности",
        ],
        boundaries: &[
            "tx ↔ комитет: pub(tx,fee,nonce) → ECVRF → validate WASM-DNA → aggregate",
            "комитет ↔ L2: запись в source chains и обновление аккумулятора",
            "L3 ↔ L5: чекпоинт корня каждые 10 минут",
        ],
        threats: &[
            LayerThreat {
                stride: StrideCategory::Spoofing,
                vector: "подделка «консенсуса» без t подписей",
                mitigation: Mitigation {
                    mechanism: "t = ⌊2n/3⌋+1 при n=16/t=11 и n=64/t=43; P подделки ≈ 3·10⁻¹⁶ при n=64",
                    reference: "ARCHITECT §1, §3 L3; ADR-PH-0001",
                },
            },
            LayerThreat {
                stride: StrideCategory::Tampering,
                vector: "лидер комитета подменяет агрегат BLS",
                mitigation: Mitigation {
                    mechanism: "любой узел пересчитывает агрегат из долей в DHT; расхождение = proof → slashing",
                    reference: "ARCHITECT §3 L3, §8 (G8); ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::Repudiation,
                vector: "двойная запись/эквивокация свидетеля",
                mitigation: Mitigation {
                    mechanism: "доказательство двумя подписями + автоматический slashing",
                    reference: "ARCHITECT §4 L4, §8 (G3); ADR-PH-0001",
                },
            },
            LayerThreat {
                stride: StrideCategory::InformationDisclosure,
                vector: "предсказуемость выборки witnesses (подготовка атаки)",
                mitigation: Mitigation {
                    mechanism: "внешний drand 30 с с локальной верификацией + fallback commit-reveal; ECVRF",
                    reference: "ARCHITECT §1, §3 L3; ADR-PH-0002",
                },
            },
            LayerThreat {
                stride: StrideCategory::DenialOfService,
                vector: "комитет не собрал порог в раунде",
                mitigation: Mitigation {
                    mechanism: "до 3 раундов пере-выборки из нового beacon-раунда; затем tx → unwitnessed и возврат fee",
                    reference: "ARCHITECT §3 L3, §8 (G2); ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::ElevationOfPrivilege,
                vector: "долгоживущие Sybil занимают > 1/3 слотов",
                mitigation: Mitigation {
                    mechanism: "динамический n = max(16, min(64, ceil(k·√N))); удвоение n по алерту VRF-гистограмм",
                    reference: "ARCHITECT §1, §3 L3, §8 (G9); ADR-PH-0003",
                },
            },
        ],
    },
    Layer {
        id: "L4",
        name: "Экономический слой",
        assets: &[
            "bonds участников и bootstrap-комитета",
            "fee за запись и fee-split 50/30/20",
            "slashing-доказательства",
            "PHP-управление параметрами",
        ],
        boundaries: &[
            "witness ↔ bond: bond выставляется до участия в комитете",
            "L4 ↔ L3: fee-split и активация параметров эпохи",
            "governance ↔ epoch: изменение только после on-chain сигналинга",
        ],
        threats: &[
            LayerThreat {
                stride: StrideCategory::Spoofing,
                vector: "дешёвый Sybil без экономического взноса в ранней сети",
                mitigation: Mitigation {
                    mechanism: "bootstrap-комитет из genesis-узлов с обязательными bonds",
                    reference: "ARCHITECT §4 L4, §8 (G7); ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::Tampering,
                vector: "подмена экономических параметров через governance",
                mitigation: Mitigation {
                    mechanism: "PHP-изменения активируются только в эпохе после on-chain сигналинга",
                    reference: "ARCHITECT §4 L4",
                },
            },
            LayerThreat {
                stride: StrideCategory::Repudiation,
                vector: "отказ от slashing-доказательства",
                mitigation: Mitigation {
                    mechanism: "эквивокация доказуема двумя подписями → автоматический slashing",
                    reference: "ARCHITECT §1, §4 L4; ADR-PH-0001",
                },
            },
            LayerThreat {
                stride: StrideCategory::DenialOfService,
                vector: "fee-спам и вытеснение обычных переводов",
                mitigation: Mitigation {
                    mechanism: "адаптивный base fee по загрузке шарда с нулевым полом; бесплатный коридор обычных переводов (G6)",
                    reference: "ARCHITECT §4 L4, §8 (G6); ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::ElevationOfPrivilege,
                vector: "обход ограничений testnet и сжигания genesis key",
                mitigation: Mitigation {
                    mechanism: "testnet-only, genesis key burning (SCIP-0001), mainnet только через PHP-gate (G10)",
                    reference: "ARCHITECT §4 L4, §8 (G10); ADR-PH-0003",
                },
            },
        ],
    },
    Layer {
        id: "L5",
        name: "Мост / чекпоинты",
        assets: &[
            "корень аккумулятора и Merkle-root срезов source chain",
            "якоря BTC OP_RETURN / ETH calldata",
            "light client проверки заголовков внутри узла",
        ],
        boundaries: &[
            "L3 → L5: чекпоинт корня раз в 10 минут",
            "L5 ↔ BTC/ETH: только проверка заголовков, без доверия внешним сервисам",
            "L5 → L2: проверка snapshot до genesis",
        ],
        threats: &[
            LayerThreat {
                stride: StrideCategory::Tampering,
                vector: "подмена якоря во внешней цепи или локального light client",
                mitigation: Mitigation {
                    mechanism: "light client проверяет только заголовки внутри узла; безопасность подтверждённой BTC-сети",
                    reference: "ARCHITECT §1, §3 L5; ADR-PH-0001",
                },
            },
            LayerThreat {
                stride: StrideCategory::Spoofing,
                vector: "ложный anchor_id в клиенте/UI",
                mitigation: Mitigation {
                    mechanism: "каждое значение несёт источник anchor_id; верификация цепочки якорей до genesis",
                    reference: "ARCHITECT §3 L5, §8 (G5); ADR-PH-0003",
                },
            },
            LayerThreat {
                stride: StrideCategory::Repudiation,
                vector: "отсутствие публичного доказательства якорения",
                mitigation: Mitigation {
                    mechanism: "якорь в BTC OP_RETURN / ETH calldata — публично проверяем",
                    reference: "ARCHITECT §3 L5",
                },
            },
            LayerThreat {
                stride: StrideCategory::DenialOfService,
                vector: "лаг якорей сверх SLO",
                mitigation: Mitigation {
                    mechanism: "мониторинг лага (SLO ≤ 10 мин) и детерминированная финальность через якорь",
                    reference: "ARCHITECT §3 L3, §5, §7",
                },
            },
        ],
    },
    Layer {
        id: "L6",
        name: "Агентский слой",
        assets: &[
            "MCP-ответы и подписи node_id",
            "ACP-сессии, escrow и state machine",
            "Agent Card и граф делегирования A2A",
            "значения UI и доступ к OperatorKeystore/AgentKeystore",
        ],
        boundaries: &[
            "MCP: stdio только локально / HTTP+SSE через Noise-XX",
            "ACP: wire-семейство поверх Noise-P2P",
            "A2A: Agent Card в DHT, делегирование поверх ACP",
            "UI ← ph_explorer/MCP, никогда не компонент консенсуса",
            "AgentKeystore ↔ OperatorKeystore: разделение типами на этапе компиляции",
        ],
        threats: &[
            LayerThreat {
                stride: StrideCategory::Spoofing,
                vector: "MCP tool poisoning и фиктивные данные в UI (ложное состояние)",
                mitigation: Mitigation {
                    mechanism: "AI-1 pure-core + AI-2 подпись node_id, mcp-cli verify; AI-8 unavailable-бейдж и источник значений",
                    reference: "ARCHITECT §11, §14, §15; ADR-PH-0004; ADR-PH-0007",
                },
            },
            LayerThreat {
                stride: StrideCategory::Tampering,
                vector: "фейковый escrow txid в ACP",
                mitigation: Mitigation {
                    mechanism: "AI-4: ACP_SETTLE ссылается на реальный txid, проверка get_witness_proof до accept",
                    reference: "ARCHITECT §12, §15; ADR-PH-0005",
                },
            },
            LayerThreat {
                stride: StrideCategory::Repudiation,
                vector: "двойной SETTLE / replay ACP-сообщений",
                mitigation: Mitigation {
                    mechanism: "AI-5: persisted state machine + typed reject + монотонный agent_nonce",
                    reference: "ARCHITECT §12, §15; ADR-PH-0005",
                },
            },
            LayerThreat {
                stride: StrideCategory::InformationDisclosure,
                vector: "кража agent-ключа через stdio-пайп или remote-сессию",
                mitigation: Mitigation {
                    mechanism: "stdio local-only, HTTP+SSE Noise-XX, AI-3 compile-time split keystores, session keys TTL",
                    reference: "ARCHITECT §11, §15; ADR-PH-0004; ADR-PH-0009",
                },
            },
            LayerThreat {
                stride: StrideCategory::DenialOfService,
                vector: "ACP-спам NEGOTIATE и discovery-спам/Sybil-карточки",
                mitigation: Mitigation {
                    mechanism: "rate limit L2 + peer-ban; TTL карточек 24 ч и лимит per /16",
                    reference: "ARCHITECT §12, §13, §16; ADR-PH-0005; ADR-PH-0006",
                },
            },
            LayerThreat {
                stride: StrideCategory::ElevationOfPrivilege,
                vector: "делегационные циклы и фейковый ENDORSE без settle",
                mitigation: Mitigation {
                    mechanism: "AI-6: depth ≤ 3 + ацикличность; AI-7: ENDORSE только при реальном settle_txid",
                    reference: "ARCHITECT §13, §15; ADR-PH-0006",
                },
            },
        ],
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Invariant {
    Ai1,
    Ai2,
    Ai3,
    Ai4,
    Ai5,
    Ai6,
    Ai7,
    Ai8,
}

impl Invariant {
    pub const ALL: [Invariant; 8] = [
        Invariant::Ai1,
        Invariant::Ai2,
        Invariant::Ai3,
        Invariant::Ai4,
        Invariant::Ai5,
        Invariant::Ai6,
        Invariant::Ai7,
        Invariant::Ai8,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Invariant::Ai1 => "AI-1",
            Invariant::Ai2 => "AI-2",
            Invariant::Ai3 => "AI-3",
            Invariant::Ai4 => "AI-4",
            Invariant::Ai5 => "AI-5",
            Invariant::Ai6 => "AI-6",
            Invariant::Ai7 => "AI-7",
            Invariant::Ai8 => "AI-8",
        }
    }

    pub fn meaning(self) -> &'static str {
        match self {
            Invariant::Ai1 => {
                "MCP output — чистая функция от chain state, источник у каждого значения"
            }
            Invariant::Ai2 => "MCP-ответы подписаны node_id Ed25519, клиент верифицирует",
            Invariant::Ai3 => {
                "OperatorKeystore ≠ AgentKeystore; handlers не имеют доступа к операторским ключам"
            }
            Invariant::Ai4 => "ACP escrow/settle txid реален и witness-подтверждён до accept",
            Invariant::Ai5 => "ACP lifecycle только по спецификации; двойной settle → typed reject",
            Invariant::Ai6 => {
                "A2A delegation-граф ацикличен, depth ≤ 3, погашение по порядку хопов"
            }
            Invariant::Ai7 => "A2A_ENDORSE валиден только при реальном settle txid",
            Invariant::Ai8 => "UI: недоступные данные — unavailable, WCAG AA — CI-gate",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AgentThreat {
    pub id: &'static str,
    pub vector: &'static str,
    pub invariant: Option<Invariant>,
    pub invariant_note: Option<&'static str>,
    pub enforcement: &'static str,
    pub reference: &'static str,
    pub coverage: &'static str,
    pub test_item: &'static str,
}

pub const AGENT_THREATS: [AgentThreat; 10] = [
    AgentThreat {
        id: "V-MCP-01",
        vector: "MCP tool poisoning — подмена ответов, LLM принимает ложное состояние",
        invariant: Some(Invariant::Ai1),
        invariant_note: Some("AI-2 (подпись node_id)"),
        enforcement: "pure core + подпись node_id Ed25519, mcp-cli верифицирует, fuzz mcp_determinism",
        reference: "ARCHITECT §11, §15; ADR-PH-0004",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4-A05",
    },
    AgentThreat {
        id: "V-MCP-02",
        vector: "кража agent-ключа через stdio-пайп / remote-подключение",
        invariant: Some(Invariant::Ai3),
        invariant_note: None,
        enforcement: "compile-time split OperatorKeystore/AgentKeystore, session keys TTL, ephemeral Noise key",
        reference: "ARCHITECT §11, §15; ADR-PH-0004; ADR-PH-0009",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4-A04",
    },
    AgentThreat {
        id: "V-ACP-01",
        vector: "ACP-спам (флуд NEGOTIATE)",
        invariant: None,
        invariant_note: Some("в ARCHITECT §15 нет прямого AI-*; enforcement — ADR-PH-0005 и лимиты L2"),
        enforcement: "rate limit L2 (token bucket), nonce-window, peer-ban",
        reference: "ARCHITECT §12, §16; ADR-PH-0005",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4-A09",
    },
    AgentThreat {
        id: "V-ACP-02",
        vector: "escrow fraud (фейковый txid)",
        invariant: Some(Invariant::Ai4),
        invariant_note: None,
        enforcement: "ACP_SETTLE ссылается на реальный witness-подтверждённый txid, вызов get_witness_proof; peer-ban",
        reference: "ARCHITECT §12, §15; ADR-PH-0005",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4-A08",
    },
    AgentThreat {
        id: "V-ACP-03",
        vector: "double settle / replay",
        invariant: Some(Invariant::Ai5),
        invariant_note: None,
        enforcement: "persisted lifecycle state machine, typed reject при двойном SETTLE, монотонный agent_nonce",
        reference: "ARCHITECT §12, §15; ADR-PH-0005",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4-A09",
    },
    AgentThreat {
        id: "V-A2A-01",
        vector: "делегационные циклы / бесконечные цепочки",
        invariant: Some(Invariant::Ai6),
        invariant_note: None,
        enforcement: "depth ≤ 3, ацикличность графа, погашение escrow строго в порядке хопов",
        reference: "ARCHITECT §13, §15; ADR-PH-0006",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4A-A05",
    },
    AgentThreat {
        id: "V-A2A-02",
        vector: "фейковые отзывы (ENDORSE без settle)",
        invariant: Some(Invariant::Ai7),
        invariant_note: None,
        enforcement: "A2A_ENDORSE {task_id, settle_txid, score} валиден только при реальном settle",
        reference: "ARCHITECT §13, §15; ADR-PH-0006",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4A-A06",
    },
    AgentThreat {
        id: "V-A2A-03",
        vector: "discovery-спам, Sybil-карточки",
        invariant: None,
        invariant_note: Some("в ARCHITECT §15 нет прямого AI-*; enforcement — ADR-PH-0006 и лимиты DHT"),
        enforcement: "Agent Card TTL 24 ч, per-peer rate limit, лимит открытых escrow и карточек per /16",
        reference: "ARCHITECT §13, §16; ADR-PH-0006",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4A-A07",
    },
    AgentThreat {
        id: "V-UI-01",
        vector: "a11y-регрессия",
        invariant: Some(Invariant::Ai8),
        invariant_note: None,
        enforcement: "контраст ≥ 4.5:1 во всех темах, axe-core CI-gate на каждый экран",
        reference: "ARCHITECT §14, §15; ADR-PH-0007",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4B-U02",
    },
    AgentThreat {
        id: "V-UI-02",
        vector: "фиктивные данные в UI (ложное чувство достоверности)",
        invariant: Some(Invariant::Ai8),
        invariant_note: None,
        enforcement: "unavailable-бейдж, источник у каждого значения (txid/round/метрика), ревью-чек-лист",
        reference: "ARCHITECT §14, §15; ADR-PH-0007",
        coverage: "Не покрыт; Planned",
        test_item: "PH-S4B-U03",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct GapRef {
    pub id: &'static str,
    pub reference: &'static str,
}

pub const GAPS: [GapRef; 10] = [
    GapRef {
        id: "G1",
        reference: "ADR-PH-0003 (§8, G1); review §3",
    },
    GapRef {
        id: "G2",
        reference: "ADR-PH-0003 (§8, G2); review §3",
    },
    GapRef {
        id: "G3",
        reference: "ADR-PH-0003 (§8, G3); review §3",
    },
    GapRef {
        id: "G4",
        reference: "ADR-PH-0003 (§8, G4); review §3",
    },
    GapRef {
        id: "G5",
        reference: "ADR-PH-0003 (§8, G5); review §3",
    },
    GapRef {
        id: "G6",
        reference: "ADR-PH-0003 (§8, G6); review §3",
    },
    GapRef {
        id: "G7",
        reference: "ADR-PH-0003 (§8, G7); review §3",
    },
    GapRef {
        id: "G8",
        reference: "ADR-PH-0003 (§8, G8); review §3",
    },
    GapRef {
        id: "G9",
        reference: "ADR-PH-0003 (§8, G9); review §3",
    },
    GapRef {
        id: "G10",
        reference: "ADR-PH-0003 (§8, G10); review §3",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct OutOfScope {
    pub topic: &'static str,
    pub reason: &'static str,
    pub reference: &'static str,
}

pub const OUT_OF_SCOPE: [OutOfScope; 4] = [
    OutOfScope {
        topic: "Кросс-DNA мультивалюта",
        reason: "обмен между разными DNA выходит за границы v1, отдельное решение после mainnet",
        reference: "ARCHITECT §9; ROADMAP §7",
    },
    OutOfScope {
        topic: "Приватность сумм и получателей",
        reason: "ZK-slot зарезервирован в wire-формате, реализация — deferred после аудита ядра",
        reference: "ARCHITECT §9; ROADMAP §7",
    },
    OutOfScope {
        topic: "Выбор UI rendering-стека (ADR-PH-0008)",
        reason: "решение отложено до закрытия Stage 4A; в v1 зафиксированы только критерии",
        reference: "ADR-PH-0008; ARCHITECT §14",
    },
    OutOfScope {
        topic: "Отсутствующие AI-* для V-ACP-01 и V-A2A-03",
        reason: "ARCHITECT §15 не определяет для них инвариант; поле оставлено пустым, enforcement указан в ADR",
        reference: "ARCHITECT §15, §16",
    },
];

pub fn layers() -> &'static [Layer] {
    &LAYERS
}

pub fn agent_threats() -> &'static [AgentThreat] {
    &AGENT_THREATS
}

pub fn gaps() -> &'static [GapRef] {
    &GAPS
}

pub fn out_of_scope() -> &'static [OutOfScope] {
    &OUT_OF_SCOPE
}

pub fn validate() -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    let layer_ids: Vec<&str> = LAYERS.iter().map(|layer| layer.id).collect();
    let expected_layers = ["L1", "L2", "L3", "L4", "L5", "L6"];
    if layer_ids != expected_layers {
        errors.push(format!(
            "слои должны быть ровно L1..L6, получено: {:?}",
            layer_ids
        ));
    }
    for layer in &LAYERS {
        if layer.assets.is_empty() || layer.boundaries.is_empty() || layer.threats.is_empty() {
            errors.push(format!(
                "{}: должны быть активы, границы и угрозы",
                layer.id
            ));
        }
        for threat in layer.threats {
            if threat.vector.is_empty() || threat.mitigation.mechanism.is_empty() {
                errors.push(format!("{}: пустой вектор или митигация", layer.id));
            }
            if !(threat.mitigation.reference.contains("ARCHITECT §")
                || threat.mitigation.reference.contains("ADR-PH-"))
            {
                errors.push(format!(
                    "{}: митигация {} без ссылки на ARCHITECT/ADR",
                    layer.id,
                    threat.stride.code()
                ));
            }
        }
    }
    for category in StrideCategory::ALL {
        if !LAYERS
            .iter()
            .any(|layer| layer.threats.iter().any(|threat| threat.stride == category))
        {
            errors.push(format!(
                "STRIDE {} не представлен ни в одном слое",
                category.code()
            ));
        }
    }

    let threat_ids: HashSet<&str> = AGENT_THREATS.iter().map(|threat| threat.id).collect();
    let expected_threats = [
        "V-MCP-01", "V-MCP-02", "V-ACP-01", "V-ACP-02", "V-ACP-03", "V-A2A-01", "V-A2A-02",
        "V-A2A-03", "V-UI-01", "V-UI-02",
    ];
    if threat_ids.len() != AGENT_THREATS.len() {
        errors.push("дублирующиеся ID агентских угроз".to_string());
    }
    for expected in expected_threats {
        if !threat_ids.contains(expected) {
            errors.push(format!("отсутствует агентская угроза {}", expected));
        }
    }
    for threat in &AGENT_THREATS {
        if !threat.reference.contains("ARCHITECT §") && !threat.reference.contains("ADR-PH-") {
            errors.push(format!(
                "{}: enforcement без ссылки на ARCHITECT/ADR",
                threat.id
            ));
        }
        if !threat.test_item.starts_with("PH-") || !threat.coverage.contains("Planned") {
            errors.push(format!(
                "{}: статус теста без честной ссылки на work-item",
                threat.id
            ));
        }
        if threat.invariant.is_none() && threat.invariant_note.is_none() {
            errors.push(format!("{}: пустой инвариант без пояснения", threat.id));
        }
    }
    for invariant in Invariant::ALL {
        if !AGENT_THREATS
            .iter()
            .any(|threat| covers_invariant(threat, invariant))
        {
            errors.push(format!(
                "инвариант {} не покрыт ни одной угрозой",
                invariant.id()
            ));
        }
    }

    let gap_ids: HashSet<&str> = GAPS.iter().map(|gap| gap.id).collect();
    let expected_gaps = ["G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8", "G9", "G10"];
    if gap_ids.len() != GAPS.len() {
        errors.push("дублирующиеся ID разрывов G1..G10".to_string());
    }
    for expected in expected_gaps {
        if !gap_ids.contains(expected) {
            errors.push(format!("отсутствует разрыв {}", expected));
        }
    }
    for gap in &GAPS {
        if !gap.reference.contains("ADR-PH-0003") {
            errors.push(format!("{}: разрыв не ссылается на ADR-PH-0003", gap.id));
        }
    }

    for topic in ["Кросс-DNA", "Приватность", "ADR-PH-0008", "AI-*"] {
        if !OUT_OF_SCOPE.iter().any(|item| item.topic.contains(topic)) {
            errors.push(format!("out-of-scope не описывает: {}", topic));
        }
    }
    for item in &OUT_OF_SCOPE {
        if !(item.reference.contains("ADR-")
            || item.reference.contains("ARCHITECT §")
            || item.reference.contains("ROADMAP §"))
        {
            errors.push(format!(
                "{}: out-of-scope без ссылки на источник",
                item.topic
            ));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn covers_invariant(threat: &AgentThreat, invariant: Invariant) -> bool {
    threat.invariant == Some(invariant)
        || matches!(threat.invariant_note, Some(note) if note.contains(invariant.id()))
}

fn invariant_cell(threat: &AgentThreat) -> String {
    match threat.invariant {
        Some(invariant) => {
            let mut cell = invariant.id().to_string();
            if let Some(note) = threat.invariant_note {
                let _ = write!(cell, "; {}", note);
            }
            cell
        }
        None => format!(
            "— ({})",
            threat.invariant_note.unwrap_or("нет прямого AI-*")
        ),
    }
}

pub fn format_threat_model() -> String {
    let mut out = String::new();

    let _ = writeln!(
        out,
        "# THREAT_MODEL.md {} — STRIDE + агентский контур",
        DOC_VERSION
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {}. **Статус:** Stage 0 — создан (PH-S0-S07); сопровождение — PH-T-SEC01.",
        DOC_VERSION
    );
    let _ = writeln!(
        out,
        "> **Сгенерировано:** `cargo run -p ph_threat` из [`crates/ph_threat`](../crates/ph_threat). Не редактировать вручную."
    );
    let _ = writeln!(
        out,
        "> **Источники:** [ARCHITECT.md](ARCHITECT.md) §1, §3, §4, §5, §7, §11–§16; [ADR-PH-0001..0009](../docs/ADR/); [review ADR-PH-0003 §3](../docs/ADR/review/ADR-PH-0003-review.md); [BACKLOG.md](BACKLOG.md)."
    );
    let _ = writeln!(
        out,
        "> **Правило митигаций:** ссылка на существующий механизм (ARCHITECT/ADR), не на «будущие улучшения»."
    );
    let _ = writeln!(
        out,
        "> **Honesty:** нереализованное помечено `Planned` со ссылкой на work-item; где в ARCHITECT §15 нет прямого AI-*, поле оставлено пустым."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 1. STRIDE по слоям L1–L6 (ARCHITECT §3)");
    let _ = writeln!(out);
    for layer in layers() {
        let _ = writeln!(out, "### {} — {}", layer.id, layer.name);
        let _ = writeln!(out);
        let _ = writeln!(out, "**Активы:** {}.", layer.assets.join("; "));
        let _ = writeln!(out);
        let _ = writeln!(out, "**Границы доверия:** {}.", layer.boundaries.join("; "));
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "| STRIDE | Угроза | Митигация (существующий механизм) | Ссылка |"
        );
        let _ = writeln!(out, "|---|---|---|---|");
        for threat in layer.threats {
            let _ = writeln!(
                out,
                "| {} — {} | {} | {} | {} |",
                threat.stride.code(),
                threat.stride.title(),
                threat.vector,
                threat.mitigation.mechanism,
                threat.mitigation.reference
            );
        }
        let _ = writeln!(out);
    }

    let _ = writeln!(out, "## 2. Агентский контур (ARCHITECT §16)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Для V-ACP-01 и V-A2A-03 ARCHITECT §15 не задаёт прямой AI-*; поле инварианта оставлено пустым со ссылкой на enforcement в ADR."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "| ID | Вектор | Инвариант | Enforcement | Ссылка | Покрытие тестом |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|---|");
    for threat in agent_threats() {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {}: [{}](BACKLOG.md) |",
            threat.id,
            threat.vector,
            invariant_cell(threat),
            threat.enforcement,
            threat.reference,
            threat.coverage,
            threat.test_item
        );
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "## 3. Разрывы G1–G10");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Источник — [ADR-PH-0003](../docs/ADR/ADR-PH-0003-degradation-model.md) (таблица G1–G10 в §8) и [review §3](../docs/ADR/review/ADR-PH-0003-review.md) (матрица «разрыв → стейдж → тест»). Текст разрывов здесь не дублируется."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Разрыв | Источник |");
    let _ = writeln!(out, "|---|---|");
    for gap in gaps() {
        let _ = writeln!(out, "| {} | {} |", gap.id, gap.reference);
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "## 4. Допущения и out-of-scope");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Тема | Причина | Источник |");
    let _ = writeln!(out, "|---|---|---|");
    for item in out_of_scope() {
        let _ = writeln!(
            out,
            "| {} | {} | {} |",
            item.topic, item.reason, item.reference
        );
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_cover_all_stride_categories() {
        assert_eq!(layers().len(), 6);
        for category in StrideCategory::ALL {
            assert!(
                layers()
                    .iter()
                    .any(|layer| layer.threats.iter().any(|threat| threat.stride == category)),
                "STRIDE {} не представлен",
                category.code()
            );
        }
    }

    #[test]
    fn agent_threats_match_architect_16() {
        let ids: Vec<&str> = agent_threats().iter().map(|threat| threat.id).collect();
        assert_eq!(
            ids,
            vec![
                "V-MCP-01", "V-MCP-02", "V-ACP-01", "V-ACP-02", "V-ACP-03", "V-A2A-01", "V-A2A-02",
                "V-A2A-03", "V-UI-01", "V-UI-02"
            ]
        );
    }

    #[test]
    fn all_invariants_are_used() {
        for invariant in Invariant::ALL {
            assert!(
                agent_threats()
                    .iter()
                    .any(|threat| covers_invariant(threat, invariant)),
                "инвариант {} не использован",
                invariant.id()
            );
        }
    }

    #[test]
    fn gaps_are_references_only() {
        let ids: Vec<&str> = gaps().iter().map(|gap| gap.id).collect();
        assert_eq!(
            ids,
            vec!["G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8", "G9", "G10"]
        );
        for gap in gaps() {
            assert!(gap.reference.contains("ADR-PH-0003"));
            assert!(gap.id.len() <= 3);
        }
    }

    #[test]
    fn validation_passes_and_report_is_idempotent() {
        assert!(validate().is_ok(), "{:?}", validate().err());
        let first = format_threat_model();
        let second = format_threat_model();
        assert_eq!(first, second);
        assert!(first.contains("## 1. STRIDE по слоям L1–L6"));
        assert!(first.contains("## 2. Агентский контур (ARCHITECT §16)"));
        assert!(first.contains("## 3. Разрывы G1–G10"));
        assert!(first.contains("## 4. Допущения и out-of-scope"));
        assert!(!first.contains("Триггер: "));
        assert_eq!(first.matches("будущие улучшения").count(), 1);
    }
}
