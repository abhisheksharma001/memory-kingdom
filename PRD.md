# PRD — FAUNA: Memory Lifecycle and Learning Layer for AI Agents

| | |
|---|---|
| **Version** | 3.0 |
| **Date** | 2026-11-06 |
| **Status** | Draft for owner review; v3 planning baseline |
| **Supersedes** | FAUNA PRD v1.0 and the requirement fragmentation in Waves 6–7 |
| **Product standard** | `~/.claude/skills/mystandard/SKILL.md` v2 |
| **Engineering detail** | [`TECH-PRD.md`](TECH-PRD.md), [`DECISIONS.md`](DECISIONS.md) |
| **Evidence** | Waves 1–7; historical claims retain their original evidence dates |

## 0. Frozen product contract

**Goal:** Provide an embeddable memory lifecycle layer that helps agents retain useful experience, remember commitments, revise stale knowledge, and erase covered data verifiably without becoming an agent runtime or an authority boundary.

**Goal status:** Frozen for the v3 documentation baseline by the owner's v3 revision directive. A goal change requires a new dated revision and cannot retroactively turn a failed evaluation into a success.

**For whom:**
- Primary product user: an agent-platform engineer who needs explicit memory lifecycle behavior rather than another opaque vector store.
- First internal consumer: Light Harness, which needs cross-task recovery learning and bounded computer place/route memory.
- Governance user: an operator who must inspect provenance, scope, invalidation, retention, and erasure coverage.

**Success:**
1. WHEN an event or time cue matches a dormant intention THEN FAUNA SHALL deliver exactly one logical notification or proposal and SHALL NOT execute its associated action.
2. WHEN a newer sourced fact contradicts a current fact THEN FAUNA SHALL preserve both lineage and validity history while excluding the invalidated fact from default current-state retrieval.
3. WHEN a covered subject is erased THEN FAUNA SHALL remove covered source records and projections, return an honest receipt, and disclose backup or external-copy limitations.
4. WHEN two memories differ only in confidence THEN retrieval rank SHALL remain unchanged and confidence SHALL remain separately visible.
5. WHEN Light Harness records a verified failure and recovery THEN later scoped retrieval SHALL return the applicable evidence and preconditions without granting execution authority.
6. WHEN the SP evaluation runs on unchanged local fixtures THEN place/route memory SHALL reduce recovery actions against the no-memory baseline without increasing wrong-place actions. [RESEARCH R-5]

**Not doing:**
- No agent loop, planner, session-transcript store, operating-system authority, approval engine, or executor.
- No literal neural emulation or claim that biological analogy proves software benefit.
- No unrestricted shared memory, credential/cookie storage, automatic action execution, or silent cross-scope retrieval.
- No mandatory vector database, graph database, Redis, Kubernetes, cloud control plane, or hosted service for the local profile.
- No voice, plugin platform, world model, Jev integration, dream replay, or multi-agent expansion without a measured trigger.
- No GA, SOC 2, HIPAA, residency, or compliance certification claim before the corresponding evidence exists.

**Money ceiling:** $0 new model, embedding API, cloud, research-council, or go-to-market spend without Abhishek's explicit approval for that spend. No engineering-time budget has been estimated or approved. Buyer-demand research remains an owner gate for the standalone business. [RESEARCH R-1]

## 1. Current reality and correction

FAUNA has research, architecture, and a frozen Python/SQLite reference MVP. It does not have a production service, a production local sidecar, or an implemented Light Harness `MemoryPort`.

Reference-MVP defect F-B1 was corrected by F-01: confidence no longer affects MVP ranking, and the invariance test is the guard. The MVP remains evidence about a prototype, not proof of the v3 product requirements.

This v3 revision corrects four earlier documentation errors:

1. Replaces the broad “bio-inspired composite” pitch with the triage-supported lifecycle/write-path wedge.
2. Makes ADR-007 through ADR-012 decisions visible instead of listing settled questions as open.
3. Integrates FR-27..59 and candidate FR-60..62 into one requirement register.
4. Separates standalone business demand from internal Light Harness usefulness; internal reuse does not prove buyer demand.

## 2. Problem and product wedge

Agents need more than similar-text lookup:

- Commitments must survive interruption and fire at the right cue.
- Facts must become invalid without losing their history.
- Repeated benign events should not create unlimited duplicate projections.
- Risk memories must remain scoped and must not disappear because one context became safe.
- Retrieval must expose confidence, provenance, validity, and salience as different properties.
- Erasure must cover derived records and indexes, with limitations stated honestly.
- Computer-use agents need verified recovery and place/route experience, not saved coordinates treated as permanent truth.

**One wedge:** make the memory write path and lifecycle explicit, testable, and governable. Intentions are the beachhead use case; provable forgetting and scoped learning are the lifecycle consequences. Biological research informs design hypotheses; evaluations decide whether those hypotheses survive.

The original market sizing and competitor claims remain historical research, not current facts. No new market or willingness-to-pay claim is made here. [RESEARCH R-1]

## 3. Users and jobs

