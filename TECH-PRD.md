# FAUNA — Technical PRD (Engineering Specification v1)

| | |
|---|---|
| **Version** | TechPRD 1.6 · November 2026 |
| **Supersedes** | Nothing. Complements [`PRD.md`](PRD.md) (product requirements) and [`TRIAGE.md`](TRIAGE.md) (verdict: CONDITIONAL GO, gate = buyer interviews only). |
| **Inputs** | Waves 1–6 research, platform audit, MVP prototype learnings (`mvp/`, frozen as reference) |
| **Audience** | The engineer building this. Every section opens with the hard questions I asked myself first — including where my evidence is thin. |

---

## 0. Stack at a glance (the "which tech" answer, upfront)

Production architecture is **one Rust FAUNA binary** (ADR-013). Prototype/docs language percentages do not decide the stack. Python and TypeScript are boundary/eval languages, not extra memory services. Sections below that still name FastAPI, Alembic, or numpy describe evaluation tooling or a later server profile until rewritten.

| Layer | Choice | One-line why |
|---|---|---|
| Production runtime | **Rust** (Tokio, Serde, tracing; Axum where HTTP is appropriate) | One engine for memory, retrieval, consolidation, storage, governance, sidecar, MCP |
| Local storage | SQLite schema/migrations/queries inside the Rust core | Embedded source of truth; SQL is not a second service |
| SQLite access | rusqlite 0.41.1, bundled, in `engine/` (F-10). SQLx is not a dependency | One access layer |
| Vector index | sqlite-vec only after retrieval evaluation justifies it | Optional; not an initial dependency [RESEARCH R-3] |
| Clients | TypeScript `MemoryPort` / SDK; ordinary typed HTTP/client | Pi and agent integration; no TypeScript retrieval service |
| Research/eval | Python SDK, pytest, embedding experiments | Algorithms prove out here; only proven ones enter Rust |
| Contracts | JSON Schema / OpenAPI | Prevent silent drift across Rust, TypeScript, Python |
| MCP | Adapter on the Rust core; TS/Python agents are clients | One server, many clients |
| Server storage (later D6) | Postgres remains the standalone-server direction | Gated on buyer demand [RESEARCH R-1]; not a second language runtime |
| Embeddings | `bge-small-en-v1.5` local default when enabled; external APIs opt-in | Unchanged policy; production path must not require a Python service |
| Keyword search | Engine-native FTS in the chosen SQL engine; MVP BM25 is not production | Unchanged |
| Must not | Separate Python/TS memory services; Go; Java/C#; C++; vector/graph DB before benchmarks | Avoid several systems to package and secure |

---

## 1. What we're building (scoped by triage, not by enthusiasm)

A memory layer whose **beachhead is the intention store** and whose **moat is provable forgetting**, per Triage #2/#2b: trace log → typed stores (E, S, IN, AR live; ID/SP/SH deferred with triggers) → salience-gated writes → async lifecycle engine → hybrid retrieval → governance.

**In scope v1:** capture/write-gate, E/S/IN/AR stores, sleep-cycle consolidation, dual-route retrieval, erasure receipts, redaction, tenant isolation, REST + MCP, eval harness.
**Out of scope v1 (defer list §13):** ID/SP/SH stores, stigmergy, spatial maps, neural parametric memory, dream replay (flagged experimental only), UI console.

---

## 2. Self-critique protocol

Every major section starts with `### Tough questions` — the objections a skeptical staff engineer would raise, answered bluntly, including admissions where the honest answer is "unknown" or "MVP was wrong." Three admissions upfront:

1. **MVP's hand-rolled BM25 and O(n) familiarity scan are prototype code.** Production familiarity check = vector top-1 distance threshold (ANN), not full-table Jaccard.
2. **MVP had no delivery story for fired intentions.** Matching at `observe()` only works if the agent is the writer. Real design in §5.3 — this was a hole, not a feature.
3. **MVP had zero auth, single process, no migrations.** Fine for a demo; all three are T0 exit criteria here.

---

## 3. System context

