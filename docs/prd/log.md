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
