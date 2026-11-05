# Wave 5 — FAUNA Architecture Blueprint

*Translates Waves 1–4 into a buildable technical design. The PRD turns this into verifiable requirements.*

---

## 1. Layer diagram

```
 ┌────────────────────────────────────────────────────────────────────┐
 │ L5 GOVERNANCE   tenant isolation (RLS) · PII redaction · audit log │
 │                 poison quarantine · region residency · consent     │
 ├────────────────────────────────────────────────────────────────────┤
 │ L4 RETRIEVAL    query router → hybrid search (vector+BM25+PPR)     │
 │                 prefetch buffer · context assembler (≤4 chunks)    │
 │                 reconsolidation hooks · authority weighting        │
 ├────────────────────────────────────────────────────────────────────┤
 │ L3 CONSOLIDATION ("sleep" workers, async, salience-budgeted)       │
 │     extract gists · merge/dedupe entities · promote episodic→      │
 │     semantic · reflect (synthesize higher-order notes) · decay ·   │
 │     dream (counterfactual replay) · skill distillation             │
 ├────────────────────────────────────────────────────────────────────┤
 │ L2 STORES (typed)                                                  │
 │   W0 Working scratchpad (session, TTL minutes)                     │
 │   E  Episodic WWW events (what-where-when tuples, per-type decay)  │
 │   S  Semantic fact graph (bi-temporal entity/relation edges)       │
 │   PR Procedural skills (verified, versioned code/playbooks)        │
 │   ID Identity & preferences (self-model, user model, "specials")   │
 │   SP Spatial map (landmark-anchored environment graph)             │
 │   SH Shared/stigmergic org layer (evaporating reinforced marks)    │
 │   AR Rare-event archive (decay-exempt, elder-provenance)           │
 ├────────────────────────────────────────────────────────────────────┤
 │ L1 TRACE LOG   append-only immutable event stream (source of truth)│
 │                all indexes = rebuildable projections               │
 ├────────────────────────────────────────────────────────────────────┤
 │ L0 CAPTURE     instruments: conversations · tool calls · outcomes  │
 │                write gate: surprise × importance × consent         │
 └────────────────────────────────────────────────────────────────────┘
```

## 2. Component specifications

### L0 Capture & write gate
Every candidate memory arrives with metadata `{source_agent, session, timestamp, modality, raw_ref}`. The **write gate** scores `salience = α·surprise + β·importance + γ·affect` (Generative Agents formula extended with Titans-style surprise: prediction-error magnitude against existing semantic state). Below-threshold writes still hit the trace log but skip indexing (cheap reprocessing later). Durable first-impression classes (user identity, stated preferences, safety constraints) pass only inside explicit **onboarding windows** (imprinting principle) or via confirmed statements.

### L1 Trace log (source of truth)
Append-only, immutable, event-sourced. Every mutation downstream is a projection. Gives free: audit trail, time travel, crash recovery, poison rollback (BadRAG/Zombie-agent defense), GDPR cascade targeting. Idempotent writes keyed `(tenant, session, seq)`; optimistic concurrency on stream position.

