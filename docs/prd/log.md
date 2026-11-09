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