| User | Job to be done | First observable result |
|---|---|---|
| Agent-platform engineer | Add persistent commitments and sourced facts without building lifecycle infrastructure | An intention fires once at a tested cue; stale facts leave default retrieval with lineage intact |
| Light Harness runtime | Learn from verified computer-use outcomes and recover from interruption | A matching recovery is returned with provenance and preconditions, but no action runs |
| Operator | Inspect and correct memory without trusting model-generated content blindly | Lineage, scope, trust, confidence, validity, and retention are visible through a control plane |
| End user | Correct or erase information about themselves | Corrections preserve history; erasure returns a scoped receipt with limitations |
| Multi-agent operator | Share selected knowledge without cross-principal leakage | Disabled by default; any later sharing passes audience and provenance checks |

## 4. Release scope

### 4.1 Reference correction

Complete F-01 before reusing MVP ranking. This changes prototype behavior only; it does not make the MVP production-ready.

### 4.2 Core local contract

First production-boundary candidate:

- Append-only source events, except explicit legal-erasure cascades.
- E, S, PR, IN, AR projections plus deliberately simple confirmed ID records.
- `MemoryPort`, event-ID idempotency, scoped retrieval, validity, trust, confidence separation, and erasure receipts.
- Supervised local **Rust** FAUNA sidecar over a user-only Unix-domain socket for Light Harness (ADR-013). Python remains research/evaluation only.
- SQLite embedded storage; artifact references instead of large sensitive blobs.
- No model call on the hot path. External extraction or embedding calls require separate approval and budget.

### 4.3 Standalone server profile

Postgres, pgvector, row-level tenant isolation, MCP/REST adapters, and background workers remain the standalone server direction. This profile is not required for the first Light Harness consumer proof. Its business continuation remains gated by buyer research. [RESEARCH R-1]

### 4.4 Bounded SP consumer profile

Only after the core contract and no-memory baseline work:

- Store semantic places and verified route edges as SQLite projections.
- Scope places by principal/account, device, application or sanitized origin, and environment version.
- Treat snapshot refs, coordinates, cookies, tokens, and sensitive URL values as non-durable or prohibited.
- Reobserve after interface or coordinate-transform changes.
- Compare against no-memory fixtures before claiming value. [RESEARCH R-5]

### 4.5 Later candidates

FR-60..62, advanced ID/SH behavior, dream replay, graph retrieval, and learned prediction remain gated. They create no new store, service, or authority path by existing in this PRD.

## 5. Ownership and integration

| Owner | Owns | Must not own |
|---|---|---|
| Consuming agent runtime | Planning, working context, live task state, runtime checkpoints | FAUNA's derived memory projections |
| Light Harness Pi runtime | Conversations, model turns, task graph, observation/transition IDs, pending memory outbox | OS authority or a second long-term memory system |
| Light Harness Rust core | Exact-action authorization, approvals, leases, cancellation, takeover, side-effect evidence | Semantic memory or model planning |
| FAUNA | Cross-task memory, source traces, retrieval, lifecycle, consolidation, erasure | Live execution, approvals, permissions, independent task checkpoints |
| Artifact store | Large sensitive evidence and its retention metadata | Structured authorization or memory policy |

Memory confidence, retrieval rank, intention firing, route familiarity, Jev output, and predictions never grant authority. FAUNA unavailability must not change an existing authorization, cancellation, or verification result. Unknown memory state is not “safe” or “no risk.”

The consumer schema and acceptance cycle are specified in [`docs/light-harness-integration.md`](docs/light-harness-integration.md).

## 6. Memory model

The source trace log is truth. Indexes and typed stores are rebuildable projections, except that legal erasure deliberately removes covered source and derived data.

| Store | Meaning | v3 disposition |
|---|---|---|
| W0 | Working scratchpad | Consumer-owned live state; not a second FAUNA session store |
| E | Episodic what/where/when experience | Core |
| S | Semantic facts with validity and lineage | Core |
| PR | Procedures distilled from repeated verified outcomes | Core candidate promotion; one success is insufficient |
| IN | Intentions and commitments | Core beachhead |
| AR | Scoped rare-event and risk records | Core |
| ID | Stable identity and confirmed preferences | Simple confirmed records first; advanced binding later |
| SP | Semantic environment places and routes | Bounded Light Harness profile after baseline |
| SH | Shared/stigmergic memory | Disabled by default; later |

Every derived memory carries source trace IDs, scope, provenance, trust, validity, retention, and schema version. Confidence, salience, authority, and retrieval rank remain separate.

## 7. Functional requirements

Each requirement is observable and testable. “Later” and “candidate” requirements are not MVP claims.

### 7.1 Capture, encoding, and source truth

