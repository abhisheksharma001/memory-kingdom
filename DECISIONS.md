# FAUNA — Architecture Decision Records

*Standing rule (user directive): decisions are made on engineering merit alone. "The builder knows this tool" is struck out as a justification everywhere it appeared. Each ADR: options scored, winner, accepted cost, trigger to revisit.*

---

## ADR-001 — Language & runtime

**Context:** TECH-PRD §D1 originally justified Python partly by builder familiarity. Re-adjudicated blind.

**Scoring** (weights derived from triage reality: demand-side gate open ⇒ time-to-evidence dominates):

| Criterion | Wt | Python 3.11 | TypeScript | Rust |
|---|---|---|---|---|
| Time-to-evidence (iterate toward interview results) | .35 | **9** | 7 | 4 |
| Local-first distribution (single binary story) | .20 | 5 | 7 | **10** |
| Perf headroom at forecast scale (§7 budgets) | .15 | 5 | 6 | **10** |
| Ecosystem fit: MCP SDK, LLM gateways, eval tooling, embeddings | .15 | **9** | 8 | 5 |
| Solo-maintainer velocity long-run | .15 | **8** | 7 | 6 |
| **Weighted** | | **7.45** | 7.00 | 6.55 |

**Decision:** Python 3.11 through T2. This is a merit outcome, not inertia: MCP official SDK maturity, LiteLLM-style multi-provider gateways, sentence-transformers embeddings, and the disclosed-eval harness ecosystem are worth more right now than Rust's distribution/perf wins — because the project's binding constraint is *surviving the buyer-interview gate*, not runtime efficiency.

**Pre-committed Rust port triggers** (any two firing before end of T3 forces rewrite of `core/` behind existing ports):
1. ≥3 design partners report install/setup friction on embedded profile
2. observe p95 >250ms or search p95 >150ms sustained at design point despite tuning
3. server density cost >2× forecast at >50 active tenants

Review checkpoint: T2 exit. Ports/adapters boundary (TECH-PRD §10) is what keeps this a port, not a rewrite.
**Accepted cost:** worst-case double implementation of core if triggers fire; bounded by pure-core discipline (no I/O in `core/`).

## ADR-002 — LLM gateway & failure policy

Options: LiteLLM adapter / direct per-provider SDKs / bespoke gateway.
**Decision:** LiteLLM adapter, retained **on merits** — one interface across providers, per-tenant token budgeting, response caching — with these bindings locked:
- Consolidation/extraction only. Hot path (`observe`, `search`) contains zero LLM calls, forever (NFR-2 restated as architectural invariant).
- Failure policy: primary model error/unbudgeted → **heuristic extractor** (regex+patterns), episode stays raw-E. No cross-provider retry storms; max 1 LLM attempt per item per cycle.
- Every extraction must cite source trace_ids; uncited output rejected at parse time (poison defense).
**Revisit:** if per-tenant model-routing demands exceed config-file expression (>~20 routing rules), move to DB-backed routing table.

## ADR-003 — Job queue

Options: Postgres SKIP LOCKED / Redis+RQ/Arq / Kafka-class.
**Decision:** Postgres SKIP LOCKED. Merit argument: jobs and projections commit in ONE transaction — crash between "fact promoted" and "job done" cannot orphan state; brokers buy throughput we don't need at 200k events/day design point.
**Revisit:** sustained >5k jobs/sec or multi-region workers.

## ADR-004 — SQL access layer

Options: SQLAlchemy Core+ORM / asyncpg + explicit SQL repositories.
**Decision:** asyncpg + hand-written repository SQL. Reason: dual-profile promise (Postgres/sqlite) requires dialect differences to be *visible*, not papered over by an ORM that silently emits non-portable SQL. sqlite profile uses same repositories via thin wrapper.
**Accepted cost:** more boilerplate; mitigated by repository tests being the CI matrix.

## ADR-005 — Embeddings default

**Decision:** `bge-small-en-v1.5` (384d cosine) local default; external API models are per-tenant opt-in flags. Model id + dims stamped per collection; upgrade = backfill job + dual-read window. Confirmed unchanged under merit review — local default serves the compliance wedge (data never leaves box) better than any quality delta from larger models at beachhead scale.

## ADR-006 — Semantic trigger matching

