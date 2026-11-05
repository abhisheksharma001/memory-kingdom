# FAUNA step register and bug log

Status: legacy single-writer register. Research and architecture documents plus a frozen Python/SQLite reference MVP exist; the production system and Light Harness integration are not implemented. Git is initialized; F-01 may ship as its own PR.

Only known standalone work is registered here. Convert later consumer or production milestones into standalone tickets only after their dependencies and research flags supply enough evidence.

## Delivery and lane gate

- Canonical product source: `../PRD.md` v3. Research unknowns: `research.md`.
- Claude Code `mystandard` v2 is the working standard.
- F-01 retains its existing legacy ID and ships as one PR after this baseline.
- Lane record storage and branch-aware ID allocation are not active: Git exists, but no compatible ID tool is installed. Do not hand-allocate competing IDs or create parallel implementation tickets from separate sessions.
- Adopt lanes additively when the owner installs the ID tool. Keep this register as history; do not move or renumber F-01/F-B1 merely to adopt the new format.
- D0..D6 in the PRD are milestones, not PR-sized tasks. No production implementation ticket is currently ready beyond F-01. ADR-013 (one Rust production runtime) is recorded; it does not replace F-01 and does not authorize a Rust implementation ticket until D1/D2 are specified as standalone steps.

## Bug log

### F-B1 — Confidence affects MVP ranking despite the contract

**Status:** confirmed; fix not started.
**Evidence:** `../mvp/faunamem/retrieval.py` accepts `w_conf=0.10` and adds `w_conf * confidence` to `score`; `../mvp/faunamem/__init__.py` supplies that default. `test_confidence_separate_from_score` checks only that both fields exist, so it cannot catch ranking influence. This contradicts FR-53, the MVP README, and Light Harness trust rules.
**Requirement:** FR-53; PRD v3 Success 4.
**Needs first:** nothing. Git exists; F-01 ships as its own PR.
**Blocks:** reuse of the MVP retrieval ranking and any claim that the MVP satisfies FR-53. Does not block Light Harness S-01's fake-memory contract tests.
**Files:** `../mvp/faunamem/retrieval.py`, `../mvp/faunamem/__init__.py`, `../mvp/tests/test_mvp.py`, `../mvp/README.md`; no other product or session is known to share them.
**Research:** none — cause and inadequate guard were read directly in the named files.
**Model:** sonnet — narrow, fully specified prototype correction; escalate if the observed test behavior differs.
**Confidence:** 0.99 (high) — source code and test weakness were inspected directly; runtime correction remains unverified until F-01 runs.
**Serves:** PRD v3 Success 4 and confidence/content/rank separation.
**Disposition:** F-01 is next before any MVP retrieval code is reused. The frozen MVP remains a reference prototype, not a production base with a compatibility guarantee.

## Steps

### F-01 — Remove confidence from MVP ranking and prove the guard

**Status:** ready; not started; ships as one PR now that Git exists.
**PR:** one.
**Depends on:** nothing.
**Blocks:** any reuse of MVP retrieval ranking; FR-53 MVP compatibility claim.
**Research:** none · cause and required behavior are present in FR-53 and the named source files.
**Model:** sonnet — narrow code/test correction with exact fixtures and commands.
**Confidence:** 0.95 (high) — code cause and desired invariant are directly observed; no implementation or test run has occurred yet.
**Serves:** PRD v3 Goal, Success 4, FR-53, and D0.
**Files:** `mvp/faunamem/retrieval.py`, `mvp/faunamem/__init__.py`, `mvp/tests/test_mvp.py`, `mvp/README.md`.
**Today:** confidence contributes 0.10-weighted influence to retrieval score, while documentation says confidence is returned separately and never folded into ranking.
**Change:**
- Remove `w_conf` from the retrieval signature and facade configuration, and remove the confidence term from score calculation. Continue returning confidence as a separate result field.
- Replace the weak confidence test with two directly inserted `MemoryRow` fixtures whose tenant, content, timestamps, salience, source trust, experience depth, and decay are identical, whose deterministic IDs differ, and whose confidence values are 0.1 and 0.9. Search their shared terms with `k=2`; assert both scores are equal and their original confidence values remain present.
- Keep the F-B1 note in this register and update the MVP known-limits entry to record the correction and learned test requirement.
**Acceptance:** WHEN two otherwise identical MVP memories differ only in confidence THEN retrieval SHALL assign them equal scores while returning each memory's distinct confidence separately.
**Verify:** run `cd mvp && python -m pytest tests/ -q` from the FAUNA directory. Pass means exit 0 and all existing plus new tests pass. After an authorized commit, temporarily restore `+ w_conf * m["confidence"]` in the score expression, rerun the exact test file, and confirm only the new confidence-invariance test fails; restore the committed file and rerun to green.
**Must not:** change other ranking weights, add embeddings or services, modify the production contract, weaken provenance or scope checks, present the MVP as production-ready, add a GitHub landing README, or make paid/model calls without the owner's explicit go.
**Patch or fix:** intended fix — remove the confidence term and weak test that allowed the defect; do not merge as a patch.
**Confidence after:** not applicable until implemented and verified.

No next step ID is pre-allocated. After F-01, choose the next work from the PRD's blocked milestones and write a complete standalone ticket only when its dependencies are satisfied. Do not start a Rust engine from this ADR text alone.
