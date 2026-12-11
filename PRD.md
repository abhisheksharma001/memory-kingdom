# PRD — FAUNA: Memory Lifecycle and Learning Layer for AI Agents

| | |
|---|---|
| **Version** | 3.2 |
| **Date** | 2026-11-15 |
| **Status** | Draft for owner review. v3.1 added the owner decisions of 2026-11-07; v3.2 brings the current state up to date, applies the 2026-11-15 market and science audits, and records that TRIAGE kill criterion K5 is triggered for the standalone business |
| **Supersedes** | FAUNA PRD v1.0 and the requirement fragmentation in Waves 6–7 |
| **Product standard** | `~/.claude/skills/mystandard/SKILL.md` v2 |
| **Engineering detail** | [`TECH-PRD.md`](TECH-PRD.md), [`DECISIONS.md`](DECISIONS.md) |
| **Evidence** | Waves 1–7; historical claims retain their original evidence dates. Audits of 2026-11-15: [`docs/audits/2026-11-15-market-audit.md`](docs/audits/2026-11-15-market-audit.md) and [`docs/audits/2026-11-15-science-audit.md`](docs/audits/2026-11-15-science-audit.md) |

## 0. Frozen product contract

**Goal:** Provide an embeddable memory lifecycle layer that helps agents retain useful experience, remember commitments, revise stale knowledge, and erase covered data verifiably without becoming an agent runtime or an authority boundary.

**Goal status:** Frozen for the v3 documentation baseline by the owner's v3 revision directive. A goal change requires a new dated revision and cannot retroactively turn a failed evaluation into a success. Revision 3.1 (2026-11-07) changes only the list of first internal consumers below; the goal sentence, success criteria, exclusions, and money ceiling are unchanged.

**Revision 3.2 note (2026-11-15):** v3.2 changes no goal, success, exclusion, or money wording in this section.