```
 Agents (Claude Code, custom, Vapi-style)          Humans/Admins
      │ MCP │ REST/SDK                                  │ console API (read-mostly)
      ▼                                                 ▼
┌─────────────────────────── FAUNA Service ──────────────────────┐
│ auth/tenant middleware → rate limits                           │
│ hot path:   observe() → gate → stores → trigger match → reply  │
│ read path:  search router → FTS + ANN + PPR → fuse → respond   │
│ workers:    sleep-cycle jobs (SKIP LOCKED queue)               │
│ delivery:   intention webhooks + /due polling + dead-letter    │
│ governance: redaction pre-persist · taint quarantine · audit   │
└──────────────┬─────────────────────────────────────────────────┘
               ▼
   Postgres 16 (rows, vecs, FTS, edges, jobs, audit)
        or embedded profile: sqlite (+FTS5, sqlite-vec) for local mode
```

### Tough questions
- **Why not split services (separate vector DB, graph DB, queue)?** Because wave-3 evidence says quality lives in the write path, not infra exoticness; every extra system adds a consistency problem between projections. One Postgres keeps invalidation transactional across rows/vectors/jobs. Split when numbers force it (§8 capacity triggers).
- **Embedded AND server profiles — maintenance trap?** Real risk. Mitigation: portable SQL subset (no PL/pgSQL in hot paths), repository layer owns dialect differences, CI runs the full suite against both profiles. If divergence cost exceeds ~15% of velocity by T2, cut embedded to "E/S/IN read-write, no AR receipts" scope instead of maintaining parity everywhere.

---

## 4. Technology decisions (options considered, decision, cost)

### D1 — Language & runtime
**Options:** Python-only production / TypeScript production retrieval / Rust core + polyglot SDKs / extra Go/Java/C++ modules.
**Decision:** ADR-013 — one Rust production FAUNA runtime; TypeScript and Python only at client and evaluation boundaries. ADR-001's Python-through-T2 scoring is historical: it described prototype/docs, not production architecture.
**Tough questions:** *Does this delay buyer-interview evidence?* The frozen Python MVP and Python eval harness remain for research; they are not a production service. *Two Rust binaries?* Yes, on purpose: Light Harness Rust owns authority; FAUNA Rust owns memory. Do not merge them. *SQLx or rusqlite?* Prototype chooses one.
**Consequence accepted:** production code is a Rust implementation, not a promotion of `mvp/`. Extra language runtimes are forbidden until this ADR is explicitly revisited.

### D2 — Storage: dual-profile Postgres/sqlite
**Decision:** Repository pattern over portable SQL; Postgres for any multi-tenant deployment, sqlite for local-first.
**Tough questions:** *Why not just Postgres-only?* Your own usage is local agents; zero-infra mode is adoption oxygen (sqlite-vec/Letta precedent). *RLS in sqlite?* Doesn't exist — embedded profile is single-tenant by definition; tenant column still present so upgrade path is a dump-and-load.
**Cost accepted:** two test matrices; mitigated by shared suite (§10).

### D3 — Vector search & embeddings
**Decision:** pgvector HNSW (m=16, ef_search=64 start) server-side; sqlite-vec embedded; `bge-small-en-v1.5` 384d cosine default; adapter interface `EmbeddingModel.embed(texts)->np.ndarray`; model name+dims stamped per collection; background re-embed job on upgrade with dual-read transition window.
**Tough questions:** *Do embeddings even matter, since wave-3 shows consolidation policy drives benchmarks more than vectors?* They matter less than vendors claim — that's exactly why they're a pluggable detail, not the architecture. *Why not text-embedding-3-large by default?* Cost per write-event at 2M events/day (§8) makes large-model-default a budget leak; small-local wins the default, large stays an option flag.
**Failure modes:** dimension mismatch on model switch → collection-scoped dims make it structurally impossible; embedding service down → degrade to FTS-only retrieval (documented degraded mode), never block writes.

### D4 — Keyword index: delete my BM25
**Decision:** Postgres generated `tsvector` column + GIN; sqlite FTS5 virtual table. BM25 ranking via `ts_rank_cd`.
**Admission:** MVP BM25 existed to avoid dependencies, not because it was good. It lacks IDF tuning, positions, language handling. Engine-native wins outright.

