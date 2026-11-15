# FAUNA PRD set — log

Append-only. One entry per change, newest last. Format: `## [YYYY-MM-DD] action | subject`.

## [2026-11-09] plan | PRD set
Created the index with twelve planned PRDs (P00–P11), their dependencies, and a shared file shape. No PRD file exists yet. Inputs: the engine mechanism map in `../mechanisms/README.md`, PRD v3.1, and ADR-015 with its 2026-11-09 addendum.

## [2026-11-09] draft | P00 Foundation
Wrote `P00-foundation.md`. New: log order is an explicit `seq` column (F-53, planned) and policy outcomes are recorded at ingest, never recomputed on rebuild (ADR-016). Added `../../scripts/check_prd.py`; its first run found the missing `P00 --> P04` arrow in the index drawing, now fixed.

## [2026-11-09] draft | P01 Intentions
Wrote `P01-intentions.md`, the short form of `../intentions-v1.md`. The owner decided two open points. Expiry: a word reminder whose end date passes before its cue appears is shown once as expired without its cue until acknowledged, following how people keep unfinished commitments surfacing until closed (dossier D6 addendum). Coding-agent events: typed prompts and tool output, with tool output `untrusted`; keeping secrets out of the log and an event size limit stay open under R-7. F-46 amended so `get_intention` reads only within its principal and audience. F-51 moved to P10.

## [2026-11-09] plan | P12 Identity and preferences; species roster
Added P12 to the index (depends on P00, P02, P04; P08 now depends on it), because PRD §4.2 puts simple confirmed identity records in the first release and no PRD covered FR-3 or FR-56. Its dossier is R-10. Added `../mechanisms/species-roster.md`: every species named in the research, with one verdict each. A coverage check also found nine more core requirements with no PRD (FR-22, FR-23, FR-35, FR-36, FR-37, FR-40, FR-50, FR-51, FR-52); they are not assigned yet.