- **FR-1 — Idempotent ingest (core).** WHEN a consumer delivers the same tenant/session sequence or Light Harness `event_id` more than once THEN FAUNA SHALL create one logical source event and return the original delivery result without duplicate projections.
- **FR-2 — Salience-gated projection (core).** WHEN an observation falls below the configured projection threshold THEN FAUNA SHALL retain its source trace under the retention policy while withholding unnecessary derived indexes.
- **FR-3 — Confirmed durable writes (core).** WHEN identity, authority, or durable preference content lacks an explicit eligible write path or confirmation THEN FAUNA SHALL reject its durable promotion.
- **FR-4 — Contextual episodes (core).** WHEN an episode is encoded THEN FAUNA SHALL bind content, applicable context, event time, scope, and provenance into one auditable retrieval unit.
- **FR-5 — Entity keys (later ID).** WHEN the same entity is addressed through an approved alias or modality THEN the ID projection SHALL resolve it to a stable key or record an unresolved conflict rather than silently merging entities.

### 7.2 Storage and lifecycle

- **FR-6 — Independent store policies (core).** WHEN records enter different stores THEN each store SHALL apply its declared write, read, retention, and decay policy rather than one global lifecycle.
- **FR-7 — Validity with lineage (core).** WHEN a sourced contradiction invalidates a fact THEN FAUNA SHALL record validity and supersession lineage and SHALL NOT silently overwrite or delete the historical record.
- **FR-8 — Typed decay and reinforcement (core).** WHEN decay or verified reuse affects a memory THEN FAUNA SHALL apply that memory class's policy while preserving source traces and exempt legally or explicitly pinned records as declared.
- **FR-9 — Rare-event archive (core).** WHEN a verified high-consequence event or explicit authorized flag meets AR policy THEN FAUNA SHALL create a context-scoped, decay-exempt risk record with full provenance.
- **FR-10 — Asynchronous consolidation (server lifecycle).** WHEN consolidation runs THEN it SHALL remain outside the hot path and SHALL be idempotent, budgeted, observable, and safe to resume.
- **FR-11 — Schema-consistent promotion (lifecycle).** WHEN an extracted fact matches a supported schema and cites valid source traces THEN one consolidation cycle SHALL be able to promote it without increasing its source trust.
- **FR-12 — Sourced reflection (lifecycle).** WHEN related episodes support a higher-order note THEN FAUNA SHALL store it as synthesized provenance with source links rather than as directly observed fact.
- **FR-13 — Verified procedure promotion (PR).** WHEN a procedure has repeated verified success and passes current-context replay or evaluation THEN FAUNA SHALL create a versioned PR candidate; one successful sequence SHALL NOT be sufficient.
- **FR-14 — Reconsolidation with history (lifecycle).** WHEN retrieval exposes a validated contradiction or correction THEN FAUNA SHALL write a new linked version and preserve the contested earlier report.

### 7.3 Retrieval and context

- **FR-15 — Routed retrieval (core/later channels).** WHEN a query arrives THEN FAUNA SHALL use only enabled scoped channels and return provenance and warnings; adding vector, graph, spatial, or procedure channels SHALL require an applicable query or measured retrieval need.
- **FR-16 — Authority as a separate ranking input (core).** WHEN source authority is used in ranking THEN FAUNA SHALL calculate it from declared trust and experience metadata and expose it separately from confidence.
- **FR-17 — Bounded context assembly (core).** WHEN retrieval context is assembled THEN FAUNA SHALL emit at most four hierarchical chunks by default and provide a source-backed verbatim fallback when compression would lose required meaning.
- **FR-18 — Prefetch remains gated (later).** WHEN dream or idle prefetch is proposed THEN it SHALL remain disabled until ADR-009's measured trigger is met and a disclosed evaluation shows benefit.
- **FR-19 — Scoped shared marks (later SH).** WHEN SH is explicitly enabled THEN shared marks SHALL carry source reliability, audience, configurable expiry, and reinforcement metadata and SHALL NOT cross unauthorized scopes.
- **FR-20 — Memory-only checkpoints (later).** WHEN a FAUNA memory snapshot is restored THEN it SHALL support measured relearning evaluation without becoming or replacing a consumer's live task checkpoint.

### 7.4 Interfaces and control plane

- **FR-21 — Narrow consumer interfaces (core).** WHEN an agent integrates with FAUNA THEN it SHALL use the scoped `MemoryPort` contract or an equivalent REST/MCP adapter and SHALL NOT receive control-plane authority through model-callable retrieval tools.
- **FR-22 — Inspectable correction surface (core control plane).** WHEN an authorized operator lists, inspects, corrects, retires, or soft-deletes a memory THEN FAUNA SHALL expose its lineage and scope and record the control-plane decision without letting retrieved content perform the operation.

### 7.5 Governance

- **FR-23 — Redaction before derivation (core).** WHEN sensitive content is ingested THEN configured redaction SHALL occur before embedding, external processing, or derived projection creation, and prohibited secrets SHALL NOT be persisted.
- **FR-24 — Taint and quarantine (core).** WHEN content or its derived lineage is untrusted THEN default retrieval SHALL quarantine or exclude it according to policy and SHALL NOT promote its trust through repetition or consolidation.
- **FR-25 — Honest legal erasure (core).** WHEN an authorized subject erasure completes THEN FAUNA SHALL delete covered source records, projections, indexes, and artifact references in a traceable cascade and return a tamper-evident receipt that states backup and external-copy limitations.
- **FR-26 — Residency namespaces (server later).** WHEN a deployment declares a residency requirement THEN all covered reads, writes, derived jobs, and exports SHALL remain in that namespace and produce a data-flow record. [RESEARCH R-6]

