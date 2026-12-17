#![forbid(unsafe_code)]

//! # PH-S0-U02 — карта экранов и модель источников данных
//!
//! **README / метаданные артефакта.**
//!
//! Промпт (`analytics/prompt-stage0.md`, PH-S0-U02) требует спеку
//! `docs/SPEC/ui-screens-v0.md` в виде карты данных, а не макетов (Stage 0 — стек
//! рендеринга ещё не выбран, ADR-PH-0008 отложен). Здесь спета не пишется вручную:
//! она является детерминированной проекцией типизированной модели в этом крейте.
//! Источник истины — `SCREENS`; генератор `format_ui_screens()` и валидатор
//! `validate()` гарантируют, что у каждого блока есть источник, полный набор
//! состояний (включая `unavailable`) и резолвимые цели команд.
//!
//! Запуск одной командой: `cargo run -p ph_ui_screens`.
//! Exit: `docs/SPEC/ui-screens-v0.md`. `--check` сверяет файл с генератором.
//!
//! Источники: `analytics/ARCHITECT.md` §10, §11, §12, §13, §14, §15;
//! `docs/ADR/ADR-PH-0007` (design system), `ADR-PH-0008` (стек отложен),
//! `ADR-PH-0009` (ротация agent-ключей); `analytics/prompt-stage0.md` §3 PH-S0-U02.
//!
//! Честность: имена метрик Prometheus и шаблоны DHT-ключей, отсутствующие в
//! ARCHITECT/ADR, помечены `proposal`. Детерминизм: без RNG, wall-clock и float,
//! без сортировки по хеш-таблицам.

use std::fmt::Write;

/// Выходной артефакт.
pub const OUTPUT_PATH: &str = "docs/SPEC/ui-screens-v0.md";
/// Версия документа.
pub const DOC_VERSION: &str = "v0";

/// Допустимые типы источников (промпт PH-S0-U02: txid / round / anchor_id /
/// метрика Prometheus / DHT-ключ).
pub const SOURCE_KINDS: [&str; 5] = ["anchor_id", "dht_key", "prometheus_metric", "round", "txid"];
/// Полный набор состояний блока данных (AI-8).
pub const STATE_IDS: [&str; 6] = [
    "empty",
    "error",
    "loading",
    "offline",
    "partial",
    "unavailable",
];
/// События live-обновлений из ARCHITECT §11 (`subscribe_events`).
pub const ALLOWED_EVENTS: [&str; 3] = ["anchor", "finalized", "witness_round"];
/// Ожидаемые экраны в порядке ARCHITECT §14.
pub const EXPECTED_SCREENS: [&str; 4] = ["explorer", "agent-console", "wallet", "network-health"];

const ALL_STATES: [&str; 6] = STATE_IDS;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Transport {
    None,
    Sse,
    WebSocket,
}

