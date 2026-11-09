# FAUNA PRD set — log

Append-only. One entry per change, newest last. Format: `## [YYYY-MM-DD] action | subject`.

## [2026-11-09] plan | PRD set
Created the index with twelve planned PRDs (P00–P11), their dependencies, and a shared file shape. No PRD file exists yet. Inputs: the engine mechanism map in `../mechanisms/README.md`, PRD v3.1, and ADR-015 with its 2026-11-09 addendum.

## [2026-11-09] draft | P00 Foundation
Wrote `P00-foundation.md`. New: log order is an explicit `seq` column (F-53, planned) and policy outcomes are recorded at ingest, never recomputed on rebuild (ADR-016). Added `../../scripts/check_prd.py`; its first run found the missing `P00 --> P04` arrow in the index drawing, now fixed.