### 7.6 Intentions and prospective memory

- **FR-27 — Intention lifecycle (core).** WHEN an intention is created, fired, expired, or cancelled THEN FAUNA SHALL persist its trigger, optional deadline, scope, provenance, and current lifecycle state.
- **FR-28 — Event-cued firing (core).** WHEN an incoming event matches a dormant focal trigger THEN FAUNA SHALL fire at most one logical intention delivery and record the matched source event and channel.
- **FR-29 — Time-cued firing (core).** WHEN a due time intention is observed by the scheduler THEN FAUNA SHALL make it available through the configured delivery path with idempotent retry semantics.
- **FR-30 — Delivery without execution (core).** WHEN an intention fires through push or pull THEN FAUNA SHALL emit a notification or proposal only and SHALL NOT create a lease, approval, or executed action.

### 7.7 Risk, salience, and contextual safety

- **FR-31 — One-shot verified aversive learning (core).** WHEN a verified novel security, destructive, privacy, or data-loss event occurs THEN FAUNA SHALL immediately write a context-scoped AR record without waiting for repetition.
- **FR-32 — Novelty guard (core).** WHEN a familiar benign or previously processed event repeats THEN the one-shot promotion path SHALL NOT treat repetition alone as new high-consequence evidence.
- **FR-33 — Map before mark (SP later).** WHEN risk or valence references an unknown place THEN FAUNA SHALL require a scoped observation/index record before attaching place-specific meaning and SHALL NOT authorize exploration or action.
- **FR-34 — Delayed outcome linkage (lifecycle).** WHEN an outcome arrives after its originating action THEN FAUNA SHALL link them through stable IDs and source evidence even when they are not adjacent in time.
- **FR-35 — Asymmetric error priority (core).** WHEN negative and positive prediction errors have comparable magnitude THEN negative high-consequence evidence SHALL receive greater review and retention priority without gaining execution authority.
- **FR-36 — Fast risk prefilter (core).** WHEN ranked retrieval is requested THEN applicable pinned AR records SHALL be checked first and returned as warnings or defensive data; unavailable risk state SHALL NOT be represented as safe.
- **FR-37 — Context-gated resolution (core).** WHEN a risk is resolved in one context THEN FAUNA SHALL write a separate scoped inhibitory record and re-expose the original risk when its original context returns unless fresh verification applies.

### 7.8 Social transmission

- **FR-38 — Typed shared alerts (later SH).** WHEN an authorized shared alert is received THEN FAUNA SHALL preserve its alert class and recommended response as data or a proposal; any execution SHALL require the consumer's independent authorization.
- **FR-39 — Source reliability ledger (later SH).** WHEN a source's alerts are verified or refuted THEN FAUNA SHALL update that source's scoped reliability history without converting the score into confidence or authority.
- **FR-40 — Unverified social danger claims (core policy/later SH).** WHEN danger knowledge arrives socially rather than from direct verified evidence THEN FAUNA SHALL retain it as a quarantined unverified prior until applicable direct verification.
- **FR-41 — Sensitive third-party information (later SH; narrowed from Wave 6).** WHEN socially charged third-party information is stored or shared THEN FAUNA SHALL apply provenance, minimization, audience, and retention controls and SHALL NOT give reputational content priority merely because it is socially salient.
- **FR-42 — Curated group merge (later SH).** WHEN memories are merged across members THEN FAUNA SHALL preserve unmentioned-item coverage and source identity and SHALL NOT replace the inputs with raw pooled conversation.

### 7.9 Temporal and task context

- **FR-43 — Bounded temporal linking (lifecycle).** WHEN episodes are linked because they occurred close in time THEN FAUNA SHALL use a configurable window and degree cap and preserve separate episode identities.
- **FR-44 — Event boundaries (lifecycle).** WHEN a consumer supplies or derives a prediction-error boundary THEN FAUNA SHALL store the marker and prefer it in retrieval indexing; the consumer runtime SHALL remain responsible for flushing its own working state.
- **FR-45 — Situation-model projection (lifecycle).** WHEN who/where/when/causality/intention dimensions are supplied THEN FAUNA SHALL persist an indexed historical projection without becoming owner of live task state.
- **FR-46 — Running-context retrieval key (later).** WHEN contextual vectors are enabled THEN each derived entry SHALL carry model/version and validity metadata and SHALL NOT override explicit scope filters.

### 7.10 User history and proactive memory

- **FR-47 — Hierarchical user history (later ID/E).** WHEN user history is retrieved THEN FAUNA SHALL support period, general-event, and episode tiers and flag overgeneral answers that lack episode support.
- **FR-48 — Distinct proactive cues (later).** WHEN proactive delivery is enabled and live context distinctively matches a stored trace THEN FAUNA SHALL emit only a scoped notification or proposal and suppress common-cue flooding.
- **FR-49 — Identity-defining retention (later ID).** WHEN an identity-defining interaction is explicitly confirmed THEN FAUNA SHALL give it declared retention priority while keeping it correctable and erasable.

