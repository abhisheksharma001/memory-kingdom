# Engine redo plan: the best form of the engine, and how to reach it from today's

Status: **proposed**, written 2026-12-01 by Claude at the owner's request ("put the redo plan, then I can think of what to update and what to remove"). Not a decision. No ADR, F-, or R- id is allocated; the names below are labels, and a planner allocates ids. Nothing in `../engine/` was changed. Read from `main` at `b69a8b6`.

Companion pages: the ideas are in [`prior-art/classical-indian-methods.md`](prior-art/classical-indian-methods.md); the overall shape is in [`three-questions-architecture.md`](three-questions-architecture.md).

**How to use this page.** Section 4 lists every built part with a proposed mark: KEEP, UPDATE, REDO, or ADD. The owner changes any mark, strikes any row, and the planner then tickets what is left.

## 1. Three ways to redo, and the one chosen

| Way | What it means | What it costs | What it gains |
|---|---|---|---|
| **A. Add beside** | Leave every built line. Add read-only commands and one tokenising fix. | Smallest. This is the five-step plan in [`three-questions-architecture.md`](three-questions-architecture.md). | Fills the visible gaps. Leaves two weak joints in place (section 2, rules 1 and 2). |
| **B. Reshape in place** | Keep the engine and its tests. Change the parts whose *shape* is wrong, one PR at a time, with the existing tests locked as the safety net. | Medium. Two table changes and one module move, each needing a senior review because the log's shape changes ([`prd/index.md`](prd/index.md), review rules). | Everything way A gains, plus the two weak joints are fixed before any outside file exists. |
| **C. Clean rebuild** | A new crate from an empty file, with the old tests as the specification. | Largest: the engine source is about 12,600 lines with 229 tests, built over the steps F-10 to F-51.10. All of it is repeated and re-reviewed. | Nothing way B does not also gain. No outside user holds a file today ([`../PRD.md`](../PRD.md) §1), so way B is already free to change tables. |

**Chosen: B.** Way C buys nothing over B and discards the proof the tests give. Way A is safe but leaves in place the cause of a risk the project has already recorded three times (rule 1 below).

n8n analogy: A adds new nodes to the workflow. B also rewires two nodes whose output format was wrong. C deletes the workflow and builds it again from memory.

## 2. Design rules of the best engine

Eight rules. Each gives the idea it came from, the technical form, and what is true today.

| # | Rule | Idea it comes from | Technical form | Today |
|---|---|---|---|---|
| 1 | **The log keeps what was given. Every worked form is rebuilt from it.** | The Veda keeps the spoken text and, separately, its word-by-word analysis | The cue words are stored as the caller gave them; the folded form lives only in the rebuildable index | **Not so.** `intention_spec.words` holds only the composed and folded words (`check_words`); the original spelling is not kept. So a change to the fold rule cannot be replayed, which is why F-61 recorded that "reminders stored before may silently stop matching". |
| 2 | **Every rule set that shapes stored text has a version, written beside what it produced.** | The rules of pronunciation were a named body of rules, kept apart from the text | One module holds compose, split, and fold, with one version number; that number is stored with each cue and each stored word set | **Not so.** The rules have changed four times (F-52, F-56, F-60, F-61) with no version recorded anywhere. |
| 3 | **Checks are one ordered table.** The same table drives the engine, the documents, the tests, and the explanation. | A grammar where an exception beats its general rule and a tie has a stated winner | An ordered list of checks, each with its refusal reason; the order is the documented precedence | **Partly.** The order exists but is spread through function bodies and prose ("the trust check comes first", "the duplicate is named before the cap"). |
| 4 | **Every projection ships with four operations:** apply an event, rebuild, check, explain. | The three questions: how do you know, is it the same, why are you telling me | A fixed contract every later PRD's table must meet | **Half.** Reminders have apply and rebuild. Check and explain do not exist. Reminders are the only projection, so no shared code is needed yet. |
| 5 | **What is fixed at a file's birth is decided once.** | The Purāṇic ages: each age carries its own rules | A schema-version stamp; and, if [R-12](research.md#r-12--should-faunas-records-carry-content-fingerprints-and-checksums-like-dna-storage-error-correction) is answered yes, the page reserve for checksums and the secure-delete setting | **Not so.** No stamp is stored. [`prd/P00-foundation.md`](prd/P00-foundation.md) §4 says a version field is added "when the first real migration is needed, not before"; [`../PRD.md`](../PRD.md) §4.0 proposes a version check before the first outside install. This plan sides with §4.0. |
| 6 | **A cue is a definition, and is judged like one:** refused if impossible, warned if too wide, counted if too narrow. | The three faults of a definition | Refusal at create (exists); a measured count at create (new); the expired-without-firing reason (exists) | **Two of three.** |
| 7 | **Trust comes from the channel. Each event kind declares its channel.** | Testimony counts only from a reliable speaker | One table of kinds: for each, the channel that writes it and the highest trust it may carry | **Mostly.** The program fixes the label. The kinds are plain strings with no table. |
| 8 | **A way to delete exists before a user's text is stored.** | None. This is the project's own recorded gap. | The minimal per-audience delete that [`../PRD.md`](../PRD.md) §4.0 proposes | **Not so.** "Erasure comes last" is listed there as a gap that becomes user-facing at launch. |

