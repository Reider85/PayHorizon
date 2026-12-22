# ECONOMICS.md — PayHorizon Founder & Operator Economics

**Document version:** 1.0 (English)
**Date:** 2026-12-22
**Repository snapshot:** `4ef7de5` (2026-12-22; state before this memo's files were added)
**Russian version:** [`ECONOMICS_RUS.md`](ECONOMICS_RUS.md)
**Status:** economic strategy memo — not a protocol specification, financial advice, or legal advice.

**Primary sources:** [`ARCHITECT.md`](ARCHITECT.md) v2.1, [`ROADMAP.md`](ROADMAP.md) v2.1, [`BACKLOG.md`](BACKLOG.md), [`THREAT_MODEL.md`](THREAT_MODEL.md), the [ADR catalogue](../docs/ADR/README.md), [`wire-format-v1.md`](../docs/SPEC/wire-format-v1.md), [`Cargo.toml`](../Cargo.toml), and the crates in [`crates/`](../crates/).

> **How to read this document.** Evidence labels are used throughout:
>
> - **code** — present in the repository at the stated snapshot; verified against source files.
> - **accepted design** — fixed in `ARCHITECT.md` / an accepted ADR, but not implemented or activated.
> - **roadmap** — planned work traced to `ROADMAP.md` / `BACKLOG.md`; not present in code.
> - **open decision** — not selected by any accepted document; requires an ADR, a PHP, or both.
>
> PayHorizon is **testnet-only** and has no operating economic layer. No statement below should be read as a live offer, a token allocation, a yield promise, or a forecast. Any unlabelled material is analysis, not protocol fact.

---

## 0. What the code actually implements

PayHorizon is at the specification and cryptographic-foundation stage. **Stage 0 is Done; Stage 1 is In Progress** (C01/C03 Done; C02/C04/S05 In Progress; D06 Planned); **Stages 2–7 are Planned** (`BACKLOG.md:15-19`). This is earlier than a testnet with a live ledger: there is no node binary, no consensus runtime, and no economic module.

| Area | Current reality at snapshot | Evidence |
|---|---|---|
| Chain status | Public policy is **testnet-only**; mainnet activation is reserved for a PHP gate at Stage 7. The genesis key is described as burned; mainnet is not launched. | `README.md:37`; `ARCHITECT.md` §8 G10; `ROADMAP.md` §3 Stage 7, §1 principle 3 |
| Workspace scope | 10 crates: `ph_threat`, `ph_ci`, `ph_design`, `ph_ui_screens`, `ph_i18n`, `ph_ui_stack`, `ph_ui_qa`, `ph_chain`, `ph_crypto`, `ph_prob`. None is an economics, node, wallet, agent, or explorer runtime. | `Cargo.toml:2-13`; `crates/` |
| Missing planned crates | `ph_econ`, `ph_consensus`, `ph_dna`, `ph_dht`, `ph_agent`, `ph_a2a`, `ph_ui`, `ph_node`, `ph_wallet`, `ph_explorer`, `ph_indexer`, `ph_faucet` are absent. | `ARCHITECT.md` §4; `Cargo.toml`; `crates/` |
| Transaction fee field | `Transaction` carries `fee: u64` and `committee_class`. Wire v1 permits `fee = 0` in the free corridor. No price rule, balance check, fee split, or settlement exists. | **code**: `crates/ph_chain/src/wire/tx.rs:13-36,70-81`; `docs/SPEC/wire-format-v1.md` §3.1–3.2 |
| Committee classes | Wire v1 defines `Normal` (n=16, t=11) and `Financial`, `Escrow`, `DNA_UPDATE` (n=64, t=43). These are serialized class parameters, not an operating committee system. | **code**: `crates/ph_chain/src/wire/tx.rs:13-50`; wire v1 §3.2 |
| Replay bookkeeping | The wire crate includes a nonce-conflict/replay ledger primitive. It is a reference codec component, not a live double-spend system. | **code**: `crates/ph_chain/src/wire/replay.rs:11-29` |
| Cryptography | Threshold BLS, ECVRF, ed25519, beacon, and accumulator primitives exist with tests and benchmarks. This is Stage 1 work, not a fee or incentive system. | **code**: `crates/ph_crypto/src/lib.rs`; `crates/ph_crypto/src/threshold/mod.rs`; `crates/ph_crypto/src/accumulator/mod.rs` |
| Future slashing input | `AggregateDiscrepancy` is a typed discrepancy record (committee config, share indices, claimed/recomputed aggregates, SHA-256 shares digest — not a signature or an equivocation proof). Aggregate recomputation exists as an input to the future G8 slashing path. No bond, proof market, challenge, or slashing transaction exists. | **code**: `crates/ph_crypto/src/threshold/aggregate.rs`; ADR-PH-0010-amendment (threshold BLS) v2.2 |
| Accumulator economics | The implemented accumulator is an **authenticated canonical set with threshold BLS attestations** and slice roots, not a pure algebraic accumulator. There is no payee, maintenance revenue, fee, or maintenance pool in code. | `ADR-PH-0010-amendment-accumulator.md`; `crates/ph_crypto/src/accumulator/mod.rs:1-13` |
| Probability model | `ph_prob` reproduces the hypergeometric consensus safety/liveness estimates of `ARCHITECT.md` §1. It does not model token supply, fees, bonds, or founder income. | **code**: `crates/ph_prob/src/lib.rs:1-23` |
| Monetary policy | No initial supply, denomination, genesis allocation, issuance schedule, burn accounting, cap, tail, or treasury is defined in the reviewed sources. The `fee` field is denominated in unspecified "base units". | `docs/SPEC/wire-format-v1.md` §3.1; repository-wide absence of `ph_econ` and genesis code |
| "Emission accumulator" wording | Stage 3 `PH-S3-C01` calls the accumulator step an "emission accumulator" (`аккумулятор эмиссии`). In context this is cryptographic issuance of accumulator attestations, not monetary coin emission. | `ROADMAP.md:70-71`; `BACKLOG.md:68`; ADR-PH-0010-amendment-accumulator |
| Fee market, bonds, slashing | Fixed only as accepted design. All implementation is planned for Stage 5: `PH-S5-E01`, `PH-S5-E02`, `PH-S5-E04`, `PH-S5-S05`. | `ROADMAP.md` §3 Stage 5; `BACKLOG.md:119-127` |
| Agent economy | MCP, ACP v2, A2A, escrow, and hosted infrastructure are accepted designs / roadmap only (`PH-S4-*`, `PH-S4A-*`, `PH-S4B-*` all Planned). No agent, wallet, indexer, or billing code exists. | `ARCHITECT.md` §§11–16; `BACKLOG.md:73-117` |
| UI references to fees | `witness-fee-report`, `escrow-timeline`, and `fee-split 50/30/20` appear in the screen model and i18n strings. They describe intended displays; they do not prove a working fee or escrow system. | `crates/ph_ui_screens/src/lib.rs:285-373`; `tools/design/i18n/en/wallet.toml` |
| Staking / proof-of-stake | Not defined or implemented. There is no staking, delegation, validator reward, commission, or staking placeholder in the reviewed sources. | `Cargo.toml`; `ARCHITECT.md` §§3–4; `ROADMAP.md` §3 |

**Bottom line:** the only code-visible economic facts are a `fee: u64` wire field, committee class sizes, and cryptographic primitives that future mechanisms may use. There is no protocol income, token distribution, fee flow, bond market, or economic governance to audit today.

---

## 1. Structural logic: the founder's position

An ordinary participant earns in the usual ways: buys and holds the token, sells labour or services, consumes network services, or — once and if the roadmap is delivered — operates infrastructure, serves as a bonded witness, or offers agent services. No role comes with a protocol subsidy in the reviewed design.

A founder is differently positioned only in ways that can be explained publicly:

1. **Ability to build the missing infrastructure first.** Explorer, indexer, RPC/MCP gateway, developer tooling, and agent services do not exist yet. The founder can be the first operator, but customers are free to choose another provider and the software is open source.
2. **Early operational position after launch.** A founder who runs a bonded witness node may receive a share of fees from an early, low-competition network. This is conditional on witnessing being implemented, the bond being funded, selection rules existing, and real fees being paid. It is not mining and not a guaranteed seat.
3. **Knowledge and timing.** The founder knows the code, ADRs, and PHP process before outside participants do. That is legitimate only through public documents and public process; acting on non-public material information is a legal and reputational risk.
4. **Ability to convert work into network value and service revenue.** The founder can build a product, charge for it in fiat, and improve the protocol. This does not automatically create token demand or protocol income.
5. **Reputation as an asset.** PayHorizon's economics depend on voluntary bond posting, agent participation, and governance. Concealment or self-dealing would damage the one asset that cannot be rebuilt quickly.

### 1.1 Ordinary participant vs founder

| Channel | Ordinary participant | Founder | Current status |
|---|---|---|---|
| Protocol issuance | None defined | None defined | **No issuance mechanism exists in the reviewed sources** |
| Holding the token | Buys on a market that does not yet exist | Same market exposure; no protocol yield | No token sale, market, or yield is defined |
| Witness fees | Posts a bond, is selected, receives a share of fees | Same, with a possible early-operator advantage | **Accepted design**, Stage 5; not implemented |
| Infrastructure | Pays another operator for service | Can be the first operator and charge customers | Roadmap Stage 4/4B; no runtime or billing code |
| Agent services | Sells tasks through ACP/A2A and earns task payments | Can be an early agent-service provider | Roadmap Stage 4/4A; no runtime |
| Governance | Public participation rules are undefined | Can author a PHP, but has no defined extra privilege | PHP mechanism is open; Stage 5 counterpart is roadmap |
| Early allocation | No allocation exists | No founder allocation exists | **Open decision**; nothing in code or source docs grants one |

The difference is **positional, not magical**. In the current design the founder can earn from two distinct categories only:

- **ordinary business income** — paid development, integration, consulting, audits, hosting, support, agent services;
- **conditional protocol participation** — witness fees and any future publicly defined role, each requiring the relevant stage, capital at risk, and governance decisions.

The founder cannot currently claim any third category (premine, block reward, staking yield, protocol commission per agent task, or automatic control of the 30% maintenance share), because none of those mechanisms exists.

### 1.2 What a true founder advantage would require

It has to be built and disclosed:

- operating a reliable service that customers pay for;
- posting real capital and running a reliable bonded witness;
- publishing economic proposals and getting them approved through the rule-based process;
- maintaining a public record of allocations, conflicts, and service revenue;
- never treating the token price as a balance-sheet guarantee.

---

## 2. Founder income sources: what exists, what is conditional, what is not a source

### 2.1 Protocol-defined founder allocation — none

Nothing in the reviewed repository creates a founder allocation, premine, advisory share, or genesis grant. There is no genesis distribution implementation. The statement that the genesis key is burned is a launch-policy statement, not evidence of an allocation.

Any future allocation would be an **open decision** with a separate ADR/PHP, a defined genesis and audit trail, public disclosure, custody arrangements, and legal review. This document proposes no percentage, amount, vesting period, or recipient. A native vesting or multisig mechanism is not defined in the reviewed sources; any lock-up or custody arrangement would be external and must be described as such, not as a consensus guarantee.

### 2.2 Witness / node operation — conditional, Stage 5

**Accepted design:** witnesses post a bond before participating; equivocation or a fraudulent aggregate is slashable; witnesses receive 50% of fees (`ARCHITECT.md` §3 L3–L4, §8 G3/G8; ADR-PH-0001 §6). The roadmap work is `PH-S5-E01` and `PH-S5-E02` (Planned).

**What is missing:** bond size and asset, lock-up and unbonding, selection weight, leader share, payout timing, proof/dispute procedure, slashing fraction and beneficiary, and bootstrap eligibility. The architecture says G7 uses a bootstrap committee of genesis nodes with mandatory bonds, but the selection process is undefined. Witness operation is therefore a **conditional operator business**, not a current income stream and not staking. Its economics are covered in §6.

### 2.3 Infrastructure and developer services — future business, not protocol income

Once the corresponding stages exist, an operator could offer:

- hosted devnet/testnet environments, faucets, and developer onboarding;
- public RPC / MCP gateways, archive or historical API access, and explorer services;
- wallet, SDK, indexing, smart-contract/agent integration, audits, and support;
- paid uptime, monitoring, or incident-response services for node operators.

`ARCHITECT.md` §4 places `ph_explorer`, `ph_indexer`, `ph_faucet`, `ph_wallet`, `ph_node`, and CLI work in later stages. None is in the workspace. Billing, subscriptions, SLAs, customer support, and service contracts are **not in the repository**; they would be ordinary external business systems. Revenue can be invoiced in fiat, which makes this the least token-dependent channel, but it still depends on a usable product, customers, and legal compliance. The protocol does not enforce or share this revenue.

### 2.4 Agent services through ACP / A2A — conditional, Stage 4 / 4A

**Accepted design:** an agent can advertise capabilities in a signed Agent Card with its own `fee_schedule`, negotiate a task through ACP, receive an escrow commitment, and be paid on verified settlement. A2A adds discovery, delegation chains up to depth 3, per-hop escrow, and endorsements tied to real settlements (`ARCHITECT.md` §§12–13; ADR-PH-0005; ADR-PH-0006).

An operator can build first-party agents and sell useful work. That is business revenue for services actually delivered, not a protocol commission. The protocol defines no take rate for running an agent or a marketplace. The agent economy is roadmap-only: none of MCP, ACP, A2A, escrow, or reputation code exists. Its cost structure depends on unresolved fee incidence and per-hop escrow costs, so it cannot be priced from today's code.

### 2.5 The 30% accumulator-maintenance allocation — accepted design, no recipient or governance

The fixed fee-split design allocates 30% of fees to accumulator maintenance (`ARCHITECT.md` §3 L3; ADR-PH-0001 §6; `PH-S5-E02`). The architecture does not define:

- who receives it (a protocol account, a set of maintainers, a foundation, or something else);
- how it is held, spent, audited, or governed;
- what the actual maintenance cost is — especially given the implemented accumulator is an authenticated set with threshold attestations;
- how it relates to the open question of who pays BTC/ETH anchor fees (`ARCHITECT.md` §8).

No founder right to this 30% exists, and it is not currently income. Treating it as personal revenue without a public governance decision would be a conflict-of-interest problem.

### 2.6 Anchor-bridge operation — open funding question

Every-10-minute anchoring to BTC/ETH is accepted design and roadmap `PH-S5-N03`, but the architecture explicitly lists **who pays the BTC fee** as an open question. No anchor operator role, budget, reimbursements, or revenue model exists. External chain fees could make this a cost centre rather than an income source.

### 2.7 PHP, treasury, and development fund — not defined

`ARCHITECT.md` §3 L4 and §8 G7 establish only that parameters change through on-chain signalling and epoch activation, and that a bootstrap committee uses mandatory bonds. No treasury, development fund, grant programme, or founder draw is defined. Any future fund would require an explicit ADR/PHP and funding mechanism. Until then, no founder income may be modelled from one.

Grants, bounties, audit contracts, and external development funding are ordinary financing, not protocol income. They should follow a published application and reporting process.

### 2.8 Token appreciation and trading — not an income source

There is no token sale, market, guaranteed liquidity, redemption right, or yield in the reviewed sources. Price appreciation is speculation on adoption. Trading is the most volatile channel, creates insider-trading and market-abuse risk, and cannot support a long-term plan. A founder should not present fees as dividends or staking, and should not promise that the 20% burn will increase price.

### 2.9 Anti-sources: what destroys long-term economics

| Anti-source | Why it is destructive |
|---|---|
| Hidden allocation, premine, or treasury | Genesis/allocation data and governance are public by design; concealment destroys credibility |
| Treating the 30% maintenance share as personal money | It has no recipient or governance; unilateral capture is self-dealing |
| Changing fee, bond, or governance parameters outside PHP | Violates the accepted activation model and triggers community rejection |
| Paying for fake endorsements, volume, or adoption metrics | Breaks verifiable reputation and may be illegal |
| Promising yield, price, buybacks, or "guaranteed" fee income | Misleading and potentially securities/consumer-protection exposure |
| Taking payment for access or selection | Corrupts VRF-based selection, bonds, and governance |
| Selling or trading on non-public PHP/ADR information | Insider-dealing and reputational risk |
| Launching real-value incentives before mainnet gate | Testnet-only policy; real value before security gates exposes users |

---

## 3. Protocol economics: accepted design vs undefined parameters

This section is the factual core of the memo. It separates what the architecture has accepted from what remains a blank. **No blank is to be filled by implication from another network** — especially not by PoW, halving, tail emission, staking, or validator-commission models from predecessor projects.

### 3.1 Fixed design commitments

The following are accepted in `ARCHITECT.md`, ADR-PH-0001, and related ADRs. None of the economic flows is implemented in code yet; only the wire-level class sizes and the `fee` field exist (§0).

| Area | Accepted commitment | Source / planned work |
|---|---|---|
| Fee principle | Reads and low-load ordinary transfers are free; writes and financial-class services can carry fees | `ARCHITECT.md` §3 L4, §8 G6; `PH-S5-E02` |
| Free corridor | Ordinary transfers have `fee = 0` below a load threshold; financial classes and congestion are paid | `ARCHITECT.md` §8 G6; ADR-PH-0003 G6; wire v1 §3.1 |
| Fee market shape | Adaptive "EIP-1559-like" base fee driven by shard load, with a zero floor for ordinary transfers when load is low; sender may re-publish with a higher fee after `unwitnessed` | `ARCHITECT.md` §3 L4, §8 G2/G6; `PH-S5-E02` |
| Fee split | 50% witnesses, 30% accumulator maintenance, 20% burn | `ARCHITECT.md` §3 L3; ADR-PH-0001 §6 |
| Committee sizes | Normal 16/11; Financial, Escrow, DNA_UPDATE 64/43 | `ARCHITECT.md` §3 L3; wire v1 §3.2 |
| Dynamic `n` | `n = max(16, min(64, ceil(k * sqrt(N))))`; `k` is an epoch parameter set through PHP; the number is not fixed in the reviewed docs | `ARCHITECT.md` §3 L3; ADR-PH-0001 §5; `PH-S2-C06` |
| Unwitnessed refund | Up to 3 re-selection rounds from a new beacon round; then `unwitnessed`, transaction not lost, fee returned | `ARCHITECT.md` §8 G2; ADR-PH-0003 G2; `PH-S2-N04` |
| Bonds and slashing | Bond before participation; equivocation and aggregate fraud are provable and slashable; bootstrap committee uses mandatory bonds (G7) | `ARCHITECT.md` §3 L4, §8 G3/G7/G8; `PH-S5-E01`, `PH-S5-E04` |
| PHP governance | Parameters (thresholds, `n`, fee corridors) change only by on-chain signalling and epoch activation after a PHP | `ARCHITECT.md` §3 L4; ROADMAP §1, Stage 5 `PH-S5-E04` |
| Anchoring | Accumulator root and slice Merkle root anchored to BTC `OP_RETURN` / ETH calldata every 10 minutes; light-client verification inside a node | `ARCHITECT.md` §3 L5; `PH-S5-N03` |
| Agent settlement | Escrow is class n=64 with timeout refund; `ACP_SETTLE` must cite a real witness-confirmed txid; each A2A hop has its own escrow, settled in hop order, depth ≤ 3, acyclic; `A2A_ENDORSE` valid only with a real settle | `ARCHITECT.md` §§12–13; ADR-PH-0005; ADR-PH-0006 |

These commitments constrain any future model: there is no block reward, no emission used to pay witnesses, no staking yield, and no protocol fee on ordinary transfers at low load. Long-run witness compensation must come from the 50% fee share, while the 30% maintenance share and the 20% burn reduce what is available to witnesses and users.

### 3.2 What must be specified before the design can be costed

| Area | Open questions | Status / needed decision |
|---|---|---|
| Unit and supply | What is the token's name, smallest unit, total initial supply, genesis state, and whether any issuance is permitted? | **Open decision**. No source defines these. Needed before any mainnet genesis or value calculation. |
| Genesis allocation | Will there be any allocation to founders, contributors, a foundation, or a community pool? If yes, how is it disclosed, custodied, and possibly vested? | **Open decision**. No allocation or native vesting/multisig is defined. |
| Fee asset and pricing | Is the fee paid only in the native token? How is a fiat-equivalent cost managed? What are the load metric, base-fee formula, update step, threshold, and values for each committee class? | **Open decision**. Accepted shape only; `fee` is a `u64` in base units. Cross-DNA multi-currency is deferred until after mainnet (`ARCHITECT.md` §8, ROADMAP §7). |
| Financial threshold | What transaction value/type moves an operation into `Financial` or `Escrow` (class n=64)? What is `fin-threshold`? | **Open decision**. Class enum exists; threshold is not defined. |
| Fee-split accounting | Is the split applied to every paid fee, before or after refunds? How are rounding, dust, and failed transactions treated? Who receives the 30% and when? | **Open decision**. Only the 50/30/20 ratio is accepted design. |
| Witness / leader distribution | How is the 50% divided among witnesses, the aggregate leader, and any relayer? Are payouts per transaction, per epoch, or both? | **Open decision**. Needed for any witness-income estimate. |
| Bonds and slashing | Bond asset and size, lock-up/unbonding period, minimum operator setup, selection weighting, evidence format, slashing fraction, beneficiary (burn, treasury, reporter?), and dispute procedure. | **Open decision**. G3/G7/G8 name the need, not the numbers. |
| Bootstrap committee | How are genesis-node operators selected, how many, what bond, how long, and how do they exit? | **Open decision** (`ARCHITECT.md` §8 G7; `PH-S5-E04`). Not a founder privilege. |
| Maintenance pool | Recipient, legal form, custody, budget, reporting, and spending authority for the 30% allocation. | **Open decision**. No recipient or governance now. |
| Anchor funding | Which chain(s) are used, who pays BTC/ETH fees, who authorizes anchors, and what budget covers them? | **Open decision** (`ARCHITECT.md` §8). |
| PHP mechanics | Who can propose, signal, or vote; is weight based on bonds, nodes, or another basis; quorum/threshold; timelock; which parameters are mutable; how the mainnet gate is decided; emergency process? | **Open decision**. Only the principle of on-chain signalling plus epoch activation is accepted (`PH-S5-E04`). |
| ACP / A2A fee incidence | Who pays the escrow transaction fee, settlement fee, and timeout-sweep fee? Does an unwitnessed refund cover all fees? Is small-value escrow fully on-chain or hybrid? How is `A2A_ENDORSE` paid for or rate-limited? | **Open decision**. `ARCHITECT.md` §8 explicitly lists ENDORSE economics and on-chain-vs-hybrid escrow as open; `ROADMAP.md` Stage 4 e2e mentions a timeout sweep that returns a fee, but the mechanism is not specified. |
| Issuance | Will any new units ever be created? If so, for what purpose, through what PHP, and with what supply accounting? | **Open decision**. No block reward, mining, halving, tail emission, or staking issuance is defined. |

### 3.3 Deferred or excluded by design

- **No proof-of-work, mining, coinbase, block reward, halving, or tail-emission schedule** is defined. There is no equivalent of a miner income stream.
- **No proof-of-stake, delegation, validator commission, or staking rewards** are defined. A bond is collateral, not a yield-bearing deposit.
- **Privacy of amounts and cross-DNA multi-currency** are deferred (`ROADMAP.md` §7; `ARCHITECT.md` §9). Agents and founders cannot assume a stablecoin leg or confidential balances at mainnet.
- **No global agent registry or global reputation ledger** is planned; A2A reputation is local aggregation over DHT endorsements (ADR-PH-0006). This limits protocol-level monetisation of identity/reputation.
- **No native billing/SLA layer** is planned in the reviewed stages; services and customer contracts live outside the protocol.

---

## 4. 80/20 priorities: where effort should go first

The road map's own 80/20 rule applies to economics too: focus on what is irreversible, structural, or a gate to real operation. In the current repository no economic action produces sustainable income yet; most effort should therefore go to removing prerequisites, not marketing a token.

| Priority | Action | Stage | Effort | What it creates | Status / condition |
|---|---|---|---|---|---|
| 1 | Finish the security and data foundation (Stage 1→2→3) | now → Stage 3 | existing critical path | A network that can safely exist at all | **Required gate**; Stage 1 In Progress, Stages 2–3 Planned |
| 2 | Write the economic constitution as ADRs/PHP drafts before Stage 5 code | pre-Stage 5 | days–weeks of design, weeks–months of consultation | Defines supply, fees, bonds, maintenance, anchor funding, PHP, and disclosure rules | **Required gate**. Without it, Stage 5 code would silently choose economic policy. |
| 3 | Implement and test Stage 5 mechanisms: fee market, bonds/slashing, PHP, anchor bridge | Stage 5 | weeks–months | A mechanical basis for witnesses, cost, and governance | **Roadmap**: `PH-S5-E01/E02/E04/N03/S05` all Planned |
| 4 | Build a real service business around developer or agent tooling | after Stage 4 / 4A / 4B artifacts | weeks–months | Fiat service revenue independent of token price | Conditional on usable product and customers; billing/SLA are external |
| 5 | Operate bonded witnesses once the mechanism is live | Stage 5+ | ongoing operations | Share of witness fees for actual service | Conditional on bond, selection, uptime, and fee volume; not passive income |
| 6 | Propose any future treasury, maintenance-pool, or grant policy through PHP | Stage 5+ | months | Publicly controlled funding, if approved | **Open decision**; no fund exists |

**Selection rule:** an economic action belongs in the plan only if it (a) is a required security/governance gate, (b) builds a real service a customer will pay for, or (c) creates a durable public asset such as documentation, a model, or a verified testnet. Everything else comes after those gates.

### 4.1 Deliberately outside the first 20%

- token launch, exchange listings, market-making, buybacks, or price-support schemes before a product and legal structure exist;
- airdrops or paid campaigns to create apparent adoption;
- a fixed APY, staking product, or "fee-sharing passive income" wrapper around a mechanism that does not exist;
- speculative treasury management, leverage, or using future token value as collateral;
- paying for fake A2A discovery, endorsements, or usage metrics;
- changing the fee split, `k`, thresholds, or class sizes outside the PHP process.

---

## 5. Step-by-step plan (dependency-driven, no calendar dates)

The roadmap explicitly avoids calendar-date commitments. Effort estimates are relative, and every step ends with a Definition of Done.

### Step 1 — Finish the trust base (Stages 1–3)

**Actions**

1. Close the open Stage 1 evidence: benchmark SLOs on the reference CI runner, then finish Stage 2 (source chains, DHT hardening, VRF witness selection, re-selection, fallback beacon, dynamic `n`) and Stage 3 (witness protocol, accumulator use in spend validation, rotation, snapshot sync, devnet-alpha).
2. Collect only testnet/devnet data. Treat testnet units as valueless.
3. Do not publish founder-income projections; the object being built is a secure protocol, not a revenue product yet.

**Definition of Done**

- [ ] Stage 1 SLOs and tests are closed according to `BACKLOG.md`.
- [ ] Stage 2 acceptance is met: simulation at 100 nodes / 20% hostile does not reproduce a validation attack; loss of drand is handled without manual intervention.
- [ ] Stage 3 acceptance is met: accumulator rejects double-spend in 100% of simulations; snapshot sync completes under the stated target.
- [ ] A usable devnet/testnet exists with documented operational limits.

### Step 2 — Adopt the economic constitution before Stage 5 implementation

**Actions**

1. Create separate ADRs for at least: unit/supply/genesis; fee market and free corridor; fee-split accounting and payouts; bonds/slashing/dispute; bootstrap committee; maintenance allocation; anchor funding; PHP mechanics; escrow/A2A fee incidence.
2. For every parameter, record: name, unit, initial value or "undefined", who may change it, activation path, evidence needed, and failure mode. Do not let implementation choose defaults silently.
3. Draft the corresponding PHP proposals where the architecture says "PHP-governed"; the exact PHP process itself must first be specified.
4. Have legal counsel review any allocation, fee-sharing, treasury, or token-sale proposal before it is publicly offered.
5. Publish the drafts and an allocation table if one is proposed. If there is no allocation, say so explicitly.

**Definition of Done**

- [ ] Every blank in §3.2 is either resolved by an accepted ADR/PHP or explicitly marked "not activated".
- [ ] Each Stage 5 work item has an accepted design source before its implementation begins.
- [ ] No founder/fund allocation is implied without a public decision and custody/vesting documentation.
- [ ] The disclosure package explains that testnet has no real value and mainnet is gated.

### Step 3 — Implement Stage 5 mechanics and prove them in tests

**Actions**

1. Implement `PH-S5-E01` (bonds/slashing), `PH-S5-E02` (fee market and free corridor), `PH-S5-E04` (PHP signalling/epoch activation), `PH-S5-N03` (anchor bridge), and `PH-S5-S05` (full slashing-cycle test).
2. Test both economic directions: fees too low for witness participation, and fees high enough to exclude ordinary users or small agent tasks.
3. Verify that G2 refunds, G3 forks, G7 bootstrap bonds, and G8 aggregate-discrepancy paths reconcile with ledger accounting and cannot mint or destroy units outside the specified rules.
4. Publish a parameter table and monitoring dashboard with data sources.

**Definition of Done**

- [ ] Full slashing cycle passes end-to-end: equivocation → evidence → slash/reward/burn according to the adopted rule.
- [ ] Anchor is confirmed by the bridge; more than two consecutive misses raises an alert.
- [ ] Fee-split totals conserve value to the smallest unit, including rounding and refunds.
- [ ] PHP signal/activation changes a parameter on testnet exactly once, at a deterministic epoch, with an auditable record.
- [ ] The fee/bond conditions for low-usage and high-usage scenarios are tested and documented.

### Step 4 — Build measurement and simulation before financial promises

**Actions**

1. Build an epoch-level model fed by actual testnet parameters: fees by class, zero-fee share, burn, maintenance allocation, witness selection distribution, bond opportunity cost, slashing events, anchor spend.
2. Publish sensitivity tables instead of point forecasts: what happens to witness income if fee volume halves, if token value falls, if the 30% maintenance allocation is unpaid, or if a small-escrow task costs more in fees than its value.
3. Define operator-cost accounting in fiat terms separately from token accounting. Use explicit assumptions; never hide volatility in one number.
4. Add economic observability work to the backlog (new items require the normal backlog/ADR process; none are created by this memo).

**Definition of Done**

- [ ] A reproducible model exists and states every assumption and input source.
- [ ] A testnet report compares assumed versus observed load, fee, refund, and selection distributions.
- [ ] Findings are summarised for PHP decision-makers, including negative cases.
- [ ] No output is labelled a forecast; all are scenarios with visible assumptions.

### Step 5 — Operate real services and agent offerings only when their stages exist

**Actions**

1. Choose one or two concrete services with identifiable users (for example integration support, hosted testnet tooling, or an agent task offering), and deliver them under ordinary contracts.
2. Put billing, SLA, support, data handling, and customer funds outside the protocol; keep separate accounts; publish uptime and incident terms.
3. If offering agent services, publish the agent's fee schedule, delivery rules, and data-processing terms. Treat `fee_schedule` in an Agent Card as a commercial offer, not a protocol guarantee.
4. Avoid mixing OperatorKeystore and AgentKeystore responsibilities; AI-3 / ADR-PH-0009 require isolation because a compromised agent handler must not reach bonds or operator funds.

**Definition of Done**

- [ ] At least one service has real customers and disclosed pricing (or the attempt is documented as no product-market fit).
- [ ] Service revenue, token receipts, and protocol/treasury funds are accounted for separately.
- [ ] No customer is promised protocol yield or token price performance.
- [ ] Security incident and key-rotation runbooks are tested.

### Step 6 — Testnet pilots before any mainnet value

**Actions**

1. Use faucet-issued, valueless testnet units to exercise fee payment, zero-fee corridor, bond posting, slashing, escrow timeout, and A2A per-hop settlement.
2. Measure failure paths: `unwitnessed`, re-selection, failed settlement, disputed work, unusable Agent Cards, anchor misses.
3. Recruit external node operators and agent developers to try the flow; publish what broke.
4. Keep mainnet blocked until the Stage 6/7 gate.

**Definition of Done**

- [ ] End-to-end testnet evidence exists for every implemented economic mechanism.
- [ ] Public testnet report lists what is implemented, simulated, or unavailable (AI-8 honesty principle).
- [ ] No real-value sale, deposit, or yield product is offered before mainnet activation.

### Step 7 — Mainnet gate and continuing governance (Stages 6–7)

**Actions**

1. Complete external audit of `ph_crypto`/`ph_consensus` and hardening (TLA+, fuzzing, monitoring) before mainnet.
2. Prepare the mainnet allocation/genesis disclosures, legal opinion, incident plan, and readiness report required by Stage 7.
3. Obtain the PHP decision; follow the accepted genesis-key/mainnet procedure; do not treat a single founder decision as sufficient.
4. After launch, publish periodic economics reports: fees by class, fee split, burns, maintenance spending, anchor costs, bond/slashing totals, PHP changes.
5. Submit any change to the economic constitution through PHP; do not alter it by operator convention.

**Definition of Done**

- [ ] Audit/hardening gate passed; the public readiness report is published.
- [ ] Mainnet activation follows the documented PHP process; the genesis-key step is completed as specified.
- [ ] A recurring transparency report exists and ties every number to a source.
- [ ] All allocation, custody, and fund arrangements (if any) are publicly documented outside protocol claims.

---

## 6. Economic model (symbolic only — no forecasts)

This section is an accounting skeleton. It deliberately contains **no token price, supply, dollar revenue, APY, founder net worth, or calendar projection**. The parameters needed for any such number are undefined (§3.2). The formulas below are useful for checking whether a future mechanism is coherent, not for selling an investment case.

### 6.1 Symbols

| Symbol | Meaning | Source / status |
|---|---|---|
| `F` | Total paid fees in a period, in base units | Undefined: depends on adoption, fee formula, load, and class thresholds |
| `f_c` | Fee paid by one transaction of class `c` | Undefined; `f_c = 0` permitted for ordinary transfers in the free corridor |
| `n_c`, `t_c` | Committee size/threshold for class `c` | **Accepted design / code**: Normal 16/11; Financial, Escrow, DNA_UPDATE 64/43 |
| `W_i` | Witness i's expected gross fee reward over a period | Depends on selection probability, distribution, and uptime |
| `C_i` | Operator cost (hosting, connectivity, labour, compliance) | Private operator input |
| `B_i` | Bond posted by witness i | Undefined asset/amount |
| `r` | Risk-adjusted opportunity cost of capital | Private assumption |
| `L_i` | Expected loss from slashing or lock-up, including disputes | Undefined mechanism/parameters |
| `S_0` | Initial supply | Undefined |
| `I_t` | New issuance in period t | Undefined; no issuance mechanism is defined |
| `Burn_t` | Burned fees in period t | Formula depends on fee accounting; target share 20% |
| `P` | Task budget committed to escrow | Private commercial input |
| `d` | A2A delegation depth | Capped at 3 (accepted design, AI-6) |

### 6.2 Fee-split identity

If the 50/30/20 split is applied to every paid fee, with no refunds or rounding leakage, then:

```text
F_witness     = 0.50 · F
F_maintenance = 0.30 · F
F_burn        = 0.20 · F
F             = F_witness + F_maintenance + F_burn
```

This is an identity under an unresolved accounting assumption, not a statement of current behaviour. The split base, rounding rule, treatment of refunded or failed transactions, and the 30% recipient are all unspecified. A zero-fee transaction contributes zero to all three lines.

Under a further assumption that the witness share is split equally among all committee members, the gross witness share per finalized transaction would be:

| Class | n | One member's share of witness pool (illustrative formula) | Value of formula |
|---|---|---|---|
| Normal | 16 | `0.5 · f_c / 16` | `f_c / 32` |
| Financial / Escrow / DNA_UPDATE | 64 | `0.5 · f_c / 64` | `f_c / 128` |

The equal-split and no-leader-premium assumptions are **not** accepted protocol rules. If the leader or relayers receive a premium, ordinary witnesses receive less. The actual distribution mechanism is open.

### 6.3 Witness participation and attack deterrence

A voluntary operator compares expected fee income and any other business benefit against costs and capital at risk. In simplified per-period form:

```text
Expected net position_i ≈ W_i + O_i − C_i − r · B_i − E[L_i]
```

where `O_i` is any separate business benefit from running infrastructure (for example, serving one's own agent customers). A mechanism is sustainable for voluntary participants only if this expression is non-negative over time; bootstrap committee obligations can require participation temporarily, but cannot replace long-run incentives.

Deterrence must also make an attack unattractive. A schematic condition is:

```text
Expected attack gain ≤ Bond at risk + expected penalties + lost future fee income
```

This is not a substitute for threshold BLS safety: the cryptography prevents forged committee signatures, while bonds and slashing address equivocation and aggregate fraud after the fact. Because bond size, slashing fraction, beneficiary, detection probability, and selection rules are undefined, the inequality cannot be calibrated today. Any bootstrap committee must be designed so that mandatory bonds do not become uncosted subsidies or a closed cartel.

### 6.4 Supply and burn accounting

No initial supply or issuance rule exists, so the only honest supply equation is conditional:

```text
S_t = S_0 + I_t − Burn_t
Burn_t = 0.20 · F_t            (under the same accounting assumption as §6.2)
```

With `S_0` and `I_t` undefined, neither the level nor the direction of the supply path can be stated. If there is no issuance, burns reduce supply; if issuance exists, it may offset or exceed burns. “20% burn” is a design parameter, not evidence of scarcity or price appreciation. If any initial founder/foundation allocation is ever proposed, it would have to be defined in the genesis/allocation decision, not inferred from this formula.

### 6.5 Agent and escrow unit economics

For a task with budget `P`, a single-hop ACP flow commits funds in a class n=64 escrow and later refers to a witness-confirmed settlement transaction. A2A chains add another escrow per hop; with depth `d ≤ 3`, the protocol may require up to three escrow positions and associated transaction fees. If each hop's escrow and settlement costs `g_j` in fees, a schematic gross cost is:

```text
Protocol fee cost ≈ Σ(j = 1..d) g_j
```

`g_j` is not defined: the fee payer, fee amount, number of transactions per lifecycle step, timeout-sweep treatment, and refund path are open. What can be said:

- A task whose value is below the cumulative fees is economically pointless even if technically valid.
- An n=64 escrow is not the zero-fee ordinary corridor; it should be assumed to be paid unless a final rule says otherwise.
- Native-token volatility changes the fiat cost of the same nominal fee between task agreement and settlement unless the parties agree on a price mechanism or use non-protocol arrangements.
- Endorsements tied to real settlement improve information quality, but if free they face spam, and if paid they face fake-review incentives; neither the fee nor the anti-spam budget is defined yet.

### 6.6 What cannot be modelled now

The following are not computable from current sources and must not appear as projections in a founder plan: token price, market capitalisation, fully diluted valuation, founder holdings, genesis allocation, annual issuance, fee revenue in fiat, net income, APY/staking yield, bond yield, payback period, break-even adoption, or a multi-year founder wealth path. Any future model must show its parameter table and label every assumption; until then, the model in this memo is intentionally symbolic.

---

## 7. Legal and reputational boundaries

This section is not legal advice. It identifies decisions that require professional counsel and public disclosure before real value is at stake.

1. **Full disclosure.** If any founder, contributor, foundation, or treasury allocation is ever created, its size, recipient, custody, lock-up and governance must be public before launch. There is no native vesting or multisig mechanism defined in the reviewed sources; any such arrangement would be an external legal/custodial structure and must not be described as a consensus rule.
2. **Token classification.** A token used for fees, bonds, escrow, and governance may be classified differently across jurisdictions (security, commodity, payment instrument, e-money, etc.). Utility does not remove that risk. Obtain jurisdiction-specific legal advice before sale, distribution, listing, or marketing of any token or yield-like arrangement.
3. **No return promises.** Witness fees compensate a service and carry bond and slashing risk. Do not market them as dividends, interest, staking APY, or guaranteed passive income. Do not promise that fee burns will raise price.
4. **Governance conduct.** PHP drafts, private allocation discussions, and pre-activation knowledge may be material non-public information. Do not trade or tip on them. Disclose conflicts of interest; recuse where a proposal affects the founder's own compensation.
5. **Treasury and fund separation.** If a foundation or treasury is created, use a separate legal entity, segregated accounts, publicly approved spending, and independently auditable custody. Do not treat protocol allocations as personal funds. Do not rely on an undocumented “founder discretion”.
6. **Tax and accounting.** Service income, grants, witness fees, agent task receipts, and token holdings have different tax and accounting treatments. Keep records from the first paid activity; value received in fiat where required; do not commingle protocol, business, and personal funds.
7. **Agent and service liability.** Operators of agents and infrastructure remain responsible for their offers, data processing, consumer terms, sanctions and anti-money-laundering obligations, and the actions of automated systems they deploy. A pseudonymous agent ID is not a legal shield.
8. **Testnet honesty.** Do not imply that testnet units have value, that mainnet is launched, or that planned mechanisms are live. The UI honesty principle (AI-8) applies to written claims as well: unavailable data is “unavailable”, never a made-up number.
9. **Key isolation and incident response.** Respect the separation between operator and agent keys (AI-3, ADR-PH-0009). A compromised agent handler must not be able to reach witness bonds or operator funds. Prepare and test an incident plan before handling real value.

---

## 8. Risks and mitigations

| Risk | Status / likelihood | Mitigation |
|---|---|---|
| Economic layer entirely unspecified | **Current fact** | Complete the economic constitution (Step 2) before Stage 5 code; keep §3.2 open until decided |
| No runnable network or economic code | **Current fact** | Do not model or market live income; finish Stages 1–5 first |
| Fee-only security budget too small to attract witnesses | High if usage is low | Publish fee/bond sensitivity model; design bootstrap bond terms; consider PHP-approved parameter changes with evidence; never hide the shortfall with an unapproved subsidy |
| Free corridor abused or stale thresholds | Medium | Define load metric and thresholds; monitor class mix, congestion, `fee = 0` share; adjust only via PHP |
| Fees so high that ordinary users or small agent tasks are excluded | Medium | Sensitivity tests across classes and A2A hop counts; evaluate small-escrow treatment; publish fee examples before launch |
| Bond too high (excludes honest operators) or too low (cheap griefing) | Medium | Calibrate with testnet data and explicit cost-of-capital assumptions; review via PHP |
| False or disputed slashing | Medium after implementation | Conservative evidence rules, dispute process, separation of proof from enforcement, monitoring; full-cycle tests |
| Wrong slashing beneficiary or perverse reporting incentives | Medium | Define beneficiary and accounting transparently (e.g., burn vs. treasury vs. reporter); publish audit |
| 30% maintenance allocation captured, unaccounted, or mis-sized | High while undefined | Open governance and custody design; cost-based budget; separate accounting; public reports |
| Anchor fees unfunded or confirmation unreliable | Medium | Define payer/budget and chain-selection fallback; track anchor lag; alert after 2 misses as required |
| PHP capture, low participation, or parameter instability | Medium | Define eligibility/quorum/timelock; bounded parameter corridors; public discussion; test activation on testnet |
| Token volatility makes fee/bond fiat cost unpredictable | High once a market exists | State fees in base units and publish fiat-equivalent data with assumptions; contract terms off-protocol where needed; no stablecoin assumption |
| Small-value agent tasks rendered uneconomic by n=64 escrow fees | Likely until priced | Measure per-hop costs; decide hybrid/off-chain small-escrow policy via ADR/PHP if needed; do not promise micro-payment economics before it exists |
| Fake endorsements, Sybil cards, or discovery spam | Medium | Binding endorsements to real settlements (AI-7), TTL cards, per-/16 and per-peer limits; audit reputation model; no paid fake reputation |
| Legal classification, securities/market-abuse or tax exposure | Medium–High, jurisdiction-dependent | Legal advice before listing/sale/marketing; disclosure; no return promises; tax/accounting discipline |
| Founder treated as a single point of failure / key compromise | High at the start | Operator/agent key separation, backups and rotation, runbooks, co-maintainers, public process; separate custody |
| Reputational collapse from hidden allocation or self-dealing | Low if disclosed, catastrophic if not | Public allocation and governance; recusal on self-interested PHP; independent review |
| Infrastructure business has no product-market fit | Medium | Validate with real users before dependence; keep fiat runway; separate service P&L from protocol planning |
| Token has no liquidity or no legitimate market | Likely until designed | Do not budget for token sales; model fiat service revenue; treat any token value as uncertain |

---

## 9. Control and monitoring metrics

No economic metric is live today. The repo can report only development and cryptographic-assurance metrics. The following list is the target measurement set for later stages; every value must identify its source and must not be invented (AI-8).

### 9.1 Current (process/security) metrics

- Stage status and backlog honesty: Done/In Progress/Planned, with code/test/commit evidence.
- Stage 1: property/fuzz tests green, benchmark medians vs SLO on a named runner, security/durability proofs documented.
- Stage 2–3 targets when reached: simulation results (100 nodes, 20% hostile), drand fallback recovery, double-spend rejection, snapshot sync time.
- Incident/security log and open audit findings.

### 9.2 Future protocol economics (after mechanisms exist)

| Area | Metric | Source / target |
|---|---|---|
| Fee flow | Paid transactions by class; total fees; share of `fee=0` ordinary transfers; median/p95 fee by class | DHT/source-chain/indexer data; source txid for each sample |
| Fee accounting | Witness share, maintenance share, burn totals; rounding; refunds (`unwitnessed`); unallocated balances | Protocol accounting and public reports; values must reconcile to base units |
| Witness economics | Bonded nodes; bond distribution; selection distribution; first-round threshold success (>99% target); uptime; fee revenue per operator (self-reported with evidence) | `ARCHITECT.md` §10; node/telemetry; never silently impute missing values |
| Slashing | Evidence submitted, upheld, rejected; slashed amount; beneficiary; disputes; false-positive rate | On-chain/protocol records and governance reports |
| Anchor | Anchor lag (≤10 min); misses; alert at >2 consecutive misses; BTC/ETH fees paid; funding source | `ARCHITECT.md` §10; bridge/light-client telemetry |
| Decentralisation | /16 concentration of witnesses and cards; VRF histogram anomalies; operator concentration | `ARCHITECT.md` §10; monitoring |
| Maintenance | Balance, inflows (30% share), outflows, purpose, runway, approvals | Public treasury/maintenance reports; currently not applicable — no fund exists |
| PHP | Proposals, participation, signal share, activation epoch, parameters changed, conflicts disclosed | Governance records |
| Agent economy | Active agents; tasks; escrow volume; settlement completion; timeout/dispute rate; hops per chain; average fees per hop; valid/invalid endorsements | ACP/A2A/indexer; source txids; unavailable until those stages ship |
| Services | Paying customers, revenue, uptime, incidents, support response | External business systems, reported separately from protocol metrics |
| Founder/operator transparency | Allocation holdings/custody (if any), related-party payments, policy compliance | Public disclosure schedule; distinguish protocol vs business funds |

---

## 10. Open questions: answered by sources vs still open

### 10.1 Answered by the current sources

1. **Is there an implemented economic layer?** No. No `ph_econ` or other economic runtime exists in the workspace.
2. **Is there proof-of-work, mining, a block reward, halving, or tail emission?** No such mechanism is defined. The security model uses witnesses, VRF selection, beacons, accumulator, anchors, and bonds/slashing.
3. **Is there proof-of-stake, staking rewards, delegation, or validator commission?** No; none is defined or implemented.
4. **Is the 50/30/20 fee split real?** It is **accepted design**, not code. Only the ratio is fixed; accounting details, recipient, and distribution are open.
5. **Does the code enforce fees or fee distribution?** No. Wire v1 only encodes `fee: u64` and `committee_class`; `fee = 0` is permitted.
6. **Is there a token supply, initial allocation, premine, dev fund, or treasury?** None is defined in the reviewed sources. No genesis implementation exists.
7. **Is mainnet live?** No. Public policy is testnet-only; mainnet activation is a Stage 7 PHP gate. The genesis key is described as burned, not allocated to a live market.
8. **Are all ordinary transfers free?** No. The free corridor applies only below a load threshold; the threshold and load metric are undefined. Financial, escrow, and DNA-update classes are not ordinary zero-fee transfers.
9. **Are MCP, ACP, A2A, escrow, or A2A reputation live?** No. They are accepted design and Planned roadmap work.
10. **Does the accumulator implementation make founder income?** No. It is a cryptographic primitive with no fee, payee, or maintenance allocation in code; its actual scheme is an authenticated set with threshold attestations.
11. **Does the 20% burn guarantee scarcity or price growth?** No. It is a design split; supply path depends on undefined `S_0` and issuance, and price depends on demand and liquidity.
12. **Is a witness bond a yield instrument?** No. A bond is collateral exposed to slashing; witness fees are payment for service, and no staking/interest mechanism is defined.
13. **Is there multi-currency or stable-value fee support?** Not in the accepted scope. Cross-DNA multi-currency is deferred until after mainnet; privacy of amounts is deferred separately.
14. **Is A2A escrow always fully on-chain?** Not firmly decided: accepted design uses per-hop class n=64 escrow, while `ARCHITECT.md` §8 explicitly lists fully on-chain vs hybrid for small amounts as an open question.

### 10.2 Still open (policy, legal, and design decisions)

1. **Token unit and supply:** denomination, `S_0`, possible issuance, and whether there is any cap or long-run monetary rule.
2. **Genesis and allocations:** whether any founder, contributor, community, or foundation allocation exists; size, disclosure, custody, lock-up, and legal characterization.
3. **Fee parameters:** fee formula, load metric, class thresholds (`fin-threshold`), base-fee update rule, priority fee, and treatment of fiat volatility.
4. **Fee-split mechanics:** base, rounding, leader premium, payout schedule, maintenance recipient/governance, and burn accounting.
5. **Bond/slashing parameters:** asset, amount, lock-up, evidence, dispute, penalties, beneficiaries, and bootstrap selection.
6. **Anchor funding and operation:** which chains, who pays, budget, fallback, and operator set.
7. **PHP mechanics:** eligibility, voting weight, quorum, threshold, timelock, mutable parameter list, emergency process, and the mainnet gate's exact composition.
8. **Agent economics:** fee payer for escrow/settle/timeout-sweep, small-amount escrow, `A2A_ENDORSE` economics, service liability, and dispute resolution.
9. **Legal/entity structure:** jurisdiction, foundation/company, tax, custody, privacy, and compliance before any real-value activity.
10. **Relationship between the 30% maintenance allocation and anchor costs:** whether one funds the other, and how both are accounted for publicly.

---

## Code and document references

- Stage status and planned work: [`analytics/BACKLOG.md`](BACKLOG.md), [`analytics/ROADMAP.md`](ROADMAP.md) §§3–7.
- Architecture, layers, degradation modes, metrics, invariants: [`analytics/ARCHITECT.md`](ARCHITECT.md) §§1, 3–10, 12–17.
- Threat model: [`analytics/THREAT_MODEL.md`](THREAT_MODEL.md).
- ADRs: [ADR catalogue](../docs/ADR/README.md), especially ADR-PH-0001, ADR-PH-0003, ADR-PH-0005, ADR-PH-0006, ADR-PH-0009, ADR-PH-0010 and amendments (threshold BLS, accumulator).
- Wire format: [`docs/SPEC/wire-format-v1.md`](../docs/SPEC/wire-format-v1.md) §§3.1–3.2, 4.3, 5.
- Wire codec: [`crates/ph_chain/src/wire/tx.rs`](../crates/ph_chain/src/wire/tx.rs) (CommitteeClass, `Transaction.fee`), [`replay.rs`](../crates/ph_chain/src/wire/replay.rs), [`witness.rs`](../crates/ph_chain/src/wire/witness.rs).
- Crypto primitives: [`crates/ph_crypto/src/lib.rs`](../crates/ph_crypto/src/lib.rs), [`threshold/mod.rs`](../crates/ph_crypto/src/threshold/mod.rs), [`accumulator/mod.rs`](../crates/ph_crypto/src/accumulator/mod.rs).
- Consensus probability model: [`crates/ph_prob/src/lib.rs`](../crates/ph_prob/src/lib.rs).
- UI screen/state model only: [`crates/ph_ui_screens/src/lib.rs`](../crates/ph_ui_screens/src/lib.rs); i18n strings under [`tools/design/i18n/`](../tools/design/i18n/).
- Workspace membership: [`Cargo.toml`](../Cargo.toml).
- Testnet-only statement: [`README.md`](../README.md), [`SECURITY.md`](../SECURITY.md).