### 7.11 Recovery and procedural learning

- **FR-50 — Domain retrieval structures (core recovery).** WHEN a project or domain has repeated recovery queries THEN FAUNA SHALL maintain scoped indexes that retrieve applicable cases without scanning unrelated principals or domains.
- **FR-51 — Expectation-failure indexing (core recovery).** WHEN an observed outcome violates an expectation THEN FAUNA SHALL index the case by goal, context, failed expectation, verified outcome, and recovery so the next similar failure can retrieve it.
- **FR-52 — Interruption cues (core recovery).** WHEN a goal is parked or interrupted THEN the consumer SHALL be able to store associative resumption cues in FAUNA while retaining its own live checkpoint and resume authority.

### 7.12 Trust and confidence

- **FR-53 — Confidence/content/rank separation (core).** WHEN two otherwise equivalent memories differ only in confidence THEN their retrieval scores SHALL remain equal unless an explicitly versioned policy independent of confidence changes, and the API SHALL return confidence separately.
- **FR-54 — First-report immutability (core).** WHEN a fact is contested or corrected THEN FAUNA SHALL preserve the initial report and make repeated-but-inconsistent versions detectable through lineage.
- **FR-55 — Institutional-source precedence (core).** WHEN a designated canonical source disputes internal recall THEN FAUNA SHALL prefer the canonical current record under its versioned deference policy while retaining the disputed memory and provenance.

### 7.13 Developmental and synthetic learning

- **FR-56 — Source-of-truth onboarding gates (core).** WHEN a durable identity or preference write is requested THEN eligibility SHALL depend on explicit trusted-source and confirmation policy rather than reward valence, and reopening a closed window SHALL require an authorized control-plane action.
- **FR-57 — Staged entity binding (later ID).** WHEN entity evidence arrives across sessions THEN FAUNA SHALL retain a stable key while versioning mutable recognition features and SHALL NOT require full-fidelity identity at first observation.
- **FR-58 — Tagged play mode (later evaluation).** WHEN synthetic perturbation scenarios run THEN their memories SHALL be tagged synthetic, isolated from verified real-world evidence, and denied any special authority in production retrieval.
- **FR-59 — Scheduled detail pruning (later lifecycle).** WHEN episodic detail is pruned under retention policy THEN extracted regularities and trigger-level lineage SHALL remain available without hard deletion, except under FR-25 legal erasure.

### 7.14 Wave 7 test-gated candidates

- **FR-60 — Habituation/sensitization-aware write gate (candidate).** WHEN the same benign synthetic event repeats in one scope THEN duplicate projections and salience SHALL decrease without deleting traces; cross-principal or environment boundaries SHALL block habituation carry-over; repeated untrusted danger claims SHALL remain untrusted. [RESEARCH R-3]
- **FR-61 — Temporal place availability (candidate SP).** WHEN a fixture place has a learned availability window THEN retrieval SHALL report temporal state and timezone without executing a route; changed time or environment SHALL require fresh observation rather than a claim of availability. [RESEARCH R-5]
- **FR-62 — Memory-class-specific plasticity (candidate ID/SP).** WHEN mutable recognition features change THEN the projection SHALL create a scoped valid version with lineage; the same observation SHALL NOT implicitly change durable preferences, identity confirmations, or permissions.

## 8. Non-functional requirements

- **NFR-1 — Latency budget.** WHEN the agreed fixture load runs THEN local retrieval SHALL target p95 ≤200 ms warm and server retrieval p95 ≤150 ms warm without PPR; cold-tier and PPR targets remain separate measurements, not current claims.
- **NFR-2 — No hot-path model dependency.** WHEN observation or retrieval handles a request THEN it SHALL complete without an external LLM call and shall degrade according to declared policy when optional embedding is unavailable.
- **NFR-3 — Honest availability.** WHEN cloud availability is marketed THEN a measured service objective SHALL exist; no 99.95% claim applies to the current unbuilt service.
- **NFR-4 — Poison resistance.** WHEN the disclosed attack suite runs THEN cross-session poisoning reuse SHALL be ≤5% under the published baseline and configuration.
- **NFR-5 — Scope isolation.** WHEN adversarial queries cross tenant, principal, account, audience, or environment scope THEN storage and retrieval SHALL deny leakage; SQLite local mode remains single-principal unless scoped controls are explicitly tested.
- **NFR-6 — Rebuildability.** WHEN a derived index is removed THEN it SHALL be rebuildable from retained source traces without inventing missing provenance; legal-erased data is excluded.
- **NFR-7 — Tiering by trigger.** WHEN storage exceeds measured local/server capacity targets THEN a tiering step SHALL be proposed; DiskANN or object storage is not an initial dependency.
- **NFR-8 — Quantization by evaluation.** WHEN quantization is enabled THEN recall and erasure tests SHALL pass against the exact model/index version; it is not a default initial requirement.
- **NFR-9 — Bounded context growth.** WHEN stored records grow 100× in the evaluation fixture THEN assembled tokens per turn SHALL grow <5% from the declared baseline or emit a regression alert.
- **NFR-10 — Scale only where needed.** WHEN multi-worker or multi-region demand is measured THEN scaling shall preserve transactional ownership and scope isolation; no distributed infrastructure is presumed now.
- **NFR-11 — Sensitive embeddings.** WHEN embeddings exist THEN they SHALL be excluded from logs, protected under the deployment's data policy, and covered by erasure.
- **NFR-12 — Compliance evidence.** WHEN a compliance claim is made THEN it SHALL link to an actual audit or control result; SOC 2, HIPAA, and EU AI Act work remain roadmaps, not certifications.
- **NFR-13 — Durable stable identity.** WHEN the later ID fixture simulates 24 months of feature drift THEN stable entity keys SHALL resolve without silently merging different entities.
- **NFR-14 — Consumer safety during memory outage.** WHEN FAUNA is unavailable or an outbox delivery repeats THEN consumer authorization, cancellation, and verification SHALL remain unchanged and FAUNA SHALL store one logical event after recovery.
- **NFR-15 — Local transport containment.** WHEN the Light Harness sidecar starts THEN it SHALL use a user-only Unix-domain socket with verified directory/socket permissions, request limits, bounded restart, and no TCP fallback. [RESEARCH R-4]

