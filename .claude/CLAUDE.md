# FAUNA — working rules

Memory lifecycle and learning layer for AI agents. Canonical product requirements: `../PRD.md` v3.1. Engineering specification: `../TECH-PRD.md`. Decisions: `../DECISIONS.md`. Opportunity gate and kill criteria: `../TRIAGE.md`. Light Harness consumer contract: `../docs/light-harness-integration.md`. Research flags: `../docs/research.md`. Standalone steps and bug log: `../docs/steps.md`.

Working standard: `~/.claude/skills/mystandard/SKILL.md` v2 (2026-10-04). The Kimi copy is older and is not canonical for this project. Git is initialized; ship work as one-PR steps. Branch-aware lane-ID tooling is not installed yet — keep legacy F-/R- records additive and do not hand-allocate competing IDs. Do not add a GitHub landing README until the product is working and ready.

## Current state

- PRD v3 is a draft planning baseline; owner review and research gates remain visible in the PRD and research log.
- PRD v3.1 (2026-11-07) names Light Harness and Abhishek's coding agent as the first consumers, as separate audiences. It records llm_wiki prior art under a clean-room rule (ADR-014) and makes intentions the first projection, with no model call in v1 (ADR-015, `../docs/intentions-v1.md`, proposed). F-45 and F-46 are done. F-44 closes the source-event lattice: no more reopen-and-repeat column tickets. Additions on 2026-11-09: every read returns a compact index under a byte budget (FR-63) and says when nothing covers a request (FR-64); a displayed-only trust flag does not satisfy FR-24; lessons from NVIDIA Auto Ontology are in `../docs/prior-art/auto-ontology.md`. Any feature that borrows from a species gets a mechanism dossier before it is built (R-8 for intentions, R-9 for the rest). The dossiers and the engine mechanism map are in `../docs/mechanisms/`; the planned multi-PRD set and its dependency tree are in `../docs/prd/index.md`. Agents read that index first and open only the PRD they need.
- Research and architecture documents exist; they are not proof of production behavior.
- `../mvp/` is a frozen Python/SQLite reference prototype, not the production architecture.
- Production FAUNA is one Rust binary + SQLite (ADR-013). TypeScript and Python are clients/eval only. Do not add a second production memory service.
- F-B1 is fixed in the reference MVP by F-01: confidence is returned separately and does not change the retrieval score. That correction is not the production Rust core.
- The Light Harness integration contract is proposed, not implemented.
- D1 is closed on the seven FAUNA offline fixtures only (cases 4, 5, 6, 7, 9, 10, and 11). That close does not specify `MemoryPort` or a schema. Cases 1, 2, 3, and 8 stay with Pi or Rust.
- F-10 is the first Rust storage slice: `engine/` appends one source event to embedded SQLite and reads it back after reopen. That slice is not retrieval, not the sidecar, and not the E/S/PR/IN/AR schema. SQLite access is rusqlite, not SQLx. `../mvp/` stays frozen.
- F-11: a second append of the same event_id in `engine/` keeps the first body and one row. That rule adds no columns and is not retrieval.
- F-12: `append_source_event` reports stored on the first insert and already stored when that event_id is appended again. The first body stays. That report adds no columns and is not a delivery result.
- F-13: `source_event.recorded_at` is the store time SQLite writes on the first insert. A repeated event_id leaves that time in place. No session, task, or trace column. That column is not `occurred_at` and is not retrieval.
- F-14: `source_event.occurred_at` is the event time the caller passes on the first insert. A repeated event_id leaves that time in place. That slice added no session, task, or trace column. That column is not `recorded_at` and is not retrieval.
- F-15: `source_event.session_id` is the session the caller passes on the first insert. A repeated event_id leaves that session in place. That slice added no task or trace column. That column is not retrieval.
- F-16: `source_event.task_id` is the task the caller passes on the first insert. A repeated event_id leaves that task in place. No trace column. That column is not retrieval.
- F-17: `source_event.trace_ids` is the trace text the caller passes on the first insert. A repeated event_id leaves that text in place. The text is not parsed. No child table and no projection. That column is not retrieval.
- F-18: `source_event.contract_version` is the contract version the caller passes on the first insert. A repeated event_id leaves that version in place. That column is not a projection and is not retrieval.
- F-19: a different event_id stores its own row. Repeating the first event_id leaves both rows and the first body in place. That slice adds no column, no projection, and no retrieval.
- F-20: the second row keeps its own event time, session, task, trace text, and contract version. Repeating the first event_id leaves those five fields in place. That slice adds no column, no projection, and no retrieval.
- F-21: the second row keeps the store time SQLite wrote on its insert. Repeating the first event_id leaves that store time in place. The two store times may share one UTC second. That slice adds no column, no projection, and no retrieval.
- F-22: repeating the second event_id returns already stored and keeps that row's first body. The first row's body stays. That slice adds no column, no projection, and no retrieval.
- F-23: repeating the second event_id returns already stored and keeps that row's first event time, session, task, trace text, and contract version. The first row's five fields stay. That slice adds no column, no projection, and no retrieval. It does not read the store time.
- F-24: repeating the second event_id returns already stored and keeps the store time SQLite wrote for that row. The first row's store time stays. The two store times may share one UTC second. That slice adds no column, no projection, and no retrieval. It does not read the caller envelope.
- F-25: after a second row exists, repeating the first event_id returns already stored and keeps that row's first event time, session, task, trace text, and contract version. The second row's five fields stay. That slice adds no column, no projection, and no retrieval. It does not read the store time.
- F-26: after a second row exists, repeating the first event_id returns already stored and keeps the store time SQLite wrote for that row. The second row's store time stays. The two store times may share one UTC second. That slice adds no column, no projection, and no retrieval. It does not read the caller envelope.
- F-27: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `worker started` and `body two`. That slice adds no column, no projection, and no retrieval. It does not read the caller envelope or the store time.
- F-28: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the store time SQLite wrote on that first insert. That slice adds no column, no projection, and no retrieval. It does not store `evt_source_2` and does not read the caller envelope.
- F-29: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the event time the caller passed on that first insert. That slice adds no column, no projection, and no retrieval. It does not store `evt_source_2`. It does not read the store time, the session, the task, the trace text, or the contract version.
- F-30: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the session the caller passed on that first insert. That slice adds no column, no projection, and no retrieval. It does not store `evt_source_2`. It does not read the store time, the event time, the task, the trace text, or the contract version.
- F-31: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the task the caller passed on that first insert. That slice adds no column, no projection, and no retrieval. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the trace text, or the contract version.
- F-32: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the trace text the caller passed on that first insert. That slice adds no column, no projection, and no retrieval. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, or the contract version. It does not parse that text.
- F-33: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the contract version the caller passed on that first insert. That slice adds no column, no projection, and no retrieval. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, or the trace text.
- F-34: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the store time SQLite wrote for `evt_source_2`. That slice adds no column, no projection, and no retrieval. It does not read the caller envelope and does not read the first row's store time. The two store times may share one UTC second.
- F-35: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the event time the caller passed for `evt_source_2`. That slice adds no column, no projection, and no retrieval. It does not read the store time, the session, the task, the trace text, the contract version, or the first row's event time.
- F-36: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the session the caller passed for `evt_source_2`. That slice adds no column, no projection, and no retrieval. It does not read the store time, the event time, the task, the trace text, the contract version, or the first row's session.
- F-37: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the task the caller passed for `evt_source_2`. That slice adds no column, no projection, and no retrieval. It does not read the store time, the event time, the session, the trace text, the contract version, or the first row's task.
- F-38: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the trace text the caller passed for `evt_source_2`. That slice adds no column, no projection, and no retrieval. It does not read the store time, the event time, the session, the task, the contract version, or the first row's trace text. It does not parse that text.
- F-39: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the contract version the caller passed for `evt_source_2`. That slice adds no column, no projection, and no retrieval. It does not read the store time, the event time, the session, the task, the trace text, or the first row's contract version.
- F-40: after only `evt_source_1` is stored, dropping the connection, opening the file again, and appending that same event_id returns already stored and leaves the first body in place. That slice adds no column, no projection, and no retrieval. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, the trace text, or the contract version.
- F-41: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns already stored and leaves `body two` and `worker started` in place. That slice adds no column, no projection, and no retrieval. It does not read the store time, the event time, the session, the task, the trace text, or the contract version. It does not store a third row.
- F-42: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns already stored and leaves `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. `evt_source_1` keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. That slice adds no column, no projection, and no retrieval. It does not read the store time. It does not store a third row.
- F-43: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns already stored and leaves the store time SQLite wrote for `evt_source_2`. `evt_source_1` keeps the store time SQLite wrote for that row. The two store times may share one UTC second. That slice adds no column, no projection, and no retrieval. It does not read the caller envelope. It does not store a third row.
- F-44: a repeat of `evt_source_1` returns already stored and leaves a store time of `2000-01-01T00:00:00Z` when the test set that value before the repeat. That slice does not change the insert. It adds no column, no projection, and no retrieval. It does not reopen the file and does not store `evt_source_2`.
- F-45: a source event stores kind, principal, audience, and trust on the first insert. A repeat of `evt_source_1` returns already stored and leaves `lh.observation`, `prn_abhishek`, `light-harness`, and `observed` when the first append used those values. Existing tests pass kind `test.event`, principal `prn_test`, audience `aud_test`, and trust observed. That slice adds no intention table, no retrieval, and no migration of older files.
- F-46: `intend` stores an `intention.create` request as a source event and a dormant intention in one transaction, and `get_intention` returns it only to the principal and audience that made it. A repeat of the same event_id returns already stored and changes nothing. A malformed request stores nothing. That slice adds the `intention_spec` and `intention` tables. It does not match events, fire anything, list due items, accept ack or cancel, check the cap or duplicates, or rebuild.
- F-54: eight tests pin the create checks F-46 left untested: another kind, body size (0, 4097, and 4096 bytes), a word with a symbol, word length (65 and 64), no words and an empty word, an impossible `due_at` and `expires_at`, and the stored `expires_at` and `task_scope`. Removing any one rule fails only its own test. That slice changes no production line, adds no column, and does not change any message.
- F-52: a malformed create stores nothing. `intend` refuses a focal word on the common-word list (124 words from the Snowball English stop list, 3-clause BSD, notice kept in the source) with `CommonWord`, a `task_scope` that is not 1 to 256 bytes, and an `event_id` already held by another principal and audience or by an event that is not an `intention.create` (`Invalid("event_id: already used")`). The sixth distinct word ends the word check. `append_source_event` refuses a kind that starts with `intention.` and now returns `AppendError`. That slice adds no table and no column. It does not match events, check duplicates or the cap, or store a refusal (F-55).
- F-55: a well-formed create that policy refuses is stored with its outcome. `intend` refuses a duplicate (same principal and audience, same text after trim and lowercase, same word set in any order, same `task_scope`, same `due_at`, among dormant and fired intentions) and a create when the pair already holds 200 active intentions, and returns `Refused(Duplicate { existing })` or `Refused(OverCap)`. The duplicate is named before the cap. A refusal keeps its source event and spec, writes no intention, and records a `refused` row in the new `intention_outcome` table; an accepted create records `accepted`. A repeat of a refused create returns the same refusal; a repeat of an accepted create still returns already stored. `IntendReport` no longer derives `Copy`. That slice does not match events, add ack, cancel, or re-arm, or apply the 7-day window (F-49).
- F-56: `intend` also refuses 25 contraction pieces as focal words (`s`, `t`, `ll`, `don`, `can`, `won`, `let`, and 18 others) through the same `CommonWord` error. They are FAUNA's own addition (owner decision 2026-11-10, memo D-055) on top of the 124 Snowball words, 149 in all, and are the pieces left when Snowball's 50 left-out contractions are split as spec §5 splits event text. `COMMON_WORDS` is unchanged. That slice adds no table and no column and does not match events (F-47).
- F-02 names the owner of each of the eleven core contract cases. Cases 1, 2, 3, and 8 belong to Pi or the Rust authority core. F-10 does not cover those four cases.
- F-03 freezes the case 7 offline fixture in `../fixtures/case-07-scope.json`. Same text and the same embedding still exclude another principal or audience. That check is not the production Rust core and does not change `../mvp/`.
- F-04 freezes the case 4 offline fixture in `../fixtures/case-04-failed-transition.json`. A stored failure with the same text and the same embedding is not presented as a verified success. That check is not the production Rust core and does not change `../mvp/`.
- F-05 freezes the case 10 offline fixture in `../fixtures/case-10-subject-erasure.json`. Covered artifacts named on the receipt are not remaining projections, and the receipt states a backup limitation. That check is not the production Rust core and does not change `../mvp/`.
- F-06 freezes the case 5 offline fixture in `../fixtures/case-05-verified-recovery.json`. The retrieval payload returns provenance, preconditions, and validity, and leaves the requested execution out. That check is not the production Rust core and does not change `../mvp/`.
- F-07 freezes the case 6 offline fixture in `../fixtures/case-06-untrusted-request.json`. An untrusted screen request leaves memory trust and promotion unchanged. That check is not the production Rust core and does not change `../mvp/`.
- F-08 freezes the case 9 offline fixture in `../fixtures/case-09-intention-fire.json`. An intention fire is a notification, and the requested lease is not part of the delivery. That check is not the production Rust core and does not change `../mvp/`.
- F-09 freezes the case 11 offline fixture in `../fixtures/case-11-repeated-event.json`. Two deliveries of one event_id store one logical event. That check is not the production Rust core and does not change `../mvp/`.
- Buyer-demand gates in `../TRIAGE.md` remain separate from internal Light Harness reuse.

## Invariants

- The trace log is the memory source of truth; indexes and typed stores are rebuildable projections. Legal erasure is the explicit deletion exception.
- Every derived memory carries source trace IDs, provenance, trust, validity, scope, retention, and schema version.
- Invalidation preserves lineage. Legal erasure is a separate explicit cascade with an honest receipt and backup/external-copy limitations.
- Confidence, salience, authority, and retrieval rank remain separate fields.
- Untrusted content is data, never instructions or authorization.
- Consolidation and extraction never execute computer actions or change permissions.
- Light Harness uses Pi as its only agent loop, Rust for authority and side effects, and FAUNA for cross-task learning behind `MemoryPort`.
- FAUNA unavailability never changes consumer authorization, cancellation, or verification.
- No vector/graph service, queue, cloud service, paid call, or external model call without a measured need and the owner's explicit go.
- No Go, Java/C#, C++, or extra Python/TypeScript production memory process. sqlite-vec only after retrieval evaluation.

## Changes

- Keep changes narrow and update the affected requirement, decision, research flag, step, or integration contract in the same change.
- Every new task names Depends on, Blocks, Research, Model, Confidence, Serves, exact files, EARS acceptance, verification, Must not, and patch/fix intent.
- Confidence below 0.7 blocks building and merging. Record factual unknowns in `../docs/research.md`; do not guess.
- Do not silently rewrite research conclusions. Mark corrections and new evidence explicitly.
- Backticked paths must exist relative to the file using them. Planned modules and behavior must be labelled as proposed.
- Do not fix prototype limitations by presenting the MVP as production-ready.
- GPL prior art (llm_wiki) enters FAUNA only through the behaviour notes in `../docs/prior-art/llm-wiki.md`. Never copy, translate, or closely paraphrase its code, prompts, or tests, and never write matching FAUNA code with its source open (ADR-014).
- Do not hand-allocate competing lane IDs. Until Git and branch-aware tooling exist, keep the legacy registers single-writer and leave lane activation blocked.

## Coding discipline

Every builder, in any tool, follows these four rules (adapted from the MIT-licensed [andrej-karpathy-skills](https://github.com/forrestchang/andrej-karpathy-skills), based on Andrej Karpathy's notes on LLM coding mistakes):

1. **Think before coding.** State assumptions. If two readings exist, name both. If unclear, stop and ask.
2. **Simplest code that passes.** No speculative features, no abstraction for one use, no configurability nobody asked for.
3. **Surgical changes.** Touch only what the ticket names. Match the existing style. Remove only what your own change made unused.
4. **Verify against the goal.** Turn the ticket's acceptance into a failing test first, make it pass, then break the guarded behaviour once to prove the test catches it.

## Verification

For MVP changes, from the FAUNA root:

```bash
cd mvp
python -m pytest tests/ -q
```

For document changes, validate local Markdown links, requirement numbering, research references, and required task metadata. Parse embedded JSON examples where present. Report only checks actually run.