impl Transport {
    pub fn id(self) -> &'static str {
        match self {
            Self::None => "—",
            Self::Sse => "SSE",
            Self::WebSocket => "WebSocket",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub kind: &'static str,
    pub pattern: &'static str,
    pub proposal: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct LiveUpdate {
    pub transport: Transport,
    pub events: &'static [&'static str],
}

impl LiveUpdate {
    pub fn render(self) -> String {
        if self.transport == Transport::None || self.events.is_empty() {
            return self.transport.id().to_owned();
        }
        format!("{}: {}", self.transport.id(), self.events.join(", "))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DataBlock {
    pub id: &'static str,
    pub title: &'static str,
    pub sources: &'static [Source],
    pub states: &'static [&'static str],
    pub interactive: &'static [&'static str],
    pub live: LiveUpdate,
    pub honesty: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Command {
    pub id: &'static str,
    pub label: &'static str,
    pub target: &'static str,
    pub keys: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub id: &'static str,
    pub title: &'static str,
    pub purpose: &'static str,
    pub blocks: &'static [DataBlock],
    pub commands: &'static [Command],
}

const NO_LIVE: LiveUpdate = LiveUpdate {
    transport: Transport::None,
    events: &[],
};
const FINALIZED_SSE: LiveUpdate = LiveUpdate {
    transport: Transport::Sse,
    events: &["finalized"],
};
const ANCHOR_SSE: LiveUpdate = LiveUpdate {
    transport: Transport::Sse,
    events: &["anchor"],
};
const ROUND_SSE: LiveUpdate = LiveUpdate {
    transport: Transport::Sse,
    events: &["witness_round"],
};
const FINALIZED_WS: LiveUpdate = LiveUpdate {
    transport: Transport::WebSocket,
    events: &["finalized"],
};

const EXPLORER_BLOCKS: [DataBlock; 5] = [
    DataBlock {
        id: "dht-map",
        title: "Карта DHT",
        sources: &[Source {
            kind: "dht_key",
            pattern: "dht://buckets/{prefix}/peers",
            proposal: true,
        }],
        states: &ALL_STATES,
        interactive: &["зум/панорама", "фильтр по /16", "drill-down до узла"],
        live: NO_LIVE,
        honesty: "недоступные ведра — unavailable-бейдж, не пустая карта и не нулевой счётчик",
    },
    DataBlock {
        id: "source-chain-browser",
        title: "Source chain браузер",
        sources: &[
            Source {
                kind: "dht_key",
                pattern: "chain://agent/{addr}",
                proposal: false,
            },
            Source {
                kind: "txid",
                pattern: "txid каждой записи цепочки",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &["выбор агента", "переход к записи", "проверка подписи"],
        live: FINALIZED_SSE,
        honesty: "непроиндексированная цепочка — unavailable-бейдж, а не пустая цепочка",
    },
    DataBlock {
        id: "witness-rounds",
        title: "Witness-раунды",
        sources: &[Source {
            kind: "round",
            pattern: "round + get_witness_proof(txid) (ARCHITECT §11)",
            proposal: false,
        }],
        states: &ALL_STATES,
        interactive: &[
            "фильтр по классу комитета",
            "переход к txid",
            "просмотр BLS-агрегата",
        ],
        live: ROUND_SSE,
        honesty: "отсутствующий proof — unavailable-бейдж, не «0 подписей»",
    },
    DataBlock {
        id: "anchors",
        title: "Якоря BTC/ETH",
        sources: &[
            Source {
                kind: "anchor_id",
                pattern: "anchor_id (BTC OP_RETURN / ETH calldata)",
                proposal: false,
            },
            Source {
                kind: "round",
                pattern: "get_anchor_status(round) (ARCHITECT §11)",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &["фильтр по сети", "merkle-путь", "переход к чекпоинту"],
        live: ANCHOR_SSE,
        honesty: "незаякоренный чекпоинт — unavailable-бейдж, не фиктивный anchor_id",
    },
    DataBlock {
        id: "tx-agent-detail",
        title: "Tx / agent detail",
        sources: &[
            Source {
                kind: "txid",
                pattern: "get_tx(txid) (ARCHITECT §11)",
                proposal: false,
            },
            Source {
                kind: "dht_key",
                pattern: "chain://agent/{addr}",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &["копировать txid", "открыть агента", "перейти к якорю"],
        live: FINALIZED_SSE,
        honesty: "неизвестный txid — unavailable-бейдж, не заглушка с нулями",
    },
];

const AGENT_BLOCKS: [DataBlock; 4] = [
    DataBlock {
        id: "acp-inspector",
        title: "ACP inspector",
        sources: &[
            Source {
                kind: "txid",
                pattern: "escrow_txid / settle_txid (ARCHITECT §12)",
                proposal: false,
            },
            Source {
                kind: "round",
                pattern: "round подтверждения witness-ами",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &[
            "lifecycle NEGOTIATED → TASKED → SETTLED | REVOKED | TIMEOUT",
            "фильтр по статусу",
            "переход к escrow txid",
            "показать typed reject",
        ],
        live: FINALIZED_WS,
        honesty: "неподтверждённый settle — unavailable-бейдж, не SETTLED по умолчанию",
    },
    DataBlock {
        id: "delegation-graph",
        title: "A2A delegation graph",
        sources: &[
            Source {
                kind: "dht_key",
                pattern: "a2a/card/{agent_id} (ARCHITECT §13)",
                proposal: false,
            },
            Source {
                kind: "txid",
                pattern: "escrow_txid каждого хопа",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &[
            "интерактивный DAG",
            "фильтры agent/capability/status",
            "drill-down до escrow txid",
            "контроль depth ≤ 3",
        ],
        live: FINALIZED_WS,
        honesty: "отсутствующая карточка — unavailable-бейдж, не вымышленный агент",
    },
    DataBlock {
        id: "escrow-timeline",
        title: "Escrow timeline",
        sources: &[
            Source {
                kind: "txid",
                pattern: "escrow_txid / settle_txid",
                proposal: false,
            },
            Source {
                kind: "round",
                pattern: "round погашения хопа",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &[
            "зум по хопам",
            "переход к witness-раунду",
            "фильтр по агенту",
        ],
        live: LiveUpdate {
            transport: Transport::Sse,
            events: &["finalized", "witness_round"],
        },
        honesty: "непогашенный хоп — unavailable-бейдж, не нулевая сумма",
    },
    DataBlock {
        id: "mcp-playground",
        title: "MCP playground",
        sources: &[
            Source {
                kind: "txid",
                pattern: "результаты get_tx / get_witness_proof (ARCHITECT §11)",
                proposal: false,
            },
            Source {
                kind: "dht_key",
                pattern: "chain://tip | chain://tx/{txid}",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &["выбор tool", "ввод аргументов", "проверка подписи node_id"],
        live: NO_LIVE,
        honesty:
            "неподписанный или недоступный ответ — unavailable-бейдж, не демонстрационные числа",
    },
];

const WALLET_BLOCKS: [DataBlock; 3] = [
    DataBlock {
        id: "balances",
        title: "Балансы",
        sources: &[
            Source {
                kind: "txid",
                pattern: "записи source chain агента",
                proposal: false,
            },
            Source {
                kind: "round",
                pattern: "round snapshot-чекпоинта",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &["выбор агента", "переход к записи", "обновление snapshot"],
        live: FINALIZED_SSE,
        honesty: "несинхронизированный баланс — unavailable-бейдж, не «0»",
    },
    DataBlock {
        id: "witness-fee-report",
        title: "Witness-fee отчёт",
        sources: &[
            Source {
                kind: "txid",
                pattern: "txid операций с fee",
                proposal: false,
            },
            Source {
                kind: "round",
                pattern: "round списания fee-split 50/30/20",
                proposal: false,
            },
        ],
        states: &ALL_STATES,
        interactive: &["фильтр по периоду", "детализация fee-split", "экспорт txid"],
        live: NO_LIVE,
        honesty: "незагруженный отчёт — unavailable-бейдж, не фиктивная сумма fee",
    },
    DataBlock {
        id: "agent-keys",
        title: "Agent-ключи (создание/ротация)",
        sources: &[Source {
            kind: "dht_key",
            pattern: "a2a/card/{agent_id} после ротации (ADR-PH-0009)",
            proposal: false,
        }],
        states: &ALL_STATES,
        interactive: &["создать ключ", "ротировать ключ", "сравнить карточку"],
        live: NO_LIVE,
        honesty: "недоступный keystore — unavailable-бейдж, не «ключ по умолчанию»",
    },
];

const HEALTH_BLOCKS: [DataBlock; 4] = [
    DataBlock {
        id: "vrf-histograms",
        title: "Гистограммы VRF (ARCHITECT §10)",
        sources: &[Source {
            kind: "prometheus_metric",
            pattern: "ph_vrf_output_histogram{epoch}",
            proposal: true,
        }],
        states: &ALL_STATES,
        interactive: &["выбор эпохи", "подсветка аномальной концентрации"],
        live: NO_LIVE,
        honesty: "нет метрики — unavailable-бейдж, не нулевая гистограмма",
    },
    DataBlock {
        id: "first-attempt-threshold",
        title: "Доля раундов с порогом с 1-й попытки",
        sources: &[Source {
            kind: "prometheus_metric",
            pattern: "ph_witness_round_first_attempt_ratio",
            proposal: true,
        }],
        states: &ALL_STATES,
        interactive: &["выбор эпохи", "порог цели > 99% (ARCHITECT §10)"],
        live: NO_LIVE,
        honesty: "нет метрики — unavailable-бейдж, не «100%» по умолчанию",
    },
    DataBlock {
        id: "anchor-lag",
        title: "Лаг якорей BTC/ETH",
        sources: &[Source {
            kind: "prometheus_metric",
            pattern: "ph_anchor_lag_seconds",
            proposal: true,
        }],
        states: &ALL_STATES,
        interactive: &["выбор сети", "алерт при 2 пропусках подряд"],
        live: NO_LIVE,
        honesty: "нет метрики — unavailable-бейдж, не «0 секунд»",
    },
    DataBlock {
        id: "slot-concentration-16",
        title: "Концентрация слотов по /16-подсетям",
        sources: &[Source {
            kind: "prometheus_metric",
            pattern: "ph_witness_slot_per16_concentration",
            proposal: true,
        }],
        states: &ALL_STATES,
        interactive: &["сортировка по доле", "drill-down до узлов"],
        live: NO_LIVE,
        honesty: "нет метрики — unavailable-бейдж, не пустой список подсетей",
    },
];

const EXPLORER_COMMANDS: [Command; 3] = [
    Command {
        id: "explorer.open-tx",
        label: "Открыть txid",
        target: "explorer.tx-agent-detail",
        keys: "⌘K → Explorer → Открыть txid",
    },
    Command {
        id: "explorer.open-agent",
        label: "Открыть агента",
        target: "explorer.source-chain-browser",
        keys: "⌘K → Explorer → Открыть агента",
    },
    Command {
        id: "explorer.anchors",
        label: "Показать якоря",
        target: "explorer.anchors",
        keys: "⌘K → Explorer → Показать якоря",
    },
];

const AGENT_COMMANDS: [Command; 3] = [
    Command {
        id: "agent.inspector",
        label: "Открыть ACP-сессию",
        target: "agent-console.acp-inspector",
        keys: "⌘K → Agent console → Открыть ACP-сессию",
    },
    Command {
        id: "agent.graph",
        label: "Показать delegation graph",
        target: "agent-console.delegation-graph",
        keys: "⌘K → Agent console → Показать delegation graph",
    },
    Command {
        id: "agent.escrow",
        label: "Перейти к escrow txid",
        target: "agent-console.escrow-timeline",
        keys: "⌘K → Agent console → Перейти к escrow txid",
    },
];

const WALLET_COMMANDS: [Command; 3] = [
    Command {
        id: "wallet.balances",
        label: "Балансы",
        target: "wallet.balances",
        keys: "⌘K → Wallet → Балансы",
    },
    Command {
        id: "wallet.fee",
        label: "Witness-fee отчёт",
        target: "wallet.witness-fee-report",
        keys: "⌘K → Wallet → Witness-fee отчёт",
    },
    Command {
        id: "wallet.rotate-key",
        label: "Ротировать agent-ключ",
        target: "wallet.agent-keys",
        keys: "⌘K → Wallet → Ротировать agent-ключ",
    },
];

const HEALTH_COMMANDS: [Command; 3] = [
    Command {
        id: "health.vrf",
        label: "VRF-гистограммы",
        target: "network-health.vrf-histograms",
        keys: "⌘K → Network health → VRF-гистограммы",
    },
    Command {
        id: "health.threshold",
        label: "Порог с 1-й попытки",
        target: "network-health.first-attempt-threshold",
        keys: "⌘K → Network health → Порог с 1-й попытки",
    },
    Command {
        id: "health.anchor-lag",
        label: "Лаг якорей",
        target: "network-health.anchor-lag",
        keys: "⌘K → Network health → Лаг якорей",
    },
];

pub const SCREENS: [Screen; 4] = [
    Screen {
        id: "explorer",
        title: "Explorer",
        purpose: "карта DHT, source chain, witness-раунды, якоря BTC/ETH, tx/agent detail",
        blocks: &EXPLORER_BLOCKS,
        commands: &EXPLORER_COMMANDS,
    },
    Screen {
        id: "agent-console",
        title: "Agent console",
        purpose: "ACP inspector, A2A delegation graph, escrow timeline, MCP playground",
        blocks: &AGENT_BLOCKS,
        commands: &AGENT_COMMANDS,
    },
    Screen {
        id: "wallet",
        title: "Wallet",
        purpose: "балансы, witness-fee отчёт, agent-ключи (создание/ротация)",
        blocks: &WALLET_BLOCKS,
        commands: &WALLET_COMMANDS,
    },
    Screen {
        id: "network-health",
        title: "Network health",
        purpose:
            "гистограммы VRF, порог с 1-й попытки, лаг якорей, концентрация /16 (ARCHITECT §10)",
        blocks: &HEALTH_BLOCKS,
        commands: &HEALTH_COMMANDS,
    },
];

pub fn screens() -> &'static [Screen] {
    &SCREENS
}

pub fn has_block(screen: &Screen, block_id: &str) -> bool {
    screen.blocks.iter().any(|block| block.id == block_id)
}

pub fn resolve_target(target: &str) -> bool {
    resolve_target_in(screens(), target)
}

pub fn resolve_target_in(screens: &[Screen], target: &str) -> bool {
    match target.split_once('.') {
        Some((screen_id, block_id)) => screens
            .iter()
            .find(|screen| screen.id == screen_id)
            .is_some_and(|screen| has_block(screen, block_id)),
        None => screens.iter().any(|screen| screen.id == target),
    }
}

pub fn validate() -> Result<(), Vec<String>> {
    validate_screens(screens())
}

pub fn validate_screens(screens: &[Screen]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    let ids: Vec<&str> = screens.iter().map(|screen| screen.id).collect();
    let expected: Vec<&str> = EXPECTED_SCREENS.to_vec();
    if ids != expected {
        errors.push(format!(
            "экраны должны быть ровно {:?}, получено {:?}",
            expected, ids
        ));
    }

    let mut seen_blocks = Vec::new();
    for screen in screens {
        if screen.title.is_empty() || screen.purpose.is_empty() {
            errors.push(format!("{}: пустое название или назначение", screen.id));
        }
        if screen.blocks.is_empty() || screen.commands.is_empty() {
            errors.push(format!("{}: нет блоков или команд", screen.id));
        }

        for block in screen.blocks {
            if seen_blocks.contains(&block.id) {
                errors.push(format!("дублирующийся блок {}", block.id));
            }
            seen_blocks.push(block.id);
            if block.title.is_empty() {
                errors.push(format!("{}: пустое название блока", block.id));
            }
            if block.sources.is_empty() {
                errors.push(format!("{}: нет источника данных", block.id));
            }
            for source in block.sources {
                if !SOURCE_KINDS.contains(&source.kind) {
                    errors.push(format!(
                        "{}: неизвестный тип источника {}",
                        block.id, source.kind
                    ));
                }
                if source.pattern.is_empty() {
                    errors.push(format!("{}: пустой шаблон источника", block.id));
                }
            }
            for state in STATE_IDS {
                if !block.states.contains(&state) {
                    errors.push(format!("{}: нет состояния {}", block.id, state));
                }
            }
            for state in block.states {
                if !STATE_IDS.contains(state) {
                    errors.push(format!("{}: неизвестное состояние {}", block.id, state));
                }
            }
            if !block.honesty.contains("unavailable") {
                errors.push(format!(
                    "{}: нет явной пометки unavailable (AI-8)",
                    block.id
                ));
            }
            if block.interactive.is_empty() {
                errors.push(format!("{}: нет интерактивных элементов", block.id));
            }
            if block.id == "acp-inspector" {
                let interactive = block.interactive.join("; ");
                for step in ["NEGOTIATED", "TASKED", "SETTLED", "REVOKED", "TIMEOUT"] {
                    if !interactive.contains(step) {
                        errors.push(format!("{}: нет lifecycle {}", block.id, step));
                    }
                }
            }
            if block.id == "delegation-graph" && !block.interactive.join("; ").contains("DAG") {
                errors.push(format!("{}: нет интерактивного DAG", block.id));
            }
            if block.live.transport == Transport::None && !block.live.events.is_empty() {
                errors.push(format!("{}: события без транспорта", block.id));
            }
            for event in block.live.events {
                if !ALLOWED_EVENTS.contains(event) {
                    errors.push(format!("{}: неизвестное событие {}", block.id, event));
                }
            }
        }

        for command in screen.commands {
            if !command.keys.contains("⌘K") {
                errors.push(format!("{}: команда {} без ⌘K", screen.id, command.id));
            }
            if !resolve_target_in(screens, command.target) {
                errors.push(format!(
                    "{}: команда {} указывает на несуществующую цель {}",
                    screen.id, command.id, command.target
                ));
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn render_sources(block: &DataBlock) -> String {
    block
        .sources
        .iter()
        .map(|source| {
            let proposal = if source.proposal { " (proposal)" } else { "" };
            format!("`{}`: `{}`{}", source.kind, source.pattern, proposal)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn format_ui_screens() -> String {
    let mut out = String::new();

    let _ = writeln!(
        out,
        "# PayHorizon — карта экранов {DOC_VERSION} (PH-S0-U02)"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** Stage 0 — реализовано (PH-S0-U02)."
    );
    let _ = writeln!(
        out,
        "> **Сгенерировано:** `cargo run -p ph_ui_screens` из [`crates/ph_ui_screens`](../../crates/ph_ui_screens). Не редактировать вручную."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §10, §11, §12, §13, §14, §15; [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md), [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), [ADR-PH-0009](../../docs/ADR/ADR-PH-0009-agent-key-isolation.md); [промпт PH-S0-U02](../../analytics/prompt-stage0.md)."
    );
    let _ = writeln!(
        out,
        "> **Honesty:** это карта данных, а не макеты; стек рендеринга не выбран (ADR-PH-0008 отложен). Имена метрик Prometheus и шаблоны DHT-ключей, не зафиксированные в ARCHITECT/ADR, помечены `proposal`."
    );
    let _ = writeln!(
        out,
        "> **AI-8:** каждое значение несёт источник (`txid` / `round` / `anchor_id` / метрика Prometheus / DHT-ключ); недоступные данные — `unavailable`-бейдж, не заглушка и не «0»."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 1. Единый источник и модель");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Артефакт | Роль | Правило |");
    let _ = writeln!(out, "|---|---|---|");
    let _ = writeln!(
        out,
        "| [`crates/ph_ui_screens`](../../crates/ph_ui_screens) | типизированная модель экранов, блоков, источников и команд | редактируется вручную |"
    );
    let _ = writeln!(
        out,
        "| [`ui-screens-v0.md`](ui-screens-v0.md) | детерминированная проекция модели | генерируется, ручные правки запрещены; `--check` в CI |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/tokens.toml`](../../tools/design/tokens.toml) | дизайн-токены (PH-S0-U01) | состояние данных `unavailable` определено в `color.*.data_state` |"
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "**Типы источников** (промпт PH-S0-U02):");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Тип | Что идентифицирует | Пример |");
    let _ = writeln!(out, "|---|---|---|");
    for (kind, meaning, example) in [
        (
            "txid",
            "транзакцию или запись source chain",
            "`get_tx(txid)` (ARCHITECT §11)",
        ),
        (
            "round",
            "witness/beacon-раунд",
            "`get_anchor_status(round)` (ARCHITECT §11)",
        ),
        (
            "anchor_id",
            "якорь в BTC OP_RETURN / ETH calldata",
            "`anchor_id` (ARCHITECT §3 L5)",
        ),
        (
            "prometheus_metric",
            "метрику здоровья сети",
            "`ph_anchor_lag_seconds` (proposal, ARCHITECT §10)",
        ),
        (
            "dht_key",
            "запись в DHT",
            "`a2a/card/{agent_id}` (ARCHITECT §13)",
        ),
    ] {
        let _ = writeln!(out, "| `{kind}` | {meaning} | {example} |");
    }
    let _ = writeln!(out);

    let _ = writeln!(
        out,
        "**Состояния данных** (все обязательны для каждого блока):"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Состояние | Отображение |");
    let _ = writeln!(out, "|---|---|");
    for (state, meaning) in [
        ("loading", "skeleton"),
        ("empty", "явное сообщение «нет данных»"),
        (
            "partial",
            "загруженная часть + unavailable-бейдж на остатке",
        ),
        ("error", "сообщение об ошибке и повтор запроса"),
        ("offline", "баннер офлайна, последнее значение с источником"),
        (
            "unavailable",
            "бейдж «unavailable», никакого значения и никакой заглушки",
        ),
    ] {
        let _ = writeln!(out, "| `{state}` | {meaning} |");
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "## 2. Экран → блок → источник → состояния");
    let _ = writeln!(out);
    for (index, screen) in screens().iter().enumerate() {
        let _ = writeln!(
            out,
            "### 2.{} {} (`{}`)",
            index + 1,
            screen.title,
            screen.id
        );
        let _ = writeln!(out);
        let _ = writeln!(out, "Назначение: {}.", screen.purpose);
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "| Блок | Источник значения | Состояния | Интерактив | Live | Honesty |"
        );
        let _ = writeln!(out, "|---|---|---|---|---|---|");
        for block in screen.blocks {
            let _ = writeln!(
                out,
                "| {} (`{}`) | {} | {} | {} | {} | {} |",
                block.title,
                block.id,
                render_sources(block),
                block.states.join(" · "),
                block.interactive.join("; "),
                block.live.render(),
                block.honesty
            );
        }
        let _ = writeln!(out);
    }

    let _ = writeln!(out, "## 3. Live-обновления (SSE/WebSocket)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "События — из `subscribe_events` ARCHITECT §11: `finalized`, `anchor`, `witness_round`. Транспорт выбирается на входе в Stage 4B (ADR-PH-0008); здесь зафиксированы только подписки блоков."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Экран | Блок | Транспорт | События |");
    let _ = writeln!(out, "|---|---|---|---|");
    for screen in screens() {
        for block in screen.blocks {
            if block.live.transport == Transport::None {
                continue;
            }
            let _ = writeln!(
                out,
                "| {} | `{}` | {} | {} |",
                screen.title,
                block.id,
                block.live.transport.id(),
                block.live.events.join(", ")
            );
        }
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "## 4. Командная палитра (⌘K) и keyboard-first");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Все команды доступны из палитры ⌘K; каждая имеет клавиатурный путь и цель — экран или блок экрана. Навигация keyboard-first — требование, а не улучшение (ARCHITECT §14)."
    );
    let _ = writeln!(out);
    for screen in screens() {
        let _ = writeln!(out, "### {} (`{}`)", screen.title, screen.id);
        let _ = writeln!(out);
        let _ = writeln!(out, "| Команда | Цель | Клавиатурный путь |");
        let _ = writeln!(out, "|---|---|---|");
        for command in screen.commands {
            let _ = writeln!(
                out,
                "| {} (`{}`) | `{}` | {} |",
                command.label, command.id, command.target, command.keys
            );
        }
        let _ = writeln!(out);
    }

    let _ = writeln!(out, "## 5. Honesty-чек-лист (AI-8, V-UI-02)");
    let _ = writeln!(out);
    let _ = writeln!(out, "- [ ] Каждое числовое значение несёт источник: `txid`, `round`, `anchor_id`, метрику Prometheus или DHT-ключ.");
    let _ = writeln!(
        out,
        "- [ ] Недоступные данные показаны `unavailable`-бейджем, не заглушкой и не «0»."
    );
    let _ = writeln!(
        out,
        "- [ ] Фиктивных значений нет (V-UI-02); proposal-метрики помечены как proposal."
    );
    let _ = writeln!(out, "- [ ] Каждый блок реализует все шесть состояний: loading, empty, partial, error, offline, unavailable.");
    let _ = writeln!(
        out,
        "- [ ] A11y-гейт axe-core (V-UI-01) и контраст ≥ 4.5:1 — по PH-S0-U01/U05."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 6. Внеscope и связи");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- Вне scope: макеты и выбор rendering-стека (ADR-PH-0008), реальные ключи и живые значения, i18n-строки (PH-S0-U03), QA-гейты (PH-S0-U05)."
    );
    let _ = writeln!(
        out,
        "- PH-S0-U01 — токены и состояния данных; PH-S0-U03 — i18n en/ru/zh по блокам этой карты; PH-S0-U04 — матрица критериев стека; PH-S0-U05 — QA/a11y-базлайн."
    );
    let _ = writeln!(
        out,
        "- PH-S4B-U04..U08 — реализация экранов после выбора стека; PH-S0-O08 — CI-гейт сгенерированных файлов."
    );

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_validates() {
        assert!(validate().is_ok(), "{:?}", validate().err());
    }

    #[test]
    fn four_screens_match_architect_14() {
        let ids: Vec<&str> = screens().iter().map(|screen| screen.id).collect();
        assert_eq!(ids, EXPECTED_SCREENS);
    }

    #[test]
    fn every_block_has_a_source_and_all_states() {
        for screen in screens() {
            for block in screen.blocks {
                assert!(!block.sources.is_empty(), "{} без источника", block.id);
                for source in block.sources {
                    assert!(SOURCE_KINDS.contains(&source.kind), "{}", block.id);
                    assert!(!source.pattern.is_empty(), "{}", block.id);
                }
                for state in STATE_IDS {
                    assert!(block.states.contains(&state), "{}: {}", block.id, state);
                }
                assert!(block.honesty.contains("unavailable"), "{}", block.id);
            }
        }
    }

    #[test]
    fn command_targets_resolve_and_palette_is_keyboard_first() {
        for screen in screens() {
            assert!(!screen.commands.is_empty(), "{}", screen.id);
            for command in screen.commands {
                assert!(command.keys.contains("⌘K"), "{}", command.id);
                assert!(resolve_target(command.target), "{}", command.id);
            }
        }
        assert!(!resolve_target("explorer.no-such-block"));
        assert!(!resolve_target("no-such-screen"));
    }

    #[test]
    fn generator_is_deterministic_and_covers_all_sections() {
        let first = format_ui_screens();
        assert_eq!(first, format_ui_screens());
        for section in [
            "## 1. Единый источник и модель",
            "## 2. Экран → блок → источник → состояния",
            "## 3. Live-обновления (SSE/WebSocket)",
            "## 4. Командная палитра (⌘K) и keyboard-first",
            "## 5. Honesty-чек-лист (AI-8, V-UI-02)",
            "## 6. Внеscope и связи",
        ] {
            assert!(first.contains(section), "нет раздела {section}");
        }
        for screen in screens() {
            assert!(first.contains(screen.title));
            for block in screen.blocks {
                assert!(first.contains(block.id));
            }
        }
    }

    #[test]
    fn acp_lifecycle_and_delegation_dag_are_explicit() {
        let acp = SCREENS[1]
            .blocks
            .iter()
            .find(|block| block.id == "acp-inspector")
            .unwrap();
        let interactive = acp.interactive.join("; ");
        for step in ["NEGOTIATED", "TASKED", "SETTLED", "REVOKED", "TIMEOUT"] {
            assert!(interactive.contains(step), "{}", step);
        }
        let graph = SCREENS[1]
            .blocks
            .iter()
            .find(|block| block.id == "delegation-graph")
            .unwrap();
        assert!(graph.interactive.join("; ").contains("DAG"));
    }

    #[test]
    fn no_live_block_has_no_events() {
        for screen in screens() {
            for block in screen.blocks {
                if block.live.transport == Transport::None {
                    assert!(block.live.events.is_empty(), "{}", block.id);
                } else {
                    assert!(!block.live.events.is_empty(), "{}", block.id);
                }
            }
        }
    }
}