## 9. Evaluation and acceptance gates

1. **F-01 correction:** confidence-invariance test fails when the confidence term is restored and passes after committed restoration.
2. **Core contract:** all eleven core acceptance cases in [`docs/light-harness-integration.md`](docs/light-harness-integration.md) pass offline with no model or paid call.
3. **Prospective:** event-based fixture delivery ≥95% and time-based delivery ≥99%, with duplicate-delivery results disclosed separately.
4. **Lifecycle:** contradiction, first-report, renewal, erasure, rebuild, and scope-isolation suites pass against the exact storage profile.
5. **Recovery:** labelled fixtures compare no memory, raw transcript retrieval, and FAUNA recovery retrieval; report completion, wrong recall, token, and latency outcomes. [RESEARCH R-3]
6. **SP:** identical local fixtures compare no-memory and SP-memory runs; report recovery actions, wrong-place actions, completion, and latency. [RESEARCH R-5]
7. **Later bio-inspired gates:** when the corresponding stores are implemented, disclose fixtures and measure Shortcut ≥80% novel-edge composition, Drought ≥90% rare-event recall at 90 days amid distractors, Cache ≥85% perishability ordering, Regeneration ≤50% of cold-start learning steps, and Hibernation ≥90% of unpruned task performance at a 50% budget cut. These are later release targets, not current MVP results.
8. **Standalone quality:** any LongMemEval or competitor comparison publishes model, judge, data, configuration, versions, and per-question outputs. LongMemEval-S ≥70 and a competitive disclosed BEAM-10M result remain later targets; the triage's like-for-like improvement gate still applies. No target is claimed as achieved before that run.

Biological tests are engineering fixtures inspired by the cited behavior, not proof that software reproduces animal cognition.

## 10. Delivery sequence

| Stage | Scope | Exit gate |
|---|---|---|
| D0 — Correct reference defect | F-01 only | MVP confidence invariance proved by breaking; no production claim |
| D1 — Core contract design | `MemoryPort`, schemas, idempotency, scope, trust, erasure, outage semantics | Closed 2026-11-06 on the seven FAUNA offline fixtures only. `MemoryPort` and the schemas are not specified |
| D2 — Embedded core | SQLite source/projections, E/S/PR/IN/AR, simple ID, retrieval, erasure | Offline core and F-01 regression suites green |
| D3 — Light Harness sidecar | Unix socket, supervision, outbox consumer, request limits | Safe local consumer proof; memory outage cannot alter authority |
| D4 — Recovery evaluation | Verified failure/recovery cases and baselines | Measured benefit or stop/revise retrieval design [RESEARCH R-3] |
| D5 — SP profile | Places, landmarks, route edges, redaction, re-anchoring | Beats no-memory baseline without more wrong-place actions [RESEARCH R-5] |
| D6 — Standalone server | Postgres/MCP/REST/workers only after applicable demand and design gates | Owner-approved continuation plus security, isolation, and load evidence [RESEARCH R-1] |