**Decision:** intention triggers match on lexical hit OR cosine(trigger_emb, event_emb) ≥ 0.82; threshold tenant-tunable; every fire logs `match_channel{lexical,semantic}` so precision is measurable from day one. If production precision <90% semantic-channel after first 10k fires → auto-narrow to lexical until retuned.

## ADR-007 — License boundary (resolves TECH-PRD open question #4)

**Decision:** entire core (including receipts/audit ledger) Apache-2.0, single package. Managed cloud = the product, not a crippled-open-core split. Rationale: trust product — the erasure/receipt code MUST be inspectable by the buyers whose procurement it targets; proprietary governance code would undermine the wedge. Moat is operational (running it, certifications, eval corpus), not source-hidden.

## ADR-008 — Authority weighting configurability (resolves open question #5)

**Decision:** v1 ships fixed heuristic weights in global config (w_rel/w_rec/w_auth/w_sal defaults already specified). Per-tenant override arrives only with T3 enterprise tier AND evidence a tenant actually needs it. Prevents config-surface sprawl before first paying user.

## ADR-009 — Dream/counterfactual replay

**Decision:** stays `experimental` feature-flagged OFF through v1 GA. Build order protection: only revisited if LongMemEval progression plateaus with instrumentation attributing the gap to missing prefetch (TECH-PRD deferral table agrees).

## ADR-010 — Graph backend (resolves open question #1, confirms D5)

**Decision:** Postgres edge tables + query-scoped PPR. Apache Age reconsideration trigger unchanged (>10M active edges OR PPR p95 >100ms). Neo4j permanently out unless a top-3 revenue account contractually demands it.

## ADR-011 — Light Harness consumer boundary

**Context:** Light Harness needs durable agent execution, authorized whole-computer control, and cross-task learning. FAUNA already designs memory lifecycle and governance; Pi and Rust provide separate runtime and authority responsibilities.

**Decision:** adopt the proposed contract in [`docs/light-harness-integration.md`](docs/light-harness-integration.md). Pi is the only agent loop and owns live task state; Rust owns exact-action authorization, execution leases, cancellation, and side-effect evidence; FAUNA owns cross-task memory behind `MemoryPort`. FAUNA never grants permission or executes an action. Use the embedded SQLite profile and artifact references before considering additional infrastructure.

**Rationale:** separating runtime state from learned memory prevents duplicate transcripts, agent loops, and checkpoint stores. Verified transitions and recovery-oriented episodes make computer-use learning measurable without allowing memory or model confidence to become authority.

**Accepted cost:** cross-process ID linking and contract tests are required; the existing MVP does not implement this contract. A local Python FAUNA sidecar may be used for evaluation without becoming a second agent brain.

**Revisit:** only after a measured integration failure shows that the interface cannot support required recovery, retrieval, packaging, or latency targets. Do not add another runtime or memory service merely to bypass the boundary.

## ADR-012 — Versioned computer place and route memory

**Context:** Light Harness must recognize and revisit browser/desktop places without treating stale snapshot refs, coordinates, or screenshots as durable identity. FAUNA already defers an SP spatial store; the consumer requirement now supplies a concrete trigger.

**Decision:** adopt the bounded SP consumer profile in [`docs/light-harness-integration.md`](docs/light-harness-integration.md). Store hierarchical semantic places and verified route edges in the embedded SQLite profile. Pi owns live observation and transition IDs; FAUNA stores their cross-task projections. Use a local Python sidecar over a user-only Unix-domain socket for the first integration. Snapshot refs and coordinates remain ephemeral. Route strength informs proposals only and never grants authority.

**Rationale:** bats/rats motivate multiscale environment representation, scrub jays motivate what/where/when plus perishability, and ants motivate reinforced/decaying route preference. These are source-cited engineering analogies; utility must be demonstrated against a no-memory baseline on local fixtures.

**Accepted cost:** place normalization, sensitive-URL redaction, account scoping, landmark versioning, idempotent outbox delivery, and additional contract tests are required. The frozen MVP does not implement them.

**Revisit:** if SP does not reduce recovery actions without increasing wrong-place actions, or if maintaining environment-specific normalization costs more than the measured recovery benefit. Do not respond by adding a graph database, unrestricted exploration, or coordinate replay.

---

*Supersedes familiarity-based justifications in TECH-PRD §D1/D6/D7 (conclusions mostly stand; reasoning now merit-only). TECH-PRD §14 updated.*
