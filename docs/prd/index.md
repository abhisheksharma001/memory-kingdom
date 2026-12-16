# FAUNA PRD set — index

Status: plan, 2026-11-09. P00 and P01 are drafted; the other PRD files are **not written yet**. Each one is created in its own PR. `../../PRD.md` stays the umbrella document: frozen goal, success criteria, and the master requirement list (FR and NFR ids). Each PRD here refines one engine part, cites those ids, and never redefines them.

How an agent should use this folder (the LLM Wiki pattern: read the index first, open only what you need):

1. Read this index.
2. Open only the PRD for your task, then its `depends_on` PRDs if needed.
3. Read its mechanism dossier in `../mechanisms/` only when the PRD sends you there.
4. Append every change to `log.md` in this folder.

## The set

| Id | PRD | Engine stage | Depends on | Serves | First build tickets | Gates |
|---|---|---|---|---|---|---|
| P00 | [Foundation: event log, scope, trust, byte budgets](P00-foundation.md) | — | — | FR-1, FR-21, FR-24, FR-63, FR-64, NFR-5, NFR-6 | F-44, F-45, F-53 | — |
| P01 | [Intentions (reminders)](P01-intentions.md) | G | P00 | Success 1, FR-27..30 | F-46, F-54, F-52, F-55, F-56, F-57, F-58, F-47, F-59, F-48, F-62, F-49, F-50, F-60, F-61, F-63 | R-8 answered |
| P02 | Write gate and risk records | A | P00 | FR-2, FR-9, FR-31, FR-32, FR-60; FR-35, FR-37, FR-40 (proposed 2026-11-15, owner confirms) | to be planned | write-gate dossier |
| P03 | Episodes and verified transitions | — | P00, P02 | FR-4, contract cases 4 and 5; FR-51, FR-52 (proposed 2026-11-15, owner confirms) | to be planned | — |
| P04 | Facts and revision | B | P00, P03 | Success 2, FR-7, FR-14, FR-53..55 | to be planned | write-gate dossier |
| P05 | Consolidation | C | P03, P04, P11 | FR-10..13, FR-59 | to be planned | retention dossier; R-3 |
| P06 | Forgetting and accessibility | D | P03, P04 | FR-6, FR-8, NFR-9 | to be planned | retention dossier |
| P07 | Retrieval | E | P02, P04, P06, P11 | Success 4, FR-15..17, FR-63, FR-64; FR-36, FR-50 (proposed 2026-11-15, owner confirms) | to be planned | retrieval dossier; R-3 |
| P08 | Erasure and receipts | H | P03, P04, P05, P07, P12 | Success 3, FR-25 | to be planned | R-6 for policy |
| P09 | Places and routes | F | P07, P10, P11 | Success 6, FR-33, FR-61 | to be planned | R-5 |
| P10 | Transport and adapters | — | P00, P01 | NFR-14, NFR-15, coding-agent surface; FR-22, FR-23 (proposed 2026-11-15, owner confirms) | F-51, split into proposed steps F-51.0 to F-51.9 ([`../intentions-v1.md`](../intentions-v1.md) §11); F-51.1, F-51.2, and F-51.3 are done (PR #214, PR #225, PR #229); F-51.4 to F-51.10 (F-51.6 as 6a and 6b, F-51.8 as 8a to 8c) are ticketed; F-51.3a to F-51.3e (follow-ups from the F-51.3 review: issues #230, #231 with #199, #234, #233, #236) are ticketed | R-4 for the Light Harness sidecar; R-7 answered 2026-11-13, lookup R-7a open |
| P11 | Evaluation harness | — | P00 | R-3 method, token reporting | to be planned | R-3 |
| P12 | Identity and preferences (confirmed records) | — | P00, P02, P04 | FR-3, FR-5, FR-56, FR-57, FR-62, NFR-13 | to be planned | R-10 identity dossier |
| P13 | [Integrity and proof](P13-integrity-and-proof.md) | — | P10 | Success 3 (first slice, if the owner agrees in P13 D-1), FR-6, FR-22, FR-23, FR-25, NFR-6, NFR-12 | IP-1 and IP-2 (claims, docs), IP-3 (R-13); the rest in P13 section 9, not yet filed as F-ids | R-13 to R-18; P13 section 10 owner decisions |

**Homes for nine core requirements (proposed 2026-11-15, owner confirms; project memo item O-006):** each was assigned to the PRD whose EARS trigger it matches. FR-35 (negative evidence gets review priority), FR-37 (a scoped inhibitory record that re-exposes the risk), and FR-40 (social danger claims kept as quarantined priors) are write-gate and risk-record rules, so P02. FR-36 goes to P07 rather than P02 because its trigger is "WHEN ranked retrieval is requested"; P07 already depends on P02 for the risk records it checks first. FR-51 (index a failed expectation with its verified outcome and recovery) and FR-52 (store resumption cues for a parked goal) store a kind of episode, which matches P03 and contract cases 4 and 5; FR-52 could instead sit in P01, but its cue is retrieved on resumption, not fired. FR-50 (scoped indexes for repeated recovery queries) is a retrieval structure, so P07. FR-22 (the operator's inspect-and-correct surface) and FR-23 (redaction before persistence, which step F-51.3 builds) are adapter and control-plane surfaces, so P10. No dependency changed.

## Dependency tree

```mermaid
graph TD
  P00[P00 Foundation] --> P01[P01 Intentions]
  P00 --> P02[P02 Write gate]
  P00 --> P11[P11 Evaluation harness]
  P00 --> P10[P10 Transport and adapters]
  P01 --> P10
  P02 --> P03[P03 Episodes]
  P00 --> P03
  P00 --> P04
  P03 --> P04[P04 Facts and revision]
  P03 --> P05[P05 Consolidation]
  P04 --> P05
  P11 --> P05
  P03 --> P06[P06 Forgetting]
  P04 --> P06
  P02 --> P07[P07 Retrieval]
  P04 --> P07
  P06 --> P07
  P11 --> P07
  P03 --> P08[P08 Erasure]
  P04 --> P08
  P05 --> P08
  P07 --> P08
  P12 --> P08
  P00 --> P12[P12 Identity and preferences]
  P02 --> P12
  P04 --> P12
  P07 --> P09[P09 Places and routes]
  P10 --> P09
  P11 --> P09
  P10 --> P13[P13 Integrity and proof]
```

**Suggested build order:** P00 → P01 → P10 (coding-agent adapter, once R-7 is answered) → P11 → P02 → P03 → P04 → P12 → P06 → P07 → P05 → P08 → P09. Reminders come first because they work without Light Harness and they are the beachhead in `../../TRIAGE.md`. (Note 2026-11-15: TRIAGE K5 is triggered, so the beachhead reason now holds only for the internal consumers, not for the standalone business; `../../PRD.md` §0.) P10 plan after R-7 (2026-11-13; the P10 file is not written yet): one SQLite file per audience. The Light Harness sidecar is the only writer of its file; the coding-agent adapter opens its own file directly, with no sidecar and no socket; both run the same Rust engine (ADR-013). The model's calls are always `untrusted`, and only the owner's terminal command closes a reminder (a speed bump until the sandbox is set up; `../intentions-v1.md` §11). P12 was added on 2026-11-09: PRD §4.2 puts simple confirmed identity records in the first release, and no other PRD covered FR-3 or FR-56. Erasure depends on it because identity data is what a subject erasure most needs to reach.

## Proposed additions, 2026-12-01 (owner confirms)

Nothing in this section is decided, ticketed, or built. It records where three proposal pages of 2026-12-01 would touch this plan, so the owner can accept, change, or strike each line. No PRD row, dependency arrow, or requirement above is changed by it.

- Ideas: [`../prior-art/classical-indian-methods.md`](../prior-art/classical-indian-methods.md). Overall shape: [`../three-questions-architecture.md`](../three-questions-architecture.md). Part-by-part plan with marks: [`../engine-redo-plan.md`](../engine-redo-plan.md).
- **One cross-cutting rule (proposed):** every projection ships with four operations: apply an event, rebuild, check (replay and compare), and explain (why a row is as it is). Reminders have the first two today.

| PRD | Proposed addition | Kind | Before the first outside install |
|---|---|---|---|
| P00 Foundation | A schema-version stamp; the cue words kept as given; one versioned module for compose, split, and fold; a table of event kinds with each kind's channel and highest trust | file format, table change, module move, documents | yes for the first three |
| P01 Intentions | The split keeps a combining mark in its word (memo item O-036); one precedence table for the create and close checks with a test over every combination; a cue-width count at create | behaviour change, documents and tests, read-only | yes for the split |
| P10 Transport and adapters | Three read-only commands (check, explain, width); the due line prints the date a reminder was made; the minimal per-audience delete that `../../PRD.md` §4.0 already proposes | new commands, a deletion | yes for the delete |
| P11 Evaluation harness | One evaluation rig designed to serve FAUNA's proof tests and the owner's separate Shastra Leads project; six kinds of memory mistake as its test categories, with a result per kind | design note | no |
| P02, P04, P05, P07, P08, P09, P12 | Rival rules for their proof tests, entered when each PRD is written: the absence record and its four kinds (P02, P07); a ladder for records that clash and a stored question for a conflict (P04); the promotion rule, the "neither adds nor loses" properties, valid by default against confirmed by use, agreement counted once per channel, and "never promote" as the plainest baseline (P05); the quote checker pointed the other way and the inseparable or separable tie (P08); a reused route that records where it came from (P09); instruction or exaggeration and the two kinds of "not" (P12) | rival rules | no |

**Second read, 2026-12-02 (proposed; the owner's answers of that day are in section 9.9 of the plan).** A probe on `main` at `99b842a` confirmed the two weak joints, found a third, and corrected twelve statements of the plan. The owner asked on the same day for the gaps to be fixed and the design made "dynamic". All of it is in [`../engine-redo-plan.md`](../engine-redo-plan.md), section 9, and a dated block in `../../PRD.md` §4.0. What changes in the table above:

- For the foundation PRD: add **fires recorded in the log** (a rebuild replays them and matches nothing again), and the text-rules version on every stored word set. The file stamp carries an older listed file forward instead of only refusing it.
- For the intentions PRD: *(first proposal, dropped by the owner later the same day)* the split is stated by character property and proven on a list of words per script, not written for one language. *(In its place:)* version 2 of the text rules is English matching: a piece of a code name, and a plural. Word cues stay built for English, and a script written without spaces stays a stated limit. Match keys are made again from the cue words as given whenever the text rules change.
- For the transport PRD: the check command also makes every key again and lists what a rule change touched. The split change runs inside the recorder's secret handling and carries that review.
- The cross-cutting rule above gains a fifth operation: **make again** (derive the worked forms once more under the rules of the day), beside apply, rebuild, check, and explain.
- For the transport PRD, also: **owner settings**. A terminal command stores a setting request in the log, as a close request is stored: the owner's own blocked cue words, lower limits, and four switches. A setting can only make the engine stricter than its built-in values; the engine clamps each setting to its allowed range wherever it is read (never above its built-in value, never below its lowest allowed value; a row that cannot be read is not applied), so a row written into the log by another route cannot loosen it.
- The order of work is replaced by section 9.7 of the plan: fourteen steps, six of them before the first outside install. The owner's answer: the core repairs first, then the owner settings, then English matching, built now and in parallel with the F-51 line.
- For the shared-memory PRD (P08), design only: section 10 of the plan records what is taken from Nostr. Sharing is a sealed envelope to an address, with no network until the owner's explicit go. Nothing from it is built now.

**The conflict below dissolves** if the owner's daily-use file must survive a table change: that change is the first real migration, so both documents ask for the stamp at the same moment.

**Conflict to settle:** [`P00-foundation.md`](P00-foundation.md) §4 says a schema version field is added "when the first real migration is needed, not before". `../../PRD.md` §4.0 proposes a version check before the first outside install. The proposal above sides with §4.0; the owner chooses.

## Who builds and who reviews

Models the owner has, as of 2026-11-09: Opus 5.5 (the senior model), Sonnet 5.5 (the builder), and Grok 4.7 (another company's model, used only for a second opinion). The rules follow the working standard, sections 9b and 14:

- **Opus 5.5** writes each PRD, fills each ticket, answers each research gate, and gives the senior reviews below.
- **Sonnet 5.5, high effort** builds a step from a filled ticket. A step that *is* a trust, secrets, or erasure rule is built by Opus 5.5 instead.
- **Senior review**: Opus 5.5, in a session that did not build the step, reads the PR before it merges. It is required when a step changes who may read or change what, the shape of the log, the handling of a secret, a deletion, or the yardstick a proof test measures with, or when the ticket's confidence is below 0.85. Otherwise the break test and the builder's self-review are enough.
- **Second opinion**: Grok 4.7 reads the same diff where a blind spot shared by two models from one company would be costly; agents that agree can still be wrong together. It does not load the working standard or the project memo, so it reviews and never builds. If Grok is billed per token, each use needs the owner's go under the $0 spend ceiling.
- A session running a different model from the one a step names does not start that step.

Each PRD's slice table names the model and the review for every step. Until a PRD is written, this table holds the plan:

| PRD | Build | Senior review (Opus 5.5) | Second opinion (Grok 4.7) |
|---|---|---|---|
| P00 Foundation | Sonnet 5.5 | F-53 only: it moves the log's primary key | F-53 |
| P01 Intentions | Sonnet 5.5; F-49 by Opus 5.5 | F-46, F-52, F-55, F-58, F-47, F-59 (its sets, in the ticket), F-48, F-62, F-49, F-60, F-61 | F-59 (the miss and lure sets); F-49 |
| P10 Transport and adapters | Opus 5.5 for F-51 (secrets in tool output, trust labels); Sonnet 5.5 for the rest, which includes F-51.1, F-51.2, F-51.4, F-51.5, F-51.8a, F-51.10, and the F-51.7 script (steps with no secrets or label rule; F-51.3, F-51.6a, F-51.6b, F-51.8b, and F-51.9 are Opus 5.5; tickets in [`../steps.md`](../steps.md#f-511--open_shared-open-a-sqlite-file-that-more-than-one-process-uses)) | every PR | F-51 (not booked for F-51.1, F-51.2, F-51.4, F-51.8a, F-51.8c, or F-51.10; F-51.3, F-51.6a, and F-51.6b only if the owner approves billing) |
| P11 Evaluation harness | Sonnet 5.5 | every PR: it is the yardstick for every later proof test | the scoring rules |
| P02 Write gate and risk records | Sonnet 5.5 | every PR: trust never rises, and a verified bad outcome must write a risk record | the trust rule |
| P03 Episodes and verified transitions | Sonnet 5.5 | the first slice (a new table shape) | — |
| P04 Facts and revision | Sonnet 5.5 | every PR: a mistake here overwrites history (FR-7) | the revision rule |
| P12 Identity and preferences | Sonnet 5.5 | every PR: it holds personal data | the R-10 dossier |
| P06 Forgetting and accessibility | Sonnet 5.5 | every slice that drops an index entry | — |
| P07 Retrieval | Sonnet 5.5 | the `not covered` rule and each proof test | — |
| P05 Consolidation | Sonnet 5.5 | the promotion rule: its fast path rests on one unreplicated study | the held-out test |
| P08 Erasure and receipts | Opus 5.5 | every PR | every PR |
| P09 Places and routes | Sonnet 5.5 | the first slice and the practised-route rule | — |

Opus 5.5 writes each PRD file once that PRD's gate (the Gates column of the set table) is answered.

## Every PRD file follows one shape

Front matter, so an agent can read the graph without opening every file:

```yaml
id: P01
title: Intentions
status: draft        # draft | ready | building | done
depends_on: [P00]
blocks: [P10]
serves: [Success-1, FR-27, FR-28, FR-29, FR-30, FR-63]
mechanism: ../mechanisms/prospective-memory.md
research: [R-7, R-8]
confidence: 0.80
updated: 2026-11-09
```

Sections, in order:

1. Goal: one sentence inside the frozen goal.
2. Mechanism logic.
3. Rules.
4. Data.
5. API.
6. Acceptance (EARS).
7. Proof test and falsifier.
8. Out of scope.
9. Slices (ticket ids in `../steps.md`).
10. Open decisions.

Keep each PRD short enough to read in one sitting. Detail lives in its tickets.

**Check:** run `python3 scripts/check_prd.py` from the repo root after any change here. It fails when a PRD file is missing from this table, its front matter disagrees with the table, the drawing above disagrees with the table, the graph has a cycle, or a required field or section is missing. Its first run caught the missing `P00 --> P04` arrow.