D-stages are sequencing milestones, not PR-sized tasks. Only a filled standalone ticket may start implementation. F-01 is done. F-02 names the owner of each core contract case. F-03 freezes the case 7 offline scope fixture. F-04 freezes the case 4 offline failed-transition fixture. F-05 freezes the case 10 offline subject-erasure fixture. F-06 freezes the case 5 offline verified-recovery payload. F-07 freezes the case 6 offline untrusted-request fixture. F-08 freezes the case 9 offline intention-delivery fixture. F-09 freezes the case 11 offline repeated-event fixture. On 2026-11-06 Abhishek closed D1 on those seven fixtures. That close does not specify `MemoryPort` or a schema and does not cover cases 1, 2, 3, and 8. F-10 is the first D2 ticket he named: one Rust crate appends one source event to embedded SQLite and reads it back. F-11 is the next D2 ticket he named: a second append of the same event_id keeps the first body and does not add a row. F-12 is the next D2 ticket he named: the first append of an event_id reports stored, and a second append of that id reports already stored while the first body stays. F-13 is the next D2 ticket he named: the first insert stores the SQLite store time in `recorded_at`, and a second append of that event_id leaves that time unchanged. F-14 is the next D2 ticket he named: the first insert stores the caller event time in `occurred_at`, and a second append of that event_id leaves that time unchanged. F-15 is the next D2 ticket he named: the first insert stores the caller session in `session_id`, and a second append of that event_id leaves that session unchanged. F-16 is the next D2 ticket he named: the first insert stores the caller task in `task_id`, and a second append of that event_id leaves that task unchanged. F-17 is the next D2 ticket he named: the first insert stores the caller trace text in `trace_ids`, and a second append of that event_id leaves that text unchanged. That text is not parsed. F-18 is the next D2 ticket he named: the first insert stores the caller contract version in `contract_version`, and a second append of that event_id leaves that version unchanged. F-19 is the next D2 ticket he named: a different event_id stores its own row, and a later append of the first event_id leaves both rows and the first body unchanged. F-20 is the next D2 ticket he named: that second row keeps its own caller event time, session, task, trace text, and contract version when the first event_id is appended again. F-21 is the next D2 ticket he named: that second row keeps the store time SQLite wrote for it when the first event_id is appended again. The two store times may share one UTC second. F-22 is the next D2 ticket he named: a second append of `evt_source_2` returns already stored, keeps `body two`, and leaves `worker started` on `evt_source_1`. F-23 is the next D2 ticket he named: a second append of `evt_source_2` returns already stored and keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. `evt_source_1` keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. F-24 is the next D2 ticket he named: a second append of `evt_source_2` returns already stored and keeps the `recorded_at` SQLite wrote for that row. `evt_source_1` keeps the `recorded_at` SQLite wrote for its own row. The two store times may share one UTC second. F-25 is the next D2 ticket he named: after `evt_source_2` is stored, a later append of `evt_source_1` returns already stored and keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. `evt_source_2` keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. F-25 does not read `recorded_at`. F-26 is the next D2 ticket he named: after `evt_source_2` is stored, a later append of `evt_source_1` returns already stored and keeps the `recorded_at` SQLite wrote on that first row's first insert. `evt_source_2` keeps the `recorded_at` SQLite wrote on its own first insert. The two store times may share one UTC second. F-26 does not read the caller envelope. F-27 is the next D2 ticket he named: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `worker started` and `body two`. F-27 does not read the caller envelope or the store time. F-28 is the next D2 ticket he named: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the store time SQLite wrote on that first insert. F-28 does not store `evt_source_2` and does not read the caller envelope. F-29 is the next D2 ticket he named: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the event time the caller passed on that first insert. F-29 does not store `evt_source_2`. F-29 does not read the store time, the session, the task, the trace text, or the contract version. F-30 is the next D2 ticket he named: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the session the caller passed on that first insert. F-30 does not store `evt_source_2`. F-30 does not read the store time, the event time, the task, the trace text, or the contract version. F-31 is the next D2 ticket he named: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the task the caller passed on that first insert. F-31 does not store `evt_source_2`. F-31 does not read the store time, the event time, the session, the trace text, or the contract version. F-32 is the next D2 ticket he named: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the trace text the caller passed on that first insert. F-32 does not store `evt_source_2`. F-32 does not read the store time, the event time, the session, the task, or the contract version. F-32 does not parse that text. F-33 is the next D2 ticket: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the contract version the caller passed on that first insert. F-33 does not store `evt_source_2`. F-33 does not read the store time, the event time, the session, the task, or the trace text. F-34 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the store time SQLite wrote for `evt_source_2`. F-34 does not read the caller envelope and does not read the first row's store time. The two store times may share one UTC second. F-35 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the event time the caller passed for `evt_source_2`. F-35 does not read the store time, the session, the task, the trace text, the contract version, or the first row's event time. F-36 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the session the caller passed for `evt_source_2`. F-36 does not read the store time, the event time, the task, the trace text, the contract version, or the first row's session. F-37 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the task the caller passed for `evt_source_2`. F-37 does not read the store time, the event time, the session, the trace text, the contract version, or the first row's task. F-38 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the trace text the caller passed for `evt_source_2`. F-38 does not read the store time, the event time, the session, the task, the contract version, or the first row's trace text. F-38 does not parse that text. F-39 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the contract version the caller passed for `evt_source_2`. F-39 does not read the store time, the event time, the session, the task, the trace text, or the first row's contract version. F-40 is the next D2 ticket: after only `evt_source_1` is stored, dropping the connection, opening the file again, and appending that same event_id returns already stored and leaves `worker started` in place. F-40 does not store `evt_source_2`. F-40 does not read the store time, the event time, the session, the task, the trace text, or the contract version. F-41 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns already stored and leaves `body two` and `worker started` in place. F-41 does not read the store time, the event time, the session, the task, the trace text, or the contract version. F-41 does not store a third row. F-42 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns already stored and leaves `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. `evt_source_1` keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. F-42 does not read the store time. F-42 does not store a third row. F-43 is the next D2 ticket: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns already stored and leaves the store time SQLite wrote for `evt_source_2`. `evt_source_1` keeps the store time SQLite wrote for that row. The two store times may share one UTC second. F-43 does not read the caller envelope. F-43 does not store a third row. F-10, F-11, F-12, F-13, F-14, F-15, F-16, F-17, F-18, F-19, F-20, F-21, F-22, F-23, F-24, F-25, F-26, F-27, F-28, F-29, F-30, F-31, F-32, F-33, F-34, F-35, F-36, F-37, F-38, F-39, F-40, F-41, F-42, and F-43 do not finish D2. Retrieval, the Unix socket, projections, and erasure stay unbuilt. Later tickets must name dependencies, blocks, research, model, confidence, files, acceptance, verification, and safety limits.