### D5 — Graph & Personalized PageRank
**Decision:** edges as rows `(src_id, dst_id, type, weight, valid_at, invalid_at)`; retrieval extracts k-hop subgraph (≤50k nodes, ≤200k edges budget) → CSR → power-iteration PPR (≤20 iterations, damping .85) via scipy sparse.
**Tough questions:** *Isn't this reinventing Apache Age / Neo4j?* Partly — deliberately. At beachhead scale (entity graphs per tenant ≪1M edges) a query-scoped PPR beats operating a graph database, and bi-temporal invalidation stays plain SQL. Trigger to revisit: p95 PPR >100ms or active edges >10M.
**Honest limit:** global PageRank metrics (centrality for merge decisions) will be approximate; acceptable for v1.

### D6 — LLM adapter for extraction/merge
**Decision:** LiteLLM client (your existing proxy), model pinned per env (`FAUNA_LLM=litellm/gpt-4o-mini` class), used ONLY in sleep-cycle workers; heuristic fallback extractor when LLM unavailable/unbudgeted → episodes stay raw-E (degraded but correct).
**Tough questions:** *What does extraction hallucination do to the fact graph?* Poisoned facts are the worst failure (wave-3D). Controls: extraction outputs must cite source trace_ids; uncited extractions rejected; taint propagation marks LLM-derived facts `source_trust='observed'` max, never 'verified'; quarantine review for contradictions introduced without source.
*Cost control?* Per-tenant daily token budget in config; exceeded → consolidation skips promotion, logs metric `consolidation_budget_exhausted`.

### D7 — Workers & queue
**Decision:** `jobs(id, type, payload_json, run_after, locked_at, attempts, last_error)`; claim via `UPDATE ... WHERE id IN (SELECT id ... FOR UPDATE SKIP LOCKED) RETURNING *`; asyncio workers (asyncpg); attempts>5 → `jobs_dead` + alert metric.
Job types: `consolidate.extract`, `consolidate.merge`, `decay.sweep`, `intentions.expire`, `embed.backfill`, `audit.roll`.

### D8 — API surface
REST (OpenAPI auto) + MCP tools mirroring: `observe`, `search`, `intend`, `list_intentions`, `erase`, `get_memory`. SDK = thin generated client. CLI for ops (`faunactl erase --subject ... --receipt-out file.json`).

### D9 — Auth & tenancy
API keys: `fk_live_<24hex>`; stored sha256-hashed with 8-char prefix lookup column; key→tenant binding; every request sets `SET LOCAL app.tenant_id` inside the transaction (RLS policies on ALL tenant tables: `tenant_id = current_setting('app.tenant_id')`). Cross-tenant denial has dedicated adversarial tests (Pilferage-lite). JWT/OIDC SSO: T3, not before.

### D10 — Observability
OTel spans on hot path segments (gate, embed, match, fuse); metrics from wave-3D list: `hit_rate_k`, `wrong_recall_userflag_total`, `per_turn_tokens`, `fact_invalidation_total`, `intentions_fired_total{channel}`, `intention_delivery_failures`, `consolidation_lag_seconds`, `cost_per_retained_fact_usd` (derived), `poison_quarantine_total`. Alert rules: per-turn token growth >5% baseline; wrong-recall spike; delivery-failure ratio >1%.

---

## 5. Component specifications