**Goal status addition (2026-11-15):** TRIAGE kill criterion K5 is triggered as of 2026-11-15: Google and OpenAI ship native, event-triggered follow-up layers ([`TRIAGE.md`](TRIAGE.md) Re-run #3; sources in [`docs/audits/2026-11-15-market-audit.md`](docs/audits/2026-11-15-market-audit.md)). For the **standalone business**, K5's own text applies: "beachhead dies; wedge continues on compliance alone; re-assess viability honestly." TRIAGE Verdict #3 adds: re-triage from scratch before any go-to-market work, with no replacement thesis. K5 does not change what the two first internal consumers need; whether that internal use is worth the build is the owner's call, not a market question. Buyer research (R-1) was parked by the owner on 2026-11-15 (§11).

**For whom:**
- Primary product user: an agent-platform engineer who needs explicit memory lifecycle behavior rather than another opaque vector store.
- First internal consumers (revised 2026-11-07): Light Harness, which needs cross-task recovery learning and bounded computer place/route memory; and Abhishek's coding agent (Claude Code first), which needs commitments that survive across sessions.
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

As of 2026-11-07 the production Rust engine (`engine/`) stored one append-only `source_event` table (F-10..F-43), and no projection existed.

As of 2026-11-15 the engine is one Rust library, `engine/src/lib.rs` (about 9,400 lines, 171 tests). It holds two finished parts:

- **The append-only event log (P00).** A repeated `event_id` keeps its first row; every stored field survives closing and reopening the file; each event carries kind, principal, audience, trust, and an append sequence number (F-10..F-45, F-53).
- **The whole reminder engine (P01).** Create with guards; duplicate and cap refusals (200 active reminders per principal and audience); word-cue and time-cue firing; a due list with an item limit and a preview size; acknowledge, cancel, and re-arm with trust rules (an `untrusted` request is refused); rebuild from the log; Unicode folding of cue words and event text (F-46..F-50, F-52, F-54..F-63). Specification: [`docs/intentions-v1.md`](docs/intentions-v1.md).

Not built: the rest of the coding-agent adapter (as of 2026-12-11 its program, `fieldjay-coding`, exists in the engine crate, and steps F-51.1 to F-51.4, F-51.6a to F-51.6c, F-51.8a to F-51.8f, F-51.9, F-51.10, F-51.12, F-51.13, and F-51.16 are merged; not done are the session-start hook's live check (F-51.5), the sandbox trial (F-51.7), the live check of the model's create path (F-51.9), and the owner's demo check (F-51.9a), and F-51.14 and F-51.15 are written tickets with no code; each step's state is in [`docs/steps.md`](docs/steps.md)), an install and uninstall path run once on a clean machine, facts and revision, retrieval, consolidation, forgetting, erasure, the Light Harness sidecar, the evaluation harness, and identity. There is no LICENSE file at the repository root; `engine/Cargo.toml` declares Apache-2.0. FAUNA has no outside user. Part-by-part status: [`docs/prd/index.md`](docs/prd/index.md).

Reference-MVP defect F-B1 was corrected by F-01: confidence no longer affects MVP ranking, and the invariance test is the guard. The MVP remains evidence about a prototype, not proof of the v3 product requirements.

This v3 revision corrects four earlier documentation errors:

1. Replaces the broad “bio-inspired composite” pitch with the triage-supported lifecycle/write-path wedge.
2. Makes ADR-007 through ADR-012 decisions visible instead of listing settled questions as open.
3. Integrates FR-27..59 and candidate FR-60..62 into one requirement register.
4. Separates standalone business demand from internal Light Harness usefulness; internal reuse does not prove buyer demand.

Revision 3.2 (2026-11-15) adds one correction:

5. Removes the implication that intentions fill an unserved market gap. The 2026-11-15 market audit found native event-triggered follow-ups from Google and OpenAI (TRIAGE K5) and small open-source projects that ship cue-fired reminders and signed erasure certificates (§2). It also brings the "current state" passages in §1, §4, §10, and §11 up to the engine as built.

## 2. Problem and product wedge

Agents need more than similar-text lookup:

- Commitments must survive interruption and fire at the right cue.
- Facts must become invalid without losing their history.
- Repeated benign events should not create unlimited duplicate projections.
- Risk memories must remain scoped and must not disappear because one context became safe.
- Retrieval must expose confidence, provenance, validity, and salience as different properties.
- Erasure must cover derived records and indexes, with limitations stated honestly.
- Memory must cost fewer tokens than the context it replaces: a short index first, full content only when asked for (added v3.1).
- Computer-use agents need verified recovery and place/route experience, not saved coordinates treated as permanent truth.

**One wedge:** make the memory write path and lifecycle explicit, testable, and governable. Intentions are the beachhead use case; provable forgetting and scoped learning are the lifecycle consequences. Biological research informs design hypotheses; evaluations decide whether those hypotheses survive. (Note 2026-11-15: with TRIAGE K5 triggered, "beachhead" here means the first projection built for the two internal consumers, not evidence of an unserved market; see "Market status" below.)

The original market sizing and competitor claims remain historical research, not current facts. No new market or willingness-to-pay claim is made here. [RESEARCH R-1] The 2026-11-15 market audit corrects the competitor, pricing, and regulatory claims (for example, the EU AI Act high-risk date for Annex III systems is now 2 December 2027); see [`docs/audits/2026-11-15-market-audit.md`](docs/audits/2026-11-15-market-audit.md).

**Market status (added 2026-11-15).** As of 2026-11-15, TRIAGE kill criterion K5 is triggered. Google's Gemini Tasks run "when you receive an email that satisfies a Gmail filter" or on a topic event, and ChatGPT team tasks run on Gmail and Slack events. Two small open-source projects ship cue-fired reminders for coding agents: humemory (MIT, npm 0.2.16; time, file, branch, and error cues, shown through a Claude Code session-start hook) and Cuba-Memorys (Rust, Apache-2.0, 30 GitHub stars; triggers on entity access, session start, or error match). Signed erasure certificates ship in small open-source projects (inspeximus, Lethe Delete); no large vendor or platform ships signed erasure receipts. Research covers the same ground: 2026 papers on prospective memory for agents (arXiv 2611.05731, 2610.27400, 2609.01272) and a public benchmark, PM-Bench (arXiv 2607.12385). Intentions stay the first projection for the internal consumers. Evidence: [`docs/audits/2026-11-15-market-audit.md`](docs/audits/2026-11-15-market-audit.md).

**What FAUNA does differently (behaviours, not market claims).** Reminders fire by deterministic rules on the agent's own events, with no model call. The engine refuses an acknowledge, cancel, or re-arm request labelled `untrusted`, and the planned coding-agent adapter labels every model call `untrusted`, so a request a model originates cannot close a reminder. Each enforcement point built so far has a test that fails when its check is removed, as FR-24 requires and each P01 ticket's break test checks. Reminder state is rebuildable from the log (F-50). Whether any buyer values these behaviours is unknown [RESEARCH R-1].

**Prior art (added 2026-11-07):** [llm_wiki](https://github.com/nashsu/llm_wiki) compiles a person's documents into an LLM-maintained markdown wiki. Its three layers (immutable sources, derived pages, rules) match FAUNA's source-log-plus-projections model. It keeps no version lineage when it revises a page, leaves derived text behind when a source is deleted, has no intentions or scopes, and calls an LLM on every ingest. FAUNA adopts its deterministic provenance merge now and holds several other patterns for later tickets. It is GPL-3.0, so FAUNA uses behaviour notes only (ADR-014). Evidence and dispositions: [`docs/prior-art/llm-wiki.md`](docs/prior-art/llm-wiki.md). NVIDIA's [Auto Ontology](https://github.com/NVIDIA/auto-ontology) (Apache-2.0, read 2026-11-09) is a semantic layer for agents that query company databases, not agent memory. FAUNA adopts four of its lessons: enforce trust flags rather than display them, load only what a request touches, say when nothing covers a request, and evaluate with and without memory using a deterministic checker. Evidence: [`docs/prior-art/auto-ontology.md`](docs/prior-art/auto-ontology.md).

## 3. Users and jobs

| User | Job to be done | First observable result |
|---|---|---|
| Agent-platform engineer | Add persistent commitments and sourced facts without building lifecycle infrastructure | An intention fires once at a tested cue; stale facts leave default retrieval with lineage intact |
| Light Harness runtime | Learn from verified computer-use outcomes and recover from interruption | A matching recovery is returned with provenance and preconditions, but no action runs |
| Operator | Inspect and correct memory without trusting model-generated content blindly | Lineage, scope, trust, confidence, validity, and retention are visible through a control plane |
| End user | Correct or erase information about themselves | Corrections preserve history; erasure returns a scoped receipt with limitations |
| Multi-agent operator | Share selected knowledge without cross-principal leakage | Disabled by default; any later sharing passes audience and provenance checks |

## 4. Release scope

### 4.0 First public slice (v0.1), proposed 2026-11-15, owner decides

Nothing in this subsection is built or decided. On 2026-11-15 the owner asked for a public launch plan aimed at about 2026-12-15; a launch plan is drafted separately (proposed). That request does not reopen R-1 (§11), and a public release is not a claim of demand, benchmark advantage, compliance, or production readiness.

**In v0.1 (proposed):**

- The reminder engine as built (P01, §1).
- The coding-agent adapter, steps F-51.1 to F-51.10 ([`docs/intentions-v1.md`](docs/intentions-v1.md) §11), once built and reviewed.
- Local only: one SQLite file per audience on the user's own machine; no network service, no hosted option, no model call.
- One audience: a developer using Claude Code as the coding agent.

**Out of v0.1:** the Light Harness sidecar and `MemoryPort`; facts and revision, retrieval, consolidation, forgetting, subject erasure and receipts (P08), and identity; SDKs, a hosted service, and any MCP server beyond F-51.9's create, list, and get path (if the owner chooses it); any published benchmark result.

**Gates before anyone outside installs it (proposed; the owner sets them):**

1. **Adapter built and reviewed.** F-51.1 to F-51.10 merged, each with the senior review P10 requires ([`docs/prd/index.md`](docs/prd/index.md)).
2. **The owner's own daily use for at least 14 days,** reported as counts of reminders created, fired, missed (expected to fire and did not), and closed.
3. **An install path and an uninstall path,** each run once on a clean machine; the uninstall states what it leaves behind.
4. **A "delete my data" command** that removes the coding audience's database file and its hook entry.
5. **The redaction step (F-51.3) in place,** with its limit stated as FR-23 requires: a secret in a form not on the rule list may persist.
6. **A LICENSE file** at the repository root, and the third-party notice for the common-word list (Snowball English stop list, 3-clause BSD) and the dependencies.
7. **A README a stranger can follow.** The project rule holds a public README back until the product works; this gate is where that rule is met, not waived.

**Two engineering gaps become user-facing at that moment:**

- **No migration.** The engine has no migration for older database files (F-45 and F-53 changed the tables, and F-61 changed how cue words are stored, each without one). A user who upgrades may open a file the new code does not expect.
- **Erasure comes last.** Erasure (P08) is last in the build order, while the adapter will store tool output (F-51.8). A secret that redaction misses would stay in the log with no way to remove it.

**Owner decisions this raises (proposed):**

- A minimal per-audience delete (remove one audience's database file and its write-ahead-log files), built before the adapter stores tool output. It is not FR-25 subject erasure and issues no receipt.
- Taken for the owner's own use on 2026-12-05 (memo D-086) as F-51.8f, built 2026-12-06: the coding audience's recorded prompts and tool results, all or one, with the fires they caused taken back; the database file stays. Gate 4 for anyone else is unchanged.
- A schema-version check on open that refuses a file written by another schema version, with a clear message, rather than reading or changing it.
- Whether to release at all while K5 is triggered and R-1 is parked (§11).

**Added 2026-12-02 (proposed, owner decides).** A second read of the engine on `main` at `99b842a`, with a probe on a scratch copy, is recorded in [`docs/engine-redo-plan.md`](docs/engine-redo-plan.md), section 9. It was asked for by the owner on that day: fix the gaps the first read left, and make the whole design "dynamic" with the same idea. Nothing in this block is built or decided, no requirement id is added or changed, and gates 1 to 7 above are not changed.

*Two more engineering gaps, each run in the probe:*

- **Cue words are kept only in their folded form.** `Staging` is stored as `staging`, and the spelling as given is nowhere in the file. A cue folded by an older rule never fires again, and a rebuild does not repair it. The migration gap above names the cause (F-61); this is its effect. *(2026-12-06: the words as given are kept, F-65; a rebuild repairs nothing until redo step 4 makes the keys again from them.)*
- **The past is worked out again.** A fire is not recorded in the log. A rebuild runs the word match again under the text rules of the day, so after a rule change a rebuild can un-fire a reminder the owner was already shown. *(Closed 2026-12-06 by F-64: fires are recorded and replayed.)*

*The one rule proposed for all of it:* the log keeps what was given and what happened. Every form the engine works out from it names the version of the rules that made it, and is made again when those rules change. Nothing that already happened is decided a second time.

*What "dynamic" means (the owner's answer, 2026-12-02):* worked forms are made again when a rule changes; each set of rules is one ordered table in the program that also feeds the documents, the tests, and the explanation; a fixed list is backed by a count on the user's own events; **and the owner can tighten some rules himself.** An owner setting is a request made by a terminal command and stored in the log, as a close request is: his own blocked cue words, lower limits, and four switches (record tool output, record typed prompts, the agent may create reminders, show due reminders to the agent). A setting can only make the engine stricter than its built-in values, changes no recorded outcome, and closes no reminder. The engine also clamps every setting to its allowed range wherever the setting is read (never above its built-in value, never below its lowest allowed value, and a row that cannot be read is not applied), because the coding agent's shell can write the log file as well ([`docs/intentions-v1.md`](docs/intentions-v1.md) §11); while any setting differs from its built-in value, one line says so to the owner, not only to the model: always on his own terminal commands, and in Claude Code through the session-start hook's `systemMessage` only if a live check shows it arrives in every client he uses. It does **not** mean rules read from a file or an environment variable while the program runs: nothing would bound such a file. The trust rule, who may close a reminder, the redaction rules, and the text rules change only by a code change with a review.

*Before anyone outside installs it, in addition to gates 1 to 7 (proposed):*

1. **A file stamp.** Open refuses a file written by a newer or unknown version and changes nothing in it; it carries an older, listed version forward in one transaction. This sharpens the schema-version check proposed above.
2. **Cue words kept as given,** after the same redaction as other stored text. *(2026-12-06: storage built, F-65, and `intend` refuses a cue word `redact` changes; the caller's wider check waits for F-51.9.)*
3. **Fires recorded in the log,** so a rebuild replays what happened and matches nothing again. This applies ADR-016 ([`DECISIONS.md`](DECISIONS.md)) to the one decision it missed, and needs an addendum to it. *(Built 2026-12-06: F-64.)*
4. **One versioned module for the text rules** (compose, split, fold, the word test), used by every caller, the recorder included. The file stores the version its match keys were made under; a stored word set stores the version that made it. A change of version is a secret-handling change.
5. **A read-only check command** that replays the log, makes every match key again, compares both with the live rows, and lists every reminder a rule change touched.

*After that, at any time (proposed):* the owner settings above; English matching as version 2 of the text rules (a cue word also fires on a piece of a code name, as `staging` in `deployStaging`, and on a plural; on the engine's own miss set 3 of 9 fire in place of 2, and its lure set does not move; for tool output, which is stored without capitals, the pieces are stored only in the room the whole words leave); an explain command; a cue-width count. *(The word split for other scripts, proposed here earlier the same day, was dropped by the owner; see the limit below.)*

*A limit that stays (proposed wording for the published limits):* a script written without spaces (Thai, Lao, Khmer, Chinese, Japanese) cannot use word cues. Cutting such text into words needs a dictionary library, and no new dependency is authorised. The owner's answer (2026-12-02): a create with such a cue word is refused with its own named reason; a time cue works in any script. Also the owner's answer, later the same day: word cues are built for English. In Hindi and other scripts that write with combining marks, many words cannot be a cue word (13 of 30 ordinary Hindi words could), and a short cue word can fire inside a longer one. The owner takes that risk.

*The owner's answers (2026-12-02; the design stays proposed until a senior review and tickets):* "dynamic" means the above; fires are recorded in the log; the repairs are built now, in parallel with the F-51 line, and daily use is not held back for them; the order is the core repairs, then the owner settings, then English matching; nothing from Nostr is built now, and sharing is designed only, as a sealed envelope to an address with no network until the owner's explicit go ([`docs/engine-redo-plan.md`](docs/engine-redo-plan.md), section 10; the writer's choice there is not yet confirmed by the owner); and an Opus session that wrote none of it reviews the plan before any ticket. The full list is in [`docs/engine-redo-plan.md`](docs/engine-redo-plan.md), section 9.9. The date check of 2026-12-10 cannot be met, because the 14 days of gate 2 have not started (F-51.9 is not built on 2026-12-02); the launch plan's fallback date is the working date.

### 4.1 Reference correction

Complete F-01 before reusing MVP ranking. This changes prototype behavior only; it does not make the MVP production-ready.

### 4.2 Core local contract

First production-boundary candidate (status 2026-11-15: of this list, only the append-only source events and the IN projection, the reminders, are built; §1):

- Append-only source events, except explicit legal-erasure cascades.
- E, S, PR, IN, AR projections plus deliberately simple confirmed ID records.
- `MemoryPort`, event-ID idempotency, scoped retrieval, validity, trust, confidence separation, and erasure receipts.
- Supervised local **Rust** FAUNA sidecar over a user-only Unix-domain socket for Light Harness (ADR-013). Python remains research/evaluation only.
- Coding-agent consumer path (proposed 2026-11-07): a session-start hook shows due reminders, and a local tool lets the model create and list them. Changed 2026-11-13 (R-7 answered): the model's calls are always `untrusted`, so the model's tool cannot acknowledge, cancel, or re-arm a reminder; the owner does that from a terminal (a speed bump until the sandbox is set up; `docs/intentions-v1.md` §11). Each audience has its own SQLite file. Still open: the trust label of a typed prompt. [RESEARCH R-7] Design: [`docs/intentions-v1.md`](docs/intentions-v1.md) §11. Status 2026-11-15: steps F-51.1 to F-51.10 are ticketed; none is built; lookup R-7a is still open.
- SQLite embedded storage; artifact references instead of large sensitive blobs.
- No model call on the hot path. External extraction or embedding calls require separate approval and budget.

### 4.3 Standalone server profile

Postgres, pgvector, row-level tenant isolation, MCP/REST adapters, and background workers remain the standalone server direction. This profile is not required for the first Light Harness consumer proof. Its business continuation remains gated by buyer research [RESEARCH R-1], and TRIAGE K5 was triggered on 2026-11-15 (Re-run #3), which requires a re-triage from scratch before any go-to-market work (added 2026-11-15).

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

*Proposed 2026-12-02, owner decides (§4.0):* a form the engine works out from the log also names the version of the rules that made it and is made again when those rules change, and what already happened (an outcome, a fire) is recorded and replayed, never decided a second time. The reminder engine as built does not yet meet either half ([`docs/engine-redo-plan.md`](docs/engine-redo-plan.md), section 9).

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
- **FR-14 — Revision with history (lifecycle).** WHEN retrieval exposes a validated contradiction or correction THEN FAUNA SHALL write a new linked version and preserve the contested earlier report. (Title changed 2026-11-15 from "Reconsolidation with history" after the science audit: FAUNA rejects reconsolidation's in-place rewrite, and the human result failed a pre-registered replication. The id and the requirement text are unchanged.)

### 7.3 Retrieval and context

- **FR-15 — Routed retrieval (core/later channels).** WHEN a query arrives THEN FAUNA SHALL use only enabled scoped channels and return provenance and warnings; adding vector, graph, spatial, or procedure channels SHALL require an applicable query or measured retrieval need.
- **FR-16 — Authority as a separate ranking input (core).** WHEN source authority is used in ranking THEN FAUNA SHALL calculate it from declared trust and experience metadata and expose it separately from confidence.
- **FR-17 — Bounded context assembly (core).** WHEN retrieval context is assembled THEN FAUNA SHALL emit at most four hierarchical chunks by default and provide a source-backed verbatim fallback when compression would lose required meaning.
- **FR-63 — Index first under a byte budget (core, added v3.1).** WHEN a consumer reads from FAUNA THEN the read SHALL accept a byte budget and an item limit, SHALL return a compact index of identifiers, short previews, and a count of items left out within that budget, and SHALL return full content only through a separate call naming the identifier. A read with nothing to return SHALL return an empty result, not filler. Source: [`docs/prior-art/auto-ontology.md`](docs/prior-art/auto-ontology.md) row 2.
- **FR-64 — Say when nothing covers a request (core, added v3.1).** WHEN no in-scope memory meets the read's applicability rule THEN FAUNA SHALL return an explicit not-covered result with the reason and SHALL NOT pad the answer with low-scoring matches. Not covered is never reported as safe or as success. Source: [`docs/prior-art/auto-ontology.md`](docs/prior-art/auto-ontology.md) row 3.
- **FR-18 — Prefetch remains gated (later).** WHEN dream or idle prefetch is proposed THEN it SHALL remain disabled until ADR-009's measured trigger is met and a disclosed evaluation shows benefit.
- **FR-19 — Scoped shared marks (later SH).** WHEN SH is explicitly enabled THEN shared marks SHALL carry source reliability, audience, configurable expiry, and reinforcement metadata and SHALL NOT cross unauthorized scopes.
- **FR-20 — Memory-only checkpoints (later).** WHEN a FAUNA memory snapshot is restored THEN it SHALL support measured relearning evaluation without becoming or replacing a consumer's live task checkpoint.

### 7.4 Interfaces and control plane

- **FR-21 — Narrow consumer interfaces (core).** WHEN an agent integrates with FAUNA THEN it SHALL use the scoped `MemoryPort` contract or an equivalent REST/MCP adapter and SHALL NOT receive control-plane authority through model-callable retrieval tools.
- **FR-22 — Inspectable correction surface (core control plane).** WHEN an authorized operator lists, inspects, corrects, retires, or soft-deletes a memory THEN FAUNA SHALL expose its lineage and scope and record the control-plane decision without letting retrieved content perform the operation.

### 7.5 Governance

- **FR-23 — Redaction before persistence (core).** WHEN sensitive content is ingested THEN configured redaction SHALL occur before persistence and before embedding, external processing, or derived projection creation. Secret formats on the configured redaction rule list SHALL NOT be persisted. WHEN redaction cannot run THEN no body text SHALL be persisted. A secret in a form that is not on the rule list may persist as a disclosed leftover risk; this is not credential storage as a function, which §0 still rules out. FAUNA SHALL state that limit in this requirement's documentation and in any redaction status or receipt text it produces (reworded 2026-11-13 by owner decision on R-7; the earlier wording, "prohibited secrets SHALL NOT be persisted", promised more than any scanner can check).
- **FR-24 — Taint and quarantine (core).** WHEN content or its derived lineage is untrusted THEN default retrieval SHALL quarantine or exclude it according to policy and SHALL NOT promote its trust through repetition or consolidation. A trust or verification flag that is only displayed does not satisfy this requirement; each enforcement point SHALL have a test that fails when its check is removed (clarified v3.1).
- **FR-25 — Honest legal erasure (core).** WHEN an authorized subject erasure completes THEN FAUNA SHALL delete covered source records, projections, indexes, and artifact references in a traceable cascade and return a tamper-evident receipt that states backup and external-copy limitations. A projection derived from several sources SHALL be rebuilt from its remaining sources; removing only the erased source's reference does not satisfy this requirement (clarified v3.1 from [`docs/prior-art/llm-wiki.md`](docs/prior-art/llm-wiki.md) row 7).
- **FR-26 — Residency namespaces (server later).** WHEN a deployment declares a residency requirement THEN all covered reads, writes, derived jobs, and exports SHALL remain in that namespace and produce a data-flow record. [RESEARCH R-6]

### 7.6 Intentions and prospective memory

- **FR-27 — Intention lifecycle (core).** WHEN an intention is created, fired, expired, or cancelled THEN FAUNA SHALL persist its trigger, optional deadline, scope, provenance, and current lifecycle state.
- **FR-28 — Event-cued firing (core).** WHEN an incoming event matches a dormant focal trigger THEN FAUNA SHALL fire at most one logical intention delivery and record the matched source event and channel.
- **FR-29 — Time-cued firing (core).** WHEN a due time intention is observed by the scheduler THEN FAUNA SHALL make it available through the configured delivery path with idempotent retry semantics.
- **FR-30 — Delivery without execution (core).** WHEN an intention fires through push or pull THEN FAUNA SHALL emit a notification or proposal only and SHALL NOT create a lease, approval, or executed action.

**v1 slice (owner decisions 2026-11-07, ADR-015; proposed, not implemented):** pull delivery only; no model call and no embedding; event cues are focal words that must all appear as whole words in a later event of the same principal and audience; time cues fire at a caller-supplied `now`; a fired intention stays due until acknowledged; anyone may create, while cancel and acknowledge need a `verified` or `observed` origin; Light Harness and the coding agent are separate audiences. Added 2026-11-09: a trusted origin may re-arm a fired reminder; duplicates are refused and active reminders capped; very common words are refused as focal words. Specification and slices: [`docs/intentions-v1.md`](docs/intentions-v1.md).

### 7.7 Risk, salience, and contextual safety

- **FR-31 — One-shot verified aversive learning (core).** WHEN a verified novel security, destructive, privacy, or data-loss event occurs THEN FAUNA SHALL immediately write a context-scoped AR record without waiting for repetition.
- **FR-32 — Novelty guard (core).** WHEN a familiar benign or previously processed event repeats THEN the one-shot promotion path SHALL NOT treat repetition alone as new high-consequence evidence.
- **FR-33 — Map before mark (SP later).** WHEN risk or valence references an unknown place THEN FAUNA SHALL require a scoped observation/index record before attaching place-specific meaning and SHALL NOT authorize exploration or action.
- **FR-34 — Delayed outcome linkage (lifecycle).** WHEN an outcome arrives after its originating action THEN FAUNA SHALL link them through stable IDs and source evidence even when they are not adjacent in time.
- **FR-35 — Asymmetric error priority (core).** WHEN negative and positive prediction errors have comparable magnitude THEN negative high-consequence evidence SHALL receive greater review and retention priority without gaining execution authority. (Note 2026-11-15, science audit: an engineering priority, not a biological constant; the human asymmetry evidence is one study of 36 people. The requirement is unchanged.)
- **FR-36 — Fast risk prefilter (core).** WHEN ranked retrieval is requested THEN applicable pinned AR records SHALL be checked first and returned as warnings or defensive data; unavailable risk state SHALL NOT be represented as safe.
- **FR-37 — Context-gated resolution (core).** WHEN a risk is resolved in one context THEN FAUNA SHALL write a separate scoped inhibitory record and re-expose the original risk when its original context returns unless fresh verification applies.

### 7.8 Social transmission

- **FR-38 — Typed shared alerts (later SH).** WHEN an authorized shared alert is received THEN FAUNA SHALL preserve its alert class and recommended response as data or a proposal; any execution SHALL require the consumer's independent authorization.
- **FR-39 — Source reliability ledger (later SH).** WHEN a source's alerts are verified or refuted THEN FAUNA SHALL update that source's scoped reliability history without converting the score into confidence or authority.
- **FR-40 — Unverified social danger claims (core policy/later SH).** WHEN danger knowledge arrives socially rather than from direct verified evidence THEN FAUNA SHALL retain it as a quarantined unverified prior until applicable direct verification.
- **FR-41 — Sensitive third-party information (later SH; narrowed from Wave 6).** WHEN socially charged third-party information is stored or shared THEN FAUNA SHALL apply provenance, minimization, audience, and retention controls and SHALL NOT give reputational content priority merely because it is socially salient.
- **FR-42 — Curated group merge (later SH).** WHEN memories are merged across members THEN FAUNA SHALL preserve unmentioned-item coverage and source identity and SHALL NOT replace the inputs with raw pooled conversation.

### 7.9 Temporal and task context

- **FR-43 — Bounded temporal linking (lifecycle).** WHEN episodes are linked because they occurred close in time THEN FAUNA SHALL use a configurable window and degree cap and preserve separate episode identities. (Note 2026-11-15, science audit: the default window is fitted on fixtures; the mouse study behind it compares within a day with a week and gives no hour figure. The requirement is unchanged.)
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
3. **Prospective:** event-based fixture delivery ≥95% and time-based delivery ≥99%, with duplicate-delivery results disclosed separately. (Note 2026-11-15: a public prospective-memory benchmark exists, PM-Bench (arXiv 2607.12385, COLM 2026; best agent 65.1% F1 per the science audit). A paper proposing a "Prospective Intention Store" (arXiv 2609.01272) reports Set-F1 82.9% on it, per the market audit; abstracts only were read. Whether PM-Bench's tasks can be run by a word-cue engine with no model call is not checked. Owner decision: whether gate 3 is measured on FAUNA's own fixtures, on PM-Bench, or on both. The targets above are unchanged.)
4. **Lifecycle:** contradiction, first-report, renewal, erasure, rebuild, and scope-isolation suites pass against the exact storage profile.
5. **Recovery:** labelled fixtures compare no memory, raw transcript retrieval, and FAUNA recovery retrieval; report completion, wrong recall, token, and latency outcomes. [RESEARCH R-3]
6. **SP:** identical local fixtures compare no-memory and SP-memory runs; report recovery actions, wrong-place actions, completion, and latency. [RESEARCH R-5]
7. **Later bio-inspired gates:** when the corresponding stores are implemented, disclose fixtures and measure Shortcut ≥80% novel-edge composition, Drought ≥90% rare-event recall at 90 days amid distractors, Cache ≥85% perishability ordering, Regeneration ≤50% of cold-start learning steps, and Hibernation ≥90% of unpruned task performance at a 50% budget cut. These are later release targets, not current MVP results.
8. **Standalone quality:** any LongMemEval or competitor comparison publishes model, judge, data, configuration, versions, and per-question outputs. LongMemEval-S ≥70 and a competitive disclosed BEAM-10M result remain later targets; the triage's like-for-like improvement gate still applies. No target is claimed as achieved before that run. (Note 2026-11-15, market audit: vendor self-reports on LongMemEval-S now cluster at 90–96, each with its own answer model, and one third-party site reports 92.0 for a long-context model with no memory system (low confidence). If that holds, the ≥70 target sits below a no-memory baseline, and TRIAGE K3's +5-point threshold may be unreachable for any system. Owner decision: which yardstick gate 8 and K3 use [RESEARCH R-3]. The targets above are unchanged.)

Biological tests are engineering fixtures inspired by the cited behavior, not proof that software reproduces animal cognition.

## 10. Delivery sequence

| Stage | Scope | Exit gate |
|---|---|---|
| D0 — Correct reference defect | F-01 only | MVP confidence invariance proved by breaking; no production claim |
| D1 — Core contract design | `MemoryPort`, schemas, idempotency, scope, trust, erasure, outage semantics | Closed 2026-11-06 on the seven FAUNA offline fixtures only. `MemoryPort` and the schemas are not specified |
| D2 — Embedded core | SQLite source/projections, E/S/PR/IN/AR, simple ID, retrieval, erasure | Offline core and F-01 regression suites green. In progress as of 2026-11-15: the event log and the IN projection (reminders) are built; the rest is not |
| D3 — Light Harness sidecar | Unix socket, supervision, outbox consumer, request limits | Safe local consumer proof; memory outage cannot alter authority |
| D4 — Recovery evaluation | Verified failure/recovery cases and baselines | Measured benefit or stop/revise retrieval design [RESEARCH R-3] |
| D5 — SP profile | Places, landmarks, route edges, redaction, re-anchoring | Beats no-memory baseline without more wrong-place actions [RESEARCH R-5] |
| D6 — Standalone server | Postgres/MCP/REST/workers only after applicable demand and design gates | Owner-approved continuation plus security, isolation, and load evidence [RESEARCH R-1]. As of 2026-11-15: R-1 parked and TRIAGE K5 triggered |

D-stages are sequencing milestones, not PR-sized tasks. Only a filled standalone ticket may start implementation. F-01 is done (D0). F-02 names the owner of each core contract case, and F-03..F-09 freeze the seven FAUNA offline fixtures (cases 4, 5, 6, 7, 9, 10, and 11). On 2026-11-06 Abhishek closed D1 on those fixtures only; that close does not specify `MemoryPort` or a schema, and cases 1, 2, 3, and 8 stay with Pi or Rust.

Status of D2 (rewritten 2026-11-15): the P00 and P01 engine steps are done through F-63. P00 is the append-only event log (F-10..F-45, F-53); P01 is the whole reminder engine (F-46..F-50, F-52, F-54..F-63). R-7 was answered on 2026-11-13, except lookup R-7a. Next is the coding-agent adapter, F-51.1 onward (P10): every step is ticketed and none is built. The Light Harness sidecar (D3) still waits on R-4. Still unbuilt: any install path, facts and revision, retrieval, consolidation, forgetting, erasure, the sidecar, the evaluation harness, and identity. The PRD set and build order are in [`docs/prd/index.md`](docs/prd/index.md); each ticket and its proof is in `docs/steps.md`. Later tickets must name dependencies, blocks, research, model, confidence, files, acceptance, verification, and safety limits.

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
- 2026-11-07: GPL prior art is used through behaviour notes only (ADR-014).
- 2026-11-07: the intention store is the first projection; v1 makes no model call; Light Harness and the coding agent are the first consumers, as separate audiences (ADR-015).

- 2026-11-13: R-7 answered for the coding-agent adapter: every model call is `untrusted`, only the owner's terminal command closes a reminder, and each audience has its own SQLite file ([`docs/intentions-v1.md`](docs/intentions-v1.md) §11); FR-23 reworded.

Still open as of 2026-11-15 (rewritten in v3.2), tracked in [`docs/research.md`](docs/research.md) unless stated:

- **Buyer demand and the launch question** [RESEARCH R-1]. R-1 was parked by the owner on the morning of 2026-11-15. That evening the owner asked for a public launch plan aimed at about 2026-12-15; a launch plan is drafted separately (proposed). That request does not by itself reopen R-1: R-1's own text says reopening needs the owner to approve the interview panel and kill thresholds. Open owner decision: reopen R-1, release v0.1 with no demand claim (§4.0), or hold the release.
- **TRIAGE K5 triggered.** The standalone business needs a re-triage from scratch before any go-to-market work ([`TRIAGE.md`](TRIAGE.md) Verdict #3). Internal use is the owner's call.
- **Pricing** [RESEARCH R-2], **retrieval benefit** (R-3), **sidecar packaging and security** (R-4), **SP benefit** (R-5), and **deployment data policy** (R-6: deployments A and B first; data roles not chosen).
- **Coding-agent adapter:** lookup R-7a, the trust label of a typed prompt [RESEARCH R-7], and the owner's go on `serde_json` (given 2026-12-01), the sandbox after its trial, and F-51.6a's decisions.
- **The yardstick decision** for gate 3, gate 8, and TRIAGE K3 (§9; R-3).
- **R-10** identity (the dossier's owner decisions; proof test not run), **R-11** a rule engine against plain SQLite (no PRD needs one today), and **R-12** fingerprints and checksums (the owner decides whether a P00 slice is written).
- **Nine core requirements with no PRD:** FR-22, FR-23, FR-35, FR-36, FR-37, FR-40, FR-50, FR-51, and FR-52. Homes are proposed in [`docs/prd/index.md`](docs/prd/index.md) (2026-11-15); the owner confirms.
- **The §4.0 decisions:** the minimal per-audience delete, the schema-version check, and whether to release while K5 is triggered. Added 2026-12-02: what "dynamic" means, whether fires are recorded in the log, what a cue word in a script without spaces is answered with, and when the split change is made (the owner then dropped the split, §4.0). The owner answered all four the same day (§4.0); what stays open is the senior review of that design and the three marks of section 8 of [`docs/engine-redo-plan.md`](docs/engine-redo-plan.md).

An open research flag blocks only the work named in that flag; it does not secretly authorize surrounding implementation.

## 12. Risks and stop conditions

| Risk | Evidence response | Stop or narrow condition |
|---|---|---|
| Platform-native memory covers buyer needs | Platform audit re-run 2026-11-15: K5 triggered (Gemini Tasks, ChatGPT team tasks), K2 not; buyer interviews parked [RESEARCH R-1] | K5 applied: the standalone intention beachhead is dead; re-triage from scratch before any go-to-market work, with no replacement thesis (TRIAGE Verdict #3). Internal Light Harness and coding-agent value is assessed separately (updated 2026-11-15) |
| Small open-source projects already ship the same reminder behaviour (added 2026-11-15) | Market audit: humemory and Cuba-Memorys ship cue-fired reminders; inspeximus and Lethe Delete ship signed erasure certificates | Public text describes behaviours only and claims no novelty (§2). If the owner's daily use (§4.0 gate 2) shows an existing project serves the coding agent as well, narrow FAUNA to the internal consumers |
| Exact-word matching misses fires (added 2026-11-15) | The miss count from the owner's daily use (§4.0 gate 2): reminders expected to fire that did not, with the event text kept for review. Literal matching missing paraphrases and inflections is a published v1 limit (R-8) | The owner sets a miss threshold before the 14 days start. Above it, v0.1 is not released to others until a matching change is specified, tested against the F-59 exact, miss, and lure sets, and approved by the owner; no model call is added |
| Reminders pile up because only the owner can close them (added 2026-11-15) | Count of active reminders per audience against the 200 cap (F-55; an expired dormant reminder still counts until acknowledged, F-58) and count of cap refusals in daily use | At the cap a create is refused, never dropped silently. If refusals appear in daily use, the owner decides between a terminal bulk close and another cap before release; the model gets no closer |
| A secret from tool output persists before erasure exists (added 2026-11-15) | The redaction rule list (F-51.3) with its stated limit (FR-23); a test (proposed) that a canary secret in a listed format never reaches the file | Tool output is not recorded (F-51.8b) for anyone but the owner until the minimal per-audience delete exists (§4.0, owner decision); no text claims FAUNA keeps secrets out |
| No migration path for older database files (added 2026-11-15) | The proposed schema-version check on open (§4.0) | A file of another schema version is refused, never read or changed. No outside release until the check exists, unless the owner accepts the risk |
| A change to the text rules changes old reminders (added 2026-12-02) | Probe of 2026-12-02 on a scratch copy of `main` at `99b842a` ([`docs/engine-redo-plan.md`](docs/engine-redo-plan.md), section 9.1): a cue folded by an older rule never fires and a rebuild does not repair it; after a changed split, a rebuild un-fired a reminder that had fired | No change to compose, split, or fold is released to anyone outside until fires are recorded in the log and match keys are made again from the cue words as given (§4.0, proposed 2026-12-02), unless the owner accepts the risk *(2026-12-06: fires recorded, F-64; cue words kept as given, F-65; keys made again waits for redo step 4.)* |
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
- [`TRIAGE.md`](TRIAGE.md): opportunity gate, historical audits, and kill criteria. Its section "Re-run #3" (2026-11-15) records K5 as triggered.
- [`docs/audits/2026-11-15-market-audit.md`](docs/audits/2026-11-15-market-audit.md): market and competitor audit, live and cached sources dated 2026-11-15; kill-criteria table, gap claims, and the top-products bar.
- [`docs/audits/2026-11-15-science-audit.md`](docs/audits/2026-11-15-science-audit.md): 68 science claims re-checked against primary sources on 2026-11-15; per-stage impact.
- [`docs/prior-art/llm-wiki.md`](docs/prior-art/llm-wiki.md): clean-room behaviour notes on llm_wiki (GPL-3.0), read 2026-11-07 at commit `e08cfce`.
- [`docs/prior-art/auto-ontology.md`](docs/prior-art/auto-ontology.md): behaviour notes and lessons from NVIDIA Auto Ontology (Apache-2.0), read 2026-11-09 at commit `c447003`.
- [`docs/prior-art/cavemem-caveman.md`](docs/prior-art/cavemem-caveman.md): behaviour notes and lessons from cavemem (MIT) and caveman (Apache-2.0), read 2026-12-04 at commits `cd470f2` and `41d4d9a`; behaviour only, nothing copied; five steps (F-51.11 to F-51.15) follow from it.
- [`docs/mechanisms/README.md`](docs/mechanisms/README.md): engine mechanism map with one dossier per stage (R-8, R-9), 2026-11-09; the planned PRD set is in [`docs/prd/index.md`](docs/prd/index.md).

All biological mappings are analogies. All performance, reliability, demand, and quality claims require the named evaluation before they become product claims.

## 14. Revision record

- **1.0 — August 2026:** original broad product and research PRD.
- **3.0 — 2026-11-06:** owner-requested reconciliation against Claude Code `mystandard` v2; freezes the v3 documentation goal, narrows the wedge, integrates FR-1..62, records current ownership and release gates, resolves stale architecture/open-question conflicts, and links explicit research flags. Version 3.0 is the requested document version; no v2 product PRD was published.
- **3.1 — 2026-11-07:** owner decisions after the llm_wiki study and grill. Adds Abhishek's coding agent as a first internal consumer beside Light Harness (goal sentence unchanged); records the llm_wiki prior art under a clean-room rule (ADR-014); chooses the intention store as the first projection with no model call in v1 (ADR-015, [`docs/intentions-v1.md`](docs/intentions-v1.md)); clarifies FR-25 so shared projections are rebuilt on erasure; adds R-7; replaces the per-ticket D2 paragraph in §10 with a summary. Additions on 2026-11-09, before merge: Auto Ontology prior art; token cost as a stated need; FR-63 (index first under a byte budget) and FR-64 (say when nothing covers a request); FR-24 clarified so displayed-only trust flags do not count; R-3 method aligned with a with-and-without design that reports tokens; R-8 answered and R-9 dossiers written for six engine stages, with 27 dated corrections to the research waves; ADR-015 addendum (trusted re-arm, duplicate refusal with a cap, common words refused); a planned multi-PRD set with a dependency tree. Addition on 2026-11-13 (R-7 answered, owner decisions): FR-23 reworded as redaction before persistence; the coding-agent path in §4.2 no longer lets the model acknowledge or cancel a reminder.
- **3.2 — 2026-11-15:** makes the document true as of 2026-11-15 and applies the market and science audits of that day. No goal, success, exclusion, or money wording changed, and no requirement id was added, removed, or renumbered. Changes: §0 records that TRIAGE K5 is triggered for the standalone business; §1 states the engine as built (event log and whole reminder engine) and what is not built; §2 adds the market status and prior art (platform event-triggered follow-ups, humemory, Cuba-Memorys, inspeximus, Lethe Delete, the prospective-memory papers and PM-Bench) and states FAUNA's differences as behaviours; §4.0 proposes a first public slice with release gates and two owner decisions; §4.2 and §4.3 get dated status notes; FR-14 is retitled "Revision with history" (text unchanged) and FR-35 and FR-43 get dated notes; §9 gates 3 and 8 get yardstick notes and an owner decision (targets unchanged); §10 and §11 are brought up to date; §12 updates the platform row and adds five risks; §13 adds the audits. Reason: K5 was triggered, the engine moved past the v3.1 text, and two audits found stale claims.
- **3.2, addition of 2026-12-02 (proposed; not a new version):** records a second read of the engine against `main` at `99b842a` and the owner's request of that day to fix its gaps and make the design "dynamic". Adds a dated block to §4.0 (two more engineering gaps, one rule, what "dynamic" means with the owner settings, five proposed gates before an outside install, one limit that stays, and the owner's answers of that day), one proposed sentence to §6, one clause to §11, and one risk row to §12. No goal, success, exclusion, or money wording changed; no requirement id was added, removed, or renumbered; gates 1 to 7 of §4.0 are unchanged. Detail: [`docs/engine-redo-plan.md`](docs/engine-redo-plan.md), section 9.