## [2026-11-09] plan | Who builds and who reviews
Added a model and a review rule for every PRD to `index.md`, and Model and Senior review columns to the slice tables of `P00-foundation.md` and `P01-intentions.md`. Opus 5.5 plans and gives senior reviews, Sonnet 5.5 builds, and Grok 4.7 gives a second opinion where a blind spot shared by one company's models would be costly. Trust, secrets, and erasure steps are built by Opus 5.5. P00's slice table now shows F-44 and F-45 as done (PRs #50 and #51).

## [2026-11-09] plan | P01 steps after F-46
After F-46 merged, the planner registered F-54 and filled F-52 in `../steps.md`.
- **F-54** (test-only) pins the eight create checks that F-46 left untested (memo O-008). Its id came from a scan of every branch, worktree, PR, and the project memo, not from reading one file.
- **F-52** was split along P00 rule 7. Malformed creates store nothing: F-52. Stored refusals (duplicate, cap, and the `intention_outcome` table): F-55, planned.
- **The PR #53 senior review's recommendations are now rules.** They are planner choices, open to owner objection:
  - a create returns `AlreadyStored` only for the same pair's own create; any other taken id is malformed;
  - `append_source_event` refuses `intention.` kinds;
  - `task_scope` is 1–256 bytes;
  - adapters use unguessable event ids.
- **P01 §6 amended.** "Same as a missing id" covers reads and ack, cancel, and re-arm, not a create's own id. P00 rule 3 says the same.
- **The common-word list was looked up:** Snowball English, 3-clause BSD, 124 words after dropping 50 contractions. The spec's "about 150" is corrected.
- **New build order:** F-54, F-52, F-55, F-53, F-47. F-53 is filled after F-55 merges. The 7-day half of the duplicate rule moves to F-49, which adds the closed states it needs.

## [2026-11-10] plan | P01 steps after F-52
After F-52 merged (PR #56, `0236bac`), the planner filled F-55 and registered and filled F-56 in `../steps.md`. Both are ready. Each was run on a scratch copy before the brief was written: 63 and then 66 tests passed, and every listed break failed exactly the tests it names.
- **F-55** stores duplicate and cap refusals in a new `intention_outcome` table, and an accepted create gets a row too. Planner choices, open to owner objection: a refused create keeps its source event and `intention_spec` row and gets no intention; a repeat of a refused create returns its recorded refusal; the duplicate check runs before the cap; the word set matches in any order, the text after trimming and lowercasing, and `expires_at` is not compared; the cap of 200 is a constant until a consumer needs a setting.
- **F-56** refuses the 25 pieces that splitting Snowball's 50 contractions leaves (`s`, `t`, `ll`, `don`, …). The owner chose this on memo O-014 (decision D-055). They sit in their own list, so the Snowball list and its locked test stay unchanged.
- **New build order:** F-55, F-56, F-53, F-47. F-53 is filled after F-56 merges. F-56's id came from a scan of every branch, worktree, PR, and the memo; the highest was F-55.

## [2026-11-10] plan | P01 steps after F-56
After F-56 merged (PR #59, `da5b5ba`), the planner registered and filled F-57 and F-58 in `../steps.md`. Both are ready. Each was run on a scratch copy before the brief was written: 73 and then 79 tests passed, and every listed break failed exactly the tests it names.
- **F-57** (tests only, memo O-016) pins the five gaps the F-55 senior review found: one half of the pair alone, another pair replaying a refused id, the states the duplicate scan and the cap count read, `expires_at`, and the stored side's normalisation. Fourteen breaks, each failing one test.
- **F-58** builds the owner's decision D-056 (memo O-017 item 6, option a): a dormant reminder whose `expires_at` is at or before the new request's `occurred_at` no longer blocks its renewal, and it still counts toward the cap. Planner choices, open to owner objection: a fired reminder still blocks, and a request whose `occurred_at` is not in the form `YYYY-MM-DDTHH:MM:SSZ` skips nothing. Senior review required. The spec, ADR-015, and P01 rules 7 and 10 were updated in this plan.
- **Found while planning:** `intend` does not check the `occurred_at` it is given (memo O-020). F-58 works around it as above; F-47's expiry condition and F-49's ack time compare that field too.
- **New build order:** F-57, F-58, F-53, F-47. F-53 is filled after F-58 merges. The ids came from a scan of every branch, worktree, PR, and the memo; the highest was F-56.

## [2026-11-10] plan | P00 step F-53
After F-58 merged (PR #62, `6ebc89b`), the planner filled F-53 in `../steps.md`. It is ready. It was run on a scratch copy before the brief was written: with the two tests and `read_event_seq` but no schema change, 84 passed and the two new tests failed (`no such column: seq`); with the change, 86 passed, and each of the three listed breaks failed exactly what it names.
- **F-53** moves `source_event`'s primary key to `seq INTEGER PRIMARY KEY AUTOINCREMENT`, keeps `event_id` as `NOT NULL UNIQUE` so `ON CONFLICT(event_id) DO NOTHING` still applies, and adds `read_event_seq`. Planner choices, open to owner objection: numbers may skip, and a file written before F-53 is neither checked nor migrated. Senior review required (Opus 5.5), then a Grok 4.7 second opinion with the owner's go if it is billed.
- **Found while planning:** a repeat that stores nothing still uses up a sequence number (SQLite 3.54.1), so `seq` has gaps. P00 §4 now says so: no rule may assume consecutive numbers.
- **New build order:** F-53, F-47.

## [2026-11-10] plan | P01 step F-47
After F-53 merged (PR #64, `27523b9`), the planner filled F-47 in `../steps.md`. It is ready. It was run on a scratch copy before the brief was written: with the two O-021 replay tests alone, 88 passed; with all the tests and the matcher not yet wired in, 91 passed and the 12 tests that need a fire failed; with the whole change, 103 passed, and each of the 16 listed breaks failed exactly what it names.
- **F-47** fires a dormant word reminder once, inside the same transaction as the first later event of its own principal and audience that holds all its words (spec §5 conditions 1–6). A new `intention_word` table, keyed by pair and word, is the word index; a test shows the matcher reads one index row whether 10 or 10,000 reminders are held. It also carries memo O-018 items 1 and 2, O-021, and O-027 items 1 and 4. Planner choices, open to owner objection: the miss and lure sets of spec §12 refinement 5 wait for their own step; an event time not in the form `YYYY-MM-DDTHH:MM:SSZ` fires nothing that expires; a late event may fire both an expired reminder and its renewal; the trigger's trust is read from the log, not copied. Senior review required (Opus 5.5).
- **Found while planning:** `intend`'s duplicate scan and cap count read the whole `intention` table (no index on the pair), so creates slow down as all pairs' reminders grow.
- **New build order:** F-47, F-48.

## [2026-11-10] fix | F-47 ticket after its senior review
The Opus senior review of PR #65 asked for changes (comment `issuecomment-6773763903`): the code in the ticket is right, but its docs step would have let P01 say the miss and lure sets were done. The owner answered memo O-028 the same day, choosing the planner's option on all four questions.
- **Q1:** the miss and lure sets are now F-59, a tests-only step right after F-47, with the Grok 4.7 second opinion (owner's go if it is billed). P01 §9's F-47 row no longer names them, and F-59 has its own row. The id came from a scan of every branch, worktree, PR, and the memo; the highest was F-58.
- **Q2:** an event time not in the form `YYYY-MM-DDTHH:MM:SSZ` fires nothing that expires. Spec §5 condition 6 says so.
- **Q3:** a late-appended event dated before an expiry fires both the expired reminder and its renewal. Spec §5 now says that "late" in decision D is measured by the event's `occurred_at`.
- **Q4:** the trigger's trust is read from the log through `fired_by_event_id`. Spec §12 refinement 4 says so, and that P08 must decide what a fired reminder shows if that event is erased.
- **Also from the review:** F-47's **Blocks** now tells F-49 and F-50 to copy the pair into any `intention_word` row they write and test it across pairs, and tells P10's adapters to send the normal time form and not to append inside their own transaction.
- **New build order:** F-47, F-59, F-48.

## [2026-11-11] plan | P01 step F-59
After F-47 merged (PR #66, `4dbabeb`), the planner filled F-59 in `../steps.md`. It is ready. The whole step was run on a scratch copy before the brief was written: 107 tests passed, clippy was clean, and each of the five listed breaks failed exactly what it names.
- **F-59** (tests only, decision D-057 Q1) runs three fixed sets through the engine ("all words") and through a rival rule computed in the test ("any one word"), and pins each case's outcome. Exact set: 5 of 5 fire under both rules. Miss set: "all words" misses 9 of 9 and "any one word" misses 7 of 9. Lure set: "all words" raises 6 false alarms of 9 and "any one word" raises 9. P01 §7's falsifier is not met, so the all-words rule stays. That is built in: "any one word" fires on every event "all words" fires on, so the sets measure the size of the gap, not its direction (senior review of PR #67, B2). A fourth test pins review note N1 from the PR #66 senior review: a failing fire rolls back the whole append. The miss set holds memo O-031's two Unicode cases as expected misses.
- **Senior review:** the sets are a yardstick. Opus 5.5 reviews them in this ticket. On the build PR, Grok 4.7 reads them if the owner gives his go when it is billed; otherwise Opus 5.5 does, in a fresh session.
- **Found while planning:** memo O-031's suggested fix, lowercasing before the split, does not fix `İ`. Lowercasing first gives `i`, U+0307, `stanbul`, and the split then gives `i` and `stanbul`. Checked with `rustc` 1.98.0.
- **New build order:** F-59, F-48.

## [2026-11-11] plan | P01 step F-48
After F-59 merged (PR #68, `d1c93c8`), the planner filled F-48 in `../steps.md`. It is ready. The whole step was run on a scratch copy of `origin/main` before the brief was written: 121 tests passed (107 old, 14 new), clippy was clean, and each of the thirty listed breaks failed exactly what it names.
- **F-48** adds `list_due_intentions` (fired reminders, time reminders due at `now`, and dormant word reminders expired at `now`; oldest due first, at most `max_items`, each text cut to `preview_bytes` at a character boundary, the rest counted in `left_out`) and `next_due_at`. Neither writes. With 10, 100, and 200 reminders due, the list hands over 1,000 bytes of text each time, where listing every reminder would hand over 3,000, 30,000, and 60,000.
- **Planner choices, open to objection** (listed in the ticket): the order key of a fired reminder is its trigger's `occurred_at`; a bad `now` is an error; `next_due_at` takes no clock, so it returns a past time too, and a variant with `now` would change P01 §5 and needs the owner's go; the item carries the trigger's trust; the budget is measured up to the cap of 200, not 1,000.
- **Senior review:** raised from "not required" to Opus 5.5 in a fresh session on the build PR, because it is the first call that hands reminder text to a consumer.
- **Ticket review, round 1** (Opus 5.5, fresh session): approve with changes. Two behaviours had no test (another principal in `next_due_at`; the trigger's trust taken from the create), and the preview line had no check over every budget. The tests now pin them, breaks 19 to 22 were added, and the run was repeated. Rated major and left to the owner: `next_due_at` keeps returning a past time while anything is due and not acked, so a host timer cannot learn the next future time; the build waits for the owner's call on it. Recorded for F-49 and P10: a late cue can fire a reminder the list already showed as expired.
- **Ticket review, round 2** (Opus 5.5, a second fresh session): approve with changes. Pair isolation was tested only on time reminders, so leaks through the fired or expired path survived; the read-only proof skipped the expired path and a full page; a fired reminder was not checked at a `now` before its trigger. The tests now cover all three, breaks 23 to 27 were added, and the run was repeated. The error text became `now: must be a UTC time like ...`, matching the existing ones. The docs plan now carries the planner's choices into spec §7 and P01 §5. The ticket is now **blocked** on the owner's answer to P01 §10 D3; the late-cue conflict is P01 §10 D4.
- **Owner decision D3** (2026-11-11): `next_due_at` takes `after` and returns the earliest pending time strictly after it, so a host timer always learns the next time still to come. P01 §5, P01 §10 D3, and spec §12 refinement 6 now say so. The ticket's `next_due_at`, its test, the read-only test, and breaks 12, 14, 17, 19, 20, and 28 to 30 were rewritten, and the whole run was repeated: 121 tests, clippy clean, `7 passed`, all thirty breaks fail exactly what they name. F-48 is ready again. A third fresh Opus 5.5 review, of that rewrite only, approved it with text changes (applied): the host passes the same time as `after` that it passed as `now`, reading its clock once, or a reminder due in between is missed; plus a stale Files entry, the full list of rewritten breaks, `after` in Must not, and a return type in P01 §5.
- **Found while planning:** the due query reads the whole `intention` table, as `intend`'s duplicate scan does; an index is its own step if wanted.
- **New build order:** F-48, F-49.

## [2026-11-11] plan | P01 steps F-60 and F-61 (memo O-031)
The planner wrote two tickets in `../steps.md` for memo O-031 (Unicode in the word cue), split by what needs the owner's go. Both were run on scratch copies before the briefs were written; no dependency was added to the repo.
- **F-60** (ready, no new dependency): `fold_word` lowercases and drops U+0307, so `İSTANBUL` is stored and matched as `istanbul`, and `İT` is refused as `it`. A cue word must be letters or digits as given, the test the split uses. In rustc 1.98.0's Unicode 17 tables `İ` is the only letter or digit whose lowercase is not one letter or digit, so no stored word changes and nothing is migrated; two exhaustive tests pin that and the create-and-fire match. 126 tests on the scratch copy; five breaks each failed exactly what they name.
- **F-61** (blocked on the owner's go): NFC on both sides before the split, with `unicode-normalization` 0.1.26 (and `tinyvec`), so `cafe` + U+0301 matches `café`. It changes the stored form of 1,090 letters and refuses 19 precomposed nukta letters; development files are not migrated (P00 §4). 128 tests on the scratch copy; four breaks matched.
- **Test-change:** each step flips one of F-59's pinned O-031 misses. Neither half can merge green alone. Shipping the flip as the fix PR's own first commit, titled `test-change`, is a deviation from the working standard (rules 0.3 and 0.14, section 19), not a reading of rule 0.2; the owner chooses between that and a separate `test-change` PR that is red alone.
- **Found while planning:** the split breaks Hindi words at the virama and the nukta, and Thai words at tone marks, because those marks are not letters, so most Devanagari words with a conjunct cannot be cue words. Not in O-031; proposed as a new memo item for the owner.
- **Build order:** F-60 is planned against `main` at `6f3fe8f` (121 tests). F-62 and F-49 (planned on `docs/plan-f49`) also append tests at the end of `mod tests` from 121, so whichever of F-62, F-49, and F-60 merges first, the others' planner refreshes the counts, the "after <test name>" anchors, and the doc anchor strings before building. F-61 comes after F-60, on the owner's go.

## [2026-11-12] fix | F-60 and F-61 tickets after their review
A fresh Opus 5.5 review of the two tickets approved with changes, with no security finding. All nine items were applied, and both steps were run again on fresh scratch copies with the same counts (F-60 126 tests, F-61 128).
- **Test-change:** the tickets now call the one-PR shipping a deviation the owner must approve, give the two options, and quote F-59's ticket word for word. The lock check is scoped to `origin/main..HEAD` and counts only beside `git diff <tc>^ <tc>`.
- **Mutant:** `replacen('\u{307}', "", 1)` in `fold_word` survived every test. F-60's first test now holds `İSTİKLAL` (two dotted capitals), and break 6 proves it fails. `cargo-mutants` is not installed, so the break list stands in for it.
- **Stored reminders:** F-61 gains decision 4: reminders stored before it whose words hold one of the 1,090 changed letters silently stop matching; accept, or require a migration. The P00 §4 citation now says it covers only files written before F-45 and F-53.
- **Build order:** F-62 and F-49 (on `docs/plan-f49`) also append tests from 121; whichever merges first, the others refresh their counts. This plan PR and F-49's edit the same lines (`index.md` line 82, the P01 §9 rows, the ends of `steps.md` and `log.md`), so they merge one after the other, rebased.
- **Also:** F-61 cites weekly downloads (about 15.4 million, 2026-11-04 to 2026-11-10); the doc comments are given line for line; P01 §9's lead sentence and `index.md` line 16 now name F-60 and F-61; F-60's acceptance no longer says "in any case".

## [2026-11-13] plan | P10 after R-7 (proposed step F-51.0, documents only)
R-7 is answered in `../research.md`, with the owner's decisions of the same day (memo decision D-060). Nothing is built.
- **Index:** the P10 row now names the proposed split F-51.0 to F-51.9 and the open lookup R-7a, and the build-order note records the P10 plan: one SQLite file per audience, the Light Harness sidecar as the only writer of its file, the coding adapter opening its own file directly.
- **P01 §10:** D2 is answered (redaction before storage, tool output as a word set, 8192 bytes per event, typed prompts `untrusted` until R-7a). D5 is decided (trusted first, no separate cap) but not built, and no step for it is planned yet.
- **Elsewhere in the same change:** spec §1, §7, §8, §10, §11, and §12 E; `../light-harness-integration.md` §6 and §8; `../../PRD.md` FR-23 and §4.2; an ADR-015 addendum.
- **Still the owner's:** the Grok second opinion on F-51, the `regex` dependency, any hook in the owner's settings, an MCP dependency, turning the sandbox on, and the typed-prompt label.

## [2026-11-13] plan | P10 steps F-51.1 and F-51.2 (from the R-7 senior review)
The R-7 senior review split F-51 into steps F-51.0 to F-51.9, and the owner answered its questions (memo D-060). The two engine steps that wait for nothing were filled in `../steps.md` by a Fable 5.2 planner, from `main` at `cfa1eb3`, each run on a scratch copy first. Docs only; no engine line changed.
- **F-51.1, `open_shared(path, busy_ms)`:** `open`, then an explicit busy timeout, then WAL mode. 175 tests in the scratch run, six breaks. Ready; Sonnet 5.5; senior review required. Measured and written into the ticket: the first switch of a file to WAL fails at once with `SQLITE_BUSY` when another connection is writing it (the busy timeout does not cover it), `open`'s own statements run under rusqlite's 5000 ms, and a log that two connections wrote replays to the live rows, which is the check ADR-016's revisit line asks for.
- **F-51.2, an 8192-byte limit on a consumer event's body:** refused as `Invalid` naming `body`, never cut; the rebuild replays any stored body. 173 tests in the scratch run, seven breaks. Sonnet 5.5; senior review required. Ready; the owner chose every consumer's events (the planner's recommendation) on 2026-11-13.
- **Registers:** `index.md` (the P10 row and the P10 line of the builder table), `P00-foundation.md` §9, `P01-intentions.md` §9, `../intentions-v1.md` §10, `../research.md` R-7 (a line naming the two tickets), and the Status paragraph of `../steps.md`. The P10 PRD file is still not written; F-51.0 and F-51.3 to F-51.9 are not ticketed.

## [2026-11-13] plan | P10 steps F-51.3 to F-51.10 (tickets only)
Eleven tickets in `../steps.md`, filled by three Opus 5.5 planners from `main` at `cfa1eb3` with F-51.1 and F-51.2 applied, each run on a scratch copy first. Docs only; no engine line changed. Owner's go (2026-11-13, "do those as well"): the `regex` and MCP dependencies, the hooks of R-7a, F-51.5, and F-51.8c, the sandbox trial, the design of `adopt` and of trusted-first. Not given: Grok, `serde_json`.
- **F-51.3, `redact`:** a pure function in `engine/src/redact.rs` with the `regex` crate; 35 rules (Stripe `sk_org_` joined the Stripe rule), eleven unconfirmed vendor formats left out and named; no text when it cannot run. Every rule finds its matches in the same original text, overlaps are merged and replaced once (the review found 286 of 200,000 JWTs leaked when rules ran one after another). 181 tests in the scratch run, sixteen breaks, 33 mutants, none missed. Opus 5.5; confidence 0.80.
- **F-51.4, `fauna-coding due`:** a binary in the engine crate, no dependency; `~/.fauna/coding.db`, 0700/0600; agent-made text withheld; exits 2 on error (SessionStart shows stderr to the owner only). Review: approved. 0.88.
- **F-51.5, the session-start hook:** exact settings JSON, backup, canary and rollback; per-client test where the model quotes a nonce. Every command block stands alone, because stage B runs days after stage A. 0.85.
- **F-51.6a and F-51.6b:** `adopt` as a fourth request kind read from the log (three owner decisions open), and the owner's close commands behind a terminal gate. Measured: an agent with no terminal stored a `verified` adopt through `script` in one line, so the gate is weaker than the docs said until the sandbox is on; a direct `sqlite3` UPDATE on `~/.fauna/coding.db` is an even lower floor, so until the F-51.7 sandbox is on FR-24 and every `verified` or adopted row are unproven. Adoption counts only for `verified` or `observed` requests (a third owner decision: may `observed` adopt). 0.85 and 0.80.
- **F-51.7, the sandbox recipe and check script:** strict mode, `denyWrite` and `denyRead` on `~/.fauna`, Read/Edit deny rules; the script's self-test passes under `sandbox-exec`; a 12-test trial plan, run once at user level and once admin-required, because a repository's own settings can switch a user-level sandbox off (the managed file is the recommended choice). 0.75.
- **F-51.8a to F-51.8c, the recorder:** stored forms (the word-set property test found 12 Greek counterexamples and a matcher fold gap, a new P01 bug), the recorder (needs the owner's go on `serde_json`; builds on F-51.6b's file), and the owner's hook install (the hook can never exit 2 and block a prompt). 0.88, 0.80, 0.80.
- **F-51.9, the model's create path:** `rmcp` 3.10.0 stdio server, label fixed to `untrusted` by the channel, off-by-default feature (77 lock entries after F-51.8b, 88 without). 0.82.
- **F-51.10, trusted first on the due page (issue #76):** one `ORDER BY` key; 179 tests, 4 breaks. 0.90.
- **Review (2026-11-13, three fresh Opus 5.5 reviewers, read-only, clean-environment rebuilds):** nine of eleven tickets needed changes and were fixed and re-run by their planners; F-51.4 and F-51.8a approved. Merge order for `fauna-coding.rs`: F-51.4, F-51.6a, F-51.6b, F-51.8b, F-51.9. F-51.3 gets a second review because its apply loop changed.
- **Registers:** `index.md`, `../intentions-v1.md` §7, §10, §11, `../research.md` R-7, `P00-foundation.md` and `P01-intentions.md` notes, the Status paragraph of `../steps.md`.

## [2026-11-14] research | prior-art notes for egglog, PageIndex, and DNA storage; R-11 and R-12
The owner asked whether egg and egglog would help FAUNA's hard problems, and whether FAUNA could store knowledge "the way DNA stores it". No PRD, ticket, or engine line changed.
- **egglog:** not needed now. Every FAUNA problem checked (routes, lineage, revision context, same-event keys, trust rules) has a SQLite baseline; automatic identity merging is ruled out by FR-3, FR-56, and NFR-13. The most promising use is a dev-only test oracle. Open as R-11, after the P11 harness. egg fits no FAUNA job.
- **PageIndex:** its tree index matches stage E's index-first reads; its LLM call per lookup is rejected (NFR-2, $0 ceiling).
- **DNA storage:** addresses and selective fetch FAUNA already has; the missing idea is error detection (fingerprints and checksums), open as R-12 with two traps named: erasure residue and merging across scopes.

## [2026-11-14] research | evidence for R-3, R-11, and R-12 from a pasted deep-research report
The owner pasted another model's deep-research report on the R-11 and R-12 questions. Its load-bearing claims were re-read live; the rest are marked reported, not checked. No PRD, ticket, or engine line changed.
- **R-11:** stays open at 0.35. egglog's JSON export silently truncates at 40 functions and 40 rows (its fix, PR #1050, is still open). DDlog is archived, and CozoDB looks unmaintained. The test-oracle comparison now includes Ascent, Crepe, and Datafrog.
- **R-12:** partly answered, 0.40 to 0.55. SQLite's cksumvfs gives per-page checksums for bit flips; the EDPB says a hash of personal data is personal data, so fingerprints must be keyed, scoped, and erased.
- **R-3:** keyword versus vector results are mixed across MemoryAgentBench and LongMemEval, so the harness adds one local embedding baseline beside keyword search. Three LongMemEval figures in the report did not match the paper as read and were left out.

## [2026-11-14] research | evidence for R-1, R-2, R-4, R-5, R-6, R-10, and R-12 from a research loop
The owner ran a loop of research prompts and pasted each report back; only items marked checked were re-read live; the rest are marked reported, not checked. No PRD, ticket, or engine line changed. R-7 is left to PR #138, which answers it.
- **R-12:** 0.55 to 0.75 for the design. cksumvfs's WAL fix ships in SQLite 3.51.0; the erasure protocol needs `secure_delete=ON`, FTS5 `secure-delete`, `VACUUM`, and a checked `wal_checkpoint(TRUNCATE)`; fingerprints are keyed per principal and audience. A benchmark and a byte-flip test remain.
- **R-10:** the rule shape is at 0.75 (a stable random key, cues added to an alias table only through the confirmed write path, no automatic merge); the item stays at 0.40 until the dossier and the proof test against one key per name exist. The report's automatic alias step was corrected, since it would break FR-3 and FR-56.
- **R-4:** design 0.75, item still 0.65. A macOS socket path is at most 103 bytes (SDK `sun_path[104]`); launchd throttles restarts but never caps them, so the app keeps the restart budget. The clean-Mac spike remains.
- **R-5:** 0.35 to 0.40. Workflow memory raises step success on unseen tasks, websites, and domains, but whole-task success stays under 5%; no study measures memory under layout change, so the drift arms are new work.
- **R-6:** sources read, item still 0.30. India's DPDP duties start about May 2027; rule 8(3) requires keeping "such personal data, associated traffic data and other logs of the processing" for at least one year, which may clash with erasure and needs a lawyer; a keyed hash is personal data under the EDPB's blockchain guidance. A proposal for the owner, not a change: the log's one allowed deletion could widen to retention expiry, consent withdrawal, and the end of a purpose.
- **R-1 and R-2:** 0.35 to 0.40 and 0.20 to 0.25. Zep, not only Mem0, shows compliance claims (SOC 2 Type II and a HIPAA BAA); for EU financial-entity buyers, DORA may treat a paid support plan as an ICT service. Only buyer interviews can move these further.

## [2026-11-15] revise | umbrella PRD v3.2 after the market and science audits
`../../PRD.md` moves to v3.2. No goal, success, exclusion, or money wording changed, and no requirement id was added, removed, or renumbered. No engine line changed.
- **K5:** TRIAGE Re-run #3 found kill criterion K5 triggered (Gemini Tasks and ChatGPT team tasks ship event-triggered follow-ups). PRD §0, §2, §4.3, and §12 say so and state what K5's text requires for the standalone business: re-triage from scratch, no replacement thesis. The internal consumers are not gated by K5.
- **Current state:** PRD §1 and §10 now state the engine as built (P00 event log, P01 reminder engine through F-63) and what is not built (adapter F-51.1 to F-51.10, install path, facts, retrieval, consolidation, forgetting, erasure, sidecar, harness, identity; no LICENSE file).
- **§4.0 (proposed):** a first public slice, v0.1 (reminders plus the coding-agent adapter, local, one audience), with seven release gates and two engineering gaps (no migration; erasure last while tool output is stored). Owner decisions: a minimal per-audience delete, a schema-version check, and whether to release while K5 is triggered and R-1 is parked.
- **Requirements:** FR-14 retitled "Revision with history" (text unchanged); dated notes on FR-35 and FR-43; §9 gates 3 and 8 get yardstick notes (PM-Bench exists; LongMemEval-S self-reports cluster at 90–96) and an owner decision; targets unchanged.
- **This index:** proposed homes for the nine requirements with no PRD (O-006): FR-35, FR-37, FR-40 to P02; FR-51, FR-52 to P03; FR-36, FR-50 to P07; FR-22, FR-23 to P10. Owner confirms. No dependency changed; `../../scripts/check_prd.py` passes.
- **Research:** `../research.md` R-1, R-2, R-3, R-6, R-8, R-9, and R-10 get dated evidence or status lines from the audits; no confidence number changed. R-3 records the K3 and gate yardstick question as an open owner decision.
- **Owner decision, same evening:** decide on a public release on 2026-12-10 with daily-use and interview numbers; R-1 stays parked until he approves the panel and thresholds (`../research.md` R-1).

## [2026-11-16] rename | public names in the F-51 tickets follow the public name Fieldjay
The trademark look of 2026-11-15 (`../audits/2026-11-15-trademark-look.md`) found live United States registrations for the word FAUNA in database software. The owner made Fieldjay the public name (`../launch/launch-plan.md` §10, decision 8) and asked for the rename. Docs only; no F-51 step was built, and no engine line changed.
- **Changed in `../steps.md` (F-51.4 to F-51.9), `../intentions-v1.md`, and `../launch/service-design.md`:** the program `fauna-coding` is `fieldjay-coding`; the folder `~/.fauna` is `~/.fieldjay`; the MCP server `fauna` and its tools are `fieldjay` and `mcp__fieldjay__*`; `check-fauna-sandbox.sh` is `check-fieldjay-sandbox.sh`; the first word of the due page is `Fieldjay:`; the contract strings and the three test environment names follow.
- **Not changed:** the name FAUNA in prose and code comments, the engine crate `fauna-engine`, the built contract strings, the sandbox trial folder on the owner's disk, and the earlier entries of this log (the entries above keep the names they were written with).
- **One measured figure moves:** the largest due page, 3,443 to 3,446 characters (three more in its first word). It is marked as expected, not measured, until F-51.4 is built.
- **Still open:** the engine crate name appears in the source and in `cargo install` output, so it needs its own decision before the repository is made public.

## [2026-11-16] rename | the engine crate is `fieldjay-engine`
The owner asked for the open item of the entry above. A code change, in its own pull request: `engine/Cargo.toml` (`name`, and one word of `description`) and `engine/Cargo.lock`. No line of `engine/src/lib.rs` changed, and the 171 engine tests pass unchanged.
- **Tickets:** the unbuilt F-51 tickets in `../steps.md` now write `use fieldjay_engine::…`. Done tickets keep the name they were written with.
- **Not changed:** temporary file names inside tests (`fauna-engine-…sqlite`), FAUNA in prose and code comments, and the repository name.
- **Still open before the repository is made public:** the repository is named `fauna-memory` and its documents say FAUNA throughout; what a public repository shows is a separate decision.

## [2026-11-16] fix | follow-ups from the senior review of the F-51 ticket rename (#212)
The senior review of #212 approved the rename after it was merged and found four small text errors. Docs only.
- **`../steps.md`, F-51.9:** the measured run named `FAUNA_AUDIENCE` beside the renamed `FIELDJAY_*` names, a mix that was never run. It is now `FIELDJAY_AUDIENCE`, and the rename note at the head of the F-51 tickets lists four environment names, not three.
- **`../steps.md`, rename note:** "three other printed or typed strings" listed four; it now says four.
- **`../steps.md`, F-51.5 check B1:** the probe looks for `Fieldjay: `, so the explanation now says the bare word Fieldjay is not used.
- **`../launch/service-design.md`, decision note:** "those three points" is now "those names", since the note names four.
- **Correction to the #212 entry above:** it says the rename touched F-51.4 to F-51.9. It also changed the Status paragraph at the head of `../steps.md` and the Blocks line of F-51.1; both only name F-51.4's command. The entry is left as written (this log is append-only).
- **Not changed here:** user-facing FAUNA wording in `../launch/service-design.md` (install output, README and privacy text). That is a launch-docs rename of its own, filed as #215.

## [2026-11-16] fix | follow-ups from the senior review of F-51.1 (#214)
The senior review of #214 approved `open_shared` and found three text errors in the docs it touched, filed as #217, #218 and #219. Docs only.
- **`P00-foundation.md` §8 note (#217):** the paragraph opened with "Proposed, not built" while saying F-51.1 is built. It now opens "Proposed 2026-11-13; F-51.1 is built (PR #214), F-51.2 is not".
- **`../steps.md` Status and `../intentions-v1.md` (#218):** F-51.1 is out of the build order, and the "built in parallel" sentences about F-51.1 and F-51.2 are gone, since only F-51.2 is left to build.
- **`P01-intentions.md` (#219):** "F-51.1 (`open_shared`) (done, PR #214)" is now "F-51.1 (`open_shared`; done, PR #214)".
- **Not changed here:** the launch docs that say F-51.1 to F-51.10 are not built "as of 2026-11-15" (dated text), the F-51.2 ticket's "F-51.1 can be built at the same time" (ticket text), and P00's "which §8 leaves out today". The fourth finding, WAL leftovers after erasure, is #220 and waits for P08 and F-51.4.
