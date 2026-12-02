# Architecture reading: three questions every memory must answer

Status: **proposed**, written 2026-12-01 by Claude at the owner's request. Not a decision: no ADR id is allocated, no ticket is written, and nothing in `../engine/` was changed. The ideas behind it are in [`prior-art/classical-indian-methods.md`](prior-art/classical-indian-methods.md); this page is the one overall shape chosen from them.

**Follow-up, same day.** The owner asked to see the redo laid out, in order to mark what to update and what to remove. That fuller plan is [`engine-redo-plan.md`](engine-redo-plan.md). It keeps the answer below (no clean rebuild) and adds two fixes found by reading the engine's tables: the cue words are stored only in folded form, and the text rules carry no version. Where the two pages differ, the redo plan is the later one.

**Later the same day.** Parts E and F were added to the prior-art page. They change none of the five steps below. Two things from them bear on this page. Part F gives one more reason against a rebuild: the choice to keep a log of events and rebuild everything else from it has its own classical counterpart (a lasting thing is a name for a stream of events). And under question 3, Part F lists six kinds of memory mistake; the first is recalled text being read as a present fact, which is why the redo plan now proposes that the due line print when a reminder was made.

**Second read, 2026-12-02.** A probe on `main` at `99b842a` confirmed the gaps named here and corrected three statements on this page: the split change does not help Thai, it does not have to come before the first outside install for the reason given below, and the proposed check does not see a cue folded by an older rule. It also found that a fire is not recorded in the log, so a rebuild after a rule change can change which reminders have fired. The corrections and the form proposed for them are in [`engine-redo-plan.md`](engine-redo-plan.md), section 9. Later the same day the owner dropped the split change itself (section 9.9 there). This page is kept as written.

## What was asked

The owner asked on 2026-12-01: take the ideas from the classical texts as a whole, work out the best technical form for each, choose one form, and say whether the architecture should be rebuilt. The owner allowed redoing what is already built.

## The answer in one line

**Do not rebuild. Keep the spine, add three read-only commands beside it, redo one built part (the word split), and settle the file format once before anyone outside installs it.**

## Why not a rebuild

1. **The spine already is what these texts would prescribe.** The log is the truth and everything else is rebuilt from it. Nothing is overwritten. Trust comes from the channel, not from the words. A rebuild replays old outcomes under the rules of their own time. Each of these has a classical counterpart ([`prior-art/classical-indian-methods.md`](prior-art/classical-indian-methods.md), the two "Already the same" tables). A rebuild would arrive where the engine already stands.
2. **A rebuild throws away proof.** On `main` at `b69a8b6` the engine has 216 tests in its source files and 13 more in `../engine/tests/`, and its reminder and adapter steps each passed a senior review. The classical ideas have no test result behind them yet.
3. **FAUNA's own rule forbids it.** A source proposes a rule; a test against a simpler rival decides ([`mechanisms/README.md`](mechanisms/README.md), cross-cutting rule 6). An analogy is not a result.
4. **The gaps are at the edges, not in the middle.** When each built part was checked against the ideas (table below), every gap was either a missing read-only view or one tokenising rule. None was in the log, the states, or the trust rule.

n8n analogy: the workflow's nodes and connections are right. What is missing is an execution inspector, an error-check node, and one fix to a text-splitting node. You do not rebuild the workflow for that.

## The overall taking: three questions

Read together, the classical ideas ask three things of any piece of knowledge. This is the single idea taken from them.

| Question | Where it comes from | What FAUNA has today | Gap |
|---|---|---|---|
| **1. How do you know?** | The logic school sorts all knowledge by its source: seen, inferred, told | A trust label and an event kind on every event, both fixed by the program that writes it | None in the built part. The channel is already in the kind (`coding.prompt`, `coding.tool_output`, `lh.observation`). |
| **2. Is it still the same?** | The Veda was kept exact by holding the text in several forms that must agree | Tests prove that a rebuild equals the live table. Nothing checks a real file on the owner's machine. | **A check on a real file.** |
| **3. Why are you telling me this?** | A classical argument states its claim, reason, rule, application, and conclusion | A due item carries a reason code, its cue, and the firing event's id | **A plain account of why a reminder fired or did not.** |

A fourth, smaller gap sits under question 3: a reminder can only be explained well if its cue was a good one. So cue quality belongs here too.

## Each built part against the three questions

| Built part | Q1 source | Q2 sameness | Q3 reason | Action |
|---|---|---|---|---|
| Event log (P00) | answered | tests only | not applicable | Add the check command. No table change. |
| Reminder engine (P01) | answered | tests only | reason code only | Add explain. Add cue width. |
| Word split and fold | not applicable | not applicable | a Hindi word with a joined consonant cannot be a cue, so it can never fire | **Redo** (memo item O-036). |
| Redactor | not applicable | not applicable | not applicable | Leave. The one related idea was already declined on 2026-11-16. |
| Stored forms (word set, cut text) | answered | a property test holds | a word set cannot show order | Leave. Explain reads it as it is. |
| Coding adapter and commands | answered | no check exists | reason code only | The three commands live here. |

## The technical form chosen for each gap

For each gap, the forms considered and the one chosen. Every choice follows the same three rules: no new dependency, no model call, and no table change unless nothing else works.

