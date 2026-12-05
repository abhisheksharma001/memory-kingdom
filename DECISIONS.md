# FAUNA — Architecture Decision Records

*Standing rule (user directive): decisions are made on engineering merit alone. "The builder knows this tool" is struck out as a justification everywhere it appeared. Each ADR: options scored, winner, accepted cost, trigger to revisit.*

---

## ADR-001 — Language & runtime

**Status:** superseded 2026-11-06 by [ADR-013](#adr-013--one-production-runtime-polyglot-at-boundaries). Prototype/docs language mix is not production architecture.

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

**2026-11-07 note:** ADR-015 defers the semantic channel for the local v1 engine. v1 matches focal words only. This ADR applies again when an embedding model is approved and evaluated.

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

**Accepted cost:** cross-process ID linking and contract tests are required; the existing MVP does not implement this contract. Evaluation may use the frozen Python MVP or Python research tools; the production sidecar is the Rust FAUNA binary (ADR-013), not a second agent brain.

**Revisit:** only after a measured integration failure shows that the interface cannot support required recovery, retrieval, packaging, or latency targets. Do not add another runtime or memory service merely to bypass the boundary.

## ADR-012 — Versioned computer place and route memory

**Context:** Light Harness must recognize and revisit browser/desktop places without treating stale snapshot refs, coordinates, or screenshots as durable identity. FAUNA already defers an SP spatial store; the consumer requirement now supplies a concrete trigger.

**Decision:** adopt the bounded SP consumer profile in [`docs/light-harness-integration.md`](docs/light-harness-integration.md). Store hierarchical semantic places and verified route edges in the embedded SQLite profile. Pi owns live observation and transition IDs; FAUNA stores their cross-task projections. First integration uses the Rust FAUNA sidecar over a user-only Unix-domain socket (ADR-013). Snapshot refs and coordinates remain ephemeral. Route strength informs proposals only and never grants authority.

**Rationale:** bats/rats motivate multiscale environment representation, scrub jays motivate what/where/when plus perishability, and ants motivate reinforced/decaying route preference. These are source-cited engineering analogies; utility must be demonstrated against a no-memory baseline on local fixtures.

**Accepted cost:** place normalization, sensitive-URL redaction, account scoping, landmark versioning, idempotent outbox delivery, and additional contract tests are required. The frozen MVP does not implement them.

**Revisit:** if SP does not reduce recovery actions without increasing wrong-place actions, or if maintaining environment-specific normalization costs more than the measured recovery benefit. Do not respond by adding a graph database, unrestricted exploration, or coordinate replay.

## ADR-013 — One production runtime, polyglot at boundaries

**Date:** 2026-11-06  
**Status:** accepted. Owner freeze. Supersedes ADR-001 for production architecture.  
**Serves:** one embeddable memory lifecycle layer; Light Harness `MemoryPort`; NFR-14..15.

**Context:** ADR-001 chose Python 3.11 through T2 because time-to-evidence and eval/MCP ecosystem scored higher than Rust distribution. That scoring described the current prototype and docs, not the production system. Light Harness already splits Pi (TypeScript agent loop) from a Rust authority core. Adding a Python production memory service would create a second runtime to package, secure, and keep consistent.

**Decision:** polyglot only at boundaries. Exactly one production FAUNA runtime.

| Language | FAUNA responsibility | Production requirement? |
|---|---|---|
| Rust | Memory engine, retrieval, consolidation, storage, governance, sidecar, MCP server | Yes — main system |
| TypeScript | Pi `MemoryPort` client, agent SDK, contract tests, optional management UI | Client/integration only |
| Python | Research, embedding experiments, evaluations, data analysis, optional SDK | Development/evaluation only |
| SQL | SQLite schema, migrations, queries, projections | Inside the Rust core |
| Shell/Makefile | Setup and development commands | Tooling only |

MDX, CSS, HTML, and small JavaScript remain documentation/UI. They have no architectural weight.

**Rust production shortlist (proposed, not yet implemented):**
- Tokio — async runtime and bounded background work
- Axum — local/service HTTP where HTTP is appropriate
- Serde — versioned request, response, and event schemas
- SQLx **or** rusqlite — choose in a prototype; do not keep both
- tracing — structured logs and diagnostics
- SQLite — initial embedded source of truth and projections
- sqlite-vec — optional, only after retrieval evaluation justifies it [RESEARCH R-3]

**Integration and evaluation:**
- TypeScript SDK as an ordinary typed client; no heavy framework
- Python SDK plus pytest-based evaluation tooling
- JSON Schema/OpenAPI contracts so Rust, TypeScript, and Python cannot silently drift
- MCP adapter exposed from the Rust core; TypeScript and Python agents connect as clients

**Must not create:**
- A separate Python production memory service
- A separate TypeScript retrieval service
- A Go backend, Java/C# service, or C++ performance module
- A vector or graph database before benchmarks justify one

**Shape:** one Rust FAUNA binary + SQLite + TypeScript/Python SDKs + Python research tooling. Python may validate algorithms; only proven algorithms enter the Rust core. TypeScript connects FAUNA to Pi and other agents. Neither Python nor TypeScript receives authority over Light Harness actions. Light Harness Rust authority remains a different binary from FAUNA; do not merge memory into the executor.

**Rationale:** language flexibility without a distributed microservice project. Local-first packaging, one containment boundary, and one schema owner.

**Accepted cost:** production implementation is a Rust rewrite relative to the frozen Python MVP. The MVP remains a reference and evaluation fixture, including F-01. Dual-language maintenance is limited to SDKs and contracts, not two memory engines.

**Storage library:** rusqlite 0.41.1 with `default-features = false` and `features = ["bundled"]`, decided in F-10 on 2026-11-06. `cargo info rusqlite` reported version 0.41.1, and the downloaded crate manifest lists `bundled` as the feature that compiles SQLite in. SQLx is not a dependency of `engine/`. sqlite-vec remains gated on R-3.

**Repeat rule:** a second append of the same `event_id` keeps the first `body` and does not add a row, decided in F-11 on 2026-11-06. The statement is `ON CONFLICT(event_id) DO NOTHING`. A later body for that id is not stored. This is not a projection and not a delivery-result type.

**Append report:** `append_source_event` tells the caller whether this call stored the row, decided in F-12 on 2026-11-06. The first insert returns `Stored`. A repeated `event_id` returns `AlreadyStored` and leaves the first body in place. The report is the `sqlite3_changes` count from that insert: zero means already stored. It is not a delivery-result type.

**Store time:** `source_event.recorded_at` is set by SQLite on the first insert, decided in F-13 on 2026-11-06. The column is `TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now'))`. The insert does not bind it. A repeated `event_id` leaves that value in place. It is not `occurred_at`, and this decision adds no `session_id`, `task_id`, or `trace_ids` column. A repeat does not refresh that value to the current second: when a test sets `recorded_at` to `2000-01-01T00:00:00Z` and appends the same `event_id` again, the report is `AlreadyStored` and the store time stays `2000-01-01T00:00:00Z`, decided in F-44 on 2026-11-09.

**Kind, principal, audience, and trust:** `source_event` stores `kind`, `principal_id`, `audience`, and `source_trust` from the caller on the first insert, decided in F-45 on 2026-11-09. The columns are `TEXT NOT NULL`. `source_trust` is checked to `verified`, `observed`, or `untrusted`. `append_source_event` takes `&NewSourceEvent`. A repeated `event_id` returns `AlreadyStored` and leaves those four values in place. When a test appends `evt_source_1` as kind `lh.observation`, principal `prn_abhishek`, audience `light-harness`, and trust `observed`, then appends that same id as kind `other.kind`, principal `prn_other`, audience `claude-code`, and trust `untrusted`, the report is `AlreadyStored` and the stored four stay `lh.observation`, `prn_abhishek`, `light-harness`, and `observed`. Files created before these columns are not altered. This decision adds no intention table and no retrieval.

**Intention tables:** `open` creates `intention_spec` (append-only, keyed by the create request's `event_id`) and `intention` (the first projection, keyed by `intention_id`, which is that same `event_id`), decided in F-46 on 2026-11-09. `intend` validates the request, then in one transaction appends the source event and writes both rows only if that call stored the event. A repeated `event_id` returns `AlreadyStored` and changes nothing. A malformed request returns `Invalid` and stores nothing. The transaction comes from `Connection::unchecked_transaction(&self)` (rusqlite 0.41.1, transaction.rs line 478), so `intend` and `get_intention` take `&Connection` like every other call; it fails with a database error when the caller already holds a transaction. A time is valid only when SQLite's `strftime` returns the same text. `get_intention` filters on principal, audience, and id, so another pair's id returns `None`. This decision adds no event matching, firing, due list, ack or cancel, cap or duplicate guard, outcome table, or rebuild.

**Event time:** `source_event.occurred_at` is the event time the caller passes, decided in F-14 on 2026-11-06. The column is `TEXT NOT NULL` with no default. The insert binds it. A repeated `event_id` leaves that value in place. It is not `recorded_at`, and this decision adds no `session_id`, `task_id`, or `trace_ids` column.

**Session:** `source_event.session_id` is the session the caller passes, decided in F-15 on 2026-11-06. The column is `TEXT NOT NULL` with no default. The insert binds it. A repeated `event_id` leaves that value in place. It is not `task_id` or `trace_ids`, and this decision adds neither of those columns.

**Task:** `source_event.task_id` is the task the caller passes, decided in F-16 on 2026-11-06. The column is `TEXT NOT NULL` with no default. The insert binds it. A repeated `event_id` leaves that value in place. It is not `trace_ids`, and this decision does not add that column.

**Trace text:** `source_event.trace_ids` is the trace text the caller passes, decided in F-17 on 2026-11-06. The column is `TEXT NOT NULL` with no default. The insert binds it. A repeated `event_id` leaves that text in place. The text is not parsed. This decision adds no child table and no projection.

**Contract version:** `source_event.contract_version` is the contract version the caller passes, decided in F-18 on 2026-11-06. The column is `TEXT NOT NULL` with no default. The insert binds it. A repeated `event_id` leaves that version in place. This decision adds no projection.

**Second event:** a different `event_id` inserts its own row, decided in F-19 on 2026-11-06. `evt_source_2` with body `body two` is stored beside `evt_source_1`. A later append of `evt_source_1` returns `AlreadyStored`, keeps the body `worker started`, and leaves the second row in place. This decision adds no column and no projection.

**Second envelope:** the second row keeps the caller fields from its own insert, decided in F-20 on 2026-11-06. `evt_source_2` stores occurred_at `2022-03-04T05:06:07Z`, session_id `ses_source_2`, task_id `tsk_source_2`, trace_ids `["trace_two"]`, and contract_version `lh-fauna-two`. A later append of `evt_source_1` returns `AlreadyStored` and leaves those five fields in place. This decision adds no column and no projection.

**Second store time:** the second row keeps the store time SQLite wrote on its own insert, decided in F-21 on 2026-11-06. `read_recorded_at` for `evt_source_2` returns that value again after a later append of `evt_source_1` returns `AlreadyStored`. The two rows may share one UTC second, so this decision does not require the store times to differ. This decision adds no column and no projection.

**Second id repeat:** a second append of `evt_source_2` keeps `body two` and returns `AlreadyStored`, decided in F-22 on 2026-11-06. The repeat body `body two again` is not stored. `evt_source_1` stays `worker started`. The table stays at two rows. This decision adds no column and no projection.

**Second id envelope:** a second append of `evt_source_2` keeps that row's first caller envelope, decided in F-23 on 2026-11-07. The report is `AlreadyStored`. `occurred_at` stays `2022-03-04T05:06:07Z`, `session_id` stays `ses_source_2`, `task_id` stays `tsk_source_2`, `trace_ids` stays `["trace_two"]`, and `contract_version` stays `lh-fauna-two`. The repeat values `2021-06-07T08:09:10Z`, `ses_repeat`, `tsk_repeat`, `["trace_repeat"]`, and `lh-fauna-repeat` are not stored. `evt_source_1` keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. This decision adds no column and no projection. It does not read `recorded_at`.

**Second id store time:** a second append of `evt_source_2` keeps that row's first store time, decided in F-24 on 2026-11-07. The report is `AlreadyStored`. `read_recorded_at` for `evt_source_2` returns the time SQLite wrote on that row's first insert. `read_recorded_at` for `evt_source_1` returns the time SQLite wrote on that row's first insert. The two store times may share one UTC second, so this decision does not require them to differ. This decision adds no column and no projection. It does not read the caller envelope.

**First envelope beside a second row:** after `evt_source_2` is stored, a later append of `evt_source_1` keeps that first row's caller envelope, decided in F-25 on 2026-11-07. The report is `AlreadyStored`. `occurred_at` stays `2020-01-02T03:04:05Z`, `session_id` stays `ses_source_1`, `task_id` stays `tsk_source_1`, `trace_ids` stays `["trace_before","trace_after"]`, and `contract_version` stays `lh-fauna-0.1`. The repeat values `2021-06-07T08:09:10Z`, `ses_repeat`, `tsk_repeat`, `["trace_repeat"]`, and `lh-fauna-repeat` are not stored. `evt_source_2` keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. This decision adds no column and no projection. It does not read `recorded_at`.

**First store time beside a second row:** after `evt_source_2` is stored, a later append of `evt_source_1` keeps that first row's store time, decided in F-26 on 2026-11-07. The report is `AlreadyStored`. `read_recorded_at` for `evt_source_1` returns the time SQLite wrote on that row's first insert. `read_recorded_at` for `evt_source_2` returns the time SQLite wrote on that row's first insert. The two store times may share one UTC second, so this decision does not require them to differ. This decision adds no column and no projection. It does not read the caller envelope.

**Both bodies after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns both bodies, decided in F-27 on 2026-11-07. `read_source_event` for `evt_source_1` returns `worker started`. `read_source_event` for `evt_source_2` returns `body two`. This decision adds no column and no projection. It does not read the caller envelope or the store time.

**First store time after a second open:** after only `evt_source_1` is stored, dropping the connection and opening the file again returns the store time SQLite wrote on that first insert, decided in F-28 on 2026-11-07. `read_recorded_at` for `evt_source_1` returns that same value. This decision adds no column and no projection. It does not store `evt_source_2`. It does not read the caller envelope.

**First event time after a second open:** after only `evt_source_1` is stored, dropping the connection and opening the file again returns the event time the caller passed on that first insert, decided in F-29 on 2026-11-07. `read_occurred_at` for `evt_source_1` returns `2020-01-02T03:04:05Z`. This decision adds no column and no projection. It does not store `evt_source_2`. It does not read the store time, the session, the task, the trace text, or the contract version.

**First session after a second open:** after only `evt_source_1` is stored, dropping the connection and opening the file again returns the session the caller passed on that first insert, decided in F-30 on 2026-11-07. `read_session_id` for `evt_source_1` returns `ses_source_1`. This decision adds no column and no projection. It does not store `evt_source_2`. It does not read the store time, the event time, the task, the trace text, or the contract version.

**First task after a second open:** after only `evt_source_1` is stored, dropping the connection and opening the file again returns the task the caller passed on that first insert, decided in F-31 on 2026-11-07. `read_task_id` for `evt_source_1` returns `tsk_source_1`. This decision adds no column and no projection. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the trace text, or the contract version.

**First trace text after a second open:** after only `evt_source_1` is stored, dropping the connection and opening the file again returns the trace text the caller passed on that first insert, decided in F-32 on 2026-11-07. `read_trace_ids` for `evt_source_1` returns `["trace_before","trace_after"]`. That text is not parsed. This decision adds no column and no projection. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, or the contract version.

**First contract version after a second open:** after only `evt_source_1` is stored, dropping the connection and opening the file again returns the contract version the caller passed on that first insert, decided in F-33 on 2026-11-07. `read_contract_version` for `evt_source_1` returns `lh-fauna-0.1`. This decision adds no column and no projection. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, or the trace text.

**Second store time after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the store time SQLite wrote for `evt_source_2`, decided in F-34 on 2026-11-07. `read_recorded_at` for `evt_source_2` returns that same value. The two store times may share one UTC second, so this decision does not require them to differ. This decision adds no column and no projection. It does not read the caller envelope. It does not read the first row's store time.

**Second event time after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the event time the caller passed for `evt_source_2`, decided in F-35 on 2026-11-07. `read_occurred_at` for `evt_source_2` returns `2022-03-04T05:06:07Z`. This decision adds no column and no projection. It does not read the store time, the session, the task, the trace text, the contract version, or the first row's event time.

**Second session after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the session the caller passed for `evt_source_2`, decided in F-36 on 2026-11-07. `read_session_id` for `evt_source_2` returns `ses_source_2`. This decision adds no column and no projection. It does not read the store time, the event time, the task, the trace text, the contract version, or the first row's session.

**Second task after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the task the caller passed for `evt_source_2`, decided in F-37 on 2026-11-07. `read_task_id` for `evt_source_2` returns `tsk_source_2`. This decision adds no column and no projection. It does not read the store time, the event time, the session, the trace text, the contract version, or the first row's task.

**Second trace text after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the trace text the caller passed for `evt_source_2`, decided in F-38 on 2026-11-07. `read_trace_ids` for `evt_source_2` returns `["trace_two"]`. That text is not parsed. This decision adds no column and no projection. It does not read the store time, the event time, the session, the task, the contract version, or the first row's trace text.

**Second contract version after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the contract version the caller passed for `evt_source_2`, decided in F-39 on 2026-11-07. `read_contract_version` for `evt_source_2` returns `lh-fauna-two`. This decision adds no column and no projection. It does not read the store time, the event time, the session, the task, the trace text, or the first row's contract version.

**Repeat after a second open:** after only `evt_source_1` is stored, dropping the connection, opening the file again, and appending that same event_id returns `AlreadyStored` and leaves the body `worker started`, decided in F-40 on 2026-11-07. The repeat body `worker started again` is not stored. This decision adds no column and no projection. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, the trace text, or the contract version.

**Second repeat after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns `AlreadyStored` and leaves `body two` and `worker started`, decided in F-41 on 2026-11-07. The repeat body `body two again` is not stored. The table stays at two rows. This decision adds no column and no projection. It does not read the store time, the event time, the session, the task, the trace text, or the contract version.

**Second envelope after a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns `AlreadyStored` and leaves `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`, decided in F-42 on 2026-11-07. `evt_source_1` keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. The repeat values `2021-06-07T08:09:10Z`, `ses_repeat`, `tsk_repeat`, `["trace_repeat"]`, and `lh-fauna-repeat` are not stored. This decision adds no column and no projection. It does not read the store time.

**Second store time after a repeat on a second open:** after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns `AlreadyStored` and leaves the store time SQLite wrote for `evt_source_2`, decided in F-43 on 2026-11-07. `evt_source_1` keeps the store time SQLite wrote for that row. The two store times may share one UTC second, so this decision does not require them to differ. The repeat body `body two again` is not stored. This decision adds no column and no projection. It does not read the caller envelope.

**Revisit:** only if a measured packaging, latency, or contract failure shows the single Rust binary cannot meet NFR-14..15 or the Light Harness socket contract. Do not revisit because the prototype is written in Python.

## ADR-014 — Clean-room use of GPL prior art

**Date:** 2026-11-07  
**Status:** accepted. Owner asked to study llm_wiki and "write our own stuff".  
**Serves:** ADR-007 (Apache-2.0 core) and the PRD v3.1 prior-art section.

**Context:** [nashsu/llm_wiki](https://github.com/nashsu/llm_wiki) (GPL-3.0, read at commit `e08cfce` on 2026-11-07) implements several patterns FAUNA wants: provenance lists on derived pages, deterministic merge of provenance fields, an incremental content cache, a fixed-action review queue, and structural lint. Copying or translating GPL code into FAUNA would make FAUNA a GPL work and break ADR-007.

**Decision:** FAUNA uses GPL prior art through behaviour notes only. The notes live in [`docs/prior-art/llm-wiki.md`](docs/prior-art/llm-wiki.md), in our own words, with links to exact lines. No source code, prompt, or test is copied, translated, closely paraphrased, vendored, or linked. A session that writes the matching FAUNA code works from the notes and FAUNA's own specs, not from the llm_wiki source. A reference clone may live outside this repository; it is never added to it. FAUNA does not call a running llm_wiki.

**Not decided:** whether any adopted pattern is better than FAUNA's current design. Each adoption is its own ticket with its own acceptance test.

**Revisit:** before a commercial release that cites this lineage, get qualified legal review. This ADR is a working rule, not legal advice.

## ADR-015 — Intentions v1

**Date:** 2026-11-07  
**Status:** accepted for the v1 engine slices. Owner answers from the 2026-11-07 grill.  
**Serves:** PRD v3.1 Success 1, FR-27..30, contract case 9.

**Decision:**

- The first projection on top of `source_event` is the intention (IN) store.
- v1 makes no model call and computes no embedding. Event cues are focal words: every listed word must appear as a whole word in the event text. ADR-006's semantic channel waits until a model or embedding is approved and evaluated.
- First consumers are Light Harness and Abhishek's coding agent. Each is its own `audience`. Intentions do not cross audiences.
- A fired reminder stays in the due list until the consumer acknowledges it.
- Anyone may create a reminder. Cancel and acknowledge need a `verified` or `observed` origin. An `untrusted` cancel or acknowledgement is stored for audit and refused.
- The coding agent sees due reminders through a session-start hook and manages them through a local tool. That adapter waits on R-7.
- Planner choices inside these answers, open to objection: intention requests are source events and the intention table is rebuilt from the log; the caller supplies "now"; an intention has exactly one cue; `expires_at` applies to word cues only.

Full specification: [`docs/intentions-v1.md`](docs/intentions-v1.md).

**Addendum 2026-11-09 (owner answers after R-8):** a `verified` or `observed` origin may re-arm a fired reminder, so an early fire from untrusted text can be undone; an identical reminder that is active or finished within the last 7 days is refused as a duplicate, and active reminders are capped at 200 per principal and audience (both adjustable); focal words on a fixed list of about 150 very common English words are refused. Planner refinements from R-8 (word index, commission-error suite, measured miss and false-alarm rates, `next_due_at`, consumer idempotency) are in the spec §12. Evidence: [`docs/mechanisms/prospective-memory.md`](docs/mechanisms/prospective-memory.md).

**Addendum 2026-11-09, later (owner answers on P01):** a word intention whose `expires_at` passes before it fires is shown once in the due list as expired without its cue until a trusted acknowledgement, following the brain's handling of unfinished commitments (dossier D6 addendum); a late cue never revives it. The coding agent's typed prompts and tool output both become events that can cue word reminders; tool output is `untrusted`, and how secrets in it are kept out of the log is open under R-7.

**Addendum 2026-11-10 (owner answer on memo O-014):** the pieces that Snowball's contractions leave when event text is split (`s`, `t`, `ll`, `don`, and 21 more) are refused as focal words too, as FAUNA's own addition to the list (F-56).

**Addendum 2026-11-10, later (owner answer on memo O-017 item 6):** a dormant reminder whose `expires_at` is at or before a new create's `occurred_at` has expired without its cue. It no longer blocks that create as a duplicate, but it keeps its slot under the cap of 200 until it is acknowledged (memo D-056; F-58).

**Addendum 2026-11-13 (owner answers on R-7, memo D-060):** this changes the decision line above that the coding agent "manages them through a local tool". Every call the model makes through its tool is labelled `untrusted`, so that tool can create and list reminders and cannot acknowledge, cancel, or re-arm one (a close the model sends by running the owner's command through its shell is a different path; see the speed-bump sentence below). The owner does those, and adopts an agent-made reminder, from a terminal command labelled `verified` (a real terminal and a retyped id; no trust flag). Without Claude Code's sandbox that gate is a speed bump, because the model can run the same command through its shell; the owner trials the sandbox before any setting changes. Each audience has its own SQLite file. Tool output is stored as a redacted word set, never raw; a typed prompt as redacted text, labelled `untrusted` until lookup R-7a; an event body is at most 8192 bytes. Not decided: the Grok second opinion, the `regex` dependency, any hook in the owner's settings, and an MCP dependency. Design and proposed steps: [`docs/intentions-v1.md`](docs/intentions-v1.md) §11. Nothing is built.

**Addendum 2026-11-28 (wording of the addendum of 2026-11-13, issue #382):** "a real terminal" reads as a stronger check than the one built. The program checks `is_terminal()` on standard input and output, so any terminal device passes, as the honest limit in [`docs/intentions-v1.md`](docs/intentions-v1.md) §11 says. The decision itself is unchanged.

**Revisit:** when R-3 or a later eval shows word cues miss or over-fire on real consumer events, or when a consumer needs shared reminders across audiences.

## ADR-016 — Log order and recorded policy outcomes

**Date:** 2026-11-09  
**Status:** accepted as planner choices inside P00, open to owner objection.  
**Serves:** PRD FR-1, NFR-6; [`docs/prd/P00-foundation.md`](docs/prd/P00-foundation.md) rules 2 and 8.

**Context:** the intention spec relies on "log order" (an event cues only intentions created before it; a re-armed intention fires only on later events; rebuild replays in append order), but `source_event` has no order column. `recorded_at` has one-second resolution. SQLite's hidden row number may change on VACUUM in a table without an explicit `INTEGER PRIMARY KEY` (sqlite.org/lang_vacuum.html), and without `AUTOINCREMENT` the number of a deleted last row may be reused (sqlite.org/autoinc.html); both read live on 2026-11-09. Separately, the duplicate window, the active cap, and the common-word list are adjustable, so a rebuild that re-applied them could disagree with what happened.

**Decision:**

- `source_event` gets `seq INTEGER PRIMARY KEY AUTOINCREMENT`; `event_id` stays unique, so `ON CONFLICT(event_id) DO NOTHING` still applies. Every "before" or "after" means `seq` order. Ticket F-53, after F-46 and before F-47.
- A decision that depends on adjustable policy is recorded at ingest in an append-only outcome row keyed by `event_id`. Rebuild replays recorded outcomes and never re-decides. The first such table is `intention_outcome` (F-55; part of F-52 until the 2026-11-09 split).

**Revisit:** if a second writer process is ever allowed (NFR-10), check that `seq` order still matches commit order.

**Addendum 2026-11-13 (F-51.1):** `open_shared` lets more than one process write a file. `seq` order still matches commit order: SQLite runs one write transaction at a time, and every writing call (`append_source_event`, `intend`, the three request calls, `rebuild_intentions`) starts its transaction with a write, so a row's `seq` is given while the write lock is held. The test `two_shared_connections_in_two_threads_lose_no_write` replays a log that two connections wrote in turn, with every round started together, and gets the live rows. A later call that reads before it writes inside one transaction would get `SQLITE_BUSY` at once, without waiting for the busy timeout, when another connection wrote in between (SQLite's `SQLITE_BUSY_SNAPSHOT` in WAL mode); it must take the write lock first.

**Addendum 2026-12-05 (decided before F-64, which builds it; the owner's answer of 2026-12-02, memo D-084 item 2: every fire is recorded in the log and replayed; redo plan rule 9, [`docs/engine-redo-plan.md`](docs/engine-redo-plan.md) section 9.4):** This addendum goes in before the code, so the decision is on `main` before F-64 is built (its ticket is in [`docs/steps.md`](docs/steps.md)). Until F-64 merges, the engine works as *Context* says.

*Context.* The text rules that turn a cue word and an event's text into match keys (compose to NFC, split at every character that is not a letter or digit, fold) are adjustable policy in this ADR's sense: the fold changed in F-60 and the composition in F-61, and a word fire depends on them (F-52 and F-56 changed only the cue-word lists, which decide which creates are refused, not how text is matched). A word fire is not recorded in the log: `rebuild_intentions` runs the word match again on every stored event under the build that runs it, so after a rule change a rebuild can set back to `dormant` a reminder the owner has already been shown, or fire one that never fired live. A probe on a scratch copy of `381c698` showed it: a cue `foo` fired live on `foo-bar is ready`; a build whose split keeps `-` rebuilt the same file and left the reminder `dormant`. The same probe on a scratch build of F-64's ticket kept it `fired`.

*Decision.*

1. **A word fire is a decision recorded at ingest.** When `append_source_event` stores an event and fires a reminder, it writes one row to the append-only log table `intention_fire` (the firing event's id and the reminder's id), in the same transaction as the event and the reminder's state change. If that row cannot be written, the event is not stored and nothing fires.
2. **The rebuild replays recorded fires and runs no word match on a stored event.** At each stored event that is not an `intention.` kind, in `seq` order, it applies that event's recorded fires. A recorded fire must name a `dormant` word reminder of the event's own principal and audience at that point of the replay; otherwise the rebuild stops on that event (`Unreplayable`) and changes nothing, as for any other row it cannot replay.
3. **Only a re-arm or a delete takes a fire back; a rebuild never does.** A later accepted, trusted re-arm (ADR-015, addendum of 2026-11-09) sets the reminder `dormant` again. A delete of the firing event (the delete step, registered as F-51.8f) removes that event's fire rows and rebuilds the projection, all in the same transaction, so the reminder becomes `dormant` again, or stays fired by a later remaining event that has its own fire row. A change to the text rules, a rebuild, or a later version of the program never takes a fire back. *(The delete rule was Claude's default of 2026-12-05, memo D-087 item 2; the owner confirmed it on 2026-12-06, memo D-088.)*
4. **A fire row is removed only with its event.** Nothing else deletes or rewrites a row of `intention_fire`. A row that outlived its event would attach to a later event stored under the same id: on a scratch build of F-64's ticket, the same id with the same text then failed to store (`UNIQUE constraint failed: intention_fire...`), and the same id with other text made the rebuild differ from the live rows. Removing the rows without rebuilding is not enough either: on a scratch build of F-64's ticket, when the same id was stored again before any rebuild, the re-stored event fired nothing (the reminder was still `fired`), the live reminder named an event with no fire row, and every later rebuild refused the file (decision 6). So a delete rebuilds the projection in its own transaction (decision 3).
5. **Text rules apply forward only.** They apply to a new event, against the keys of the reminders open at that moment. So the program never needs to keep an old version of the text rules to rebuild a file.
6. **A rebuild never takes back a fire it cannot replay.** The rebuild still starts its transaction with a write, as the addendum of 2026-11-13 requires of every writing call: it empties `intention_word` first, so another writer makes it wait, not fail. Then, before it empties `intention`, it checks that every fire the live rows hold (an intention whose `fired_by_event_id` names a stored event) has its fire row. If one has none, which is what a file written by a build before F-64 holds, and what a build before F-64 leaves when it appends to a newer file, the rebuild stops with `Unreplayable` naming that event and changes nothing (the rollback puts `intention_word` back). On a scratch build of F-64's ticket without that check, a rebuild of such a file returned success and set every fired reminder back to `dormant` (the due list went from 2 items to 0, closed reminders lost their trigger, and the next cue fired one of them a second time). Carrying such a file forward (writing its fire rows once from its live rows) belongs to the file stamp (redo plan step 3), which can do it exactly once; until then such a file is not rebuilt (*owner question Q1 in F-64*).

*What this changes in the specification.* [`docs/intentions-v1.md`](docs/intentions-v1.md) §9 says that the rebuild runs the word match on every other event, that it matches with the fold of the build that runs it (F-60), and that a rebuild of a file stored before F-61 can leave a fired reminder `dormant`. F-64's docs commit replaces those sentences.

*Not decided here.* The file stamp and its one-time carry-forward (redo plan step 3); one versioned module for the text rules, and match keys made again from the cue words as given under the rules of the day (rule 10, steps 4 and 5); the `check` command, which would list a fire row whose event is not in the log or is an `intention.` kind (the rebuild never visits such a row, so it has no effect); and erasure beyond the delete step (P08), which follows decision 4. Nor how a reminder that has fire rows is removed while its firing events stay: decision 4 removes a fire row only with its event, and a reminder gone from the live rows while its fire row stays makes the rebuild stop on that row, so P08 and the delete step decide it.

**Revisit (this addendum only; ADR-016's own revisit line above still holds):** when P08 (erasure) is planned, or when a second kind of event-driven decision is added (it gets its own recorded row, not a re-run).

**Addendum 2026-12-05, second (decided before F-65, which builds it; the owner's answers of 2026-12-02 on the redo plan, memo D-084 item 12, which put "cue words as given" second, after recorded fires; redo plan rule 1, [`docs/engine-redo-plan.md`](docs/engine-redo-plan.md) section 2 and section 9.6 row 3):** This addendum goes in before the code, so the decision is on `main` before F-65 is built (its ticket is in [`docs/steps.md`](docs/steps.md)). Until F-65 merges, the engine works as *Context* says.

*Context.* A cue word is stored only folded: `Staging`, `DEPLOY` and `OAuth2Token` are stored as `staging deploy oauth2token` in `intention_spec`, and on a scratch copy of `381c698` none of the three spellings was anywhere in the file's bytes. So a later change to the text rules cannot make a cue's key again from what the caller gave: the log does not hold it ([`PRD.md`](PRD.md) §4.0, "Cue words are kept only in their folded form"). The addendum above makes the log keep what was decided for fires; this one makes it keep what was given for cues.

*Decision.*

1. **The cue words as given are a log row.** A create with a word cue stores, beside the folded words in `intention_spec`, the words as the caller gave them in the append-only log table `intention_words_given` (the create's event id and the words, joined with single spaces): of the given words that compose and fold to one word, the first as given, in the same order as the folded words, so the n-th given word composes and folds to the n-th folded word. The row is written in the create's transaction, for an accepted and for a refused create alike; a malformed create, a time cue and a repeat of a stored event id write none. The rebuild does not write or change it. *(Keeping the first spelling is the planner's default; owner question Q3 in F-65, which the owner may override.)*
2. **The engine does not redact cue words; the caller does, before `intend`.** As for event bodies (F-51.3). The rule for the one caller with a ticket is F-51.11's (registered 2026-12-04, not built): the coding agent's create path (F-51.9) passes each cue word as given through `redact` and refuses the create, storing nothing, when redaction changes the word or cannot check it (`Withheld`). A planned revision of F-51.9, which absorbs F-51.11, widens the check to every form a cue word can take on its way into the file (each word and all the words joined, each as given, in NFC, and in NFC upper and lower case). Its limit, stated and not fixed: a letters-and-digits word can match only two of `redact`'s rules (an AWS access key id, and the `AIza` form of a Google API key), so a secret of any other shape passes, as FR-23 says. That is today, and per word: once F-51.12 is built, its proposed `bearer-token` rule matches two cue words joined with a space (`Bearer` and a token of 20 or more letters and digits), which a per-word check does not see, and the row keeps the words joined with a space; the folded copy has the same gap. The planned revision of F-51.9 checks the words joined without a space, which that rule does not match either. Once F-65 is built, a cue word holding a secret of an unlisted shape is kept exactly as given, where before it was kept only lowercased; the lowercased copy was already most of the secret, but the exact copy is all of it. Any later caller of `intend` (Light Harness included) must carry the same check, and its ticket says so. *(Owner question Q2 in F-65, whose default this is; the other choice is for `intend` itself to refuse such a word as well.)*
3. **Nothing reads the words as given yet.** Making the match keys again from them (rule 10) waits for one versioned module of text rules (redo plan step 4). The table holds only the create's event id, so a reader that works per principal and audience joins it to `source_event` (or to `intention_spec` and then `source_event`) for the pair. A create stored before F-65 has no row, and the spelling it was given is not in the file, so nothing can restore it: it keeps only its folded words, and the first reader treats a missing row as "only the folded form is known". *(Owner question Q1 in F-65: the default writes no row for such a create.)*
4. **A row of `intention_words_given` is removed only with its create, in the same transaction.** Nothing else deletes or rewrites it. A row that outlived its create would block that event id: a word create stored again under it would fail to store (`UNIQUE constraint failed: intention_words_given.event_id`), and the old words as given would stay in the file. The delete step (F-51.8f, registered) deletes only recorded `coding.*` events, never a create, so it does not touch this table.

*Not decided here.* The versioned text rules and the keys made again from these words (rule 10, steps 4 and 5); the file stamp (redo plan step 3); when and how a create is removed under erasure (P08), which removes its row with it (decision 4); and showing the given form anywhere (the due page, `get`).

**Revisit (this addendum only):** when redo plan step 4 first reads `intention_words_given`, or when P08 (erasure) is planned.

**Note 2026-12-06 to this addendum (the owner's answers to F-65's three questions, memo D-088):** decisions 1 to 3 above were written for the planner's defaults of F-65's questions Q1 to Q3. The owner answered on 2026-12-06, and F-65's ticket was revised before any code to build these answers. The text above stays as it was decided on 2026-12-05; where this note differs, this note holds.
- **Which spellings are kept (decision 1, Q3): every word as given, in the order given.** Still one row per create, the words joined with single spaces, but repeats and other spellings of one word are kept too (`Deploy deploy DEPLOY`), so the given words no longer line up one to one with the folded words; folding each and keeping each folded word once, in first-seen order, gives the folded words. A word cue may list at most 5 words, repeats included (the owner asked for a limit; the number 5 is the planner's, F-65 planner choice 3); a longer list is refused (`Invalid("words: list at most 5 words")`) and nothing is stored. This refuses some creates accepted before (6 or more words that fold to at most 5).
- **Who checks cue words (decision 2, Q2): the caller and the engine.** The caller still checks each cue word with `redact` before `intend` (F-51.11's rule, for F-51.9's create path). `intend` itself also refuses a create whose cue word `redact` changes or cannot check, either as given or folded and upper-cased (the folded upper-case form is the planner's, F-65 planner choice 4) (`Invalid("words: a word has the form of a secret or could not be checked")`), and stores nothing. So a caller that forgets is still covered for the two listed shapes a word can take (decision 2), written exactly, and for the AWS key-id shape in any letter case, with a dotted capital I, or with other letters that fold or upper-case into A to Z (a Kelvin sign, a long s, a dotless i, `ß`). That rule has no word edges, so an ordinary word holding `asia` or `akia` in any letter case followed by 12 or more letters or digits is refused too (`AsiaPacificRegion`). Still passing, and then kept exactly as given: an `AIza` key with its prefix in another letter case, a key id with a combining mark that counts as a letter or with full-width letters, a key split over two cue words, two words that take a listed shape only together (decision 2's `bearer-token` case), and any unlisted shape.
- **Creates stored before F-65 (decision 3, Q1): no row**, the default, confirmed.
- Decision 4 is unchanged.
- **A read-only file written by a build before F-65** no longer opens after it (F-65 adds its table at `open`, a write); the owner accepts this as a known limit, with no fix step.

---

*ADR-001 familiarity/time-to-evidence scoring remains historical. TECH-PRD 1.6 records the production stack; remaining Python-centric TechPRD sections describe eval tooling or the later server profile until rewritten.*