Rules 1 and 2 are the two weak joints. They were found by reading the tables on 2026-12-01, not taken from a classical text; the classical idea only gives them a clear name.

**Why the spine stays (added later the same day).** Part F of the prior-art page found the closest match of all in the part this plan keeps: the log of events is the truth and the reminder row is a convenience rebuilt from it, as one classical school held that a lasting thing is only a name for a stream of events. That is a reason to keep rows 1, 9, 10, 11, and 13, not a new rule.

## 3. The shape it leads to

```
                    +-------------------------------------------+
  hook / command -> |  redact -> text rules (versioned) ->      |
                    |  stored form -> append -> fire cues       |   WRITE
                    +-------------------------------------------+
                                      |
        LOG (truth)                   v                 PROJECTION (rebuildable)
        source_event ........ what was given ........>  intention, intention_word
        intention_spec ...... cue words AS GIVEN        (folded words, states)
        + rules version       + schema stamp
                                      |
                    +-------------------------------------------+
  owner / hook  <-  |  due list (index, byte budget) -> by id   |   READ
                    +-------------------------------------------+

  BESIDE, read-only:   check (same?)   explain (why?)   width (good cue?)
  ONE ORDERED TABLE of checks feeds: the engine, the spec, the tests, explain
```

## 4. Every built part, with a proposed mark

Marks: **KEEP** (no change), **UPDATE** (same job, better shape), **REDO** (behaviour changes), **ADD** (new). "Before install" means before the first outside install.

