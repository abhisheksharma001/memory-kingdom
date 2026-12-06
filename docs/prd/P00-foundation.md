---
id: P00
title: Foundation
status: draft
depends_on: []
blocks: [P01, P02, P03, P04, P10, P11, P12]
serves: [FR-1, FR-21, FR-24, FR-63, FR-64, NFR-5, NFR-6]
mechanism: none
research: []
confidence: 0.85
updated: 2026-11-10
---

# P00 — Foundation: event log, scope, trust, and read rules

Umbrella: [`../../PRD.md`](../../PRD.md) §0, §6, FR-1, FR-21, FR-24, FR-63, FR-64, NFR-5, NFR-6. Decision: [ADR-016](../../DECISIONS.md#adr-016--log-order-and-recorded-policy-outcomes). Index: [`index.md`](index.md).

## 1. Goal

Give every later engine part one append-only, ordered, scoped, and trust-labelled event log, plus one set of read rules, so each part can be built and tested on its own.

## 2. Mechanism logic

None. The foundation is engineering. It enforces three of the cross-cutting rules in [`../mechanisms/README.md`](../mechanisms/README.md): never overwrite (rule 1), keep trust apart from every other field (rule 2), and pay per use under a byte budget (rule 4).

## 3. Rules

1. **The log is the truth.** `source_event` is append-only. Nothing updates or deletes a row except legal erasure (P08), and the owner's delete of recorded prompts and tool results with their fire rows (F-51.8f, memo D-086). The first insert of an `event_id` wins for every column (FR-1). F-10..F-43 prove this for the eight current columns; F-44 closes the store-time case.
2. **Log order is an explicit sequence.** Each row gets `seq` at its first insert. It never changes, it only grows, and it is never reused, even after a row is deleted (F-53). Every "before" or "after" in any PRD means `seq` order. `recorded_at` is an audit stamp with one-second resolution and is never used for order. SQLite's hidden row number is not used either: VACUUM may change it in a table without an explicit `INTEGER PRIMARY KEY` (sqlite.org/lang_vacuum.html, read live 2026-11-09).
3. **Scope comes from the run context.** Every event carries `principal_id` and `audience`. The consumer adapter sets them from its run context, never from model text (FR-21). Every consumer read takes the pair and returns only that pair's records. A read or request that names another pair's record answers as if the record does not exist (NFR-5). A new request's own `event_id` names no record, so this rule does not cover it: an id that is already taken cannot get the same answer as a free one, which is stored. Adapters use unguessable ids instead (P01, spec §6, 2026-11-09). The local profile is one file per tenant and has no tenant column.
4. **Trust is a label the adapter supplies.** Every event carries `source_trust`: `verified`, `observed`, or `untrusted`. Repetition, derivation, and consolidation never raise it (FR-24). Each place that acts on trust has a test that fails when that check is removed; a label that is only displayed does not count.
5. **Kinds have owners.** Every event has a `kind`. Consumer kinds are free text. A reserved prefix belongs to exactly one PRD, which alone defines what those events do:

   | Prefix | Owner |
   |---|---|
   | `intention.` | P01 |

   `append_source_event` refuses a reserved prefix, so only the owning PRD's own calls write those kinds (F-52, planned 2026-11-09).

6. **The caller supplies time.** No decision reads a clock. A read that depends on time takes `now` from the caller. A request that depends on time uses its own `occurred_at`. `recorded_at` is the only clock value the engine writes, and no rule reads it.
7. **Malformed is not stored; refused is.** A request that breaks a validation rule writes nothing, and the error names the field. A well-formed request that policy refuses is stored, and the refusal is recorded with it, so the attempt stays auditable.
8. **Policy outcomes are recorded, not recomputed.** A decision that depends on adjustable policy (a cap, a time window, a word list) is recorded at ingest in an append-only outcome row keyed by `event_id`. Rebuild replays the recorded outcome and never decides again, so changing a setting later cannot rewrite history.
9. **One transaction.** An append and every projection change it causes commit together or not at all.
10. **Rebuild equals live (NFR-6).** Every projection has a rebuild that empties it and replays the log in `seq` order. A test compares the rebuilt rows with the rows kept up to date on each append.
11. **Index first under a budget (FR-63).** Every read that hands items to an agent takes `max_items` and `preview_bytes`. It returns identifiers, previews cut at a character boundary with a `truncated` flag, and a `left_out` count. Full content comes only from a separate call that names one identifier. Nothing to return gives an empty result. Each read states its order, ending with its identifier as the tie-break, so the same state gives the same page. Each PRD states its own defaults.
12. **Say when nothing covers a question (FR-64).** A read that answers a question returns either its answer or `not covered` with a reason, never padding. A list read, such as the due list in P01, returns empty instead. No code is written for this until the first question-answering read (P07).

## 4. Data

`source_event` after F-44, F-45, and F-53:

| Column | Set by | Since |
|---|---|---|
| `seq INTEGER PRIMARY KEY AUTOINCREMENT` | engine | F-53 |
| `event_id TEXT NOT NULL UNIQUE` | caller | F-10 (primary key until F-53) |
| `body` (at most 8192 bytes through `append_source_event`, F-51.2) | caller | F-10 |
| `recorded_at` | engine, audit only | F-13 |
| `occurred_at`, `session_id`, `task_id`, `trace_ids`, `contract_version` | caller | F-14..F-18 |
| `kind`, `principal_id`, `audience` | adapter | F-45 |
| `source_trust` (`verified`, `observed`, `untrusted`) | adapter | F-45 |

`AUTOINCREMENT` is what makes the sequence never reuse a number: without it, SQLite may reuse the number of a deleted last row (sqlite.org/autoinc.html, read live 2026-11-09). Erasure (P08) deletes rows, so this matters.

`seq` may skip numbers. No stored row's number is given to another row. A repeat through `append_source_event`, which commits even when it stores nothing, still uses one up: appending `a`, `b`, `a` again, then `c` gave `c` the number 4 (SQLite 3.54.1, bundled by rusqlite 0.41.1; run on a scratch copy of `6ebc89b` with the F-53 schema, 2026-11-10). A repeated `intend` rolls its transaction back and uses none (memo O-027). So no rule may assume the numbers start at 1 or are consecutive; only their order counts.

Files written before F-45 and F-53 are development files. They are not migrated. A schema version field is added when the first real migration is needed, not before.

*Proposed 2026-12-02 (owner decides; [`../engine-redo-plan.md`](../engine-redo-plan.md), section 9):* that moment is close. Keeping the cue words as given and recording fires in the log are table changes, and a file from the owner's daily use must survive them, so the first of them is the first real migration and the stamp arrives with it. The same read proposes two additions to this log's rules. A fire is recorded in the log and replayed, as rule 8 already requires of every decision that depends on adjustable policy. And an event whose stored body is a worked form (a word set) records the version of the text rules that made it. Probe results: `PRAGMA user_version` reads 0 today, and a file with the table as it was before F-45 opens without an error and then fails on every command.

## 5. API

Rust library calls. Adapters (P10) wrap them; nothing here is a model-callable tool.

- `open(path)` creates the tables.
- `open_shared(path, busy_ms)` (F-51.1) calls `open`, sets that connection's busy timeout, and puts the file in WAL mode, for a file that more than one process uses. `open` sets neither.
- `append_source_event(conn, &NewSourceEvent) -> AppendReport { Stored, AlreadyStored }` (F-45). Proposed in F-52: it returns `Result<AppendReport, AppendError>` and refuses a reserved kind with `AppendError::Invalid`, storing nothing. Since F-51.2 it also refuses a `body` over `EVENT_BODY_MAX_BYTES` (8192 bytes) with `AppendError::Invalid`, storing nothing; the rebuild does not check stored bodies.
- `read_event_meta(conn, event_id)` and `read_event_seq(conn, event_id)` are internal readers for tests. They take no scope, so no adapter may expose them (P10 checks this).
- The budget parameters (`max_items`, `preview_bytes`) and the page shape (`items`, `left_out`, and each item's `truncated`) arrive with the first read that needs them, F-48 in P01.

## 6. Acceptance (EARS)

- WHEN `evt_source_1` is stored AND its `recorded_at` is set to `2000-01-01T00:00:00Z` through the test connection AND the same id is appended again THEN the append SHALL return `AlreadyStored` AND `recorded_at` SHALL stay `2000-01-01T00:00:00Z` (F-44).
- WHEN an event is appended with kind `lh.observation`, principal `prn_abhishek`, audience `light-harness`, and trust `observed` AND the same id is appended with other values THEN the first four values SHALL remain (F-45).
- WHEN `evt_a` then `evt_b` are appended AND `evt_a` is appended again THEN `seq(evt_a)` SHALL be less than `seq(evt_b)` AND `seq(evt_a)` SHALL be unchanged (F-53).
- WHEN the row with the highest `seq` is deleted through the test connection AND a new event is appended THEN the new `seq` SHALL be greater than the deleted one (F-53).
- Every later PRD SHALL include, for each read it adds, one test where another principal or audience gets nothing, and, for each projection it adds, one rebuild-equals-live test.

## 7. Proof test and falsifier

There is no biological rule here, so there is no rival baseline. The proof is the break method: each rule above has one test that fails when the code for that rule is removed, and each ticket names that break. The lattice for repeated appends is closed by F-44 (decision D-043 in the project memo).

Falsifier: if a later PRD cannot state its rule with these columns and has to add a caller-supplied column to `source_event`, the foundation was incomplete. That column is then added here through a new P00 ticket, not inside the other PRD.

## 8. Out of scope

The `MemoryPort` trait and any transport or socket (P10, R-4); retrieval (P07); erasure (P08); a tenant column; migration of development files; encryption at rest; more than one writer process beyond `open_shared` (F-51.1: several processes on one machine and a local disk, one write at a time; NFR-10); the `not covered` code before P07.

## 9. Slices

| Id | Slice | State | Model | Senior review |
|---|---|---|---|---|
| F-44 | A repeat does not refresh the store time | done, PR #50, ticket in [`../steps.md`](../steps.md#f-44--a-repeat-does-not-refresh-the-store-time) | Sonnet 5.5 | not required: one test, confidence 0.90 |
| F-45 | Source events carry kind, principal, audience, and trust | done, PR #51, ticket in [`../steps.md`](../steps.md#f-45--source-events-carry-kind-principal-audience-and-trust) | Sonnet 5.5, high effort | not required: it stores the columns, and no rule reads them yet |
| F-53 | Source events carry an append sequence | done, PR #64, ticket in [`../steps.md`](../steps.md#f-53--source-events-carry-an-append-sequence) | Sonnet 5.5, high effort; Opus 5.5 fills the ticket | Opus 5.5, then Grok 4.7: it moves the primary key of the log that every PRD orders by |

Who builds and who reviews, and why: [`index.md`](index.md#who-builds-and-who-reviews).

Proposed 2026-11-13; F-51.1 is built (PR #214), and so is F-51.2 (PR #225): two P10 steps add to this PRD's calls, and each edits §4, §5, or §8 here in its own build PR. F-51.1 adds `open_shared(path, busy_ms)` beside `open` for a file that more than one process uses, which ADR-016's revisit line names. F-51.2 makes `append_source_event` refuse a `body` over 8192 bytes (built, PR #225). Tickets: [`../steps.md`](../steps.md#f-511--open_shared-open-a-sqlite-file-that-more-than-one-process-uses). F-51.3 adds a module, `redact`, that no existing call uses, and the crate's third dependency, `regex`; F-51.8a adds `stored_form` and F-51.8b adds `recorder` and `serde_json`. None changes a P00 call or table.

F-53 in short: move the primary key to `seq INTEGER PRIMARY KEY AUTOINCREMENT`, keep `event_id` unique so `ON CONFLICT(event_id) DO NOTHING` still applies, add `read_event_seq`, and add the two acceptance tests above. Break: drop `AUTOINCREMENT`; only the delete-last test fails. It comes after F-46 so the filled tickets F-45 and F-46 keep their test counts.

The PRD check, [`../../scripts/check_prd.py`](../../scripts/check_prd.py), ships with this PRD. It fails when a PRD file is missing from the index table, front matter disagrees with the table, the dependency drawing disagrees with the table, the graph has a cycle, or a required field or section is missing.

## 10. Open decisions

None for the owner as of 2026-11-09. Proposed 2026-12-02, for the owner (§4 above): the file stamp, fires recorded in the log, and the text-rules version on a stored word set. Planner choices, open to objection (ADR-016): log order is `seq` with `AUTOINCREMENT`; policy outcomes are recorded and replayed, not recomputed; the local profile has no tenant column.
