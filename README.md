# PayHorizon

**An agent-centric cryptocurrency with no global blockchain: every agent owns a signed source chain, transactions are validated by random ECVRF-selected witnesses under Horizon Consensus, and finality is anchored in BTC/ETH. MCP/ACP/A2A-native from day one.**

[![Rust](https://img.shields.io/badge/rust-2021%20edition-dea584)](Cargo.toml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-design%20spec%20v2.1%20%7C%20testnet--only-FFB347)](analytics/ARCHITECT.md)
[![AI-Agent Ready](https://img.shields.io/badge/AI--agent-MCP%20%7C%20ACP%20%7C%20A2A-blueviolet)](docs/ADR/ADR-PH-0004-mcp-server.md)
[![GitHub stars](https://img.shields.io/github/stars/Reider85/PayHorizon?style=social)](https://github.com/Reider85/PayHorizon/stargazers)

---

## Why you should care

- **No global blockchain** — each agent has its own signed source chain; random witnesses validate transactions, so there is no global ledger to reorder and nothing to mine
- **Horizon Consensus** — threshold BLS committees (t = ⌊2n/3⌋+1), an external drand beacon (30 s rounds), an ECC-accumulator double-spend ledger, and a checkpoint anchored in BTC/ETH every 10 minutes
- **MCP / ACP / A2A-native** — designed as a settlement layer for AI agents: MCP server tools, ACP negotiate → task → settle, A2A agent discovery, delegation chains and verifiable reputation
- **Deterministic by construction** — no floats, no wall clock, no randomness, no map ordering in validation; witness overhead ≤ 300 bytes per transaction
- **Reference implementation already shipping** — the `ph_chain` crate (Rust, `#![forbid(unsafe_code)]`): source chains and the canonical wire format v1, pinned by golden test vectors
- **The design that launched two coins** — PayHorizon v2.1 is the architecture spec behind [strangecoin](https://github.com/Reider85/strangecoin) and [UltraFasterCoin](https://github.com/Reider85/UltraFasterCoin)

## Quick start

```bash
git clone https://github.com/Reider85/PayHorizon.git
cd PayHorizon
cargo test --workspace                      # golden vectors: wire format, replay, double-spend, SLO overhead
cargo run -p ph_chain --example gen_vectors  # regenerate docs/SPEC/vectors/wire-format-v1.json
```

## Learn more

**The full specification — Horizon Consensus, the crypto contour, the degradation model, economics — lives in [`analytics/ARCHITECT.md`](analytics/ARCHITECT.md).**

[Architecture](analytics/ARCHITECT.md) · [ADRs](docs/ADR/) · [Wire format v1](docs/SPEC/wire-format-v1.md) · [Test vectors](docs/SPEC/vectors/) · [Roadmap](analytics/ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

> **Testnet only.** The genesis key is burned; mainnet activation is a separate decision. Do not send real value.

**Star it · Fork it · Read the spec · Build your agents on it.**
