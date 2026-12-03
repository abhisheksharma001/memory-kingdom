# Engine redo plan: the best form of the engine, and how to reach it from today's

Status: **proposed**, written 2026-12-01 by Claude at the owner's request ("put the redo plan, then I can think of what to update and what to remove"). Not a decision. No ADR, F-, or R- id is allocated; the names below are labels, and a planner allocates ids. Nothing in `../engine/` was changed. Read from `main` at `b69a8b6`.

**Second read, 2026-12-02.** [Section 9](#9-second-read-2026-12-02-what-a-probe-confirmed-what-it-corrected-and-the-re-derivable-form) records a probe on `main` at `99b842a`, twelve corrections to sections 1 to 8, a third weak joint, and the form the owner asked for on that day ("dynamic"), with his answers in section 9.9. Sections 1 to 8 are kept as written; a corrected cell carries a dated mark.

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
| 3 | `intention_spec.words` | UPDATE | also keep the cue words as given, so the folded form can always be rebuilt *(2026-12-02: corrected in [section 9.2](#92-corrections-to-sections-1-to-8), point 2 and 7.)* | **yes** | **yes** | 1 |
| 4 | Compose, split, and fold (now inside `../engine/src/lib.rs`) | UPDATE | one module, one version number; the number is stored with each cue and each stored word set | **yes** (one small field; where it sits is the planner's call) | **yes** | 2 |
| 5 | The split rule itself | REDO | a combining mark stays in the word it follows (memo item O-036), so Hindi and Thai words can be cues *(2026-12-02: corrected in [section 9.2](#92-corrections-to-sections-1-to-8), point 4.)* | no, but stored forms change | **yes** | 2 |
| 6 | Create and close checks | UPDATE | first a single precedence table in [`intentions-v1.md`](intentions-v1.md) and one test over every combination; code moves into a table only if explain needs it | no | no | 3 |
| 7 | Common-word list (149 entries) | KEEP as the floor | nothing | no | — | 6 |
| 8 | Cue width | ADD | a read-only count at create: this cue would have fired on N of the last M events; a warning, never a refusal | no | no | 6 |
| 9 | Firing: all cue words in one event | KEEP | nothing | no | — | — |
| 10 | States, the trust rule, adopt and unadopt | KEEP | nothing | no | — | 7 |
| 11 | `rebuild_intentions` | KEEP | nothing; `check` calls it *(2026-12-02: corrected in [section 9.2](#92-corrections-to-sections-1-to-8), point 2 and 3.)* | no | — | 4 |
| 12 | `check` command | ADD | replay in a rolled-back transaction and compare with live rows; store time never runs backwards as the sequence rises; SQLite's own integrity check *(2026-12-02: corrected in [section 9.2](#92-corrections-to-sections-1-to-8), point 1 and 9.)* | no | no | 4 |
| 13 | Due list and its byte budget | KEEP | nothing | no | — | — |
| 14 | `explain` command | ADD | for one reminder and one event, the six cue conditions, pass or fail; for an id that gives no reminder, which kind of "not there" it is (not yet fired, closed, or never existed), for the owner's own pair only (prior-art E1) | no | no | 4 |
| 15 | Event kinds | UPDATE (small) | one table of kinds in the spec: channel and highest trust for each | no | no | 7 |
| 16 | Redactor | KEEP | nothing | no | — | — |
| 17 | Stored forms (word set, cut text) | KEEP | nothing; they inherit the version number from row 4 *(2026-12-02: corrected in [section 9.2](#92-corrections-to-sections-1-to-8), point 6.)* | no | — | 2 |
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

Steps 1 to 5 belong before the first outside install, because each one changes what a stored file means. *(2026-12-02: corrected in [section 9.2](#92-corrections-to-sections-1-to-8), point 5.)* The order proposed on 2026-12-02 is in [section 9.7](#97-order-of-work-it-replaces-the-table-in-section-5-nothing-here-is-ticketed). Steps 6 to 10 can come at any time. Step 4 is the only step that changes when a reminder can fire; step 10 changes one printed line.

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
- [ ] P00 §4 or PRD §4.0 on the schema stamp (step 1). *(2026-12-02: corrected in [section 9.2](#92-corrections-to-sections-1-to-8), point 10.)*
- [ ] Whether steps 1 to 5 go before the first outside install.
- [ ] Whether a non-biological source may propose a rival rule in a FAUNA PRD (section 6).

## 9. Second read, 2026-12-02: what a probe confirmed, what it corrected, and the re-derivable form

Status: **proposed**, written 2026-12-02 by Claude at the owner's request ("fix those things, and make the whole thing, with the same idea, dynamic"). Not built and not ticketed. The owner answered its questions the same day (section 9.9); the design stays proposed until a senior review. No ADR, F-, R-, or FR- id is allocated; a planner allocates ids. Nothing in `../engine/` was changed. Read and run against `main` at `99b842a`, which now holds the recorder (F-51.8b) that sections 1 to 8 could not read.

Sections 1 to 8 stand as written on 2026-12-01. Where a cell there is corrected, it carries a dated mark that points here. Where this section and an earlier one differ, this one is the later.

Written by a session that did not write sections 1 to 8. The reading ran on Opus 5.5 and the probe on Fable 5.2, which is outside the model table in [`prd/index.md`](prd/index.md). An Opus session that wrote neither part should review this section before any ticket is cut from it.

### 9.1 What was run

A scratch copy of `main` at `99b842a`, a scratch home folder, made-up text only, on macOS, 2026-12-02. The probe is a throwaway test file, plus a second copy with one changed line in the split. Neither is in the repository.

| # | Question | Result |
|---|---|---|
| 1 | Is a cue word kept as it was given? | No. `Staging` and `DEPLOY` were stored as `staging deploy` in `intention_spec.words`, and the spelling as given is nowhere else in the file. This confirms rule 1. |
| 2 | Is there a version stamp? | No. `PRAGMA user_version` reads 0. A file whose event table is as it was before F-45 opens without an error. After that, `fieldjay-coding due` exits 2 with a raw SQL error of about 1,500 characters at every session start, and `fieldjay-coding event prompt` stores nothing and says only that the event could not be stored. This confirms rule 5. |
| 3 | How many ordinary Hindi words can be a cue word? | 13 of 30 today, on a list of everyday and software words written for the probe. The engine refused `सर्वर` and `प्रोजेक्ट` at create, and fired a reminder whose cue was `काम`. With a combining mark kept in its word: 30 of 30. |
| 4 | Does a lost index row show? | No. With one `intention_word` row deleted, the next matching event was stored, nothing fired, and nothing was reported. `rebuild_intentions` repaired it. |
| 5 | Does a rebuild repair a cue folded by an older rule? | No. A cue stored the way the engine stored it before F-61 (not composed) never fired on the composed word, before or after a rebuild. The rebuilt rows were equal to the live rows. |
| 6 | Does a rebuild after a change to the split keep what already happened? | No. Under today's split, a reminder whose cue is `वर` fired on an event holding `सर्वर`, because the split cuts that word into `सर` and `वर`. That is a false fire, and it exists today. In the copy with the changed split, `rebuild_intentions` on the same file set that reminder back to `dormant`. A reminder the owner had already been shown was un-fired. |

### 9.2 Corrections to sections 1 to 8

1. **`check` is weaker than row 12 says.** A replay that is compared with the live rows does not see probe 5: both sides hold the same old folded word. To see it, `check` must also make each key again from the cue words as given.
2. **Keeping the cue words as given repairs nothing by itself.** `rebuild_intentions` copies the folded words from `intention_spec` (`replay_create` in `../engine/src/lib.rs`). So row 11 cannot stay KEEP: something has to make the keys again.
3. **A third weak joint, not in sections 1 to 8: a fire is not recorded in the log.** A rebuild runs the word match again for every stored event (`fire_word_cues`), under whatever text rules the program has that day. Probe 6 shows the result. ADR-016 in [`../DECISIONS.md`](../DECISIONS.md) already says that a decision which depends on adjustable policy is recorded at ingest and replayed, never decided again. The text rules have changed four times, so they are adjustable policy, and a fire depends on them. For a rebuild this joint matters more than the first two.
4. **Row 5 names Thai. The change does not help Thai.** Thai is written without spaces, so a 34-character sentence became one word. The change also still cuts a word at the two invisible joining characters (U+200C and U+200D) that Persian, Sinhala, and some Marathi spellings need. It glues an emoji variation selector or a keycap mark to the word before it, so `step1` followed by a keycap is no longer the word `step1`. And it keeps a mark that has no letter before it.
5. **Step 4 does not have to come before the first outside install for the reason given.** A stored cue word is letters and digits only, so the change orphans no stored cue. What it can change is the past, through point 3. Once fires are recorded, the split can change at any time.
6. **Rows 16 and 17 say "nothing" for the redactor and the stored forms.** The recorder removes the words of a redacted value from a stored word set with the same split (`event_words`, called from the recorder's source file, which is on `main` from `99b842a` and not yet on this branch). A change to the split is therefore a change to secret handling, and needs that review.
7. **Row 3 has a side effect on secrets.** Folding lowercases a cue word. A 20-character token of letters and digits was accepted as a cue word in the probe and stored lowercased, which happens to break a case-sensitive key. Kept as given, it would be stored exactly. So the cue words as given must pass the same redaction that other stored text passes.
8. **Row 4's "one small field" may need no table change.** Every event already carries `contract_version`, and the recorder writes one constant there. Where the text-rules version sits is still the planner's call.
9. **Row 12 is also stronger than it says.** A replay that is compared with the live rows does see a reminder row edited by hand, which is the hole the program's own header names (one `sqlite3` UPDATE on the file). It does not see an edit that also changes the log.
10. **The conflict in section 8 dissolves.** [`prd/P00-foundation.md`](prd/P00-foundation.md) §4 adds a version field "when the first real migration is needed". If the owner's daily-use file must survive a table change, that change is the first real migration. Both documents then ask for the stamp at the same moment.
11. **Row 18 is smaller than it reads.** [`../PRD.md`](../PRD.md) §4.0, gate 4, defines the delete as removing the audience's database file, its write-ahead-log files, and its hook entry.
12. **The date in section 7.** The go or no-go of 2026-12-10 needs 14 days of the owner's daily use ([`launch/launch-plan.md`](launch/launch-plan.md)). Daily use starts when F-51.9 connects the engine to the owner's sessions, and on 2026-12-02 F-51.9 is not built. So that gate cannot be met on that date, and the plan's own fallback, 2027-01-12, is the working date. The launch plan is not edited here.

### 9.3 What "dynamic" means (the owner's answer, 2026-12-02)

Nothing the engine works out from the log is frozen at the moment it was worked out, and the owner can tighten some rules himself. Four levels are taken, and one is refused.

| Level | Meaning | Taken? |
|---|---|---|
| 1. Made again | Every worked form names the version of the rules that made it, and is made again when those rules change. | Yes. Rules 9 to 11 below. |
| 2. Driven by a table | The checks, the event kinds, the migrations, and the text-rule versions are each one ordered table in the program. The same table feeds the engine, the documents, the tests, and `explain`. | Yes, as constants in the program. Rule 12. |
| 3. Measured | Where a fixed list guards quality (the common-word list), a count on the pair's own events stands beside it. | Yes, as a read-only warning (row 8, `width`). |
| 4. Owner settings | The owner adds blocked cue words, lowers limits, and switches four features off, with a terminal command whose change is stored in the log. | Yes, only to the stricter side. Rule 14. |
| Rules read while the program runs, from a file or an environment variable | The owner could change a rule by editing a file. | **No.** A rule file would let untrusted text change what counts as a word, or which check runs first, and nothing would bound it. A log event is not safer because the agent cannot write it: the coding agent's shell can write the log too, with one `sqlite3` statement ([`intentions-v1.md`](intentions-v1.md) §11, honest limit). It is safer because the engine clamps every setting to its allowed range (from its lowest allowed value up to its built-in value) wherever the setting is read, so even a forged row cannot loosen it; because a rebuild replays it; and because every change is listed with its time. Every other rule changes only by a code change with a review. *(Reworded after the senior review of 2026-12-03, finding 2.)* |

n8n analogy: today each node saves its finished output and throws away its input. The dynamic form saves the input, and stamps each output with the version of the node that made it. When a node is improved, its outputs are produced again from the saved inputs. The execution history is never run again: what happened stays as it happened.

### 9.4 Rules 9 to 14 (they add to the eight rules of section 2)

| # | Rule | Technical form | Today |
|---|---|---|---|
| 9 | **What happened is replayed. It is never worked out a second time.** | A fire is recorded in the log in the same transaction that fires, keyed by the firing event and the reminder. A rebuild replays recorded fires, as it already replays recorded outcomes. It runs no word match on a stored event. | **Not so.** Probe 6. This is ADR-016's own rule, applied to the one decision it missed. It needs an addendum to ADR-016, which is not written here. It also reverses [`intentions-v1.md`](intentions-v1.md) §9, which says today that the rebuild runs the word match on every other event, and the F-60 and F-61 sentences there that accept a rebuild matching again under the fold of the build that runs it. Those spec sentences change in the same step. |
| 10 | **A match key is made again, from what was given, under the rules of the day.** | The folded cue words of an open reminder are an index entry, not an outcome. They are made from the cue words as given: at create, at a rebuild, and at open after the text rules have changed. A reminder that was accepted stays accepted, even when today's rules would refuse its words. | **Not so.** Probes 1 and 5. |
| 11 | **One module holds the text rules, and every caller uses it.** That includes the recorder's removal of redacted words. | One module with compose, split, fold, and the word test, and one version number. The file stores the version its keys were made under. A stored word set, which cannot be made again because the original text is deliberately not kept, stores the version that made it. A change to the version is a change to secret handling. | **Partly.** `compose` and `fold_word` are shared, but the split itself (`!c.is_alphanumeric()`) is written out in four places on `main` at `99b842a`: `word_set` (`../engine/src/stored_form.rs`, line 56), `is_plain_separator` (same file, line 137), `event_words` (`../engine/src/lib.rs`, line 522), and the create check of cue words (same file, line 1087). None has a version. A change made in one place only leaves the others on the old rule. |
| 12 | **Each table of rules is a constant in the program.** | The order of checks, the kinds of event, the list of migrations, and the list of text-rule versions. None is read from a file or an environment variable while the program runs. The only values that change without a new program are the owner settings of rule 14. | **Partly.** Rule 3 and rule 7 of section 2 name two of these tables. |
| 13 | **A change of rules announces itself.** | Open compares the file's stamps with the program's. Older and listed: it runs the listed steps in one transaction, then writes the new stamp. Newer or unknown: it refuses the file and changes nothing in it. `check` lists every reminder whose key changed, every reminder that can no longer match, and every reminder today's rules would refuse. | **Not so.** Probe 2. |
| 14 | **An owner setting is an event in the log.** | The owner's terminal command stores a setting request as a source event of a reserved kind, with a recorded outcome, as a close request is stored today. A setting takes effect for later events only and is replayed by a rebuild. It can only make the engine stricter than the program's built-in values, and this is enforced twice: the command refuses a looser value, and the engine clamps every setting to its allowed range (from its lowest allowed value up to its built-in value) wherever the setting is read, so a row written into the log by another route cannot loosen it either. | **Not so.** No setting exists. The blocked-word list, the limits, and what is recorded are constants. |

**What rule 10 does when a key made again differs.** Two cue words that now fold to one are kept once. Two reminders that now look like duplicates both stay, because each was accepted. A reminder whose words give no usable key stays open, never fires by word, and is named by `check` and `explain`. Whether the due page also lists it is the planner's call.

**Why the past needs no old rules.** With rule 9, a rebuild never applies a text rule to a stored event. Text rules apply only forward: to a new event, against keys made under today's rules. So the program never has to keep an old version of the rules. The recorded version on a stored word set is for `explain` and `width`, which must say under which rules an old event was cut.

**Rule 14 in detail (the owner's answers, 2026-12-02).**

- **Who.** Only the owner's terminal command, under the same guard as the close commands: standard input and output are both a terminal, the command shows the value now and the value asked for, and the owner types a confirmation. The request is stored as `verified`. A request from any other origin is stored and refused before any lookup. No file, environment variable, or text chooses a setting.
- **What can be set.** (a) The owner's own blocked cue words, added to the built-in list; a built-in word cannot be removed. (b) Limits and sizes, such as the cap on open reminders, the number of items on the due page, and the length of a preview: each can be lowered, and raised again only as far as the built-in value. (c) Four switches, each of which can only be turned off and back on: record tool output; record typed prompts; the agent may create reminders; show due reminders to the agent.
- **The list is closed.** Nothing outside (a) to (c) is an owner setting until this rule is changed by a reviewed step. A list of accepted envelope addresses (section 10.3, point 4) would be item (d) only if section 10 is confirmed, with a built-in value of "accept from anyone, always `untrusted`". The list is then never wider than the built-in value, and every address on it is still `untrusted`. Adding an address is not always a narrowing: the first one narrows "anyone" to one sender, but a second one widens the list again.
- **What can never be set.** The trust rule, who may close a reminder, the redaction rules, the text rules, the order of the checks, and where the file is.
- **Effect on what exists.** A setting changes no recorded outcome. An open reminder that uses a newly blocked word stays and keeps working; the command lists the reminders that use it, and `check` lists them too. Nothing is closed for the owner.
- **Clamped where it is read.** Every place that reads a setting clamps it to its allowed range: never higher than the built-in value, never lower than the lowest value the command allows. A setting row outside that range is applied only as the clamped value, whoever wrote it, and a row that cannot be read (wrong type, a value that does not parse) is not applied at all; the built-in value holds. `check` lists both kinds of row.
- **Worst case.** Without the sandbox, the guard is a speed bump, as it is for the close commands ([`intentions-v1.md`](intentions-v1.md) §11). There are two routes. A model can run the command under a pseudo-terminal, or it can write a setting row straight into the file with `sqlite3`. By either route it can move any setting anywhere between its lowest allowed value and its built-in value, in either direction: make the engine stricter, bring a setting back to the built-in value (for example switch recording back on), or add its own address to an owner's list of accepted addresses if item (d) exists. Because of the clamp, it cannot move a setting outside that range, so it cannot make the engine looser than the built-in values or push a limit below its lowest value. **Stricter is not harmless.** Switching off "show due reminders to the agent" and recording, and lowering the due page and the cap to their lowest values, would silence every reminder in the session. So while any setting differs from its built-in value, one line says so, with the time of the last change, even when the switch that shows reminders is off; that line holds no reminder text. **The line must reach the owner, not only the model**, because the model may be the one that made the change. It goes out on two channels, so that neither one alone is trusted:
  - **The owner's own commands (always).** Every owner terminal command (the close commands of F-51.6b, the settings command, and the read-only command that prints the settings) and `check` print the line first, with the time of the last change. This channel needs nothing from Claude Code.
  - **The session-start hook's `systemMessage` (only if a live canary passes in every client the owner uses).** The hooks page describes `systemMessage` as a "Warning message shown to the user" and names it as the way "to surface a message to the user on any platform" (<https://code.claude.com/docs/en/hooks>, read live 2026-12-03, page dated 2026-12-03). **This reverses F-51.5's planner choice 4** ("Plain text, no JSON, no `systemMessage`", [`steps.md`](steps.md), F-51.5) and the part of its "Must not" that forbids a JSON output, for this one hook, and the ticket must say so. The reasons F-51.5 gave still stand: anthropics/claude-code #98162 ("SessionStart:startup systemMessage intermittently not rendered in the interactive TUI") and #96698 (`systemMessage` dropped on `--continue`, `--resume`, and fork) were both open when read through `gh api` on 2026-12-03. A third reason, anthropics/claude-code #88086, was closed as `not_planned` (read through `gh api` on 2026-12-03). In it, a SessionStart `additionalContext` was logged as succeeded but never reached the model in the VS Code extension. A JSON reply also changes how the due page travels: the page says "Print nothing but the JSON object to stdout" (same URL, read live 2026-12-03), so the due page moves from plain stdout into `additionalContext` in the same reply, and the copy of the line in the session goes there too. The hook stays synchronous, because the page says an async hook's `systemMessage` is not shown. **The stop condition is a live canary, not a page read:** before the build, a canary stage like F-51.5's Stage A runs in each client the owner uses and for each session source, with one random nonce in `systemMessage`, which the owner must see, and another in `additionalContext`, which the model must quote. Because the due page now moves into `additionalContext`, the model-quotes-the-nonce check must pass in VS Code too (#88086).
    - **The canary must also run the real hook's shape.** Besides random nonces, it repeats the same `additionalContext` byte for byte across a resume and a `--continue` (not a fork: F-51.5's matcher leaves `fork` out). That is the case #96698 drops. In that issue the reporter says a random `additionalContext` on every launch displayed correctly in 27 of 27 launches, so a canary with random nonces only can pass while the real hook fails.
    - **The other SessionStart hooks decide the result unless the hook adds a new value.** #96698 drops the message for the whole batch of SessionStart output, not for one hook: "When no keyed item in the batch is new", the user-facing messages of that batch go too (open, last updated 2026-11-24, read through `gh` on 2026-12-03). That batch rule is the reporter's reading of the bundled CLI on version 2.1.281; the confirmations in the issue are on 2.1.281 to 2.1.291. So a plugin whose SessionStart text changes on every start hides the drop, and plugins whose text never changes can cause it (a comment on that issue, 2026-10-06). **So the hook takes the issue's own workaround:** a second, tiny command in the same SessionStart entry prints a short unique `additionalContext` (the start time and a random value) on every start. The batch then always holds a new item, whatever the other hooks print, and the due page's repeated text is still left out as a repeat. Its cost is that short value, a few tokens, in the model's context on every start. Chosen over running the canary with the plugins' hooks off, because that only shows the hook works alone, while the workaround removes the dependence. The reporter saw it keep the message in 2 of 2 launches, too few on their own, so the canary's repeat rows run with it and with the owner's plugins on. (Found by the fifth senior review of 2026-12-03.)
    - **The skip rule may change.** The hooks page says that since v2.1.295 Claude Code skips an async SessionStart hook's output when that hook repeats itself: "Claude Code skips the hook's output when the `additionalContext` and `systemMessage` text matches what Claude last received from that hook, unless a synchronous `SessionStart` hook has added other text since", and "Before v2.1.295, Claude Code added the same text to the conversation again on every resume" (<https://code.claude.com/docs/en/hooks>, read live as `hooks.md` on 2026-12-04 at 00:31 IST). It does not apply to this hook, which is synchronous. If a later version gives synchronous hooks the same rule, the new value from the second command would no longer keep this hook's message, because this hook's own pair would repeat. So the `systemMessage` itself carries the start time ("checked at <start time>"), which makes the pair new on every start without adding anything to the model's context. The canary also records the Claude Code version of every run, and its repeat rows run again after each Claude Code update. Low confidence: nothing yet shows the synchronous behaviour changing. (Found by the sixth senior review of 2026-12-03; the wording by the seventh.)
    - **A fixed run count.** At least 20 starts for each session source (startup, resume, clear, compact) in each client the owner uses. The channel counts as working only if every run shows the message. #98162 reported the message on only 4 of 15 starts. The startup runs include starts with an initial prompt, both a plain one (`claude "fix the build"`) and a slash command (`claude "/color blue"`). They run under the renderer setting the owner uses, and each run records that setting. A comment on #98162 (2026-10-04) reports the message dropped on all 9 launches with an initial prompt in one of two setups on one machine. The launches it lists used a slash command (`/color blue`) as the prompt and ran in the default renderer, and with `"tui": "fullscreen"` the message appeared. That is one user's report, on Windows, so it is low confidence, and the canary is what settles it. (Found by the fifth senior review of 2026-12-03; the slash command and the renderer by the sixth.)
    - **No per-client fallback.** One user-level hook serves the terminal, VS Code and the desktop app. The hooks page names no input field that tells the hook which client runs it (<https://code.claude.com/docs/en/hooks>, read live by the fourth senior review on 2026-12-03). So the choice is all or nothing. The hook uses `systemMessage` only if the canary passes in every client the owner uses. Otherwise the hook keeps F-51.5's plain stdout everywhere, and the owner's own commands are his only channel for the line. The ticket also says so in the published limits.

  Every change is in the log with its time, and the read-only command prints the settings and when each was changed.
- **The same four operations.** The current settings are a rebuildable table like any other: apply, rebuild, check, and explain.

### 9.5 The split, stated by character property and not by language

**Dropped by the owner, 2026-12-02, later the same day** ("hindi split we can skip ... we are going to be taking that risk"). The five rules and the fixture list below are kept as the record of what was proposed and probed; they are not in the order of work. Text rules version 2 is now [section 9.10](#910-text-rules-version-2-is-english-matching-it-replaces-section-95). The paragraph on scripts written without spaces still holds.

Proposed as version 2 of the text rules. No new library: `char::is_alphanumeric` is in the standard library, and the test for a combining mark is in the crate the engine already uses.

1. A letter or a digit is a word character, as today.
2. A combining mark continues a word only when it follows a word character or another continuing mark. A mark with nothing before it is a separator.
3. A variation selector and an enclosing mark (the keycap) are separators, as today. So `step1` followed by a keycap stays `step1`.
4. The two joining characters U+200C and U+200D continue a word only between two characters that are themselves part of a word. The exact rule is fixed by a probe before the ticket is written, because an invisible character inside a word is also a way to dodge a match.
5. Everything else is a separator, as today.

**Acceptance is a fixture list per script, not a rule about one language.** A word of a script that writes spaces between words survives the split as one word. The list holds at least Devanagari, Bengali, Tamil, Arabic-script Persian, Sinhala, Hebrew with points, and Latin with accents. Probe 3 gave 30 of 30 for Devanagari with rule 2 alone; Bengali and Tamil words also became one word; the Persian, Sinhala, and Marathi cases need rule 4.

**Scripts written without spaces** (Thai, Lao, Khmer, Chinese, Japanese). A word cue cannot match inside a run of text with no spaces. Cutting such text into words needs a dictionary, which means a new dependency, and none is authorised. The owner's answer (2026-12-02): a create whose cue word is in such a script is refused with its own named reason, so it is never a silent miss, and the limit is stated in the published limits. A reminder with a time cue works in any script. No library is asked for.

**Secret handling.** This change runs inside the recorder (9.2, point 6). Its ticket carries the secret-handling review and a comparison of the program before and after on hostile inputs.

### 9.6 Changes to the table in section 4

| # | Built part | Mark on 2026-12-01 | Mark proposed now | What changes |
|---|---|---|---|---|
| 3 | `intention_spec.words` | UPDATE | UPDATE | Keep the cue words as given, after they pass the same redaction as other stored text. |
| 4 | Compose, split, and fold | UPDATE | UPDATE | One module and one version (rule 11). The recorder's calls move with it, so this step carries the secret-handling review even though no behaviour changes. |
| 5 | The split rule itself | REDO | **KEEP as built** (the owner, 2026-12-02) | The split for other scripts is dropped. Section 9.5 is kept as the record, and section 9.10 states the limit. |
| 11 | `rebuild_intentions` | KEEP | **UPDATE** | It replays recorded fires and makes keys again from the cue words as given (rules 9 and 10). |
| 12 | `check` command | ADD | ADD, wider | The replay compared with the live rows; each key made again and compared; store time against sequence; SQLite's own integrity check; the lists of rule 13. It states its limit: an edit that also changes the log is not seen. |
| 14 | `explain` command | ADD | ADD, wider | It also lists a stored event that would fire a reminder under today's rules and has no recorded fire. That is a candidate for the "missed" count of [`../PRD.md`](../PRD.md) §4.0, gate 2. |
| 17 | Stored forms | KEEP | UPDATE (small) | Each stored word set records the text-rules version that made it. It is never made again. |
| 21 | Fires in the log | — | **ADD** | Rule 9. One append-only record per fire. For a file written before, the migration writes the records once from the live rows. |
| 22 | Made again at open | — | **ADD** | Rule 13. The file stores the schema version and the text-rules version of its keys. Several programs can open the file at once, so the step runs in one transaction under the program's busy wait. |
| 23 | A cue word in a script without spaces | — | **ADD** (small) | Refused at create with a named reason (section 9.5). |
| 24 | Owner settings: the command, and blocked cue words | — | **ADD** | Rule 14. A terminal command that stores a setting request in the log, a read-only command that prints the settings, and the owner's blocked words beside the built-in list. |
| 25 | Owner settings: limits | — | **ADD** | Rule 14. Each limit can be lowered, and raised again only to the built-in value. |
| 26 | Owner settings: four switches | — | **ADD** | Rule 14. Record tool output, record typed prompts, the agent may create reminders, show due reminders to the agent. Off, and back on. |
| 27 | Code-name pieces in the words of an event | — | **ADD** | Section 9.10. Text rules version 2. The whole word is kept; its pieces are added. |
| 28 | Plural forms | — | **ADD** | Section 9.10. Text rules version 2. Singular forms are added to the words of an event. The cue word's key does not change. |
| 29 | Identity key and sealed envelope | — | **ADD, later; design only** | Section 10. Not in the order of section 9.7. It needs a cryptography library, which is a new dependency. |

Nothing built is marked for removal, as before.

### 9.7 Order of work (it replaces the table in section 5; nothing here is ticketed)

The order is the owner's answer of 2026-12-02: the core repairs first, then the owner settings, then text rules version 2. Step 9 was the split for other scripts until the owner dropped it later the same day; it is now English matching (section 9.10). One PR per step, existing tests locked while the code moves. Names are labels, not ids.

| Order | Step | Rows | Waits for | Senior review | Drop it if |
|---|---|---|---|---|---|
| 1 | Fires recorded in the log; the rebuild replays them; [`intentions-v1.md`](intentions-v1.md) §9 and its F-60 and F-61 sentences changed to match | 11, 21 | an addendum to ADR-016 | yes: log shape | the owner accepts that a rebuild after a rule change may change which reminders have fired (answered: he does not) |
| 2 | Cue words as given, through the redaction | 3 | nothing | yes: log shape, secret handling | the owner accepts that a fold change can orphan old reminders |
| 3 | File stamp and a list of carry-forward steps | 2, 22 | F-51.8d built (both change how the file is opened) | yes: file format | files stay throwaway until a later version |
| 4 | Text rules module with a version; keys made again at open. All four places that split today (rule 11) call the module, and a test fails if any of them splits on its own | 4, 17, 22 | steps 2 and 3 | yes: stored form, secret handling | no further change to the rules is expected, ever |
| 5 | `check` | 12 | steps 1 and 4 | no | on a file with one hand-broken row, and on a file with one stale key, it reports nothing |
| 6 | Owner settings: the command, and blocked cue words | 24 | steps 1, 3, and 5 | yes: access (who may change a rule) | on the owner's log, no cue word outside the fixed list fires on noise |
| 7 | Owner settings: limits | 25 | step 6 | no | the owner never wants a lower limit in daily use |
| 8 | Owner settings: four switches | 26 | step 6 | yes: it changes what is stored and shown | the owner never switches one off in daily use |
| 9 | Text rules version 2: code-name pieces and the plural forms of section 9.10, and the named reason for a script without spaces | 23, 27, 28 | step 4; and a step of its own, before it, that changes the six pinned tests and the spec's known limit, and adds the known false fires of section 9.10 to the lure set | yes: it changes what matches, a stored form, secret handling, and a test yardstick | on the engine's miss set and the 20 sentences of section 9.10 the count of fires does not rise; or any lure case fires that is not one of the known costs the tests step pinned |
| 10 | Minimal delete | 18 | nothing | yes: a deletion | the owner decides nobody else installs before P08 |
| 11 | `explain` | 14 | step 1; the recorder storing events | no | the due page alone already tells the owner why a reminder was missed |
| 12 | `width` | 8 | the recorder storing events | no | on the owner's log it flags no cue the fixed list missed |
| 13 | Precedence table, table of kinds, and their test | 6, 15 | nothing | no: documents and tests | the combined test finds no undocumented order |
| 14 | Due line prints when the reminder was made | 20 | nothing | the planner's call: it changes a line a model reads, and tests pin that line | the owner's daily use shows no old reminder taken for a new one |

**Before the first outside install:** steps 1 to 5 and step 10. The owner settings and text rules version 2 can come before or after.

**Against the owner's daily use (the owner's answer: now, in parallel).** The steps are built while the F-51 line waits on reviews and on the owner. Daily use is not held back for them. A step that lands before any real file exists needs no carry-forward code, which is why steps 1 and 2 come first and do not wait for the stamp. A step that lands after F-51.9 has turned daily use on is carried forward by the list of step 3.

**Before any ticket (the owner's answer):** an Opus session that wrote neither this section nor sections 1 to 8 reviews the pull request that adds this section.

**Cost, stated plainly.** Fourteen steps against ten in section 5, and eight of them carry a senior review. It is added to a product whose standalone business is under a triggered kill criterion ([`../PRD.md`](../PRD.md) §0 and §11).

### 9.8 Confidence, and what was not checked

- That the three weak joints are real: 0.9. Each was run (probes 1, 5, and 6).
- That rules 9 and 10 are the right repair: 0.75. No code for them was written or run. How a fire is recorded, where the two versions are stored, and how a file written before is carried forward are open design questions for the planner.
- **The senior review of 2026-12-03** (verdict on the pull request that adds this section: changes needed, no blocker, three major findings, five minor, one nit) was answered in the same pull request: the clamp where a setting is read, the second route in the worst case, and the line printed while a setting differs (rule 14); the closed list and the built-in value for accepted addresses (rule 14, 10.3); where English forms are made for each channel and the byte order (9.10, point 7); the four places that split today (rule 11, step 4); the spec text that rule 9 reverses (rule 9, step 1); the lure cases (9.10, point 6, step 9); the two envelope checks and the remaining NIP-44 and NIP-59 limits (10.1, 10.3). The review confirmed probes 1 and 2 on `main` at `99b842a`. It ran in a fresh Opus subagent started from the session that wrote this section, at the owner's request.
- **The second senior review of 2026-12-03** (changes needed, no blocker, one major finding, four minor, one nit; seven of the first nine answered, two in part) was answered in the same pull request: pieces only from the whole words version 1 stored, with capitals only from the joined text's redaction (9.10, point 4); the clamp to the whole allowed range, with an unreadable row not applied (rule 14); the warning line sent to the owner through the hook's `systemMessage` (rule 14, worst case); "never wider than the built-in value" in place of "can only narrow" (rule 14, 10.3, 10.4); and NIP-59's two further "MUST" lines (10.3, point 3). It ran in a fresh Opus subagent that wrote neither this section nor the pull request it is stacked on.
- **The third senior review of 2026-12-03** (changes needed, no blocker, one major finding, one minor, two nits; four of the second review's six answered, two in part) was answered in the same pull request. The capitals rule of the second answer was incomplete. Its reason, that "a word pass A removed anywhere is already left out of the stored set", is false in the code: `removed_words` is a set difference for each string. So a token only pass A removes, with a lowercase copy in the same string, kept its capitals in pass B's text. Point 4 of 9.10 now has a third rule, no pieces from a word either pass removed even once (counted, not compared as sets), and says what to do with several forms. Rule 14's warning line now has two channels: the owner's own commands always, and `systemMessage` only where a live canary passes. The plan says this reverses F-51.5's choice 4 and names the two upstream bugs that are still open. The clamp wording in 9.3 and in rule 14's row now matches. It ran in a fresh Opus subagent that wrote none of this pull request.
- **The fourth senior review of 2026-12-03** (approved, no blocker, no major, two minor and one nit) was answered in the same pull request. Point 4 of 9.10: the counting rule now takes out what the redaction itself adds (the `Authorization: ` prefix and every `[REDACTED]` marker) and blocks a word on any change of its count, in either direction, so a word the redaction adds back, or a fragment a cut-short token leaves, gives no pieces; `redacted` and `authorization` never do; the ticket's test holds three more inputs. Rule 14: the canary also repeats the same `additionalContext` byte for byte across a resume and a `--continue` (not a fork: F-51.5's matcher leaves `fork` out), which is the case #96698 drops and a random nonce cannot show; it needs at least 20 starts for each session source in each client the owner uses; the fallback is all or nothing, because the hooks page names no field that tells the hook which client runs it; and #88086 is named, so the model-quotes-the-nonce check must pass in VS Code too. The review ran its probe on `main` at `99b842a` with made-up values. It ran in a fresh Opus subagent that wrote none of this pull request.
- That rule 14 is safe as described: 0.7. No code was written. The lower bound of each limit, the names of the kinds and commands, and how the recorder reads a switch on every event are open for the planner. The guard is only as strong as the close commands' guard until the sandbox is set up.
- That text rules version 2 as chosen in section 9.10 is right: 0.7, down from 0.75. The review found that the prototypes measured typed text only; the stored-piece design for tool output (point 7) is proposed and was not run. Two prototypes ran against the engine's own tests and sets, and the first one showed a design point of this section to be wrong before it was written (point 3). The order inside the recorder (point 4 there) is proposed, not run. The counts on this repository's text come from a script that copies the split closely, not from the engine.
- *(Dropped 2026-12-02 with section 9.5; kept for the record.)* That the split of section 9.5 is right: 0.6. Rule 2 was run on 30 Hindi words and 11 other cases. Rules 3 and 4 were not run. The rule for the joining characters is not settled.
- That every step of section 9.7 is worth its cost: 0.7. Steps 12, 13, and 14 are the least certain, as before.
- Not read in full: [`steps.md`](steps.md), `../engine/src/redact.rs`, and `../engine/src/stored_form.rs`. Not checked: whether the create path of F-51.9 will pass a reminder's text through the redaction; how the recorder's stored forms behave under the changed split.
- Not run: Linux; any file made by the real program under the owner's home folder, which no probe touched.

### 9.9 The owner's answers, 2026-12-02

Asked in the session that wrote this section, and answered by the owner the same day. The design stays proposed until the senior review and the tickets.

| Question | Answer |
|---|---|
| What "dynamic" means | Both: worked forms are made again when a rule changes, **and** the owner can change some rules himself (section 9.3, rule 14). |
| Record each fire in the log | Yes (rule 9). |
| When the file-shape repairs are built | Now, in parallel with the F-51 line. Daily use is not held back for them. |
| How to start | A fresh Opus session reviews this section first. No ticket before its verdict. |
| What the owner may change | His own blocked cue words, limits and sizes, and on/off switches. Not how text is split: that stays in the program. |
| How a change is made | A terminal command, stored in the log. Not a settings file. |
| Which way a setting may move | Only to the stricter side of what the program has built in. |
| An open reminder that uses a newly blocked word | It stays and keeps working. The command lists the reminders that use the word; the owner cancels any himself. |
| The switches | Record tool output; record typed prompts; the agent may create reminders; show due reminders to the agent. Each can only be switched off, and back on. |
| A cue word in a script written without spaces | Refused with its own named reason. No library is asked for. |
| The split for Hindi and other scripts | First answer: after the core repairs. **Changed later the same day: dropped.** The owner takes the risk; section 9.10 states the limit. |
| English matching | Left to the writer, to be chosen from data. Chosen: code-name pieces and plural forms; not accents and not other word endings for now (section 9.10). |
| What to take from Nostr | Left to the writer, for the least friction. Chosen: section 10. **Not confirmed by the owner.** |
| Sharing | Nobody yet. Design only. |
| A network | Relays later, and only with the owner's explicit go. |
| The order | The core repairs, then the owner settings, then text rules version 2 (section 9.7). |

**Still for the owner (from section 8):** way A, B, or C; any row to strike; whether a non-biological source may propose a rival rule. And any row of sections 9.6 and 9.7 to change or strike.

### 9.10 Text rules version 2 is English matching (it replaces section 9.5)

Added 2026-12-02, later the same day. The owner dropped the split for other scripts ("hindi split we can skip ... we are going to be taking that risk") and asked that any part of that work which helps English be used. He left the choice to the writer, to be made from data. Proposed; not built; no id.

**What was measured.** All on a scratch copy of `main` at `99b842a`, with made-up data.

| # | Measured on | Today | With the prototype |
|---|---|---|---|
| 1 | 20 sentences of coding text, written by the writer for this probe, matched with their capitals (as a typed prompt is stored; point 7) | 8 of 20 fire their reminder | 13 of 20 |
| 2 | The engine's own miss set (`miss_set_rates_for_both_rules`; [`intentions-v1.md`](intentions-v1.md) §12, refinement 5) | 2 of 9 fire | 3 of 9: the plural case |
| 3 | The engine's own lure set (`lure_set_rates_for_both_rules`), where none should fire | 6 of 9 fire | 6 of 9: its test still passes |
| 4 | The engine's tests in its source files | all pass | 222 pass, 6 fail (below) |
| 5 | Words kept per line of this repository's text | 11.77 | 13.08, which is 11% more (counted for the first prototype only) |

Two prototypes were run; point 3 below says how they differ. Rows 1 to 4 came out the same for both. Row 5, and the counts in the next table, come from a script that copies the engine's split closely but not exactly, run over the 79 text and source files of the repository (36,177 lines that are not empty, 539,345 words). They are a guide, not a result of the engine.

**The four options, and the choice.**

| Option | Example | Counted on this repository's text | What others do (read live 2026-12-02) | Taken |
|---|---|---|---|---|
| Code-name pieces | `staging` fires on `deployStaging`, `StagingConfig`, `stagingServer.ts`; `oauth` on `OAuth2` | 18.5% of lines hold a word with a piece hidden inside it | Elasticsearch's word delimiter filter splits at a change of case and between letters and digits by default (`split_on_case_change`, `split_on_numerics`, both `true`), and can keep the whole word too (`preserve_original`). <https://www.elastic.co/docs/reference/text-analysis/analysis-word-delimiter-graph-tokenfilter> | **Yes** |
| Plural forms | `invoice` fires on `invoices` | 1,387 pairs of words differ only by this rule, and the form with the `s` is 7.3% of all words | The three rules of the "S stemmer": `ies` to `y`, `es` to `e`, and a final `s` dropped, each with a short list of endings it leaves alone (Harman 1991, as quoted by the search index from <https://doi.org/10.1002/(sici)1097-4571(199101)42:1%3C7::aid-asi2%3E3.0.co;2-p>, copy of 2026-10-24; the paper itself was not opened). | **Yes**, on the event's side only, with one more rule (point 3) |
| Accents | `cafe` fires on `café` | 0.030% of words, 31 different ones, mostly names of people | SQLite's FTS5 removes them by default (`remove_diacritics`, default `1`). <https://www.sqlite.org/fts5.html> | **No, not now.** Almost nothing to gain on this text. It is the one part of the dropped work that touches English. |
| Other word endings | `migrate` fires on `migrated`, `migration` | not counted | FTS5's `porter` option is "designed for use with English language terms only". | **No, not now.** It needs a full stemmer: a few hundred lines or a new library, and more wrong merges. `explain` (row 14) will count the real misses first. |

Not taken either: joining `e-mail` with `email`, or `data base` with `database`.

**What the six failing tests showed.** They are the design points for the ticket.

1. **The spec's known limit changes.** [`intentions-v1.md`](intentions-v1.md) §12, refinement 5, records "Matching is literal after lowercasing, so 'Invoices' does not match 'invoice'" as a measured limit the owner accepted. The miss-set case `plural` is pinned to stay a miss. Both change, in a step of their own that touches only tests and the spec, before the build step ([`steps.md`](steps.md), the note under the three sets: "its expected value then changes in a step of its own").
2. **Nothing that fires today may stop firing.** The whole word is always kept, and pieces and folded forms are added beside it. The lure set did not move. The ticket states this as an "always" line with a property test, and the property includes the stored byte limit: for every input, the whole words that version 2 stores are exactly the whole words that version 1 stores (point 7).
3. **Only the event's side gains forms. The cue word's key stays as it is today.** The first prototype folded both sides by the three S-stemmer rules. Run: the cue word `news` then fired on "a new file", because `new` is not on the blocked list; and `status` did not fire on `statuses`. The second prototype adds the singular forms to the words of an event and leaves the cue word alone, with a fourth rule: `es` is also dropped after `s`, `x`, `z`, `ch`, or `sh`. Run: `news` no longer fires on "a new file"; `status` fires on `statuses`, `fix` on `fixes`, `cache` on `caches`; `mod` does not fire on `modes`. Its cost, also run: a plural cue word does not fire on the singular (`invoices` on "send the invoice"), so the create says so or asks for the singular; and a short cue word fires on a longer word that only looks like its plural (`new` on "read the news"). Because no cue key changes, rule 10 has nothing to make again for this version. The exact rules are fixed in the ticket against a fixture that holds these cases.
4. **The recorder's secret removal must not use the pieces.** In the prototype it did, and it removed the ordinary word `db` from a stored event, because a made-up secret held those two letters between two changes of case. No secret was stored in that test: the failure was on the safe side, and it would cost fires. Proposed: the removal keeps working on whole words, and pieces are made afterwards from the words that survive it. Today the removal (`redact_response`, in the recorder module that F-51.8b added on `main` at `99b842a`) hands back folded words, which have no capitals left to split at. It also makes two redacted texts that keep capitals: one from all of the output's strings joined by line breaks (pass B), and one from each string alone (pass A). The two passes do not always remove the same values, in either direction:
   - A value only pass B removes, such as a header split across two strings, is still whole, with its capitals, in pass A's text (found by the second senior review of 2026-12-03 and run on `99b842a` with a made-up token).
   - A value only pass A removes, such as a string under an `Authorization` key, which pass A redacts with `Authorization: ` in front, is still whole, with its capitals, in pass B's text (found by the third senior review of 2026-12-03 and run on `99b842a` with a made-up token).

   And a removed value's folded word can still be stored. Today `removed_words` holds, for each string, the words of the string minus the words left in its pass A text: a set difference. So when the same letters occur in that string once inside the removed value and once outside it (`Bearer QaWsEdRfTgYhUjIkOl (copy qawsedrftgyhujikol)`), the word is not in `removed_words`, and it is stored. So three rules, all required:
   - **Pieces come only from the whole words that version 1 actually stored** in the word set, after the byte limit. A word that was removed, or left out for room, gives no pieces.
   - **A tool output that lost anything to the redaction gives no pieces at all.** One check, made once for each event (one tool output): the event gives no pieces when pass A's counts or pass B's counts are not empty (any rule, any `<private>` block, any string under a secret's name), or when the response was collapsed to the marker. A withheld response stores no words, so it has none to give (`../engine/src/recorder.rs:101`–`103`). What "counts empty" means, checked in the code at `8977293`:
     - **Nothing was removed.** `redact` counts every `<private>` block (`../engine/src/redact.rs:221`–`224`). A rule's first match always counts, and a later match goes uncounted only when its secret ends inside one already counted (`redact.rs:239`–`245`), so no span is replaced without a count. A text with no match comes back byte for byte (`redact.rs:195`–`196`, `278`–`301`).
     - **A string under a secret's name** always adds `secret-assignment` to pass A's counts, whatever its value holds (`recorder.rs:235`–`238`).
     - **Pass A's `Authorization: ` prefix** (`recorder.rs:229`–`230`) removes nothing by itself. When no rule matches the prefixed string, its counts stay empty and nothing is taken out; when the header rule matches, it adds `authorization-header`.
     - **A collapsed response is checked on its own,** because its counts can be empty. The response is collapsed when a `<private>` block or a private key is still open at the end of a string, or when a key holds a `<private>` tag or a private key's first line or is too long to scan (`recorder.rs:226`–`234`, `252`–`253`). A key is scanned only to decide what its strings are (`recorder.rs:157`–`171`) and is never part of either pass, so `{"<private>":"hello worldWide"}` collapses with both counts empty.
     - **The returned counts are enough.** `redact_response` returns, for every rule either pass named, the larger of the two counts (`recorder.rs:251`, `272`–`279`), so its counts are empty exactly when both passes' counts are. The ticket checks those counts and the collapse.

     **Why.** Every way found so far for a removed value's letter case to come back needs an output from which something was removed: the two directions above, the set difference, a fragment glued to the marker, a removed value inside another word or as a run of pieces, a removed token balanced by a glued fragment and back inside a host word (the seventh review's X1), and a *part* of a removed value: the first characters of a key that a tool prints (X2), a host word that holds most of a password (X3), and the tail of a token cut at a plain separator (X5). No rule that matches words against the removed value can catch the last one, because the tail shares no letters with what was removed. With nothing removed, there is no removed value whose case could come back, and no rule has to work out which words a pass touched. The earlier rule that `redacted` and `authorization` never give pieces is dropped: with both counts empty, the redaction wrote no marker and added no word to the stored set, so either word in such an output is the tool's own text. The cost: a tool output that held any redaction gives no pieces at all, and an ordinary word beside the secret (`deployStaging` beside a password) loses its pieces too. Its whole words stay exactly as version 1 stores them, so point 2 still holds. How many outputs lose their pieces this way will show in `width` and `explain`.

     *Provenance.* The second and third senior reviews of 2026-12-03 found the two directions above. The fourth, run on `99b842a` with made-up values, found that counting only falls let through a word the redaction adds back, such as `redacted` or `authorization`, and a fragment that a cut-short token leaves beside the marker. The fifth, run on `99b842a` with made-up values, found that equal counts let through a token one pass removed and the other kept, when a glued fragment of the same word balanced the count; that "takes out" the marker could be read as deleting it; and that a removed value could come back as a piece of another word. The sixth, run on `19c83be` with made-up values, found that a combining mark left after a cut separated a glued fragment from the marker, and that a removed value could come back as a run of pieces. Each answer added to a rule that tried to find the words a pass touched, until it had six steps. The seventh, run on `8977293` with made-up values, found that a removed token balanced by a glued fragment still came back inside a host word, because the step that blocked host words read only the words whose count changed (X1), and that a part of a removed value gave pieces with its capitals (X2, X3, X5). It recommended this single check in place of the six steps, and the owner chose it. The check was run on `8977293` with a new probe that calls the real `collect_strings`, `redact_response` and `redact`, on all sixteen test inputs below, with made-up values: each has a count in at least one pass, so none gives a piece. Tool outputs with no redaction still give pieces (`{"log":"run deployStaging now"}` gives `deploy` and `staging`), so the check is not empty.
   - **The capitals come only from pass B's text.** For an output that gives pieces, that text is the output's strings joined by line breaks, byte for byte, because no rule matched it (`redact.rs:195`–`196`; checked by the probe on every input that gives pieces), and the stored whole words are exactly the words of those strings. Pass A's text is never read for capitals: it is the same strings, each with a short line after it (`recorder.rs:230`) and with `Authorization: ` in front of a string under an `Authorization` key (`recorder.rs:229`), and the words of that prefix are never stored unless the output holds them itself (`recorder.rs:257`–`264`). When the text holds one word in more than one form with capitals (`deployStaging` and `DeployStaging`), the pieces of every form are taken, each piece kept once.

   Being part of a stored word is not enough on its own: in every case above, the pieces of a removed value would be parts of a stored word, yet together with it they would give back the letter case that folding had thrown away (section 9.2 point 7: lowercasing breaks a case-sensitive key). This is settled under the secret-handling review. The ticket's test holds sixteen made-up inputs, each a tool response written as JSON, and none may give a piece. Combining marks are written as JSON escapes so that they stay separate characters:
   - the one from the second review: `["Header.Set(\"Authorization\",","\"Bearer QaWsEdRfTgYhUjIkOl\"","note qawsedrftgyhujikol"]`;
   - the one from the third: `{"headers":{"Authorization":"Bearer QaWsEdRfTgYhUjIkOl (copy qawsedrftgyhujikol)"}}`;
   - three from the fourth: `{"password":"ReDaCtEd lunch"}`, `{"Authorization":"Bearer AuThOrIzAtIoN"}`, and `{"log":"Authorization: Bearer QaWsEdRfÄTgYhUj"}` (a token cut short by the letter `Ä`, written precomposed, U+00C4);
   - three from the fifth: `{"log":"FoOAKIAQWERTYUIOPASDFoP"}` (a token glued between two fragments), `{"a":{"Authorization":"Bearer QwErTyUi AKIAQWERTYUIOPASDFqwertyui"},"b":["'Authorization',","'Bearer qwertyui'"]}` (equal counts, yet `QwErTyUi` is a token pass A removed), and `{"log":"run deployStaging now","password":"Staging"}` (which gives no piece at all: it loses the harmless `deploy` too);
   - three from the sixth: `{"a":{"Authorization":"Bearer QwErTyUi AKIAQWERTYUIOPASDE\u0301qwertyui"},"b":["'Authorization',","'Bearer qwertyui'"]}` (a combining accent after the key's last capital), `{"a":{"Authorization":"Bearer QwErTyUi AKIAQWERTYUIOPASDFA\u0308qwertyui"},"b":["'Authorization',","'Bearer qwertyui'"]}` (a decomposed `Ä` after the key's capitals: a capital `A` and a combining diaeresis), and `{"log":"run runStagingProd now","password":"StagingProd"}` (a removed value as a run of pieces);
   - five from the seventh: `{"a":{"Authorization":"Bearer QwErTyUi AKIAQWERTYUIOPASDFqwertyui"},"b":["'Authorization',","'Bearer qwertyui'"],"c":"run runQwErTyUi now"}` (X1: a removed token balanced by a glued fragment, back inside the host word `runQwErTyUi`), `{"api_key":"AbCdEfGhIjKlMnOp","log":"loaded key AbCdEfGh"}` (X2: the first characters of a removed key, as a tool prints them), `{"log":"run runStagingPro now","password":"StagingProd"}` (X3: a host word that holds most of a password), `{"log":"Authorization: Bearer QaWsEdRfA\u0308TgYhUj"}` (X4: the fourth review's input as that review wrote it, with a decomposed `Ä`), and `{"log":"Authorization: Bearer AbCdEfGh%2FIjKlMnOp"}` (X5: a token cut at a plain separator, `%`, so its tail `2FIjKlMnOp` is a word of its own).

   The same test holds tool outputs with no redaction that must still give pieces: `{"log":"run deployStaging now"}` gives `deploy` and `staging`.
5. **A stored word set cannot be made again.** It holds folded words, so the capitals that mark a piece are gone. Old events keep the set that version 1 made (rule 11 records the version). Cue keys are made again (rule 10). Three tests of the stored form say that splitting a stored set gives the same words as splitting the text; they are restated.
6. **A piece can be a word of its own.** Run: the cue word `java` fired on "fix the JavaScript build". `git` inside `GitHub` is the same case. How often this happens was not counted. `width` (row 8) shows the owner how often a cue word would have fired, and his own blocked words (rule 14) are the lever. The engine's lure set cannot see these false fires: its three cases that do not fire today each lack a cue word entirely, which no piece or plural can add. So the tests step before step 9 adds them to the lure set (`java` on "fix the JavaScript build", `git` on a sentence with `GitHub`, `new` on "read the news"), pinned as known costs, and step 9 stops if any other lure case fires.
7. **Where the forms are made depends on how the event is stored.** Found by the senior review of 2026-12-03 (finding 1) and run on `main` at `99b842a`: tool output is stored as a folded word set, and the word match runs on what is stored, so `run deployStaging now` is stored as `deploystaging now run` and a reminder on `staging` stays dormant. The capitals are gone before any match. So:
   - **Typed prompts** are stored as cut text, with their capitals. Pieces and singular forms are made at match time. The counts in rows 1 to 3 above were measured on text in this form, so they hold for typed prompts.
   - **Tool output** gets its pieces from the recorder, at the moment it stores the word set, only from the whole words it stored, only when neither redaction pass removed anything from that output and it was not collapsed to the marker (point 4's second rule), and with capitals only from pass B's text, which is then the output's own text (point 4). The pieces are stored in the word set, but **only in the room the whole words leave**: whole words take the 8,192-byte room first, exactly as version 1 chooses them, and pieces fill what is left, in sorted order, and are counted when they do not fit. Without this order, a piece could push out a whole word that fires today; the review showed two whole words dropped and a cue word lost when three pieces of one word were added to a set near the limit. Singular forms need no capitals, so they are made at match time for both channels and are never stored.
   - A tool output so large that its whole words fill the room gains no pieces. How often that happens on real sessions is not known until the recorder has stored events; `width` and `explain` will show it.

**The limit that stays (the owner's risk, proposed wording for the published limits).** Word cues are built for English. In Hindi and other scripts that write with combining marks, many words cannot be a cue word (13 of 30 ordinary Hindi words could, probe 2), and a short cue word can fire inside a longer word (probe 6: `वर` fired on `सर्वर चालू है`). A reminder with a time cue works in any script.

**A second limit, for tool output (proposed wording for the published limits; found by the seventh senior review).** A secret that the redactor does not recognise, in a tool output with no other redaction, keeps its letter-case boundaries through pieces: version 1 stores tool output folded, and that folding used to hide them (section 9.2 point 7). The same holds for part of a recognised secret that a tool prints on its own, in an output with nothing else redacted. Typed prompts already keep their capitals, so this is FR-23's limit (a secret in a form the redactor does not know passes through) reaching tool output, not a new kind of leak.

## 10. What is taken from Nostr, 2026-12-02 (design only; nothing is built)

Status: **proposed**, written 2026-12-02 by Claude. The owner asked whether something from Nostr could be used: conversation protected by encryption, reached by sharing an address, "even if it's a vector database". He answered two questions (sharing: nobody yet, design only; a network: relays later, and only with his explicit go) and left the third to the writer: which protection gives the most with the least friction. That choice is below and **the owner has not confirmed it**. No id is allocated. It is not in the order of section 9.7.

### 10.1 What Nostr has (read live 2026-12-02 from `nostr-protocol/nips` at commit `7b2b463`)

| Idea | Where | What it is |
|---|---|---|
| A key pair is the identity | NIP-01, NIP-19 | The public key is the address. `npub` and `nsec` are display forms of the public and the private key. |
| Encrypted payload | NIP-44, version 2 | "secp256k1 ECDH, HKDF, padding, ChaCha20, HMAC-SHA256, base64". It must be used inside a signed event, and that event's signature must be checked before decrypting. Its own stated limits: no deniability, no forward secrecy, no post-compromise security, no post-quantum security, an IP address seen by relays, a date that is public (`created_at`), padding that hides the length only in part, and no attachments. For an envelope written to a file, the public date is the one that applies. *(The last three were added after the senior review of 2026-12-03; read again live that day at commit `7b2b463`.)* |
| Gift wrap | NIP-59 | Three layers. The content is an unsigned event (a "rumor"). It is encrypted into a "seal" (kind 13) that the author signs. The seal is encrypted into a "gift wrap" (kind 1059) under a random key used once, so an onlooker sees neither the author nor the content. The recipient is not hidden: the wrap carries the recipient's address in its `p` tag. |
| Private messages | NIP-17 (marked draft) | NIP-44 inside NIP-59. |
| Signing on another device | NIP-46 | The private key stays on another device, which signs on request. |
| A private key under a password | NIP-49 (marked draft) | The private key is encrypted with a password. |

### 10.2 What each idea protects against here

Nostr assumes the attacker is the network: a relay, or someone watching it. The measured weak point of this engine is different: a program on the owner's own machine, running as the owner ([`intentions-v1.md`](intentions-v1.md) §11, the honest limit).

| Risk | Does a key or encryption help? | What does help |
|---|---|---|
| The coding agent acts as the owner, or edits the file | **No.** A key kept on the same machine under the same account is within the agent's reach: it can read a key file, and it can run any program the owner can run. | The sandbox already planned. A key helps only if every use needs something the agent does not have (the owner's touch, a phone, a hardware key). That is a research flag for the planner: it would also replace retyping a reminder's whole id. It needs a helper program or a new library, and neither is authorised. |
| A copy of the file leaves the machine (a backup, a synced folder, an old disk) | **Yes.** Encrypt the whole file at rest. | [`../TECH-PRD.md`](../TECH-PRD.md) already says vectors are "encrypted at rest". The SQLite library in use offers a build with SQLCipher (`bundled-sqlcipher` in `rusqlite`'s `Cargo.toml`, version 0.43.0, read live 2026-12-02; the engine uses 0.41.1 with `bundled`). That build needs a cryptography library (the same file offers `bundled-sqlcipher-vendored-openssl`), so it is a dependency change and needs the owner's go. |
| Text is sent to another device, agent, or person | **Yes.** This is what Nostr is built for. | The sealed envelope of 10.3. |
| Someone else must be able to check a record | **Yes, by a signature.** | [`../TECH-PRD.md`](../TECH-PRD.md) §5.6 already plans a signed erasure receipt, with a different kind of key (ed25519) from Nostr's (secp256k1). One kind is chosen when the first of the two is built, not two. |

### 10.3 The choice, for the least friction

1. **Nothing is added to daily use.** No password, no prompt, and no key to look after in v0.1. Nothing from this section is built until something needs it.
2. **One identity key per install, made without asking, when the first use arrives.** Its public half is the install's address. A read-only command prints it. An address is public, like an email address; what opens an envelope is the private key, which never leaves the machine.
3. **A sealed envelope is the only way anything is shared.** One command seals chosen items to an address and writes a file or a block of text. Another opens an envelope and checks who sealed it, with at least these two checks the specifications require, and refuses the envelope if either fails: each layer's signature is checked before that layer is decrypted (NIP-44), and the key that signed the seal must be the same key the rumor inside names as its author (NIP-17: "Clients MUST verify if pubkey of the `kind:13` is the same pubkey as that of the `unsignedMessageRumor`, otherwise any sender can impersonate any other by simply changing the pubkey on the rumor."; <https://github.com/nostr-protocol/nips/blob/master/17.md>, line 57, commit `7b2b463`, read live 2026-12-03). Without the second check, one sender could claim to be another. NIP-59 also requires that "Tags MUST always be empty in a `kind:13`. The inner event MUST always be unsigned." (<https://github.com/nostr-protocol/nips/blob/master/59.md>, line 56, commit `7b2b463`, read live 2026-12-03), and an envelope that breaks either is refused too. NIP-44's own decryption steps check the MAC and the padding; the reviewed library does those. The format is a NIP-44 payload inside a NIP-59 wrap, so the same bytes can travel over a relay later without a change. **No relay and no network until the owner gives his explicit go for that step.**
4. **What arrives is never trusted because it is signed.** An opened item is stored as an event of a reserved kind, with the sender's address as its principal and a trust label fixed by the channel, never above `untrusted`. A signature proves which key sealed it, not that its text is safe. The built-in value is "accept from anyone, always `untrusted`". If the owner wants to limit who may send, a list of accepted addresses becomes item (d) of rule 14. The list is never wider than the built-in value, and every address on it is still `untrusted`; it can never raise trust. Adding a second address widens the list again, so a model that can write a setting (rule 14, worst case) can add its own address; that is within the built-in value and still `untrusted`. *(Settled after the senior review of 2026-12-03, finding 3: the earlier wording left the built-in value open, and "accept nobody" as the built-in value would have made adding an address a loosening.)*
5. **A vector table changes nothing in this.** When one exists, the file is encrypted at rest and the search runs in the program's own memory after it opens the file. A share carries text, never vectors: the receiver makes its own, a vector only fits the model that made it, and the tech PRD treats vectors as sensitive. Searching vectors while they stay encrypted was not researched and is not taken.
6. **Cryptography comes from a reviewed library and is never written by hand.** None is authorised today. The ticket for the first use asks for it.

### 10.4 What the fourteen steps must not block

Checked against section 9.7: nothing there blocks this. Two things are kept open: the table of kinds (row 15) can reserve a kind for an opened item, and rule 14's settings can later hold a list of accepted addresses as item (d), never wider than "accept from anyone, always `untrusted`" (10.3, point 4).

### 10.5 Open, and confidence

- Open for the owner or the planner: where the private key is kept and how it is recovered if the machine is lost; whether a device, an agent, and the owner share one key; the kind of key (10.2, last row); the touch research flag; which library.
- That nothing from Nostr should be built now: 0.8. The reasons are facts about this repository and about the specifications read today.
- That the envelope of 10.3 is right in its details: 0.6. No code was written and no library was read.