### L2 Typed stores
Eight stores, each with its own write/read/**forget policy** (MIRIX-style typing + jay-style per-type perishability):

| Store | Backend default | Decay policy | Notes |
|---|---|---|---|
| W0 scratchpad | Redis / in-process | TTL minutes (cat 60-s profile) | Cowan cap enforced at assembly |
| E episodic | Postgres + pgvector (HNSW) | per-type λ: ephemeral hrs, task days, factual months | WWW integrated at encode time |
| S semantic | Postgres tables + graph edges (or Kuzu/Neo4j) | none; superseded via bi-temporal invalidation | schema fast-path promotion |
| PR procedural | Git-backed file store + embedding index | versioned; usage-ranked | Voyager verify-before-promote |
| ID identity | Row-level per subject | none while active; soft-deprecate | elephant entity records |
| SP spatial | graph + coordinate embeddings | edge reinforcement/evaporation | dog territory graph |
| SH shared | namespace-partitioned marks | exponential evaporation ~20–24 h halflife | ant trails; negative feedback on crowding |
| AR archive | object store (cold) | exempt | elephant drought memories |

### L3 Consolidation engine (the "hippocampal loop")
Scheduled/idle-triggered async workers:
1. **Extract** — gist + entities + relations from recent episodes (LLM OpenIE à la HippoRAG).
2. **Merge** — entity resolution across modalities (elephant multi-modal keys); conflict policy = recency-wins-WITH-explicit-invalidation, old edge marked `invalid_at`, kept auditable (Zep bi-temporal).
3. **Promote** — schema-consistent facts promoted to S within one cycle (Tse 48-h fast path); novel material stays episodic until structure accrues (fast mapping).
4. **Reflect** — synthesize higher-order observations from clusters (Park reflection); output retrievable like any memory.
5. **Decay** — apply per-store/per-type decay curves; reinforcement-on-use resets effective recency; interference detection flags near-duplicates.
6. **Dream** (optional, budgeted) — counterfactual replay generating synthetic variants to test schema robustness and precompute answers to likely future queries (prefetch buffer population; plan-for-breakfast).
7. **Distill skills** — repeated successful tool sequences → candidate procedural entries; promote after verification run (Voyager).

Replay volume budgeted by salience ranking (amygdala analogue). Never blocks conversation latency.

### L4 Retrieval
- **Router** classifies query intent → picks channel mix: vector ANN, BM25 keyword, graph walk with **Personalized PageRank spreading activation** (HippoRAG pattern completion), spatial lookup, skill lookup.
- Results fused with weights: `score = relevance·w1 + recency_decay·w2 + authority(provenance_age, source_trust)·w3 + salience·w4` — the matriarch-age term is explicit (P11).
- **Context assembler** emits ≤4 hierarchical chunks (Cowan cap): summaries over raw logs; verbatim fallback only when distilled evidence was dropped (LoCoMo verbatim finding).
- **Prefetch buffer**: anticipated next-task memories loaded before execution (nutcracker/jay prospective memory).
- **Reconsolidation hook**: if retrieved memory conflicts with live observation (prediction error), open a labile window: correction applied, new version written, lineage preserved (Nader principle).

### L5 Governance
- Tenant isolation at storage layer (Postgres RLS / physical namespaces) — never trust upstream MCP caller identity (Atlan "identity vacuum").
- PII redaction pre-chunk/pre-embed (Presidio + regex), typed placeholders with consistent per-entity mapping.
- Poison defense: provenance taint-tracking (MemLineage pattern) propagated to derived memories; quarantine + anomaly detection on writes (MemAudit pattern); rollback via trace-log replay.
- Region residency per namespace (EU/EEA option); embeddings treated as personal data (Vec2Text inversion risk); GDPR Art. 17 erasure = deterministic cascade over projections via lineage.
- Append-only audit trail of every read/write/promote/delete-forget.

## 3. Storage & scale plan

- **Tiering**: hot DRAM HNSW (<100M vecs) → warm DiskANN/NVMe beyond → cold object store (Turbopuffer/S3-Vectors style) for raw traces. Automatic tier migration by access frequency.
- **Quantization**: int8 scalar baseline + full-precision rescoring (oversample×k); binary only in cold tier.
- **Sharding**: tenant-hash shard key; per-namespace physical isolation option for enterprise; SH layer sharded by team scope.
- **Cost control**: flat tokens-per-turn target (alert on growth — leading indicator of drift/poisoning); fact-level compaction (26k-token history → ~1.8k facts demonstrated); consolidation spend explicitly budgeted idle-time only.
- **Degradation mode** (hibernation): under resource pressure, drop peripheral indexes, keep pinned set (high-fan-in, frequently-hit, archived, identity stores); rebuild peripheral structure on wake from trace log.

## 4. Reliability plan

- Source-of-truth = append-only log; all indexes rebuildable (projections).
- Conflict resolution: OCC + recency-wins-with-explicit-invalidation; CRDTs only where deltas commutative.
- Failure modes enumerated: poisoned memory (taint+quarantine), cross-tenant bleed (RLS + per-query identity assertions), embedding drift (hit-rate@k monitors), stale facts (bi-temporal invalidation), unbounded growth (decay jobs + eviction-for-compliance-only), consolidation storms (worker budgets + backpressure).
- Observability: hit-rate@k, nDCG, wrong-recall rate (user-flagged), per-turn token count, merge rate, invalidation events, retrieval latency p50/p95/p99, consolidation lag, cost-per-retained-fact.

## 5. Evaluation plan (bio-inspired suites)

Standard rigs: LongMemEval-S/M (+V2), LoCoMo with FULL disclosed harness + published per-question results (credibility response to the Mem0/Zep dispute), BEAM 10M tier, ForgetEval-Adv, MemBench harm-detection.

Custom bio-faithful suites (each maps to Wave 1 evidence):
1. **Shortcut Test** (dog): compose novel edge between known nodes; not route recall.
2. **Drought Test** (elephant): recall rare high-stakes event after 90+ days amid distractor flood.
3. **Cache Test** (jay): what-where-when accuracy incl. perishability ordering; temporal generalization gap.
4. **Pilferage Test** (corvid witness-awareness): cross-session/cross-tenant isolation under adversarial probing.
5. **Matriarch Test**: authority weighting — does older/deeper-provenance evidence outrank recent noise?
6. **Regeneration Test** (planaria): kill instance, restore checkpoint, measure savings (faster relearning).
7. **Hibernation Test** (squirrel): prune 50% under budget constraint; measure retained-task performance.
8. **Imprint Test**: onboarding-window gating — junk injected during onboarding must NOT persist.

Release gate = regression suite with synthetic contradiction injection in CI (Hindsight pattern).

Interfaces: MCP server (day-one), REST API, Python/TS SDKs, optional CLI. Detailed requirement numbering lives in [`PRD.md`](../PRD.md).