| Gap | Forms considered | Chosen | Why |
|---|---|---|---|
| **How do you know** | (a) a new column for the way a thing was known; (b) read it from the event kind through a fixed table; (c) put it in the body | **(b)** | The kind already says which channel wrote the event, and the program fixes it. A column would repeat it and change the table. Nothing to build until facts and revision (P04) need the table. |
| **Is it the same** | (a) a chain of content hashes; (b) each event stores the previous event's id; (c) a read-only check that replays the log and compares; (d) page checksums | **(c)** now; **(d)** stays with [R-12](research.md#r-12--should-faunas-records-carry-content-fingerprints-and-checksums-like-dna-storage-error-correction) | (a) leaves a guessable fingerprint of erased text, which R-12 already rejects. (b) changes the table and misses the most likely loss: a file restored from an older copy loses its newest rows, and a chain cannot see a missing end. (c) needs nothing new and reads what is already there. |
| **Why did it fire** | (a) store an explanation when a reminder fires; (b) work it out at read time from the log and the six cue conditions; (c) have a model write it | **(b)** | (a) stores what the log already holds. (c) breaks the no-model rule of v1. (b) matches how expiry is already computed at read time. |
| **Cue quality** | (a) lengthen the fixed English word list; (b) count, at create, how many recent events the cue would have fired on, and warn; (c) weight rare words when firing | **(b)**, with the fixed list kept as the floor | (a) never ends and is English-only. (c) changes when a reminder fires, which the all-words tests pin. (b) changes nothing about firing and works in any language. |
| **Hindi words** | (a) a combining mark joins the word it follows; (b) a new library for full syllable splitting; (c) hand-written syllable rules | **(a)** | It is the fix O-036 already proposes, and the function is in a crate the engine already uses. (b) is a new dependency. (c) is more code for the same result. |

## The chosen shape

```
WRITE PATH (unchanged)
  hook -> redact -> stored form -> append to log -> fire cues
                         |
                         +-- word split: REDO so a combining mark stays in its word

READ PATH (unchanged)
  due list (short index, byte budget) -> full text by id

BESIDE THE ENGINE (new, read-only, write nothing)
  check    Q2  replay the log in a rolled-back transaction, compare with live rows;
               store time never runs backwards as the sequence rises;
               SQLite's own integrity check
  explain  Q3  for one reminder and one event: the six cue conditions, pass or fail
  width    Q3  at create: this cue would have fired on N of the last M events

FILE FORMAT (settle once, before any outside install)
  a schema-version stamp that open refuses to read past, as PRD section 4.0 proposes
```

All three commands are proposed. None exists today.

## The one redo, and why it must come before the first outside install

The word split is the only built part this reading would change. A combining mark that is not a letter (the Hindi joining mark, the dot below, Thai tone marks) is treated as a word break, so `प्रोजेक्ट` becomes three pieces and is refused as a cue (memo item O-036; probe of 2026-12-01 in the prior-art page, section A2).

Changing the split changes how cue words and stored word sets are written. The engine has no migration ([`../PRD.md`](../PRD.md) §4.0), and the same kind of change in F-61 was recorded as "reminders stored before may silently stop matching". Today no one outside holds a file. After the first install that stops being true. So this is cheap now and costly later.

The schema-version stamp belongs with it for the same reason. It is the PRD's own proposal; this reading only agrees with its timing.

## What is deliberately not chosen

- **A new record format for every memory** (a five-part record with an opposing view). It suits a ledger of interpretations, which is the Shastra Leads project. A reminder has no opposing view.
- **A previous-event link on every event.** Reasons in the table above. It stays an input to R-12.
- **A list of hands on records passed between agents.** Shared memory is off; no consumer needs it.
- **Anything that changes when a reminder fires.**
- **Rules for stages not built** (absence records, the promotion rule, the no-additions property). They enter as rival rules when P02, P05, and P07 are written, not now.

## Order, and what would make us drop each

| Order | Step (proposed) | Kind | Drop it if |
|---|---|---|---|
| 1 | Schema-version stamp on open | file format | the owner decides files are throwaway until v0.2 |
| 2 | Word split keeps a combining mark in its word (O-036) | redo | a list of ordinary Hindi words already passes unchanged |
| 3 | `check` | new, read-only | on a file with one hand-broken row it reports nothing |
| 4 | `explain` | new, read-only | the owner can already tell why each missed reminder was missed from the due page alone |
| 5 | `width` | new, read-only | on the owner's own log it flags no cue that the fixed list missed |

Steps 1 and 2 come before any outside install. Steps 3 to 5 need no fixed date; 4 and 5 serve the daily-use counts in [`launch/launch-plan.md`](launch/launch-plan.md), and 5 needs the recorder (F-51.8b) to have stored events first.

## What waits for the owner

1. Whether a non-biological source may propose a rule in FAUNA at all. Under this reading it does not matter for the built part: all five steps stand on engineering grounds, and each names a plain rival.
2. Whether steps 1 and 2 go before the first outside install.
3. A planner to write the tickets and allocate ids. None is allocated here.

## Confidence and limits

- That the engine should not be rebuilt: 0.9. The reasons are facts about the repository, checked on 2026-12-01.
- That these five steps are the right ones: 0.75. The F-51.8b recorder was not read; the O-036 plan was read only as its memo line and its note in [`prd/log.md`](prd/log.md); the full PRD and the engine code were not read in full.
- The pairing of classical ideas with FAUNA rules is the writer's own and no Sanskrit scholar has reviewed it. This page does not depend on those pairings being right: remove every classical name and the five steps still stand.