## 11. Decisions and remaining questions

Resolved in [`DECISIONS.md`](DECISIONS.md):

- One production FAUNA runtime in Rust; TypeScript and Python only at client/eval boundaries (ADR-013). Prototype language mix does not set architecture.
- No external LLM in the hot path; cited extraction only in background lifecycle work.
- Postgres transactional jobs for the server profile; no initial Redis/Kafka dependency.
- Local embedding default when embeddings are enabled; external models are opt-in.
- Apache-2.0 core including governance and receipts.
- Fixed initial authority heuristic; per-tenant customization requires evidence.
- Dream replay off.
- Graph backend deferred; no Neo4j initial dependency.
- Pi/Rust/FAUNA ownership and bounded SP consumer profile.

Still open and tracked in [`docs/research.md`](docs/research.md): buyer demand, pricing [RESEARCH R-2], retrieval benefit, sidecar packaging/security evidence, SP benefit, and deployment data policy. An open research flag blocks only the work named in that flag; it does not secretly authorize surrounding implementation.

## 12. Risks and stop conditions

| Risk | Evidence response | Stop or narrow condition |
|---|---|---|
| Platform-native memory covers buyer needs | Buyer interviews and current-platform audit [RESEARCH R-1] | Apply TRIAGE kill criteria; internal Light Harness value is assessed separately |
| Lifecycle policy does not improve recall | Like-for-like disclosed baselines [RESEARCH R-3] | Do not claim technical premise if improvement is below the triage threshold |
| Memory poisoning or cross-scope leakage | Adversarial and property suites | Major isolation or instruction/authority flaw never ships |
| Dual storage profiles consume excessive effort | Shared contract suite and measured maintenance cost | Narrow server or embedded scope instead of pretending parity |
| Intentions spam users | Delivery precision, dedupe, and user dismissal metrics | Disable proactive/semantic channels until precision is acceptable |
| SP creates stale or wrong-place behavior | No-memory fixture comparison [RESEARCH R-5] | Drop SP route ranking; never respond with coordinate replay |
| Scope expands into another agent harness | Ownership and task review | Stop the task; FAUNA remains memory-only |

## 13. Evidence map

- [`waves/wave-1-animal-memory.md`](waves/wave-1-animal-memory.md) and [`waves/wave-1b-mammalian-memory-types.md`](waves/wave-1b-mammalian-memory-types.md): animal-memory analogies.
- [`waves/wave-2-human-memory-science.md`](waves/wave-2-human-memory-science.md) and [`waves/wave-2b-human-context-memory.md`](waves/wave-2b-human-context-memory.md): human cognitive evidence.
- [`waves/wave-3-ai-memory-landscape-2026.md`](waves/wave-3-ai-memory-landscape-2026.md): historical product, market, and engineering research.
- [`waves/wave-4-cross-species-synthesis.md`](waves/wave-4-cross-species-synthesis.md): cross-species design synthesis.
- [`waves/wave-5-architecture-blueprint.md`](waves/wave-5-architecture-blueprint.md): original architecture; superseded where v3 or ADRs differ.
- [`waves/wave-6-prd-addendum.md`](waves/wave-6-prd-addendum.md): source and rationale for FR-27..59.
- [`waves/wave-7-species-report-reconciliation.md`](waves/wave-7-species-report-reconciliation.md): source, limitations, and acceptance candidates for FR-60..62.
- [`TRIAGE.md`](TRIAGE.md): opportunity gate, historical audits, and kill criteria.

All biological mappings are analogies. All performance, reliability, demand, and quality claims require the named evaluation before they become product claims.

## 14. Revision record

- **1.0 — August 2026:** original broad product and research PRD.
- **3.0 — 2026-11-06:** owner-requested reconciliation against Claude Code `mystandard` v2; freezes the v3 documentation goal, narrows the wedge, integrates FR-1..62, records current ownership and release gates, resolves stale architecture/open-question conflicts, and links explicit research flags. Version 3.0 is the requested document version; no v2 product PRD was published.