| # | Built part | Proposed mark | What changes | Table change | Before install | Rule |
|---|---|---|---|---|---|---|
| 1 | `source_event` columns and the first-row-wins rule | KEEP | nothing | no | — | — |
| 2 | File format | ADD | a schema-version stamp; open refuses a file with another version and changes nothing in it | file header only | **yes** | 5 |
| 3 | `intention_spec.words` | UPDATE | also keep the cue words as given, so the folded form can always be rebuilt | **yes** | **yes** | 1 |
| 4 | Compose, split, and fold (now inside `../engine/src/lib.rs`) | UPDATE | one module, one version number; the number is stored with each cue and each stored word set | **yes** (one small field; where it sits is the planner's call) | **yes** | 2 |
| 5 | The split rule itself | REDO | a combining mark stays in the word it follows (memo item O-036), so Hindi and Thai words can be cues | no, but stored forms change | **yes** | 2 |
| 6 | Create and close checks | UPDATE | first a single precedence table in [`intentions-v1.md`](intentions-v1.md) and one test over every combination; code moves into a table only if explain needs it | no | no | 3 |
| 7 | Common-word list (149 entries) | KEEP as the floor | nothing | no | — | 6 |
| 8 | Cue width | ADD | a read-only count at create: this cue would have fired on N of the last M events; a warning, never a refusal | no | no | 6 |
| 9 | Firing: all cue words in one event | KEEP | nothing | no | — | — |
| 10 | States, the trust rule, adopt and unadopt | KEEP | nothing | no | — | 7 |
| 11 | `rebuild_intentions` | KEEP | nothing; `check` calls it | no | — | 4 |
| 12 | `check` command | ADD | replay in a rolled-back transaction and compare with live rows; store time never runs backwards as the sequence rises; SQLite's own integrity check | no | no | 4 |
| 13 | Due list and its byte budget | KEEP | nothing | no | — | — |
| 14 | `explain` command | ADD | for one reminder and one event, the six cue conditions, pass or fail; for an id that gives no reminder, which kind of "not there" it is (not yet fired, closed, or never existed), for the owner's own pair only (prior-art E1) | no | no | 4 |
| 15 | Event kinds | UPDATE (small) | one table of kinds in the spec: channel and highest trust for each | no | no | 7 |
| 16 | Redactor | KEEP | nothing | no | — | — |
| 17 | Stored forms (word set, cut text) | KEEP | nothing; they inherit the version number from row 4 | no | — | 2 |
| 18 | Minimal per-audience delete | ADD | the PRD's own proposal; not subject erasure and no receipt | no | **yes** | 8 |
| 19 | Reference MVP, contract tests, fixtures | KEEP | nothing | no | — | — |
| 20 | Due line | ADD (small) | print the date the reminder was made, which the due item already carries, so that recalled text is not read as a present fact (prior-art F1) | no | no | — |

**Nothing built is marked for removal.** Three ideas are removed from the plan instead: a previous-event link on every event, an unkeyed content hash (R-12 already rejects it), and any change to when a reminder fires.

## 5. Order of work

One PR per step, existing tests locked while the code moves. Names are labels, not ids.

| Order | Step | Rows | Waits for | Senior review | Drop it if |
|---|---|---|---|---|---|
| 1 | Schema stamp | 2 | the owner's choice between P00 §4 and PRD §4.0 | yes: file format | files stay throwaway until a later version |
| 2 | Cue words as given | 3 | step 1 | yes: log shape | the owner accepts that a fold change can orphan old reminders |
| 3 | Text rules module with a version | 4 | step 2 | yes: stored form | no further change to the rules is expected, ever |
| 4 | Split keeps combining marks | 5 | step 3 | yes: it changes what matches | a list of ordinary Hindi words already passes unchanged |
| 5 | Minimal delete | 18 | nothing | yes: a deletion | the owner decides the adapter will not store tool output before P08 |
| 6 | `check` | 12 | nothing | no | on a file with one hand-broken row it reports nothing |
| 7 | Precedence table and its test | 6, 15 | nothing | no: documents and tests | the combined test finds no undocumented order |
| 8 | `explain` | 14 | step 7 | no | the due page alone already tells the owner why a reminder was missed |
| 9 | `width` | 8 | the recorder (F-51.8b) storing events | no | on the owner's log it flags no cue the fixed list missed |
| 10 | Due line prints when the reminder was made | 20 | nothing | the planner's call: it changes a line that a model reads | the owner's daily use shows no old reminder taken for a new one |

Steps 1 to 5 belong before the first outside install, because each one changes what a stored file means. Steps 6 to 10 can come at any time. Step 4 is the only step that changes when a reminder can fire; step 10 changes one printed line.

## 6. How the concept enters the rest of the architecture

The stages not yet built take the ideas as **rival rules** in their own PRDs. Nothing is added to a PRD until that PRD is written.

| PRD | What it takes | Form |
|---|---|---|
| P00 Foundation | Rules 1, 2, 5, 7 | Steps 1 to 3 above; the table of kinds |
| P01 Intentions | Rules 3, 6 | Steps 4, 7, 8, 9 |
| P10 Transport and adapters | Rules 4, 8 | The three commands; the minimal delete |
| P11 Evaluation harness | One test rig shared with Shastra Leads; six kinds of memory mistake as test categories (prior-art F1) | A design note when P11 is planned; a result per kind |
| P02 Write gate | The absence record (prior-art B1) and its four kinds (E1) | A rival rule in its proof test |
| P03 Episodes, P04 Facts and revision | "How was it known" read from the event kind (prior-art B3); a ladder for two records that clash (E4); a stored question when two trusted records conflict (E6); seven kinds of thing a fact can be about (Part F) | The table of kinds from rule 7, reused; two rivals to "the newer record wins"; a checklist for the fact schema |
| P05 Consolidation | The promotion rule (B2) with named refusal reasons (E5); neither adds nor loses (D5); valid by default against confirmed by use (E2); agreement counted once per channel (E3); rebuildable or new (F2) | Rival rules, two proof properties, a delete-and-rebuild test, and "never promote" as the plainest baseline |
| P07 Retrieval | The absence record as a "checked, absent" answer (B1), saying which kind of absence (E1) | A rival to "not covered"; another pair's record and a missing one stay one answer |
| P08 Erasure | The quote checker pointed the other way; the inseparable or separable tie (F3) | A proof test; a rival to "erase everything linked", which is the safe baseline |
| P09 Places and routes | A reused route records where it came from, what was swapped, and what was dropped (E8) | A rival rule, later |
| P12 Identity and preferences | Instruction or exaggeration (B4); the two kinds of "not" (E7) | Candidate write checks |
| Every later PRD | Rule 4 | Its projection ships with rebuild, check, and explain |

## 7. Risks and what was not checked

- **Senior reviews.** Steps 1 to 5 each change the log's shape, a stored form, or a deletion, so each needs the review the working rules require. That is the real cost of way B over way A.
- **The launch date.** The go or no-go is set for 2026-12-10 ([`launch/launch-plan.md`](launch/launch-plan.md)). Steps 1 to 5 before the first outside install add work ahead of it. Whether the 14 days of daily use have begun was not checked.
- **Not read:** the recorder step F-51.8b in its own worktree; the O-036 plan beyond its memo line and its note in [`prd/log.md`](prd/log.md); most of [`steps.md`](steps.md). A planner must read these before ticketing.
- **Confidence.** That way B beats way C: 0.9. That rules 1 and 2 are real weak joints: 0.85 (read directly from the table definitions and `check_words`). That every step in section 5 is worth its cost: 0.7, the bar the working rules set for building; steps 7 and 9 are the least certain.
- **The classical pairings** are the writer's own and unreviewed by a scholar. Remove every classical name and each rule in section 2 still stands on engineering grounds.

## 8. For the owner to mark

- [ ] Way A, B, or C.
- [ ] Any row of section 4 to change or strike.
- [ ] P00 §4 or PRD §4.0 on the schema stamp (step 1).
- [ ] Whether steps 1 to 5 go before the first outside install.
- [ ] Whether a non-biological source may propose a rival rule in a FAUNA PRD (section 6).