### 5.1 Capture & write gate
Interface: `observe(tenant, session, text, kind, source_trust, now) -> ObserveResult`
Pipeline steps (each an OTel span): redact → embed (bg-optional, see below) → novelty probe (ANN top-1 cosine distance < τ_familiar=0.15 → familiar) → salience score → route {E,S,AR} → fact extraction (regex fast-path + worker LLM deep-path) → contradiction invalidation (SQL, inline — it's one indexed lookup, keep it synchronous like MVP but on indexes now) → trigger match (IN) → risk prefilter response block.
Embeddings written synchronously by default in server mode (adds ~10–20ms local model), async-with-backfill in low-power embedded mode.
**Tough questions:** *Inline invalidation vs worker?* Kept inline: correctness bug class "two live contradicting facts" is worse than 5ms latency; indexed subject+predicate lookup is cheap. *Redaction false positives destroying content?* Typed placeholders preserve structure; original retained ONLY in encrypted raw-trace blob w/ retention policy, never in projections.

### 5.2 Stores & schema (v1 DDL core)

```sql
CREATE TABLE memories (
  mem_id TEXT PRIMARY KEY,            -- mem_<ulid>
  tenant TEXT NOT NULL REFERENCES tenants,
  store TEXT NOT NULL CHECK (store IN ('E','S','IN','AR')),
  content TEXT NOT NULL,
  content_digest CHAR(64) NOT NULL,   -- sha256(canonical content), for receipts
  subject TEXT, predicate TEXT, object TEXT,
  embedding vector(384),
  tsv tsvector GENERATED ALWAYS AS (to_tsvector('simple', content)) STORED,
  event_time TIMESTAMPTZ NOT NULL,
  surprise REAL, importance REAL, affect REAL, salience REAL,
  decay_class TEXT CHECK (decay_class IN ('ephemeral','task_specific','factual','permanent')),
  half_life_h REAL NOT NULL,
  pinned BOOLEAN DEFAULT false,
  status TEXT DEFAULT '',             -- IN: dormant|fired|expired|cancelled
  fired_at TIMESTAMPTZ,
  reinforced_at TIMESTAMPTZ[],
  source_trust TEXT CHECK (source_trust IN ('verified','observed','untrusted')),
  experience_depth INT DEFAULT 1,
  taint TEXT[] DEFAULT '{}',
  confidence REAL NOT NULL,
  schema_version INT NOT NULL DEFAULT 1,
  valid_at TIMESTAMPTZ NOT NULL,
  invalid_at TIMESTAMPTZ, superseded_by TEXT,
  trace_ids BIGINT[] NOT NULL
);
CREATE INDEX ON memories USING hnsw (embedding vector_cosine_ops);
CREATE INDEX ON memories USING gin (tsv);
CREATE INDEX ON memories (tenant, store) WHERE invalid_at IS NULL;
-- edges (D5), triggers, events(trace log), jobs, audit_ledger, receipts, keys, redaction_maps:
-- full DDL in repo /db/migrations/0001_init.sql (Alembic-managed)
```

Record JSON (API shape) = PRD §8 minus deferred fields; unknown fields preserved in `meta JSONB` for forward-compat.

### 5.3 Intentions runtime (the hard part — designed properly this time)
**2026-11-07:** the local v1 Rust engine follows [`docs/intentions-v1.md`](docs/intentions-v1.md) (ADR-015): pull delivery only, focal words only, no webhooks, and no semantic triggers. The text below describes the later server profile.
States: dormant → fired | expired | cancelled. Firing paths:
1. **Write-time match** (writer==agent): same as MVP, now with semantic triggers: trigger stored as terms + embedding; match = lexical hit OR cosine(trigger_emb, event_emb) ≥ 0.82 (tunable per tenant).
2. **Push delivery:** tenant registers webhook URL (per-key config). On fire: POST `{intention, matched_event_trace_id, idempotency_key}`; retries exp backoff 1m→2h; >24h undelivered → dead-letter + metric + visible status `fired_undelivered`.
3. **Pull delivery:** `GET /v1/intentions/due` (idempotent cursor) for agents that can't receive webhooks — covers local/Claude-Code style use.
4. **Time-based:** scheduler sweep job every minute → due → delivered via 2 or 3.
Spam control: max 1 firing per intention; dedupe window per (intention, matched-term) configurable default 1h.
**Tough question:** *Is this a scheduler? No — deliberate boundary.* Time-based scheduling exists (cron-like), but the product surface is memory-integrated condition→commitment tracking; platforms' schedulers (audit: OpenAI/Gemini) are time-only and disjoint from memory. That disjointness IS the audited gap.

### 5.4 Sleep-cycle consolidation engine
Jobs per tenant, idle-triggered (no writes for N min) + nightly cap: extract (LLM, cited) → merge/entity-resolution (exact+ANN alias match; conflicts → recency-wins-WITH-invalidation, old kept) → promote (schema-consistent → S within cycle, FR-11) → reflect (cluster ≥5 related episodes → synthesized note, retrievable, provenance=synthesized) → decay sweep (recompute effective scores; reinforcement already applied at read) → expire intentions → dream (OFF by default; experimental flag).
Idempotency: every job keyed by (input_hash, type); re-run safe.
Budgets: tokens/day cap; wall-clock slice cap; both observable.

### 5.5 Retrieval router
`search(tenant, q, filters) -> {results[], warnings[], debug{}}`
Channels: risk prefilter (pinned AR, always first, non-ranking) → parallel FTS (ts_rank_cd) + ANN (HNSW ef_search=64) + PPR seed-by-entity-hit (if query entities resolve) → Reciprocal Rank Fusion → apply authority × recency-decay × salience × confidence-as-metadata → top-k with per-item `confidence` field separate (FR-53).
Reconsolidation hook (FR-14): if top result contradicts a newer validated fact, response carries `conflict` block; caller may POST correction which opens labile update (versioned, lineage kept).

### 5.6 Erasure & verifiable receipts
Flow: resolve subject → collect candidate ids (content/subject/entities/triggers/events) → compute per-record digest (already stored `content_digest`) → DELETE across projections in ONE transaction → append receipt entry to hash-chained `audit_ledger`: `entry = {prev_hash, receipt:{erasure_id, tenant, subject_class_only?, items:[{mem_id,digest}], completed_at}}`, chain head signed (ed25519; key via env/KMS).
Receipt exposes item digests + count + chain position — NOT contents.
**Tough questions:** *Is a signed receipt "proof"? To whom?* Honest limit: it proves what WE erased and when, tamper-evident thereafter; it cannot prove negative (nothing hidden elsewhere) to a hostile auditor — that requires transparency logs we won't build in v1. Marketing must not overclaim ("tamper-evident receipt", not "cryptographic proof of deletion").
*Residual in backups?* Documented: PITR backups retain data until rotation (default 30d); receipts note backup-window caveat. Compliance copy states it plainly.

### 5.7 Governance pipeline
Order on write: PII redact (regex+denylist v1; Presidio optional extra) BEFORE embedding/digest → taint check (source_trust=='untrusted' → memory stored but `quarantined=true`, excluded from retrieval unless explicitly searched by admin) → audit ledger entry (append-only, hash-chained same ledger as receipts).

---

## 6. Data flows (sequence sketches)

**Observe (hot):** validate key → set tenant GUC → redact → insert event (trace log commit) → gate scoring (novelty ANN probe + heuristics) → insert memory row (+embedding) → inline contradiction check → trigger match → build response (warnings, fired intentions, stored meta) → enqueue follow-ups (extract if salient). Budget: p95 ≤ 120ms excluding embedding; ≤250ms with local embedding.

**Sleep cycle:** idle detector → enqueue extract jobs batch → workers pull SKIP LOCKED → LLM cite-required extraction → merge/promote → metrics → reschedule.

**Intention fire:** match → mark fired (single UPDATE ... WHERE status='dormant' guard = race-safe) → deliver push/pull → retry/dead-letter.

**Erase:** see 5.6. Verified by property test: for ANY subject string, post-erase search returns empty and residual scan returns empty (hypothesis-generated adversarial subjects incl. unicode/like-metachars).

---

## 7. Performance budgets & capacity model [estimated — method shown]

Assume design point: 1,000 active tenants × 200 events/day = **200k events/day**, 5% become semantic facts, working set 50M memories total, largest tenant 5M.

| Path | Budget | Basis |
|---|---|---|
| observe (server, local embed) | p95 ≤ 250ms | embed ~15ms + inserts ~10ms + ANN novelty ~20ms |
| observe (external embed API) | p95 ≤ 600ms | network bound; async-backfill mode available |
| search fused | p95 ≤ 150ms warm @1M vec/tenant | HNSW ~10–30ms + FTS ~10ms + fuse in-proc |
| PPR channel (when triggered) | p95 ≤ 400ms | subgraph caps (§D5) |
| consolidation lag | p90 < 30min after idle trigger | queue depth alarms at 2× |
| tokens/turn (context assembly) | flat ±5% from p50 baseline as store grows 100× (NFR-9 alarm) | wave-3D leading indicator |
| consolidation LLM spend | ≈ 200k ev/day ×5% salient ×~800 tok ≈ 80M tok/day ≈ **$12–40/day** blended cheap tier [estimated] | method: call count × avg tokens × LiteLLM price sheet |
| storage | ~1.5KB/row avg incl. vec int8-flattened? (v1 float32: ~5KB) → 50M ≈ 250GB [estimated] | pgvector float32 384d = 1.5KB + text |

Capacity triggers to change shape: >10M active edges (→Apache Age), >100M vec/tenant total (→DiskANN/partitioning), queue depth sustained >10k (→more workers/shards).

---

## 8. Security threat model (controls ↔ FRs)

| Threat (wave-3 evidence) | Control |
|---|---|
| Persistent memory poisoning (~50% attack success literature) | citation-required extraction; untrusted→quarantine; taint propagation; poison-quarantine metric + anomaly alert on contradiction bursts |
| Cross-tenant bleed | RLS GUC per transaction; Pilferage-lite adversarial tests in CI; no cross-tenant ANN index sharing |
| Embedding inversion (~92% short-input) | vectors treated as sensitive: encrypted at rest, excluded from logs, erasure deletes them |
| Prompt injection via stored memory into agent | retrieved blocks carry provenance + trust labels; untrusted quarantined out of default retrieval (FR-38..40 asymmetry) |
| Key compromise | hashed keys, prefix lookup, per-key scopes, revocation immediate |
| Erasure non-compliance | cascade tx + receipt chain + residual property tests + backup-window disclosure |

---

## 9. Testing & evaluation strategy

1. **Unit/integration:** ≥85% coverage target on core pkg; BOTH storage profiles run the same suite in CI (matrix).
2. **Property tests (hypothesis):** erasure completeness (arbitrary subjects); invalidation-never-deletes; receipt chain integrity under random operation interleavings.
3. **Bio-suites** (pytest markers, from waves/6): prospective(fired-rate ≥95%), aversion(one-shot persistence + latent inhibition), doorway(session flush), renewal(safety-record re-exposure), flashbulb(confidence≠score), hibernation-lite(degraded-mode retrieval under budget cut).
4. **Benchmark rigs (disclosed per wave-3 lesson):** LongMemEval-S runner script + committed config (model, judge prompt, k, versions); nightly run vs pinned baselines (raw-RAG, Graphiti). Results published with per-question output files. LoCoMo optional secondary, never headline (judge-sensitive).
5. **Load:** k6 scripts for observe/search at design point; soak 24h checking token-flatness alarm.
6. **Attack sims:** poisoning reuse-rate harness target ≤5%; cross-tenant probe suite.

CI gates: PR green on 1–3; nightly 4–5 block release branch; release checklist includes disclosed-eval bundle generation.

---

## 10. Repo layout & packaging

```
fauna-memory/
├── PRD.md TRIAGE.md TECH-PRD.md README.md waves/
├── mvp/                  # frozen reference prototype (kept, clearly marked)
└── src/faunamem/
    ├── core/       # gate, stores, intentions, consolidation, erasure (pure, db-agnostic ports)
    ├── adapters/   # postgres/ (asyncpg+pgvector), sqlite/ , embeddings/(local,openai), llm/(litellm,heuristic)
    ├── api/        # FastAPI app, auth middleware
    ├── mcp_server/ # official SDK wrapper
    ├── evals/      # runners: lme_s/, bio/, attack/
    └── db/migrations/
```
Ports/adapters split is what makes the dual-profile promise testable instead of aspirational. Versioning: SemVer; breaking schema changes bump `schema_version` + backfill job.

---

## 11. Milestones — technical exit criteria (triage-sequenced)

| Phase | Weeks | Scope | Exit criteria (measurable) |
|---|---|---|---|
| **T0 Foundations** | 1–2 | repo/CI matrix, migrations, auth keys+RLS, trace log, E/S writes, redact stub, FTS+ANN retrieval behind router | suite green on BOTH profiles; p95 observe ≤250ms @1k rps burst; cross-tenant probe passes |
| **T1 Beachhead** | 3–5 | IN store prod (semantic triggers, webhook+pull delivery, dedupe, dead-letter), receipts crypto chain, MCP server | Prospective Test ≥95%; receipt verification property test green; MCP e2e from Claude Code session; K5 monitor armed |
| **T2 Lifecycle** | 6–9 | sleep-cycle workers, cite-required extraction, merge/promote, reflect, PPR channel, LongMemEval harness published | LME-S ≥60 like-for-like (disclosed rig) vs Graphiti baseline; poison-reuse ≤5%; consolidation lag p90 <30min |
| **T3 Compliance+Scale** | 10–14 | residency namespaces, quantization, partition plan, SOC2 groundwork, hibernation degraded-mode | Hibernation ≥90%@50% budget; receipts external-audit walkthrough doc; load soak clean 24h |

Buyer-interview panel runs parallel to T0–T1 (zero dev dependency); its result still GOVERNS continuation past T2 per TRIAGE kill criteria.

---

## 12. Risks & honest unknowns

| Risk | Likelihood | Mitigation / early-warning |
|---|---|---|
| LLM extraction quality silently degrades fact graph | Med | citation enforcement, sampled human review queue (n=50/wk), invalidation-burst alerts |
| Dual-profile divergence eats velocity | Med-High | shared suite from day 1; cut-rule defined (§3 tough-Q) |
| PPR latency at tenant scale | Low-Med | subgraph caps now; Age trigger defined |
| Intention notification spam trains users to ignore | Med | dedupe windows, per-tenant rate caps, fired_undelivered surfacing |
| Embedding model churn breaks recall | Med | pinned models, version-stamped, dual-read transitions |
| Buyer demand never confirmed (TRIAGE gate) | Unknown | interviews parallel-track; T2 is the committed spend ceiling |
| Solo-maintainer bus factor | High (structural) | docs-as-specs (this doc), boring tech, no brokers |

**Unknowns I can't resolve from a desk:** real trigger-expression diversity in production traffic; whether cosine-threshold semantic triggers hold precision at ≥0.82 across domains; true distribution of aversive-class phrasings. All three get instrumentation + tunables from day one rather than guesses baked in.

---

## 13. Explicit deferrals (with re-entry triggers)

| Deferred | Trigger to build |
|---|---|
| ID entity store | second design partner needs cross-session person/org continuity beyond S-subjects |
| SP spatial map | Light Harness now supplies the navigation trigger; build only the bounded consumer profile in integration v0.2 after the core contract and no-memory baseline (ADR-012) |
| SH stigmergic team layer | team-scope tenant appears; MCP multi-agent demo request |
| Dream/counterfactual replay | LongMemEval plateau attributable to missing prefetch |
| Neural parametric memory (Titans/Memory-layer) | base-model partner integration |
| UI console | ≥3 paying tenants manage memories without API docs help |

---

## 14. Change log

- 1.0 — initial technical spec; supersedes nothing; freezes `mvp/` as reference implementation.
- 1.1 — [`DECISIONS.md`](DECISIONS.md) re-adjudicates D1/D6/D7 on merit alone (builder-familiarity justifications struck per user directive); resolves open questions #1 (graph backend → deferred Age, ADR-010), #4 (license → fully Apache-2.0 core, ADR-007), #5 (authority weighting → fixed heuristic v1, ADR-008). Remaining open questions: #2 dream-phase (ADR-009: OFF until instrumented need), #3 pricing (business decision, deliberately not an engineering ADR).
- 1.2 — adds [`docs/light-harness-integration.md`](docs/light-harness-integration.md) as the proposed Light Harness consumer contract (ADR-011). Pi owns live task state, Rust owns authority and side effects, and FAUNA owns cross-task learning. The contract is not an MVP compatibility or production-readiness claim.
- 1.3 — integration contract v0.2 adds idempotent memory-outbox behavior, a local sidecar transport, and a bounded SP place/route profile for browser and desktop navigation (ADR-012). SP remains gated on the core contract and a no-memory baseline; biological mappings are labelled analogies with sources and limitations.
- 1.4 — [`waves/wave-7-species-report-reconciliation.md`](waves/wave-7-species-report-reconciliation.md) reconciles the supplied species report and proposes FR-60 habituation/sensitization gating, FR-61 temporal place availability, and FR-62 memory-class-specific plasticity. These are later test-gated candidates; they do not expand S-01 or claim existing behavior.
- 1.5 — [`PRD.md`](PRD.md) v3 becomes the reconciled product source, with FR-1..62, a frozen documentation goal, explicit scope/ownership, evaluation gates, and [`docs/research.md`](docs/research.md). This engineering spec remains directional where a v3 release gate or ADR narrows initial scope; no production implementation or benchmark result is implied.
- 1.6 — ADR-013 freezes one Rust production runtime with TypeScript/Python at boundaries only. Stack table and D1 updated. Remaining Python-centric component sections are eval/server-profile notes until rewritten; they do not authorize a Python production memory service.
