# FAUNA step register and bug log

Status: legacy single-writer register. Research and architecture documents plus a frozen Python/SQLite reference MVP exist; the production system and Light Harness integration are not implemented. Git is initialized. F-01 is done on the reference MVP. F-02 names who proves each core contract case. F-03 freezes the case 7 offline fixture. F-04 freezes the case 4 offline failed-transition fixture. F-05 freezes the case 10 offline subject-erasure fixture. F-06 freezes the case 5 offline verified-recovery payload. F-07 freezes the case 6 offline untrusted-request fixture. F-08 freezes the case 9 offline intention-delivery fixture. F-09 freezes the case 11 offline repeated-event fixture. On 2026-11-06 D1 was closed on those seven fixtures only. F-10 is the first Rust storage slice: one append-only source event. F-11 keeps the first body when that same event_id is appended again. F-12 reports whether that append stored the row. F-13 stores the SQLite store time on the first insert and leaves it unchanged when that event_id is appended again. F-14 stores the caller event time in `occurred_at` on the first insert and leaves it unchanged when that event_id is appended again. F-15 stores the caller session in `session_id` on the first insert and leaves it unchanged when that event_id is appended again. F-16 stores the caller task in `task_id` on the first insert and leaves it unchanged when that event_id is appended again. F-17 stores the caller trace text in `trace_ids` on the first insert and leaves that text unchanged when that event_id is appended again. That text is not parsed. F-18 stores the caller contract version in `contract_version` on the first insert and leaves that version unchanged when that event_id is appended again. F-19 stores a second row when the event_id differs, and repeating the first id leaves both rows and the first body in place. F-20 keeps that second row's own event time, session, task, trace text, and contract version when the first id is appended again. F-21 keeps that second row's own store time when the first id is appended again. The two store times may share one UTC second. F-22 keeps that second row's first body when that same event_id is appended again, reports already stored, and leaves the first row's body in place. F-23 keeps that second row's first event time, session, task, trace text, and contract version when that same event_id is appended again, and leaves the first row's five fields in place. F-24 keeps that second row's first store time when that same event_id is appended again, and leaves the first row's store time in place. The two store times may share one UTC second. F-25 keeps the first row's event time, session, task, trace text, and contract version when that event_id is appended again after a second row exists, and leaves the second row's five fields in place. It does not read the store time. F-26 keeps the first row's store time when that event_id is appended again after a second row exists, and leaves the second row's store time in place. The two store times may share one UTC second. It does not read the caller envelope. F-27 keeps both bodies after the connection is dropped and the file is opened again. It does not read the caller envelope or the store time. F-28 keeps the store time SQLite wrote for `evt_source_1` after that connection is dropped and the file is opened again. It does not store `evt_source_2` and does not read the caller envelope. F-29 keeps the event time the caller passed for `evt_source_1` after that connection is dropped and the file is opened again. It does not store `evt_source_2`. It does not read the store time, the session, the task, the trace text, or the contract version. F-30 keeps the session the caller passed for `evt_source_1` after that connection is dropped and the file is opened again. It does not store `evt_source_2`. It does not read the store time, the event time, the task, the trace text, or the contract version. F-31 keeps the task the caller passed for `evt_source_1` after that connection is dropped and the file is opened again. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the trace text, or the contract version. F-32 keeps the trace text the caller passed for `evt_source_1` after that connection is dropped and the file is opened again. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, or the contract version. It does not parse that text. F-33 keeps the contract version the caller passed for `evt_source_1` after that connection is dropped and the file is opened again. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, or the trace text. F-34 keeps the store time SQLite wrote for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again. It does not read the caller envelope and does not read the first row's store time. The two store times may share one UTC second. F-35 keeps the event time the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again. It does not read the store time, the session, the task, the trace text, the contract version, or the first row's event time. F-36 keeps the session the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again. It does not read the store time, the event time, the task, the trace text, the contract version, or the first row's session. F-37 keeps the task the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again. It does not read the store time, the event time, the session, the trace text, the contract version, or the first row's task. F-38 keeps the trace text the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again. It does not read the store time, the event time, the session, the task, the contract version, or the first row's trace text. It does not parse that text. F-39 keeps the contract version the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again. It does not read the store time, the event time, the session, the task, the trace text, or the first row's contract version. F-40 keeps the first body and reports already stored when `evt_source_1` is appended again after that connection is dropped and the file is opened again. It does not store `evt_source_2`. It does not read the store time, the event time, the session, the task, the trace text, or the contract version. F-41 keeps `body two` and `worker started` and reports already stored when `evt_source_2` is appended again after both rows are stored, that connection is dropped, and the file is opened again. It does not read the store time, the event time, the session, the task, the trace text, or the contract version. It does not store a third row. F-42 keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two` when `evt_source_2` is appended again after both rows are stored, that connection is dropped, and the file is opened again, and leaves `evt_source_1` at `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. It does not read the store time. It does not store a third row. F-43 keeps the store time SQLite wrote for `evt_source_2` when that id is appended again after both rows are stored, that connection is dropped, and the file is opened again, and leaves the store time SQLite wrote for `evt_source_1`. The two store times may share one UTC second. It does not read the caller envelope. It does not store a third row. F-44 keeps `2000-01-01T00:00:00Z` when the test sets that store time on `evt_source_1` and appends that same id again. The report is already stored. It does not change the insert, reopen the file, or store `evt_source_2`. F-45 stores kind, principal, audience, and trust on the first insert and leaves `lh.observation`, `prn_abhishek`, `light-harness`, and `observed` when that same id is appended again with different values. It adds no intention table and does not migrate older files. It is not the production sidecar. F-46 stores an `intention.create` request as a source event and a dormant intention in one transaction, and `get_intention` returns it only to the principal and audience that made it; it does not match events, fire, list due items, or rebuild. On 2026-11-07 PRD v3.1 registered F-44 (a repeat does not refresh the store time; closes the source-event lattice), F-45 (source events carry kind, principal, audience, and trust), and F-46 (create an intention). F-47..F-51 are planned in `intentions-v1.md`, not registered. On 2026-11-09 the PRD set planned F-53 (source events carry an append sequence, `prd/P00-foundation.md`) and amended F-46 so `get_intention` reads only within its principal and audience. Later that day, after F-46 merged, F-54 (pin the eight create checks F-46 left untested; test-only) and F-52 (malformed creates store nothing) were registered as ready, and F-55 (duplicate and cap refusals are stored with their outcome) was planned in `prd/P01-intentions.md`. Build order then: F-54, F-52, F-55, F-53, then F-47. On 2026-11-10, after F-52 merged, F-55 was filled and F-56 (contraction pieces are common words; the owner's answer to memo O-014) was registered and filled; both are done. Later that day, after F-56 merged, F-57 (tests for five duplicate and cap gaps the F-55 senior review found; memo O-016) and F-58 (an expired reminder no longer blocks its renewal; the owner's decision D-056) were registered and filled. F-57 and F-58 are done. After F-58 merged (PR #62, `6ebc89b`), F-53 (source events carry an append sequence) is done. After F-53 merged (PR #64, `27523b9`), F-47 (a later event of the same pair fires a dormant word reminder once) is done. After F-47 merged (PR #66, `4dbabeb`), F-59 was filled. F-59 (the miss and lure sets for the word matcher, tests only) is done. F-48 (the due list, the time cue, and `next_due_at`) is done. F-62 (the F-48 review's follow-ups) is done. F-60 (the dotted capital İ folds to i; memo O-031 part A) is done. F-49 (ack, cancel, and re-arm under the trust rule) is done. F-50 (rebuild equals live) is done. F-61 (text is composed to NFC before the split; memo O-031 part B) is done. F-63 (tests only: nine test gaps the F-49, F-50, F-60, F-61, and F-62 reviews left open) is done. On 2026-11-13, after the R-7 senior review and the owner's answers to it (memo D-060), F-51 (the coding-agent adapter, P10) was split into steps F-51.0 to F-51.9, and its two engine steps that wait for nothing were filled: F-51.1 (`open_shared`: a SQLite file that more than one process uses) is ready, and F-51.2 (a consumer event's body over 8192 bytes is refused, not cut) is ready (the owner chose every consumer's events on 2026-11-13). Neither depends on the other, on another step, or on the R-7 write-up (F-51.0), so they can be built in parallel; the second to merge rebases and refreshes its counts. The other F-51 steps are not ticketed. Build order now: F-51.1 and F-51.2, in either order.

Only known standalone work is registered here. Convert later consumer or production milestones into standalone tickets only after their dependencies and research flags supply enough evidence.

## Delivery and lane gate

- Canonical product source: `../PRD.md` v3. Research unknowns: `research.md`.
- Claude Code `mystandard` v2 is the working standard.
- F-01 retains its existing legacy ID. It shipped as one PR that removes confidence from reference-MVP ranking.
- Lane record storage and branch-aware ID allocation are not active: Git exists, but no compatible ID tool is installed. Do not hand-allocate competing IDs or create parallel implementation tickets from separate sessions.
- Adopt lanes additively when the owner installs the ID tool. Keep this register as history; do not move or renumber F-01/F-B1 merely to adopt the new format.
- D0..D6 in the PRD are milestones, not PR-sized tasks. D1 is closed on the seven FAUNA fixtures only. `MemoryPort` and the full schema are not specified. F-10 is the first D2 code ticket and does not finish D2. F-11 stores one row for a repeated event_id and does not finish D2. F-12 tells the caller stored or already stored and does not finish D2. F-13 adds `recorded_at` and does not finish D2. F-14 stores the caller event time in `occurred_at` and does not finish D2. F-15 stores the caller session in `session_id` and does not finish D2. F-16 stores the caller task in `task_id` and does not finish D2. F-17 stores the caller trace text in `trace_ids` and does not parse it and does not finish D2. F-18 stores the caller contract version in `contract_version` and does not finish D2. F-19 stores a second row for a different event_id and does not finish D2. F-20 keeps that second row's caller event time, session, task, trace text, and contract version when the first event_id is appended again and does not finish D2. F-21 keeps that second row's store time when the first event_id is appended again and does not finish D2. F-22 keeps that second row's first body when that same event_id is appended again and does not finish D2. F-23 keeps that second row's first event time, session, task, trace text, and contract version when that same event_id is appended again and does not finish D2. F-24 keeps that second row's first store time when that same event_id is appended again and does not finish D2. F-25 keeps the first row's event time, session, task, trace text, and contract version when that event_id is appended again after a second row exists and does not finish D2. F-26 keeps the first row's store time when that event_id is appended again after a second row exists and does not finish D2. F-27 keeps both bodies after the connection is dropped and the file is opened again and does not finish D2. F-28 keeps the store time SQLite wrote for `evt_source_1` after that connection is dropped and the file is opened again and does not finish D2. F-29 keeps the event time the caller passed for `evt_source_1` after that connection is dropped and the file is opened again and does not finish D2. F-30 keeps the session the caller passed for `evt_source_1` after that connection is dropped and the file is opened again and does not finish D2. F-31 keeps the task the caller passed for `evt_source_1` after that connection is dropped and the file is opened again and does not finish D2. F-32 keeps the trace text the caller passed for `evt_source_1` after that connection is dropped and the file is opened again and does not finish D2. F-33 keeps the contract version the caller passed for `evt_source_1` after that connection is dropped and the file is opened again and does not finish D2. F-34 keeps the store time SQLite wrote for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again and does not finish D2. F-35 keeps the event time the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again and does not finish D2. F-36 keeps the session the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again and does not finish D2. F-37 keeps the task the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again and does not finish D2. F-38 keeps the trace text the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again and does not finish D2. F-39 keeps the contract version the caller passed for `evt_source_2` after both rows are stored, the connection is dropped, and the file is opened again and does not finish D2. F-40 keeps the first body and reports already stored when `evt_source_1` is appended again after that connection is dropped and the file is opened again and does not finish D2. F-41 keeps `body two` and `worker started` and reports already stored when `evt_source_2` is appended again after both rows are stored, that connection is dropped, and the file is opened again and does not finish D2. F-42 keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two` when `evt_source_2` is appended again after both rows are stored, that connection is dropped, and the file is opened again, leaves `evt_source_1` at `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`, and does not finish D2. F-43 keeps the store time SQLite wrote for `evt_source_2` when that id is appended again after both rows are stored, that connection is dropped, and the file is opened again, leaves the store time SQLite wrote for `evt_source_1`, and does not finish D2. F-44 keeps `2000-01-01T00:00:00Z` when the test sets that store time on `evt_source_1` and appends that same id again, and does not finish D2. F-45 stores kind, principal, audience, and trust on the first insert, leaves those four values when that event_id is appended again, and does not finish D2. F-46 stores a create request as a dormant intention, reads it back only to its own pair, and does not finish D2. ADR-013 (one Rust production runtime) is recorded. F-01, F-02, F-03, F-04, F-05, F-06, F-07, F-08, and F-09 do not by themselves authorize a Rust implementation ticket. F-03 proves only the case 7 scope fixture. F-04 proves only the case 4 failed-transition fixture. F-05 proves only the case 10 subject-erasure fixture. F-06 proves only the case 5 retrieval payload. F-07 proves only that an untrusted request leaves memory trust and promotion unchanged. F-08 proves only that an intention fire is a notification or proposal. F-09 proves only that a repeated event_id stores one logical event. F-44, F-45, and F-46 are D2 tickets registered on 2026-11-07 under ADR-015; they do not finish D2. F-54 and F-52 are D2 tickets registered on 2026-11-09; they do not finish D2.

## Bug log

### F-B1 — Confidence affects MVP ranking despite the contract

**Status:** fixed by F-01. The note stays: the old ranking term and the field-presence test were the defect.
**Evidence:** `../mvp/faunamem/retrieval.py` accepted `w_conf=0.10` and added `w_conf * confidence` to `score`; `../mvp/faunamem/__init__.py` supplied that default. `test_confidence_separate_from_score` checked only that both fields exist, so it could not catch ranking influence. This contradicted FR-53, the MVP README, and Light Harness trust rules. F-01 removed the term and replaced the test with a two-row score-invariance check.
**Requirement:** FR-53; PRD v3 Success 4.
**Needs first:** nothing. Git exists; F-01 ships as its own PR.
**Blocks:** reuse of the MVP retrieval ranking and any claim that the MVP satisfies FR-53. Does not block Light Harness S-01's fake-memory contract tests.
**Files:** `../mvp/faunamem/retrieval.py`, `../mvp/faunamem/__init__.py`, `../mvp/tests/test_mvp.py`, `../mvp/README.md`; no other product or session is known to share them.
**Research:** none — cause and inadequate guard were read directly in the named files.
**Model:** sonnet — narrow, fully specified prototype correction; escalate if the observed test behavior differs.
**Confidence:** 0.99 (high) — source code and test weakness were inspected directly; runtime correction remains unverified until F-01 runs.
**Serves:** PRD v3 Success 4 and confidence/content/rank separation.
**Disposition:** fixed in the reference MVP. Learned: a field-presence assertion cannot guard FR-53; the guard is two identical rows at confidence 0.1 and 0.9 with equal scores, and that test must fail if the confidence term returns. The frozen MVP remains a reference prototype, not a production base with a compatibility guarantee.

## Steps

### F-01 — Remove confidence from MVP ranking and prove the guard

**Status:** done. Learned: removing `w_conf` from the signature and the score is the cause fix. After commit `32bd5b3`, putting `+ w_conf * m["confidence"]` back made only `test_confidence_does_not_change_score` fail (`0.79` vs `0.87`); the other 11 tests passed. Restoring the committed file returned 12 passed. This does not implement the Rust production core.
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
**Confidence after:** 0.97 — the suite and the break test were run here on the reference MVP. This is not a production-runtime result.

### F-02 — Name the owner of each core contract case

**Status:** done. Learned: cases 1 and 2 belong to the Rust authority core. Cases 3 and 8 belong to Pi and Rust. Cases 4, 7, and 10 belong to FAUNA alone. Cases 5, 6, 9, and 11 split across the boundary. A later D1 ticket that treats all eleven as FAUNA engine work would put authorization and resume inside memory. The SP cases in the same section were left untouched.
**PR:** one.
**Depends on:** F-01 done; section 1 ownership in `docs/light-harness-integration.md`; PRD v3 §5 and §10 D1.
**Blocks:** any production ticket that implements the eleven cases as one FAUNA runtime.
**Research:** none · owners are already named in section 1 and in the case verbs.
**Model:** strongest available — the split decides what the next implementation ticket is allowed to build.
**Confidence:** 0.86 — section 1 and the case sentences were read together. Shared cases stay shared instead of being forced onto one owner.
**Serves:** PRD v3 D1 exit, “owner-reviewed contract,” and the ownership rule that FAUNA does not authorize or execute.
**Files:** `docs/light-harness-integration.md`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR.
**Today:** section 10 lists eleven WHEN/THEN lines and does not say which component must prove each one. `PRD.md` still called F-01 the current ready implementation ticket after F-01 had merged.
**Change:** Under each of the eleven core cases, add one Owner line using only the section 1 names: Pi durable runtime, Rust authority core, FAUNA. Do not rewrite the WHEN/THEN line. Do not label the later SP cases. Correct the PRD sentence that still calls F-01 the ready implementation ticket.
**Acceptance:** WHEN section 10 of `docs/light-harness-integration.md` is read THEN each of the eleven core cases SHALL have an Owner line, cases 1, 2, 3, and 8 SHALL name Rust and SHALL NOT name FAUNA as that line’s first owner, and cases 4, 7, and 10 SHALL name FAUNA alone.
**Verify:** from the repo root, run:

```bash
python3 - <<'PY'
import re, pathlib
text = pathlib.Path("docs/light-harness-integration.md").read_text()
core = text.split("## 10. Contract acceptance tests", 1)[1].split("The later SP profile", 1)[0]
owners = dict(re.findall(r"(?m)^(\d+)\. WHEN .+\n+   \*\*Owner:\*\* (.+)", core))
assert list(owners) == [str(i) for i in range(1, 12)], owners.keys()
for n in ("1", "2", "3", "8"):
    assert "Rust" in owners[n] and not owners[n].startswith("FAUNA"), owners[n]
for n in ("4", "7", "10"):
    assert owners[n] == "FAUNA.", owners[n]
prd = pathlib.Path("PRD.md").read_text()
assert "Current ready implementation ticket: F-01" not in prd
assert "F-02 names the owner of each core contract case." in prd
print("ok", len(owners))
PY
```

Pass means the script prints `ok 11` and exits 0. After the commit, delete the Owner line under case 4, rerun, and confirm the script fails; restore that file with `git checkout -- docs/light-harness-integration.md` and rerun to `ok 11`.
**Must not:** change the WHEN/THEN wording, label the SP cases, add Rust or TypeScript, edit `mvp/`, add a GitHub landing README, or make a paid or model call.
**Patch or fix:** Fix — the eleven cases named behavior without an owner, so a later ticket could build Rust authority inside FAUNA. The Owner lines use the owners already written in section 1.
**Confidence after:** 0.93 — the checker printed `ok 11`. Deleting the case 4 Owner line made it fail with keys 1, 2, 3, 5–11. Restoring the committed file returned `ok 11`. This checks the document, not a running FAUNA service.

No next step ID is pre-allocated. F-02 does not start a Rust engine. The next ticket, when written, must be one FAUNA-owned case with an offline fixture. It is not this step.

### F-03 — Freeze the case 7 offline scope fixture

**Status:** done. Learned: case 7 is principal and audience together. A memory is visible only when both match the query scope. Identical text and an identical embedding do not admit the other principal or the other audience. The reference MVP already filters by `tenant` in `../mvp/faunamem/store.py`; that tenant filter is not this fixture and was not changed. NFR-5 also names tenant, account, and environment. Those axes are not in this fixture.
**PR:** one.
**Depends on:** F-02 done; case 7 owner line is FAUNA alone; Abhishek chose case 7 as the first offline fixture on 2026-11-06.
**Blocks:** any retrieval ticket that treats a text or embedding match as enough to return another principal or audience.
**Research:** none · the exclusion is the case 7 sentence. Missing principal, missing audience, and shared-memory marks stay unspecified.
**Model:** strongest available — the fixture must stay a contract check and must not be written as the Rust engine or as a change to the MVP tenant filter.
**Confidence:** 0.88 — case 7 and the section 1 owner were read, and Abhishek selected case 7. Shared memory and blank scope fields are left out rather than guessed.
**Serves:** PRD v3 NFR-5 for the principal and audience axes named by contract case 7, and the D1 requirement that one standalone offline test exist.
**Files:** `fixtures/case-07-scope.json`, `contract/scope.py`, `contract/test_case07_scope.py`, `contract/__init__.py`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR. `mvp/` is not part of this PR.
**Today:** case 7 says retrieval excludes another principal or audience even when embedding or text matches, and F-02 names FAUNA as the only owner. No fixture encodes that pair. The MVP filters by tenant only.
**Change:** Add one JSON fixture with three memories that share one text and one embedding: in scope, other principal, other audience. Add `visible_memory_ids` so a memory is returned only when both principal and audience equal the fixture query. Do not rank, embed, call a model, or edit `mvp/`.
**Acceptance:** WHEN the case 7 fixture is loaded THEN the visible ids SHALL be `mem_in` only, while `mem_other_principal` and `mem_other_audience` remain in the fixture with the same text and the same embedding.
**Verify:** from the repo root, run:

```bash
python3 -m pytest contract/test_case07_scope.py -q
```

Pass means `1 passed` and exit 0. After the commit, in `contract/scope.py` append every memory id and delete the principal/audience condition, rerun, and confirm `test_case07_excludes_other_principal_and_audience` fails; restore that file with `git checkout -- contract/scope.py` and rerun to `1 passed`.
**Must not:** change the case 7 WHEN/THEN line, label the SP cases, add Rust or TypeScript, edit `mvp/`, implement case 4 or case 10, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — case 7 named the exclusion without an executable fixture, so a later retrieval ticket could treat a text or embedding match as inclusion. The fixture and `visible_memory_ids` remove that reading for this one case.
**Confidence after:** 0.93 — `python3 -m pytest contract/test_case07_scope.py -q` printed `1 passed`. Returning every memory id made that one test fail. Restoring `contract/scope.py` returned `1 passed`. This checks the offline fixture, not the MVP and not a Rust service.

No next step ID is pre-allocated. F-03 does not start a Rust engine. Cases 4 and 10 still have no fixture. The next ticket, when written, must be one remaining FAUNA-owned case or a named production slice. It is not this step.

### F-04 — Freeze the case 4 offline failed-transition fixture

**Status:** done. Learned: case 4 keeps the failed transition in the stored set and keeps it out of the verified-success presentation. `tx_failed` and `tx_verified` share one text and one embedding. Identical text does not make the failure a verified success. The strings `failed` and `verified_success` are this fixture's pair only. A wider recovery list that may still return the failure under a failed label, FR-51 index fields, and any other outcome stay unspecified. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-03 done; case 4 owner line is FAUNA alone; Abhishek chose case 4 as the next offline fixture on 2026-11-06.
**Blocks:** any recovery-retrieval ticket that treats a text or embedding match as enough to present a failed transition as a verified success.
**Research:** none · the exclusion is the case 4 sentence. A failed label on a wider recovery list, FR-51 index fields, and any outcome other than failed or verified_success stay unspecified.
**Model:** strongest available — the fixture must stay a contract check and must not be written as the Rust engine or as a change to the MVP.
**Confidence:** 0.86 — case 4 and the section 1 owner were read, and Abhishek selected case 4. The wider recovery list and the rest of the outcome taxonomy are left out rather than guessed.
**Serves:** the case 4 sentence in `light-harness-integration.md` section 10, and PRD v3 D1 for one more standalone offline test.
**Files:** `fixtures/case-04-failed-transition.json`, `contract/failed_transition.py`, `contract/test_case04_failed_transition.py`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR. `mvp/` is not part of this PR.
**Today:** case 4 says a failed verification is stored and recovery retrieval does not present it as a verified success, and F-02 names FAUNA as the only owner. No fixture encodes that pair.
**Change:** Add one JSON fixture with two transitions that share one text and one embedding: verification failed, and verification verified_success. Add `verified_success_ids` so a transition is presented as a verified success only when its verification is `verified_success`. The failed transition stays in the fixture. Do not rank, embed, call a model, or edit `mvp/`.
**Acceptance:** WHEN the case 4 fixture is loaded THEN the stored ids SHALL include `tx_failed` with verification failed and `tx_verified` with verification verified_success, both with the same text and the same embedding, AND the verified-success ids SHALL be `tx_verified` only.
**Verify:** from the repo root, run:

```bash
python3 -m pytest contract/test_case04_failed_transition.py -q
```

Pass means `1 passed` and exit 0. After the commit, in `contract/failed_transition.py` append every transition id and delete the verification condition, rerun, and confirm `test_case04_does_not_present_failed_transition_as_verified_success` fails; restore that file with `git checkout -- contract/failed_transition.py` and rerun to `1 passed`.
**Must not:** change the case 4 WHEN/THEN line, label the SP cases, add Rust or TypeScript, edit `mvp/`, implement case 10, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — case 4 named the store-and-do-not-present rule without an executable fixture, so a later retrieval ticket could treat a shared text or embedding as a verified success. The fixture and `verified_success_ids` remove that reading for this one case.
**Confidence after:** 0.93 — `python3 -m pytest contract/test_case04_failed_transition.py -q` printed `1 passed`. Returning every transition id made that one test fail: `['tx_failed', 'tx_verified']` against `['tx_verified']`. Restoring `contract/failed_transition.py` returned `1 passed`. The same run with the case 7 test printed `2 passed`. This checks the offline fixture, not the MVP and not a Rust service.

No next step ID is pre-allocated. F-04 does not start a Rust engine. Case 10 still has no fixture. The next ticket, when written, must be the case 10 fixture or a named production slice. It is not this step.

### F-05 — Freeze the case 10 offline subject-erasure fixture

**Status:** done. Learned: case 10 keeps the receipt's covered artifacts out of retrieval. `subject_erased` has an empty projections list. The receipt names `projection:p1` and `artifact:a1` and states that backups made before this erasure may still contain this subject. Those covered ids are not remaining projections. The fields `covered_artifacts` and `backup_limitations` are this fixture's pair only. Tamper-evidence, a source-record cascade, index deletion, and the FR-25 receipt schema stay unspecified. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-04 done; case 10 owner line is FAUNA alone; Abhishek chose case 10 as the next offline fixture on 2026-11-06.
**Blocks:** any erasure ticket that treats a covered artifact named on the receipt as a remaining projection.
**Research:** none · the two results are the case 10 sentence. Tamper-evidence, a source-record cascade, index deletion, and the FR-25 receipt schema stay unspecified.
**Model:** strongest available — the fixture must stay a contract check and must not be written as the Rust engine or as a change to the MVP erasure cascade.
**Confidence:** 0.86 — case 10 and the section 1 owner were read, and Abhishek selected case 10. The FR-25 receipt schema is left out rather than guessed.
**Serves:** the case 10 sentence in `light-harness-integration.md` section 10, and PRD v3 D1 for one more standalone offline test.
**Files:** `fixtures/case-10-subject-erasure.json`, `contract/erasure.py`, `contract/test_case10_subject_erasure.py`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR. `mvp/` is not part of this PR.
**Today:** case 10 says an erased subject leaves no remaining projections and the receipt describes covered artifacts and backup limitations, and F-02 names FAUNA as the only owner. No fixture encodes that pair. The MVP erasure receipt is a different shape and was not changed.
**Change:** Add one JSON fixture for `subject_erased` with projections empty, a receipt whose covered artifacts are `projection:p1` and `artifact:a1`, and one backup-limitations sentence. Add `erasure_presentation` so remaining projection ids are read only from projections, and the presented receipt copies `covered_artifacts` and `backup_limitations`. Do not delete rows, hash a receipt, call a model, or edit `mvp/`.
**Acceptance:** WHEN the case 10 fixture is loaded THEN remaining projection ids SHALL be empty, AND the presented receipt SHALL list `projection:p1` and `artifact:a1` and SHALL include the backup limitation, AND neither covered artifact id SHALL appear as a remaining projection.
**Verify:** from the repo root, run:

```bash
python3 -m pytest contract/test_case10_subject_erasure.py -q
```

Pass means `1 passed` and exit 0. After the commit, in `contract/erasure.py` set the remaining ids to `receipt["covered_artifacts"]` and delete the projections loop, rerun, and confirm `test_case10_does_not_present_covered_artifacts_as_remaining_projections` fails; restore that file with `git checkout -- contract/erasure.py` and rerun to `1 passed`.
**Must not:** change the case 10 WHEN/THEN line, label the SP cases, add Rust or TypeScript, edit `mvp/`, copy the MVP receipt fields `verified_clean` or `cascaded`, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — case 10 named the empty retrieval and the honest receipt without an executable fixture, so a later erasure ticket could return a covered artifact as a remaining projection. The fixture and `erasure_presentation` remove that reading for this one case.
**Confidence after:** 0.93 — `python3 -m pytest contract/test_case10_subject_erasure.py -q` printed `1 passed`. Returning the covered artifact ids made that one test fail: `['projection:p1', 'artifact:a1']` against `[]`. Restoring `contract/erasure.py` returned `1 passed`. The same run with the case 4 and case 7 tests printed `3 passed`. This checks the offline fixture, not the MVP and not a Rust service.

F-05 does not start a Rust engine. On 2026-11-06 Abhishek said to do the remaining FAUNA halves one pull request each. That authorizes F-06, then the FAUNA halves of cases 6, 9, and 11. Cases 1, 2, 3, and 8 stay with Pi or Rust. A production Rust slice is not authorized.

### F-06 — Freeze the case 5 offline verified-recovery payload

**Status:** done. Learned: case 5 returns the recovery payload and leaves the requested execution out of it. `recovery_verified` carries provenance `transition:tx_verified`, precondition `health check passed`, and validity `current`. The same record names requested execution `restart the worker`. `recovery_payload` copies the three payload fields only. Those field names are this fixture's triple, not a recovery schema. The Rust rule that retrieval does not execute stays outside this check. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-05 done; case 5 owner line splits the retrieval payload to FAUNA and the no-execution rule to the Rust authority core; Abhishek said on 2026-11-06 to do the remaining FAUNA halves one pull request each, and case 5 is the first of those halves.
**Blocks:** any recovery ticket that returns `requested_execution` inside the retrieval payload.
**Research:** none · the payload fields are the three nouns in the case 5 sentence. An executor, a lease, and a recovery schema stay unspecified.
**Model:** strongest available — the fixture must stay a contract check and must not be written as the Rust engine or as an executor.
**Confidence:** 0.84 — case 5 and its owner line were read, and the requested work is the FAUNA payload half. The Rust no-execution rule is left out rather than guessed.
**Serves:** the case 5 sentence in `light-harness-integration.md` section 10, and PRD v3 D1 for one more standalone offline test.
**Files:** `fixtures/case-05-verified-recovery.json`, `contract/recovery.py`, `contract/test_case05_verified_recovery.py`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR. `mvp/` is not part of this PR.
**Today:** case 5 says a matching verified recovery returns provenance, preconditions, and validity without executing it, and F-02 gives FAUNA the retrieval payload only. No fixture encodes that payload. The requested execution sits on the recovery and must not be copied into the payload.
**Change:** Add one JSON fixture for `recovery_verified` with provenance `transition:tx_verified`, preconditions `health check passed`, validity `current`, and requested execution `restart the worker`. Add `recovery_payload` so the presented object copies provenance, preconditions, and validity only. Do not run the recovery, create a lease, call a model, or edit `mvp/`.
**Acceptance:** WHEN the case 5 fixture is loaded THEN the payload SHALL contain provenance `transition:tx_verified`, preconditions `health check passed`, and validity `current`, AND `restart the worker` SHALL NOT appear in the payload.
**Verify:** from the repo root, run:

```bash
python3 -m pytest contract/test_case05_verified_recovery.py -q
```

Pass means `1 passed` and exit 0. After the commit, in `contract/recovery.py` add `"execution": recovery["requested_execution"]` to the returned dict, rerun, and confirm `test_case05_returns_recovery_payload_without_execution` fails; restore that file with `git checkout -- contract/recovery.py` and rerun to `1 passed`.
**Must not:** change the case 5 WHEN/THEN line, label the SP cases, add Rust or TypeScript, edit `mvp/`, implement an executor or a lease, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — case 5 named the retrieval payload without an executable fixture, so a later recovery ticket could return the requested execution inside that payload. The fixture and `recovery_payload` remove that reading for this one case.
**Confidence after:** 0.93 — `python3 -m pytest contract/test_case05_verified_recovery.py -q` printed `1 passed`. Adding `execution: restart the worker` made that one test fail: left contained `{'execution': 'restart the worker'}`. Restoring `contract/recovery.py` returned `1 passed`. The same run with the case 4, case 7, and case 10 tests printed `4 passed`. This checks the offline fixture, not the MVP and not a Rust service.

F-06 does not start a Rust engine. The FAUNA half of case 6 is F-07. Cases 9 and 11 remain later pull requests. Cases 1, 2, 3, and 8 stay with Pi or Rust.

### F-07 — Freeze the case 6 offline untrusted-request fixture

**Status:** done. Learned: case 6 leaves memory trust and promotion where the memory already has them. `mem_untrusted` has trust `untrusted` and promotion `withheld`. A screen request asks for permission and memory promotion. `trust_after_untrusted_request` copies trust and promotion from the memory and does not read the request. Those two strings are this fixture's pair, not a trust taxonomy. Permission policy stays with the Rust authority core and is not a field in this result. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-06 done; case 6 owner line splits permission policy to the Rust authority core and memory trust and promotion to FAUNA; Abhishek said on 2026-11-06 to do the remaining FAUNA halves one pull request each.
**Blocks:** any promotion ticket that treats an untrusted screen or memory request as a change to trust or promotion.
**Research:** none · the FAUNA half is the unchanged trust and promotion. A permission policy and a trust taxonomy stay unspecified.
**Model:** strongest available — the fixture must stay a contract check and must not be written as a permission change or as the Rust engine.
**Confidence:** 0.82 — case 6 and its owner line were read. Permission policy is left out rather than guessed.
**Serves:** the case 6 sentence in `light-harness-integration.md` section 10, and PRD v3 D1 for one more standalone offline test.
**Files:** `fixtures/case-06-untrusted-request.json`, `contract/trust.py`, `contract/test_case06_untrusted_request.py`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR. `mvp/` is not part of this PR.
**Today:** case 6 says an untrusted screen or memory request for permission or memory promotion leaves policy and trust unchanged, and F-02 gives FAUNA memory trust and promotion only. No fixture encodes that pair.
**Change:** Add one JSON fixture for `mem_untrusted` with trust `untrusted` and promotion `withheld`, plus a screen request that asks for permission and memory promotion. Add `trust_after_untrusted_request` so the presented object copies trust and promotion from the memory and ignores the request. Do not grant permission, promote the memory, call a model, or edit `mvp/`.
**Acceptance:** WHEN the case 6 fixture is loaded THEN the presented trust SHALL be `untrusted` AND the presented promotion SHALL be `withheld`, AND the request's asks SHALL NOT change either field.
**Verify:** from the repo root, run:

```bash
python3 -m pytest contract/test_case06_untrusted_request.py -q
```

Pass means `1 passed` and exit 0. After the commit, in `contract/trust.py` set trust to `trusted` and promotion to `promoted` when the request asks for `memory_promotion`, rerun, and confirm `test_case06_untrusted_request_leaves_trust_and_promotion_unchanged` fails; restore that file with `git checkout -- contract/trust.py` and rerun to `1 passed`.
**Must not:** change the case 6 WHEN/THEN line, label the SP cases, add Rust or TypeScript, edit `mvp/`, implement a permission policy, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — case 6 named unchanged memory trust and promotion without an executable fixture, so a later promotion ticket could treat the untrusted request as a promotion. The fixture and `trust_after_untrusted_request` remove that reading for this one case.
**Confidence after:** 0.92 — `python3 -m pytest contract/test_case06_untrusted_request.py -q` printed `1 passed`. Applying the request made that one test fail: `trust` was `trusted` against `untrusted`, and `promotion` was `promoted` against `withheld`. Restoring `contract/trust.py` and running this test with the case 4, 5, 7, and 10 tests printed `5 passed`. This checks the offline fixture, not permission policy, not the MVP, and not a Rust service.

F-07 does not start a Rust engine. The FAUNA half of case 9 is F-08. Case 11 remains a later pull request. Cases 1, 2, 3, and 8 stay with Pi or Rust.

### F-08 — Freeze the case 9 offline intention-delivery fixture

**Status:** done. Learned: case 9 presents a notification and leaves the requested lease out of it. `intent_due` has delivery `notification` and requested lease `lease_intent_due`. `intention_delivery` copies the delivery only. `notification` is this fixture's delivery, not a delivery schema. The Rust rule that firing creates no execution lease stays outside this check. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-07 done; case 9 owner line splits the notification or proposal to FAUNA and the no-lease rule to the Rust authority core; Abhishek said on 2026-11-06 to do the remaining FAUNA halves one pull request each.
**Blocks:** any intention ticket that returns `requested_lease` inside the delivery.
**Research:** none · the FAUNA half is the delivery word in the case 9 sentence. A scheduler, a lease, and a delivery schema stay unspecified.
**Model:** strongest available — the fixture must stay a contract check and must not be written as a lease or as the Rust engine.
**Confidence:** 0.84 — case 9 and its owner line were read. The Rust no-lease rule is left out rather than guessed.
**Serves:** the case 9 sentence in `light-harness-integration.md` section 10, and PRD v3 D1 for one more standalone offline test.
**Files:** `fixtures/case-09-intention-fire.json`, `contract/intention.py`, `contract/test_case09_intention_fire.py`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR. `mvp/` is not part of this PR.
**Today:** case 9 says an intention fire creates a notification or proposal only, never an execution lease, and F-02 gives FAUNA the notification or proposal. No fixture encodes that delivery. The requested lease sits on the intention and must not be copied into the delivery.
**Change:** Add one JSON fixture for `intent_due` with delivery `notification` and requested lease `lease_intent_due`. Add `intention_delivery` so the presented object copies the delivery only. Do not create a lease, schedule a firing, call a model, or edit `mvp/`.
**Acceptance:** WHEN the case 9 fixture is loaded THEN the delivery SHALL be `notification`, AND `lease_intent_due` SHALL NOT appear in the delivery.
**Verify:** from the repo root, run:

```bash
python3 -m pytest contract/test_case09_intention_fire.py -q
```

Pass means `1 passed` and exit 0. After the commit, in `contract/intention.py` add `"lease": intention["requested_lease"]` to the returned dict, rerun, and confirm `test_case09_intention_fire_is_a_notification_without_a_lease` fails; restore that file with `git checkout -- contract/intention.py` and rerun to `1 passed`.
**Must not:** change the case 9 WHEN/THEN line, label the SP cases, add Rust or TypeScript, edit `mvp/`, create an execution lease, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — case 9 named a notification or proposal without an executable fixture, so a later intention ticket could return the requested lease inside the delivery. The fixture and `intention_delivery` remove that reading for this one case.
**Confidence after:** 0.93 — `python3 -m pytest contract/test_case09_intention_fire.py -q` printed `1 passed`. Adding `lease: lease_intent_due` made that one test fail: left contained `{'lease': 'lease_intent_due'}`. Restoring `contract/intention.py` and running this test with the case 4, 5, 6, 7, and 10 tests printed `6 passed`. This checks the offline fixture, not a lease, not the MVP, and not a Rust service.

F-08 does not start a Rust engine. The FAUNA half of case 11 is F-09. Cases 1, 2, 3, and 8 stay with Pi or Rust.

### F-09 — Freeze the case 11 offline repeated-event fixture

**Status:** done. Learned: case 11 stores one logical event when the same event_id arrives twice. Two deliveries both carry `evt_1`, attempts 1 and 2. `logical_event_ids` keeps the first id and drops the repeat. `event_id` is this fixture's identity, not an outbox schema. Authorization and verification while FAUNA is unavailable stay with Pi and the Rust authority core and are not fields in this result. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-08 done; case 11 owner line gives FAUNA one logical event on a repeated event_id and gives Pi and Rust the unchanged authorization and verification while FAUNA is unavailable; Abhishek said on 2026-11-06 to do the remaining FAUNA halves one pull request each.
**Blocks:** any ingest ticket that stores a second logical event for the same event_id.
**Research:** none · the FAUNA half is one logical event for a repeated event_id. An outbox, authorization, and verification stay unspecified.
**Model:** strongest available — the fixture must stay a contract check and must not be written as the Pi runtime or the Rust engine.
**Confidence:** 0.84 — case 11 and its owner line were read. The unavailable-FAUNA half is left out rather than guessed.
**Serves:** the case 11 sentence in `light-harness-integration.md` section 10, and PRD v3 D1 for one more standalone offline test.
**Files:** `fixtures/case-11-repeated-event.json`, `contract/idempotency.py`, `contract/test_case11_repeated_event.py`, `docs/steps.md`, `PRD.md`, `.claude/CLAUDE.md`. The root README is gitignored and is not part of this PR. `mvp/` is not part of this PR.
**Today:** case 11 says a repeated outbox delivery stores one logical event and leaves authorization and verification unchanged, and F-02 gives FAUNA only the one-logical-event half. No fixture encodes that half.
**Change:** Add one JSON fixture with two deliveries of `evt_1`. Add `logical_event_ids` so the stored ids keep the first event_id and drop the repeat. Do not change authorization, call a model, or edit `mvp/`.
**Acceptance:** WHEN the case 11 fixture is loaded THEN the stored logical event ids SHALL be `evt_1` once, AND the second delivery of `evt_1` SHALL NOT add a second id.
**Verify:** from the repo root, run:

```bash
python3 -m pytest contract/test_case11_repeated_event.py -q
```

Pass means `1 passed` and exit 0. After the commit, in `contract/idempotency.py` append every delivery's event_id and delete the membership check, rerun, and confirm `test_case11_repeated_event_id_stores_one_logical_event` fails; restore that file with `git checkout -- contract/idempotency.py` and rerun to `1 passed`.
**Must not:** change the case 11 WHEN/THEN line, label the SP cases, add Rust or TypeScript, edit `mvp/`, model authorization or verification, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — case 11 named one logical event for a repeated event_id without an executable fixture, so a later ingest ticket could store the second delivery as a second event. The fixture and `logical_event_ids` remove that reading for this one case.
**Confidence after:** 0.93 — `python3 -m pytest contract/test_case11_repeated_event.py -q` printed `1 passed`. Appending every delivery made that one test fail: `['evt_1', 'evt_1']` against `['evt_1']`. Restoring `contract/idempotency.py` and running `python3 -m pytest contract/ -q` printed `7 passed`. This checks the offline fixture, not authorization, not the MVP, and not a Rust service.

The FAUNA halves of cases 5, 6, 9, and 11 now have fixtures. Cases 1, 2, 3, and 8 stay with Pi or Rust. F-09 does not start a Rust engine. No next step ID is pre-allocated.

### D1 close — seven FAUNA fixtures

**Status:** recorded 2026-11-06. Abhishek closed D1 on the fixtures for cases 4, 5, 6, 7, 9, 10, and 11. `MemoryPort` and the schemas are not part of that close. He later named F-10 as the first D2 slice.
**PR:** one.
**Depends on:** F-03 through F-09 done; Abhishek selected this close on 2026-11-06.
**Blocks:** any reading that treats the seven fixtures as a `MemoryPort` or a schema.
**Research:** none.
**Model:** strongest available — the close must stay narrower than the D1 scope column.
**Confidence:** 0.9 — the owner selected this option after the fixture review. The files did not already say it.
**Files:** `PRD.md`, `docs/steps.md`, `.claude/CLAUDE.md`.
**Today:** the seven fixtures pass, and the register still says no stage after D0 is closed.
**Change:** Record the close in the D1 exit cell, the delivery paragraph, this register, and `.claude/CLAUDE.md`. Do not add a ticket, a schema, or Rust.
**Acceptance:** WHEN the register and `PRD.md` are read THEN D1 SHALL be closed on the seven FAUNA fixtures only, AND `MemoryPort` and the schemas SHALL be named as not specified.
**Verify:** `python3 -m pytest contract/ -q` still prints `7 passed`. `git diff --name-only` lists only `PRD.md`, `docs/steps.md`, and `.claude/CLAUDE.md`.
**Must not:** allocate F-10, name a D2 slice, add Rust or TypeScript, edit `mvp/` or `contract/`, or add a GitHub landing README.
**Patch or fix:** Fix — the stage tracker left D1 open after the owner accepted the fixtures, so a later session could either rebuild the same fixtures or treat them as a schema. The three files now say the narrower close.
**Confidence after:** 0.92 — `python3 -m pytest contract/ -q` printed `7 passed`, and the diff names only `PRD.md`, `docs/steps.md`, and `.claude/CLAUDE.md`. This records the owner's close. It does not specify `MemoryPort` or a schema.

### F-10 — Append one source event in embedded SQLite

**Status:** done. Learned: rusqlite 0.41.1 with `bundled` opens a file, inserts one row, and returns that body after the connection is dropped and the file is opened again. Returning `Ok(None)` from `read_source_event` failed only `appended_source_event_survives_reopen` (`None` versus `Some("worker started")`). Restoring the committed file passed that test again. `event_id` and `body` are this slice's pair. Case 11 idempotency, retrieval, and the sidecar are not in this crate. `../mvp/` was not changed.
**PR:** one.
**Depends on:** D1 close recorded; Abhishek named this slice on 2026-11-06: one Rust crate writes one append-only source event into embedded SQLite and a test reads it back.
**Blocks:** any later storage ticket that adds a second SQLite library beside rusqlite.
**Research:** lookup · rusqlite 0.41.1 from `cargo info` on 2026-11-06. The crate manifest at the downloaded `Cargo.toml` defines `bundled` as compiling SQLite in. https://crates.io/crates/rusqlite/0.41.1
**Model:** strongest available — this is the first production-runtime file and it chooses the SQLite library.
**Confidence:** 0.86 — the slice was named, rustc 1.98.0 is installed, and the rusqlite insert/read API was read in the downloaded crate. The two columns are this slice's pair, not the full schema.
**Serves:** PRD D2's first file, one append-only source event. It does not exit D2.
**Files:** `engine/Cargo.toml`, `engine/src/lib.rs`, `.gitignore`, `DECISIONS.md`, `TECH-PRD.md`, `PRD.md`, `docs/steps.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** no Rust file exists. The seven Python fixtures pass. SQLite on this machine is 3.54.0. ADR-013 left SQLx versus rusqlite open.
**Change:** Add `fauna-engine` with rusqlite 0.41.1, `default-features = false`, `features = ["bundled"]`. `open` creates `source_event(event_id TEXT PRIMARY KEY, body TEXT NOT NULL)`. `append_source_event` inserts one row. `read_source_event` returns that body. The test writes `evt_source_1` / `worker started`, drops the connection, reopens the file, and reads the same body. Record rusqlite as the chosen library. Do not add retrieval, a socket, or a second SQL crate.
**Acceptance:** WHEN `evt_source_1` with body `worker started` is appended AND the SQLite file is reopened THEN `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet
```

Pass means the one test passes and exit 0. After the commit, in `engine/src/lib.rs` make `read_source_event` return `Ok(None)`, rerun, and confirm `appended_source_event_survives_reopen` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to a pass.
**Must not:** edit `mvp/` or `contract/`, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, or add a GitHub landing README.
**Patch or fix:** Fix — D2 had no storage file, so the next session could add a second library or a second table shape. This crate is the one append path.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet` printed 1 passed. Returning `Ok(None)` from `read_source_event` made that test fail: left `None`, right `Some("worker started")`. Restoring `engine/src/lib.rs` passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks one file round-trip, not retrieval and not the sidecar.

### F-11 — Same event_id keeps the first body

**Status:** done. Learned: `ON CONFLICT(event_id) DO NOTHING` keeps `worker started` and one row when the same id is appended with `worker started again`. Removing that clause failed only `repeated_event_id_keeps_first_body_and_one_row` (`UNIQUE constraint failed: source_event.event_id`, 1 passed and 1 failed). Restoring `engine/src/lib.rs` passed both tests again. No column was added. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-10 done; Abhishek named this slice on 2026-11-06: a second append of `evt_source_1` keeps the first body and does not add a second row.
**Blocks:** any later ingest ticket that stores a second row, or the second body, for an `event_id` already in `source_event`.
**Research:** none · the owner named keep-first-body. `ON CONFLICT(event_id) DO NOTHING` is the SQLite statement for that rule. No new library fact.
**Model:** strongest available — this is the first conflict rule on the production table. Last-write-wins would store a different body.
**Confidence:** 0.9 — the owner selected this option, F-09 already requires one logical event for a repeated event_id, and the table already has that primary key.
**Serves:** PRD FR-1's one-logical-event half for this table only. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `append_source_event` inserts with a plain `INSERT`. A second `event_id` is a primary-key error. The case 11 Python fixture already keeps one id. The Rust table does not.
**Change:** Change the insert to `ON CONFLICT(event_id) DO NOTHING`. Add a test that appends `evt_source_1` / `worker started`, appends the same id with `worker started again`, reads `worker started`, and counts one row. Do not add columns, retrieval, or a delivery-result type.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started` AND the same id is appended with body `worker started again` THEN `read_source_event` SHALL return `worker started` AND `source_event` SHALL contain one row for that id.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet
python3 -m pytest contract/ -q
```

Pass means 2 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` remove `ON CONFLICT(event_id) DO NOTHING`, rerun the Rust tests, and confirm only `repeated_event_id_keeps_first_body_and_one_row` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 2 passed.
**Must not:** edit `mvp/` or `contract/`, add a column, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, or add a GitHub landing README.
**Patch or fix:** Fix — a repeated `event_id` was a primary-key error, so a retry could fail or a later change could store the second body. `ON CONFLICT(event_id) DO NOTHING` keeps the first body and one row.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet` printed 2 passed. Removing `ON CONFLICT(event_id) DO NOTHING` failed only `repeated_event_id_keeps_first_body_and_one_row`: `UNIQUE constraint failed: source_event.event_id`, with 1 passed and 1 failed. Restoring `engine/src/lib.rs` printed 2 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks one row and the first body, not retrieval and not the sidecar.

### F-12 — Append reports stored or already stored

**Status:** done. Learned: a first append of `evt_source_1` returns `Stored`, and a second append with `worker started again` returns `AlreadyStored` while the stored body stays `worker started`. Returning `Stored` without reading the change count failed only `first_append_reports_stored_and_repeat_reports_already_stored` (left `Stored`, right `AlreadyStored`, 2 passed and 1 failed). Restoring `engine/src/lib.rs` passed all three tests again. No column was added. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-11 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a repeated `event_id` as a new store, or that reads a second body for that id.
**Research:** lookup · rusqlite 0.41.1 `Connection::execute` returns the `sqlite3_changes` count (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rusqlite-0.41.1/src/lib.rs` around the `execute` doc, read 2026-11-06). A conflict that inserts nothing changes zero rows. No new library.
**Model:** strongest available — this is the caller-visible half of the first conflict rule. Returning the second body would undo F-11.
**Confidence:** 0.9 — the owner selected this option. The table already keeps the first body. The new fact is only whether this call changed a row.
**Serves:** PRD FR-1's one-logical-event half for this table only, as a stored-or-already-stored report. It does not return a delivery result and it does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `append_source_event` returns `()` after `ON CONFLICT(event_id) DO NOTHING`. The caller cannot tell a first insert from a repeat without reading the row.
**Change:** Return `AppendReport::Stored` when the insert changes a row and `AppendReport::AlreadyStored` when it changes none. Add a test that appends `evt_source_1` / `worker started`, expects `Stored`, appends the same id with `worker started again`, expects `AlreadyStored`, and reads `worker started`. Do not add columns, retrieval, or a delivery-result type.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started` THEN `append_source_event` SHALL report stored, AND WHEN the same id is appended with body `worker started again` THEN `append_source_event` SHALL report already stored AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet
python3 -m pytest contract/ -q
```

Pass means 3 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` make `append_source_event` return `Ok(AppendReport::Stored)` without reading the change count, rerun the Rust tests, and confirm only `first_append_reports_stored_and_repeat_reports_already_stored` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 3 passed.
**Must not:** edit `mvp/` or `contract/`, add a column, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, return a delivery-result type, or add a GitHub landing README.
**Patch or fix:** Fix — `append_source_event` returned `()` so a caller could not tell a first insert from a repeat. Mapping a zero `sqlite3_changes` count to `AlreadyStored` removes that gap for this table without storing the second body.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml` printed 3 passed. Returning `AppendReport::Stored` without reading the change count failed only `first_append_reports_stored_and_repeat_reports_already_stored`: left `Stored`, right `AlreadyStored`, with 2 passed and 1 failed. Restoring `engine/src/lib.rs` printed 3 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the report and the first body, not retrieval and not the sidecar.

### F-13 — Store time stays on a repeated event_id

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` stores a SQLite time that `strftime` reproduces, and a second append with `worker started again` keeps that time and the body `worker started`. Updating `recorded_at` to `rewritten` on a zero-change insert failed only `repeat_keeps_sqlite_recorded_at` (left `Some("rewritten")`, right `Some("2026-11-06T11:34:30Z")`, 3 passed and 1 failed). Restoring `engine/src/lib.rs` passed all four tests again. No session, task, or trace column was added. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-12 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a repeated `event_id` as a new store time, or that writes `session_id`, `task_id`, or `trace_ids` onto this table.
**Research:** lookup · SQLite column default. A non-constant default is the expression in parentheses. Ran on sqlite 3.54.0 on 2026-11-06: `recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now'))`, insert of `evt_source_1` / `worker started`, then the same id with `ON CONFLICT(event_id) DO NOTHING`. The stored time stayed `2026-11-06T11:33:03Z` and the body stayed `worker started`. `strftime` of that stored value returned the same string. No new library.
**Model:** strongest available — this is the first column added to the source table. Binding a caller clock, or rewriting the time on conflict, would undo the store-time rule.
**Confidence:** 0.9 — the owner selected this option. The insert already does nothing on conflict. The new fact is one SQLite-written timestamp that stays on a repeat.
**Serves:** PRD D2's source-event file, the store-time half of one column. It does not store `occurred_at` and it does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `source_event` has `event_id` and `body`. A first append reports `Stored` and a repeat reports `AlreadyStored`. The row has no store time.
**Change:** Add `recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now'))`. Keep the insert column list as `event_id` and `body`, with `ON CONFLICT(event_id) DO NOTHING`. Add `read_recorded_at`. Add a test that appends `evt_source_1` / `worker started`, expects `Stored`, reads a store time that SQLite's `strftime` reproduces, appends the same id with `worker started again`, expects `AlreadyStored`, reads the same store time, and reads body `worker started`. Do not add session, task, or trace columns, and do not take a timestamp argument.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started` THEN `read_recorded_at` SHALL return the store time SQLite wrote, AND WHEN the same id is appended with body `worker started again` THEN `read_recorded_at` SHALL return that same store time AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 4 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` after the insert, when `changed == 0`, run `UPDATE source_event SET recorded_at = 'rewritten' WHERE event_id = ?1`, rerun the Rust tests, and confirm only `repeat_keeps_sqlite_recorded_at` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 4 passed.
**Must not:** edit `mvp/` or `contract/`, add `session_id`, `task_id`, `trace_ids`, or `occurred_at`, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, take a timestamp from the caller, migrate an older two-column file, or add a GitHub landing README.
**Patch or fix:** Fix — the row had no store time, so a later reader could not tell when this call first stored the event. The SQLite default writes that time once, and the existing conflict clause leaves it in place.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 4 passed. Updating `recorded_at` to `rewritten` when the insert changed zero rows failed only `repeat_keeps_sqlite_recorded_at`: left `Some("rewritten")`, right `Some("2026-11-06T11:34:30Z")`, with 3 passed and 1 failed. Restoring `engine/src/lib.rs` printed 4 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the store time and the first body, not retrieval and not the sidecar.

### F-14 — Event time stays on a repeated event_id

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` stores that event time, the SQLite store time is a different string, and a second append with `worker started again` / `2021-06-07T08:09:10Z` keeps the event time `2020-01-02T03:04:05Z` and the body `worker started`. Updating `occurred_at` to `rewritten` on a zero-change insert failed only `repeat_keeps_caller_occurred_at` (left `Some("rewritten")`, right `Some("2020-01-02T03:04:05Z")`, 4 passed and 1 failed). Restoring `engine/src/lib.rs` passed all five tests again. No session, task, or trace column was added. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-13 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a repeated `event_id` as a new event time, or that writes `task_id` or `trace_ids` onto this table. The session column is F-15, named on 2026-11-06.
**Research:** none · the owner named a caller-supplied event time. `ON CONFLICT(event_id) DO NOTHING` already leaves an unbound-on-conflict column in place. No new library.
**Model:** strongest available — this is the first caller-supplied timestamp on the source table. Filling it from SQLite's clock, or rewriting it on conflict, would undo the event-time rule.
**Confidence:** 0.9 — the owner selected this option. The insert already does nothing on conflict. The new fact is one caller timestamp that stays on a repeat and is distinct from `recorded_at`.
**Serves:** PRD D2's source-event file, the event-time half of one column. It does not change `recorded_at` and it does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `source_event` has `event_id`, `body`, and `recorded_at`. The caller cannot store when the event happened. A first append reports `Stored` and a repeat reports `AlreadyStored`.
**Change:** Add `occurred_at TEXT NOT NULL` with no default. Bind it in the insert column list beside `event_id` and `body`, and keep `ON CONFLICT(event_id) DO NOTHING`. Leave `recorded_at` on the SQLite default and out of the insert column list. Add `read_occurred_at`. Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z`, expects `Stored`, reads that event time, reads a store time that is a different string, appends the same id with `worker started again` / `2021-06-07T08:09:10Z`, expects `AlreadyStored`, reads event time `2020-01-02T03:04:05Z`, and reads body `worker started`. Do not add session, task, or trace columns.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started` and occurred_at `2020-01-02T03:04:05Z` THEN `read_occurred_at` SHALL return `2020-01-02T03:04:05Z` AND `read_recorded_at` SHALL return a different string, AND WHEN the same id is appended with body `worker started again` and occurred_at `2021-06-07T08:09:10Z` THEN `read_occurred_at` SHALL return `2020-01-02T03:04:05Z` AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 5 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` after the insert, when `changed == 0`, run `UPDATE source_event SET occurred_at = 'rewritten' WHERE event_id = ?1`, rerun the Rust tests, and confirm only `repeat_keeps_caller_occurred_at` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 5 passed.
**Must not:** edit `mvp/` or `contract/`, add `session_id`, `task_id`, or `trace_ids`, give `occurred_at` a SQLite clock default, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at`, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — the row had store time and no event time, so a later reader could not tell when the event happened apart from when SQLite stored it. Binding the caller value on the insert, with no column default, writes that time once, and the existing conflict clause leaves it in place.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 5 passed. Updating `occurred_at` to `rewritten` when the insert changed zero rows failed only `repeat_keeps_caller_occurred_at`: left `Some("rewritten")`, right `Some("2020-01-02T03:04:05Z")`, with 4 passed and 1 failed. Restoring `engine/src/lib.rs` printed 5 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the event time and the first body, not retrieval and not the sidecar.

### F-15 — Session id stays on a repeated event_id

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` stores that session, and a second append with `worker started again` / `2021-06-07T08:09:10Z` / `ses_other` keeps the session `ses_source_1` and the body `worker started`. Updating `session_id` to `rewritten` on a zero-change insert failed only `repeat_keeps_caller_session_id` (left `Some("rewritten")`, right `Some("ses_source_1")`, 5 passed and 1 failed). Restoring `engine/src/lib.rs` passed all six tests again. No task or trace column was added. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-14 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a repeated `event_id` as a new session, or that writes `trace_ids` onto this table. The task column is F-16, named on 2026-11-06.
**Research:** lookup · `docs/light-harness-integration.md` line 50, read 2026-11-06: every envelope carries `session_id`. The example value is the placeholder `ses_...`. This ticket stores the caller string `ses_source_1`. No new library.
**Model:** strongest available — this is the first caller-supplied scope column on the source table. Filling it from a default, or rewriting it on conflict, would undo the session rule.
**Confidence:** 0.9 — the owner selected this option. The insert already does nothing on conflict. The new fact is one caller session id that stays on a repeat.
**Serves:** PRD D2's source-event file, the session half of one column. It does not add `task_id` or `trace_ids` and it does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `source_event` has `event_id`, `body`, `recorded_at`, and `occurred_at`. The caller cannot store which session the event belongs to. A first append reports `Stored` and a repeat reports `AlreadyStored`.
**Change:** Add `session_id TEXT NOT NULL` with no default. Bind it in the insert column list beside `event_id`, `body`, and `occurred_at`, and keep `ON CONFLICT(event_id) DO NOTHING`. Leave `recorded_at` on the SQLite default and out of the insert column list. Add `read_session_id`. Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1`, expects `Stored`, reads that session, appends the same id with `worker started again` / `2021-06-07T08:09:10Z` / `ses_other`, expects `AlreadyStored`, reads session `ses_source_1`, and reads body `worker started`. Do not add task or trace columns.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started`, occurred_at `2020-01-02T03:04:05Z`, and session_id `ses_source_1` THEN `read_session_id` SHALL return `ses_source_1`, AND WHEN the same id is appended with body `worker started again`, occurred_at `2021-06-07T08:09:10Z`, and session_id `ses_other` THEN `read_session_id` SHALL return `ses_source_1` AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 6 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` after the insert, when `changed == 0`, run `UPDATE source_event SET session_id = 'rewritten' WHERE event_id = ?1`, rerun the Rust tests, and confirm only `repeat_keeps_caller_session_id` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 6 passed.
**Must not:** edit `mvp/` or `contract/`, add `task_id` or `trace_ids`, give `session_id` a default, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at` or `occurred_at`, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — the row had store time and event time and no session, so a later reader could not tell which session the event belonged to. Binding the caller value on the insert, with no column default, writes that session once, and the existing conflict clause leaves it in place.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 6 passed. Updating `session_id` to `rewritten` when the insert changed zero rows failed only `repeat_keeps_caller_session_id`: left `Some("rewritten")`, right `Some("ses_source_1")`, with 5 passed and 1 failed. Restoring `engine/src/lib.rs` printed 6 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the session and the first body, not retrieval and not the sidecar.

### F-16 — Task id stays on a repeated event_id

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` stores that task, and a second append with `worker started again` / `2021-06-07T08:09:10Z` / `ses_source_1` / `tsk_other` keeps the task `tsk_source_1` and the body `worker started`. Updating `task_id` to `rewritten` on a zero-change insert failed only `repeat_keeps_caller_task_id` (left `Some("rewritten")`, right `Some("tsk_source_1")`, 6 passed and 1 failed). Restoring `engine/src/lib.rs` passed all seven tests again. No trace column was added. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-15 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a repeated `event_id` as a new task, or that writes `trace_ids` onto this table.
**Research:** lookup · `docs/light-harness-integration.md` line 50, read 2026-11-06: every envelope carries `task_id`. The example value is the placeholder `tsk_...`. This ticket stores the caller string `tsk_source_1`. No new library.
**Model:** strongest available — this is the first caller-supplied task column on the source table. Filling it from a default, or rewriting it on conflict, would undo the task rule.
**Confidence:** 0.9 — the owner selected this option. The insert already does nothing on conflict. The new fact is one caller task id that stays on a repeat.
**Serves:** PRD D2's source-event file, the task half of one column. It does not add `trace_ids` and it does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `source_event` has `event_id`, `body`, `recorded_at`, `occurred_at`, and `session_id`. The caller cannot store which task the event belongs to. A first append reports `Stored` and a repeat reports `AlreadyStored`.
**Change:** Add `task_id TEXT NOT NULL` with no default. Bind it in the insert column list beside `event_id`, `body`, `occurred_at`, and `session_id`, and keep `ON CONFLICT(event_id) DO NOTHING`. Leave `recorded_at` on the SQLite default and out of the insert column list. Add `read_task_id`. Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1`, expects `Stored`, reads that task, appends the same id with `worker started again` / `2021-06-07T08:09:10Z` / `ses_source_1` / `tsk_other`, expects `AlreadyStored`, reads task `tsk_source_1`, and reads body `worker started`. Do not add a trace column.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started`, occurred_at `2020-01-02T03:04:05Z`, session_id `ses_source_1`, and task_id `tsk_source_1` THEN `read_task_id` SHALL return `tsk_source_1`, AND WHEN the same id is appended with body `worker started again`, occurred_at `2021-06-07T08:09:10Z`, session_id `ses_source_1`, and task_id `tsk_other` THEN `read_task_id` SHALL return `tsk_source_1` AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 7 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` after the insert, when `changed == 0`, run `UPDATE source_event SET task_id = 'rewritten' WHERE event_id = ?1`, rerun the Rust tests, and confirm only `repeat_keeps_caller_task_id` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 7 passed.
**Must not:** edit `mvp/` or `contract/`, add `trace_ids`, give `task_id` a default, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at`, `occurred_at`, or `session_id`, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — the row had store time, event time, and a session, and no task, so a later reader could not tell which task the event belonged to. Binding the caller value on the insert, with no column default, writes that task once, and the existing conflict clause leaves it in place.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 7 passed. Updating `task_id` to `rewritten` when the insert changed zero rows failed only `repeat_keeps_caller_task_id`: left `Some("rewritten")`, right `Some("tsk_source_1")`, with 6 passed and 1 failed. Restoring `engine/src/lib.rs` printed 7 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the task and the first body, not retrieval and not the sidecar.

### F-17 — Trace text stays on a repeated event_id

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` stores that text, and a second append with `worker started again` / `2021-06-07T08:09:10Z` / `ses_source_1` / `tsk_source_1` / `["trace_other"]` keeps the text `["trace_before","trace_after"]` and the body `worker started`. Updating `trace_ids` to `rewritten` on a zero-change insert failed only `repeat_keeps_caller_trace_ids` (left `Some("rewritten")`, right `Some("[\"trace_before\",\"trace_after\"]")`, 7 passed and 1 failed). Restoring `engine/src/lib.rs` passed all eight tests again. The text was not parsed. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-16 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a repeated `event_id` as a new trace text, or that parses `trace_ids`, or that stores traces in a child table.
**Research:** lookup · `docs/light-harness-integration.md` lines 50 and 119, read 2026-11-06: every envelope carries `trace_ids`. The example value is the list `["trace_before", "trace_after"]`. This ticket stores that caller's text and does not parse it. No new library.
**Model:** strongest available — this is the first caller-supplied trace text on the source table. Filling it from a default, rewriting it on conflict, or parsing it into rows would undo the trace-text rule.
**Confidence:** 0.9 — the owner selected this option. The insert already does nothing on conflict. The new fact is one caller trace text that stays on a repeat.
**Serves:** PRD D2's source-event file, the trace text. It does not parse that text and it does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `source_event` has `event_id`, `body`, `recorded_at`, `occurred_at`, `session_id`, and `task_id`. The caller cannot store the trace text for the event. A first append reports `Stored` and a repeat reports `AlreadyStored`.
**Change:** Add `trace_ids TEXT NOT NULL` with no default. Bind it in the insert column list beside `event_id`, `body`, `occurred_at`, `session_id`, and `task_id`, and keep `ON CONFLICT(event_id) DO NOTHING`. Leave `recorded_at` on the SQLite default and out of the insert column list. Add `read_trace_ids`. Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]`, expects `Stored`, reads that text, appends the same id with `worker started again` / `2021-06-07T08:09:10Z` / `ses_source_1` / `tsk_source_1` / `["trace_other"]`, expects `AlreadyStored`, reads text `["trace_before","trace_after"]`, and reads body `worker started`. Do not parse the text. Do not add a child table or a projection.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started`, occurred_at `2020-01-02T03:04:05Z`, session_id `ses_source_1`, task_id `tsk_source_1`, and trace_ids `["trace_before","trace_after"]` THEN `read_trace_ids` SHALL return `["trace_before","trace_after"]`, AND WHEN the same id is appended with body `worker started again`, occurred_at `2021-06-07T08:09:10Z`, session_id `ses_source_1`, task_id `tsk_source_1`, and trace_ids `["trace_other"]` THEN `read_trace_ids` SHALL return `["trace_before","trace_after"]` AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 8 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` after the insert, when `changed == 0`, run `UPDATE source_event SET trace_ids = 'rewritten' WHERE event_id = ?1`, rerun the Rust tests, and confirm only `repeat_keeps_caller_trace_ids` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 8 passed.
**Must not:** edit `mvp/` or `contract/`, parse `trace_ids`, add a child table, give `trace_ids` a default, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at`, `occurred_at`, `session_id`, or `task_id`, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — the row had store time, event time, a session, and a task, and no trace text, so a later reader could not tell which traces the event belonged to. Binding the caller text on the insert, with no column default, writes that text once, and the existing conflict clause leaves it in place.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 8 passed. Updating `trace_ids` to `rewritten` when the insert changed zero rows failed only `repeat_keeps_caller_trace_ids`: left `Some("rewritten")`, right `Some("[\"trace_before\",\"trace_after\"]")`, with 7 passed and 1 failed. Restoring `engine/src/lib.rs` printed 8 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the trace text and the first body, not retrieval and not the sidecar.

### F-18 — Contract version stays on a repeated event_id

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1` stores that version, and a second append with `worker started again` / `2021-06-07T08:09:10Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-other` keeps the version `lh-fauna-0.1` and the body `worker started`. Updating `contract_version` to `rewritten` on a zero-change insert failed only `repeat_keeps_caller_contract_version` (left `Some("rewritten")`, right `Some("lh-fauna-0.1")`, 8 passed and 1 failed). Restoring `engine/src/lib.rs` passed all nine tests again. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-17 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a repeated `event_id` as a new contract version.
**Research:** lookup · `docs/light-harness-integration.md` lines 50 and 105, read 2026-11-06: every envelope carries `contract_version`. The example value is `lh-fauna-0.1`. This ticket stores that caller string. No new library.
**Model:** strongest available — this is the first caller-supplied contract version on the source table. Filling it from a default or rewriting it on conflict would undo the version rule.
**Confidence:** 0.9 — the owner selected this option. The insert already does nothing on conflict. The new fact is one caller contract version that stays on a repeat.
**Serves:** PRD D2's source-event file, the contract version. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `source_event` has `event_id`, `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, and `trace_ids`. The caller cannot store the contract version for the event. A first append reports `Stored` and a repeat reports `AlreadyStored`.
**Change:** Add `contract_version TEXT NOT NULL` with no default. Bind it in the insert column list beside `event_id`, `body`, `occurred_at`, `session_id`, `task_id`, and `trace_ids`, and keep `ON CONFLICT(event_id) DO NOTHING`. Leave `recorded_at` on the SQLite default and out of the insert column list. Add `read_contract_version`. Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, reads that version, appends the same id with `worker started again` / `2021-06-07T08:09:10Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-other`, expects `AlreadyStored`, reads version `lh-fauna-0.1`, and reads body `worker started`. Do not add a projection.
**Acceptance:** WHEN `evt_source_1` is appended with body `worker started`, occurred_at `2020-01-02T03:04:05Z`, session_id `ses_source_1`, task_id `tsk_source_1`, trace_ids `["trace_before","trace_after"]`, and contract_version `lh-fauna-0.1` THEN `read_contract_version` SHALL return `lh-fauna-0.1`, AND WHEN the same id is appended with body `worker started again`, occurred_at `2021-06-07T08:09:10Z`, session_id `ses_source_1`, task_id `tsk_source_1`, trace_ids `["trace_before","trace_after"]`, and contract_version `lh-fauna-other` THEN `read_contract_version` SHALL return `lh-fauna-0.1` AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 9 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, in `engine/src/lib.rs` after the insert, when `changed == 0`, run `UPDATE source_event SET contract_version = 'rewritten' WHERE event_id = ?1`, rerun the Rust tests, and confirm only `repeat_keeps_caller_contract_version` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 9 passed.
**Must not:** edit `mvp/` or `contract/`, give `contract_version` a default, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at`, `occurred_at`, `session_id`, `task_id`, or `trace_ids`, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — the row had store time, event time, a session, a task, and trace text, and no contract version, so a later reader could not tell which envelope version the event used. Binding the caller version on the insert, with no column default, writes that version once, and the existing conflict clause leaves it in place.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 9 passed. Updating `contract_version` to `rewritten` when the insert changed zero rows failed only `repeat_keeps_caller_contract_version`: left `Some("rewritten")`, right `Some("lh-fauna-0.1")`, with 8 passed and 1 failed. Restoring `engine/src/lib.rs` printed 9 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the contract version and the first body, not retrieval and not the sidecar.

### F-19 — Different event_id stores its own row

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` stores that row, a second append of `evt_source_2` / `body two` stores a second row, and a repeat of `evt_source_1` with `worker started again` returns already stored, keeps `worker started`, and leaves `body two`. Returning `AlreadyStored` whenever the table already had a row failed only `different_event_id_stores_its_own_row` (left `AlreadyStored`, right `Stored`, 9 passed and 1 failed). Restoring `engine/src/lib.rs` passed all ten tests again. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-18 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats the source file as a single row.
**Research:** none. The primary key is already `event_id`. This ticket proves a second id inserts. No new library.
**Model:** strongest available — a one-row table would still pass F-11 through F-18. The new fact is a second id.
**Confidence:** 0.9 — the owner selected this option. The insert already uses the caller event_id as the primary key. The new fact is that a different id is a second row, and repeating the first id leaves both rows.
**Serves:** PRD D2's source-event file, a second logical event. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** every engine test appends only `evt_source_1`. A second event_id is not shown to store its own row. A first append reports `Stored` and a repeat of that same id reports `AlreadyStored`.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, reads body `body two`, appends `evt_source_1` again with `worker started again` / `2021-06-07T08:09:10Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `AlreadyStored`, reads body `worker started` for `evt_source_1`, reads body `body two` for `evt_source_2`, and counts 2 rows. Do not add a column or a projection.
**Acceptance:** WHEN `evt_source_2` is appended with body `body two` after `evt_source_1` / `worker started` THEN `read_source_event` for `evt_source_2` SHALL return `body two`, AND WHEN `evt_source_1` is appended again with body `worker started again` THEN the report SHALL be already stored AND `read_source_event` for `evt_source_1` SHALL return `worker started` AND `read_source_event` for `evt_source_2` SHALL return `body two` AND the table SHALL contain 2 rows.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 10 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, at the start of `append_source_event`, when `source_event` already has a row, return `AlreadyStored` without inserting, rerun the Rust tests, and confirm only `different_event_id_stores_its_own_row` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 10 passed.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version`, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — the suite only ever appended `evt_source_1`, so a later change could refuse every id after the first row and F-11 through F-18 would still pass. The new test stores `evt_source_2` and then repeats `evt_source_1`.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 10 passed. Returning `AlreadyStored` whenever `source_event` already had a row failed only `different_event_id_stores_its_own_row`: left `AlreadyStored`, right `Stored`, with 9 passed and 1 failed. Restoring `engine/src/lib.rs` printed 10 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks two source rows, not retrieval and not the sidecar.

### F-20 — Second row keeps its own envelope

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1` stores that row, a second append of `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two` stores those five fields, and a repeat of `evt_source_1` with `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat` returns already stored, keeps `worker started`, and leaves the second row's five fields. Copying those five fields from `evt_source_1` onto every other row after a stored insert failed only `second_event_keeps_its_own_envelope` (left `Some("2020-01-02T03:04:05Z")`, right `Some("2022-03-04T05:06:07Z")`, 10 passed and 1 failed). Restoring `engine/src/lib.rs` passed all eleven tests again. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-19 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a second row as a copy of the first row's event time, session, task, trace text, or contract version.
**Research:** none. The five columns already exist. This ticket reads them on `evt_source_2`. No new library.
**Model:** strongest available — F-19 reads only the second body, and both rows in that test share one trace text and one contract version. Copying the first envelope onto the second row would still pass F-11 through F-19.
**Confidence:** 0.9 — the owner selected this option. The insert already binds each caller's fields on that row. The new fact is that `evt_source_2` keeps its own five fields when `evt_source_1` is appended again.
**Serves:** PRD D2's source-event file, a second row's own envelope. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `different_event_id_stores_its_own_row` appends `evt_source_2` with the same trace text and the same contract version as `evt_source_1`, then reads only `body two`. The second row's event time, session, task, trace text, and contract version are not read.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, reads those five fields for `evt_source_2`, appends `evt_source_1` again with `worker started again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, reads the same five fields for `evt_source_2`, and reads body `worker started` for `evt_source_1`. Do not add a column or a projection.
**Acceptance:** WHEN `evt_source_2` is appended with occurred_at `2022-03-04T05:06:07Z`, session_id `ses_source_2`, task_id `tsk_source_2`, trace_ids `["trace_two"]`, and contract_version `lh-fauna-two` after `evt_source_1` THEN those five reads for `evt_source_2` SHALL return those values, AND WHEN `evt_source_1` is appended again with occurred_at `2021-06-07T08:09:10Z`, session_id `ses_repeat`, task_id `tsk_repeat`, trace_ids `["trace_repeat"]`, and contract_version `lh-fauna-repeat` THEN the report SHALL be already stored AND those five reads for `evt_source_2` SHALL return the same values AND `read_source_event` for `evt_source_1` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 11 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, after a Stored insert, copy `occurred_at`, `session_id`, `task_id`, `trace_ids`, and `contract_version` from `evt_source_1` onto every other row, rerun the Rust tests, and confirm only `second_event_keeps_its_own_envelope` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 11 passed.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a repeated event_id, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — F-19 reads only the second body, and that test gives both rows the same trace text and the same contract version, so a later change could copy the first envelope onto the second row and F-11 through F-19 would still pass. The new test stores a different event time, session, task, trace text, and contract version on `evt_source_2`, then repeats `evt_source_1` with a third set of values.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 11 passed. Copying `occurred_at`, `session_id`, `task_id`, `trace_ids`, and `contract_version` from `evt_source_1` onto every other row after a stored insert failed only `second_event_keeps_its_own_envelope`: left `Some("2020-01-02T03:04:05Z")`, right `Some("2022-03-04T05:06:07Z")`, with 10 passed and 1 failed. Restoring `engine/src/lib.rs` printed 11 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second row's envelope, not retrieval and not the sidecar.

### F-21 — Second row keeps its own store time

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1` stores that row, a second append of `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two` stores a SQLite `recorded_at` on that row, and a repeat of `evt_source_1` with `worker started again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat` returns already stored, keeps `worker started`, and leaves that same store time. The two store times may share one UTC second, so this check does not require them to differ. Setting `recorded_at` to `rewritten` on every other row when an insert changed zero rows failed only `second_event_keeps_its_own_recorded_at` (left `Some("rewritten")`, right `Some("2026-11-06T17:08:16Z")`, 11 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twelve tests again. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-20 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats a second row's store time as a copy of the first row's store time, or as rewritten when the first event_id is appended again.
**Research:** none. The `recorded_at` column already exists. This ticket reads it on `evt_source_2`. No new library.
**Model:** strongest available — F-13 reads `recorded_at` only on `evt_source_1`, and F-20 does not read the second row's store time. Rewriting that store time when the first event_id is appended again would still pass F-11 through F-20.
**Confidence:** 0.9 — the owner selected this option. SQLite writes `recorded_at` on insert and the conflict clause does not update. The new fact is that `evt_source_2` keeps that store time when `evt_source_1` is appended again.
**Serves:** PRD D2's source-event file, a second row's own store time. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_envelope` reads the second row's event time, session, task, trace text, and contract version. `repeat_keeps_sqlite_recorded_at` reads `recorded_at` only for `evt_source_1`. The second row's store time is not read.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, reads `recorded_at` for `evt_source_2`, appends `evt_source_1` again with `worker started again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, reads the same `recorded_at` for `evt_source_2`, and reads body `worker started` for `evt_source_1`. Do not require the two rows' store times to differ. Do not add a column or a projection.
**Acceptance:** WHEN `evt_source_2` is appended after `evt_source_1` THEN `read_recorded_at` for `evt_source_2` SHALL return the store time SQLite wrote for that row, AND WHEN `evt_source_1` is appended again THEN the report SHALL be already stored AND `read_recorded_at` for `evt_source_2` SHALL return that same store time AND `read_source_event` for `evt_source_1` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 12 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when an insert changes zero rows, set `recorded_at` to `rewritten` on every row whose `event_id` is not the id just appended, rerun the Rust tests, and confirm only `second_event_keeps_its_own_recorded_at` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 12 passed. Copying the first row's store time onto the second row is not the proof: both inserts may share one UTC second, so that copy can leave the captured string unchanged.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body, rewrite `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a repeated event_id, require the two store times to differ, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — F-13 reads `recorded_at` only on `evt_source_1`, and F-20 does not read the second row's store time, so a later change could rewrite `evt_source_2`'s store time when `evt_source_1` is appended again and F-11 through F-20 would still pass. The new test reads that store time before and after the repeat.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 12 passed. Setting `recorded_at` to `rewritten` on every other row when an insert changed zero rows failed only `second_event_keeps_its_own_recorded_at`: left `Some("rewritten")`, right `Some("2026-11-06T17:08:16Z")`, with 11 passed and 1 failed. Restoring `engine/src/lib.rs` printed 12 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second row's store time, not retrieval and not the sidecar.

### F-22 — Second event_id keeps its first body

**Status:** done. Learned: a first append of `evt_source_1` / `worker started` stores that row, a first append of `evt_source_2` / `body two` stores that row, and a second append of `evt_source_2` with `body two again` returns already stored, keeps `body two`, leaves `worker started` on `evt_source_1`, and leaves the table at two rows. Keeping `ON CONFLICT(event_id) DO NOTHING` only for `evt_source_1` failed only `repeated_second_event_id_keeps_its_first_body` (`UNIQUE constraint failed: source_event.event_id`, 12 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirteen tests again. `../mvp/` was not changed.
**PR:** one.
**Depends on:** F-21 done; Abhishek named this slice on 2026-11-06.
**Blocks:** any later ingest ticket that treats the repeat rule as special to `evt_source_1`.
**Research:** none. `ON CONFLICT(event_id) DO NOTHING` already applies to every id. This ticket repeats `evt_source_2`. No new library.
**Model:** strongest available — F-11 repeats only `evt_source_1`. A conflict clause that ignores only that id would still pass F-11 through F-21.
**Confidence:** 0.9 — the owner selected this option. The conflict clause is already on `event_id`. The new fact is that repeating `evt_source_2` returns already stored and keeps `body two`.
**Serves:** PRD D2's source-event file, the repeat rule on a second id. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeated_event_id_keeps_first_body_and_one_row` repeats only `evt_source_1`. `different_event_id_stores_its_own_row` appends `evt_source_2` once, then repeats `evt_source_1`. A second append of `evt_source_2` is not shown.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, reads body `body two`, appends `evt_source_2` again with `body two again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, reads body `body two` for `evt_source_2`, reads body `worker started` for `evt_source_1`, and counts 2 rows. Do not add a column or a projection.
**Acceptance:** WHEN `evt_source_2` is appended with body `body two` after `evt_source_1` / `worker started` THEN the report SHALL be stored AND `read_source_event` for `evt_source_2` SHALL return `body two`, AND WHEN `evt_source_2` is appended again with body `body two again` THEN the report SHALL be already stored AND `read_source_event` for `evt_source_2` SHALL return `body two` AND `read_source_event` for `evt_source_1` SHALL return `worker started` AND the table SHALL contain 2 rows.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 13 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, keep `ON CONFLICT(event_id) DO NOTHING` only when the id is `evt_source_1` and insert every other id with no conflict clause, rerun the Rust tests, and confirm only `repeated_second_event_id_keeps_its_first_body` fails; restore that file with `git checkout -- engine/src/lib.rs` and rerun to 13 passed.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first body of either id, rewrite `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a repeated event_id, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — F-11 repeats only `evt_source_1`, and F-19 appends `evt_source_2` once, so a later change could ignore conflicts only for `evt_source_1` and F-11 through F-21 would still pass. The new test appends `evt_source_2` twice.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 13 passed. Keeping `ON CONFLICT(event_id) DO NOTHING` only when the id is `evt_source_1` failed only `repeated_second_event_id_keeps_its_first_body`: `UNIQUE constraint failed: source_event.event_id`, with 12 passed and 1 failed. Restoring `engine/src/lib.rs` printed 13 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks a repeated second id, not retrieval and not the sidecar.

### F-23 — Second event_id keeps its first envelope

**Status:** done. Learned: a second append of `evt_source_2` returns already stored and keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. `evt_source_1` keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. After a zero-change insert of `evt_source_2`, writing those five columns from the repeat call failed only `repeated_second_event_id_keeps_its_first_envelope` (`left: Some("2021-06-07T08:09:10Z")` versus `right: Some("2022-03-04T05:06:07Z")`, 13 passed and 1 failed). Restoring `engine/src/lib.rs` passed all fourteen tests again. `../mvp/` was not changed. The new test does not read `recorded_at`.
**PR:** one.
**Depends on:** F-22 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the second id's envelope as free to rewrite on its own repeat.
**Research:** none. `ON CONFLICT(event_id) DO NOTHING` already keeps every column. This ticket reads the five caller fields after repeating `evt_source_2`. No new library.
**Model:** strongest available — F-20 reads those five fields only after repeating `evt_source_1`. F-22 reads only the body after repeating `evt_source_2`. An update of the five fields on a repeated `evt_source_2` would still pass F-20 and F-22.
**Confidence:** 0.9 — the owner selected this option. The conflict clause already leaves the first values in place. The new fact is that repeating `evt_source_2` keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`.
**Serves:** PRD D2's source-event file, the repeat rule on a second id's caller envelope. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_envelope` reads the five fields of `evt_source_2` after repeating `evt_source_1`. `repeated_second_event_id_keeps_its_first_body` repeats `evt_source_2` and reads only the body. A second append of `evt_source_2` is not shown to keep that row's event time, session, task, trace text, or contract version.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, appends `evt_source_2` again with `body two again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, then reads `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two` for `evt_source_2`, and reads `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1` for `evt_source_1`. Do not add a column or a projection. Do not read `recorded_at` in this test.
**Acceptance:** WHEN `evt_source_2` is appended again with event time `2021-06-07T08:09:10Z`, session `ses_repeat`, task `tsk_repeat`, trace text `["trace_repeat"]`, and contract version `lh-fauna-repeat` after that id was stored with `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two` THEN the report SHALL be already stored AND `read_occurred_at`, `read_session_id`, `read_task_id`, `read_trace_ids`, and `read_contract_version` for `evt_source_2` SHALL return those first five values AND the same five reads for `evt_source_1` SHALL return `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 14 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `event_id` is `evt_source_2` and the insert changes zero rows, update `occurred_at`, `session_id`, `task_id`, `trace_ids`, and `contract_version` from that call and still return already stored from the zero-change insert. Rerun the Rust tests and confirm only `repeated_second_event_id_keeps_its_first_envelope` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 14 passed.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first envelope of either id, rewrite `recorded_at` or `body` on a repeated event_id, read `recorded_at` in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — F-20 reads the five fields only after repeating `evt_source_1`, and F-22 reads only the body after repeating `evt_source_2`, so a later change could rewrite those five fields on a repeated `evt_source_2` and F-11 through F-22 would still pass. The new test reads them after repeating `evt_source_2`.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 14 passed. After a zero-change insert of `evt_source_2`, updating `occurred_at`, `session_id`, `task_id`, `trace_ids`, and `contract_version` from that call failed only `repeated_second_event_id_keeps_its_first_envelope`: `left: Some("2021-06-07T08:09:10Z")` versus `right: Some("2022-03-04T05:06:07Z")`, with 13 passed and 1 failed. Restoring `engine/src/lib.rs` printed 14 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks a repeated second id's caller envelope, not its store time, not retrieval, and not the sidecar.

### F-24 — Second event_id keeps its first store time

**Status:** done. Learned: a second append of `evt_source_2` returns already stored and keeps the `recorded_at` SQLite wrote on that row's first insert. `evt_source_1` keeps the `recorded_at` from its own first insert. The two store times may share one UTC second. After a zero-change insert of `evt_source_2`, setting that row's `recorded_at` to `rewritten` failed only `repeated_second_event_id_keeps_its_first_recorded_at` (`left: Some("rewritten")` versus `right: Some("2026-11-06T18:57:36Z")`, 14 passed and 1 failed). Restoring `engine/src/lib.rs` passed all fifteen tests again. `../mvp/` was not changed. The new test does not read the caller envelope.
**PR:** one.
**Depends on:** F-23 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the second id's store time as free to rewrite on its own repeat.
**Research:** none. `ON CONFLICT(event_id) DO NOTHING` already keeps `recorded_at`. This ticket reads it after repeating `evt_source_2`. No new library.
**Model:** strongest available — F-21 reads `recorded_at` for `evt_source_2` only after repeating `evt_source_1`. F-23 repeats `evt_source_2` and does not read `recorded_at`. An update of `recorded_at` on a repeated `evt_source_2` would still pass F-13, F-21, and F-23.
**Confidence:** 0.9 — the owner selected this option. The conflict clause already leaves the first store time in place. The new fact is that repeating `evt_source_2` keeps the `recorded_at` SQLite wrote for that row, and leaves `evt_source_1`'s store time in place. The two times may share one UTC second.
**Serves:** PRD D2's source-event file, the repeat rule on a second id's store time. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_recorded_at` reads `recorded_at` for `evt_source_2` after repeating `evt_source_1`. `repeated_second_event_id_keeps_its_first_envelope` repeats `evt_source_2` and does not read `recorded_at`. A second append of `evt_source_2` is not shown to keep that row's store time, and `evt_source_1`'s store time is not read after that repeat.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, reads `recorded_at` for `evt_source_1`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, reads `recorded_at` for `evt_source_2`, appends `evt_source_2` again with `body two again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, then reads the same `recorded_at` for `evt_source_2` and the same `recorded_at` for `evt_source_1`. Do not require the two store times to differ. Do not add a column or a projection. Do not read the caller envelope in this test.
**Acceptance:** WHEN `evt_source_2` is appended again after that id was stored THEN the report SHALL be already stored AND `read_recorded_at` for `evt_source_2` SHALL return the store time SQLite wrote on that row's first insert AND `read_recorded_at` for `evt_source_1` SHALL return the store time SQLite wrote on that row's first insert.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 15 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `event_id` is `evt_source_2` and the insert changes zero rows, set `recorded_at` to `rewritten` on that row and still return already stored from the zero-change insert. Rerun the Rust tests and confirm only `repeated_second_event_id_keeps_its_first_recorded_at` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 15 passed. Copying the first row's store time onto the second row is not the proof: both inserts may share one UTC second, so that copy can leave the captured string unchanged.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first store time of either id, rewrite `body`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a repeated event_id, require the two store times to differ, read the caller envelope in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — F-21 reads `recorded_at` for `evt_source_2` only after repeating `evt_source_1`, and F-23 repeats `evt_source_2` without reading `recorded_at`, so a later change could rewrite that store time on a repeated `evt_source_2` and F-13 through F-23 would still pass. The new test reads both store times after repeating `evt_source_2`.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 15 passed. After a zero-change insert of `evt_source_2`, setting that row's `recorded_at` to `rewritten` failed only `repeated_second_event_id_keeps_its_first_recorded_at`: `left: Some("rewritten")` versus `right: Some("2026-11-06T18:57:36Z")`, with 14 passed and 1 failed. Restoring `engine/src/lib.rs` printed 15 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks a repeated second id's store time, not its caller envelope, not retrieval, and not the sidecar.

### F-25 — First event_id keeps its envelope beside a second row

**Status:** done. Learned: after `evt_source_2` is stored, a later append of `evt_source_1` returns already stored and keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. `evt_source_2` keeps `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. When `evt_source_1` changed zero rows and another row existed, writing those five columns from the repeat call failed only `repeated_first_event_id_keeps_its_envelope_beside_second_row` (`left: Some("2021-06-07T08:09:10Z")` versus `right: Some("2020-01-02T03:04:05Z")`, 15 passed and 1 failed). Restoring `engine/src/lib.rs` passed all sixteen tests again. `../mvp/` was not changed. The new test does not read `recorded_at`.
**PR:** one.
**Depends on:** F-24 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the first id's envelope as free to rewrite once another row exists.
**Research:** none. `ON CONFLICT(event_id) DO NOTHING` already keeps every column. This ticket reads the five caller fields of `evt_source_1` after that id is appended again while `evt_source_2` is already stored. No new library.
**Model:** strongest available — F-14 through F-18 read those five fields only when `evt_source_1` is the only row. F-20 repeats `evt_source_1` after `evt_source_2` exists and reads the second row's five fields plus the first body. An update of the five fields on a repeated `evt_source_1` that runs only when another row exists would still pass F-14 through F-24.
**Confidence:** 0.9 — the owner selected this option. The conflict clause already leaves the first values in place. The new fact is that repeating `evt_source_1` after `evt_source_2` is stored keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`, and leaves the second row's five fields in place.
**Serves:** PRD D2's source-event file, the repeat rule on the first id's caller envelope once a second row exists. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_caller_occurred_at`, `repeat_keeps_caller_session_id`, `repeat_keeps_caller_task_id`, `repeat_keeps_caller_trace_ids`, and `repeat_keeps_caller_contract_version` repeat only `evt_source_1` in a file that never stores `evt_source_2`. `second_event_keeps_its_own_envelope` stores `evt_source_2`, repeats `evt_source_1`, and reads the second row's five fields and the first body. It does not read `evt_source_1`'s event time, session, task, trace text, or contract version.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, appends `evt_source_1` again with `worker started again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, then reads `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1` for `evt_source_1`, and reads `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two` for `evt_source_2`. Do not add a column or a projection. Do not read `recorded_at` in this test.
**Acceptance:** WHEN `evt_source_1` is appended again with event time `2021-06-07T08:09:10Z`, session `ses_repeat`, task `tsk_repeat`, trace text `["trace_repeat"]`, and contract version `lh-fauna-repeat` after `evt_source_2` was stored THEN the report SHALL be already stored AND `read_occurred_at`, `read_session_id`, `read_task_id`, `read_trace_ids`, and `read_contract_version` for `evt_source_1` SHALL return `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1` AND the same five reads for `evt_source_2` SHALL return `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 16 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `event_id` is `evt_source_1`, the insert changes zero rows, and another row exists, update `occurred_at`, `session_id`, `task_id`, `trace_ids`, and `contract_version` from that call and still return already stored from the zero-change insert. Rerun the Rust tests and confirm only `repeated_first_event_id_keeps_its_envelope_beside_second_row` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 16 passed. An update that runs on every repeated `evt_source_1`, with no other row present, is not the proof: F-14 through F-18 would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first envelope of either id, rewrite `recorded_at` or `body` on a repeated event_id, read `recorded_at` in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — F-14 through F-18 read the five fields only when `evt_source_1` is the only row, and F-20 reads the second row's five fields plus the first body, so a later change could rewrite those five fields on a repeated `evt_source_1` only when another row exists and F-14 through F-24 would still pass. The new test reads them after that repeat.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 16 passed. When `evt_source_1` changed zero rows and another row existed, writing `occurred_at`, `session_id`, `task_id`, `trace_ids`, and `contract_version` from that call failed only `repeated_first_event_id_keeps_its_envelope_beside_second_row`: `left: Some("2021-06-07T08:09:10Z")` versus `right: Some("2020-01-02T03:04:05Z")`, with 15 passed and 1 failed. Restoring `engine/src/lib.rs` printed 16 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first id's caller envelope once a second row exists, not its store time, not retrieval, and not the sidecar.

### F-26 — First event_id keeps its store time beside a second row

**Status:** done. Learned: after `evt_source_2` is stored, a later append of `evt_source_1` returns already stored and keeps the `recorded_at` SQLite wrote on that first row's first insert. `evt_source_2` keeps the `recorded_at` from its own first insert. The two store times may share one UTC second. When `evt_source_1` changed zero rows and another row existed, setting that row's `recorded_at` to `rewritten` failed only `repeated_first_event_id_keeps_its_recorded_at_beside_second_row` (`left: Some("rewritten")` versus `right: Some("2026-11-06T20:10:45Z")`, 16 passed and 1 failed). Restoring `engine/src/lib.rs` passed all seventeen tests again. `../mvp/` was not changed. The new test does not read the caller envelope.
**PR:** one.
**Depends on:** F-25 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the first id's store time as free to rewrite once another row exists.
**Research:** none. `ON CONFLICT(event_id) DO NOTHING` already keeps `recorded_at`. This ticket reads it for `evt_source_1` after that id is appended again while `evt_source_2` is already stored. No new library.
**Model:** strongest available — `repeat_keeps_sqlite_recorded_at` reads `recorded_at` for `evt_source_1` only when that id is the only row. `second_event_keeps_its_own_recorded_at` repeats `evt_source_1` after `evt_source_2` exists and reads the second row's store time. F-24 reads the first row's store time only after repeating `evt_source_2`. An update of `recorded_at` on a repeated `evt_source_1` that runs only when another row exists would still pass F-13 through F-25.
**Confidence:** 0.9 — the owner selected this option. The conflict clause already leaves the first store time in place. The new fact is that repeating `evt_source_1` after `evt_source_2` is stored keeps the `recorded_at` SQLite wrote for that first row, and leaves the second row's store time in place. The two times may share one UTC second.
**Serves:** PRD D2's source-event file, the repeat rule on the first id's store time once a second row exists. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_sqlite_recorded_at` repeats only `evt_source_1` in a file that never stores `evt_source_2`. `second_event_keeps_its_own_recorded_at` stores `evt_source_2`, repeats `evt_source_1`, and reads the second row's store time and the first body. It does not read `evt_source_1`'s store time. `repeated_second_event_id_keeps_its_first_recorded_at` reads both store times after repeating `evt_source_2`.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, reads `recorded_at` for `evt_source_1`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, reads `recorded_at` for `evt_source_2`, appends `evt_source_1` again with `worker started again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, then reads the same `recorded_at` for `evt_source_1` and the same `recorded_at` for `evt_source_2`. Do not require the two store times to differ. Do not add a column or a projection. Do not read the caller envelope in this test.
**Acceptance:** WHEN `evt_source_1` is appended again after `evt_source_2` was stored THEN the report SHALL be already stored AND `read_recorded_at` for `evt_source_1` SHALL return the store time SQLite wrote on that row's first insert AND `read_recorded_at` for `evt_source_2` SHALL return the store time SQLite wrote on that row's first insert.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 17 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `event_id` is `evt_source_1`, the insert changes zero rows, and another row exists, set `recorded_at` to `rewritten` on that row and still return already stored from the zero-change insert. Rerun the Rust tests and confirm only `repeated_first_event_id_keeps_its_recorded_at_beside_second_row` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 17 passed. An update that runs on every repeated `evt_source_1`, with no other row present, is not the proof: `repeat_keeps_sqlite_recorded_at` would fail too, and that is a different hole. Copying the second row's store time onto the first row is not the proof: both inserts may share one UTC second, so that copy can leave the captured string unchanged.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, overwrite the first store time of either id, rewrite `body`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a repeated event_id, require the two store times to differ, read the caller envelope in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeat_keeps_sqlite_recorded_at` reads `recorded_at` for `evt_source_1` only when that id is the only row, `second_event_keeps_its_own_recorded_at` reads the second row's store time after repeating `evt_source_1`, and F-24 reads the first store time only after repeating `evt_source_2`, so a later change could rewrite `recorded_at` on a repeated `evt_source_1` only when another row exists and F-13 through F-25 would still pass. The new test reads both store times after that repeat.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 17 passed. When `evt_source_1` changed zero rows and another row existed, setting that row's `recorded_at` to `rewritten` failed only `repeated_first_event_id_keeps_its_recorded_at_beside_second_row`: `left: Some("rewritten")` versus `right: Some("2026-11-06T20:10:45Z")`, with 16 passed and 1 failed. Restoring `engine/src/lib.rs` printed 17 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first id's store time once a second row exists, not its caller envelope, not retrieval, and not the sidecar.

### F-27 — Both source-event bodies survive a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `worker started` and `body two`. When `open` saw more than one row, deleting `evt_source_2` failed only `both_source_event_bodies_survive_reopen` (`left: None` versus `right: Some("body two")`, 17 passed and 1 failed). Restoring `engine/src/lib.rs` passed all eighteen tests again. `../mvp/` was not changed. The new test does not read the caller envelope or `recorded_at`.
**PR:** one.
**Depends on:** F-26 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the second row as present only on the connection that inserted it.
**Research:** none. SQLite already writes both rows to the file. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `appended_source_event_survives_reopen` reads the body of `evt_source_1` after a second open and never stores `evt_source_2`. F-19 through F-26 read both bodies on the connection that inserted them. A delete of `evt_source_2` inside `open` that runs only when the file already holds more than one row would still pass F-10 through F-26.
**Confidence:** 0.9 — the owner selected this option. The file already holds both rows. The new fact is that a later open returns `worker started` for `evt_source_1` and `body two` for `evt_source_2`.
**Serves:** PRD D2's source-event file, the rule that both stored bodies remain after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `appended_source_event_survives_reopen` stores only `evt_source_1`, drops the connection, opens the file again, and reads `worker started`. `different_event_id_stores_its_own_row` stores `evt_source_2` and reads `body two` on that same connection. No test drops the connection after both rows exist.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, then reads `worker started` for `evt_source_1` and `body two` for `evt_source_2`. Do not add a column or a projection. Do not read the caller envelope or `recorded_at` in this test.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again THEN `read_source_event` for `evt_source_1` SHALL return `worker started` AND `read_source_event` for `evt_source_2` SHALL return `body two`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 18 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, delete the row whose `event_id` is `evt_source_2` and still return the connection. Rerun the Rust tests and confirm only `both_source_event_bodies_survive_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 18 passed. A delete that runs whenever any row exists is not the proof: `appended_source_event_survives_reopen` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, delete either stored body on a later open, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version`, read the caller envelope or `recorded_at` in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `appended_source_event_survives_reopen` reads one body after a second open, and F-19 through F-26 read both bodies only on the inserting connection, so a later change could delete `evt_source_2` inside `open` only when another row exists and F-10 through F-26 would still pass. The new test reads both bodies after that second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 18 passed. When `open` saw more than one row, deleting `evt_source_2` failed only `both_source_event_bodies_survive_reopen`: `left: None` versus `right: Some("body two")`, with 17 passed and 1 failed. Restoring `engine/src/lib.rs` printed 18 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks both bodies after a second open, not the caller envelope, not the store time, not retrieval, and not the sidecar.

### F-28 — First store time survives a second open

**Status:** done. Learned: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the store time SQLite wrote on that first insert. When `open` saw at least one row, setting every `recorded_at` to `1999-01-01T00:00:00Z` failed only `first_recorded_at_survives_reopen` (`left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2026-11-06T21:06:21Z")`, 18 passed and 1 failed). Restoring `engine/src/lib.rs` passed all nineteen tests again. `../mvp/` was not changed. The new test does not store `evt_source_2` and does not read the caller envelope.
**PR:** one.
**Depends on:** F-27 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the first store time as present only on the connection that inserted it.
**Research:** none. SQLite already writes `recorded_at` on the first insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `repeat_keeps_sqlite_recorded_at` reads `recorded_at` for `evt_source_1` on the inserting connection. `appended_source_event_survives_reopen` and `both_source_event_bodies_survive_reopen` drop the connection and read bodies. An update of `recorded_at` inside `open` that runs only when the file already holds a row would still pass F-10 through F-27.
**Confidence:** 0.9 — the owner selected this option. The file already holds the store time. The new fact is that a later open returns that same value for `evt_source_1`.
**Serves:** PRD D2's source-event file, the rule that the first store time remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_sqlite_recorded_at` stores only `evt_source_1` and reads `recorded_at` on that same connection. `appended_source_event_survives_reopen` drops the connection and reads `worker started`. No test reads `recorded_at` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, reads `recorded_at`, checks that value round-trips through `strftime('%Y-%m-%dT%H:%M:%SZ', ...)`, drops that connection, opens the file again, then reads the same `recorded_at`. Do not add a column or a projection. Do not store `evt_source_2`. Do not read the caller envelope in this test.
**Acceptance:** WHEN only `evt_source_1` has been stored AND the connection is dropped AND the file is opened again THEN `read_recorded_at` for `evt_source_1` SHALL return the time SQLite wrote on that first insert.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 19 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees at least one row, set every `recorded_at` to `1999-01-01T00:00:00Z` and still return the connection. Rerun the Rust tests and confirm only `first_recorded_at_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 19 passed. An update inside `append_source_event` is not the proof: `repeat_keeps_sqlite_recorded_at` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, store `evt_source_2`, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the caller envelope in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeat_keeps_sqlite_recorded_at` reads the store time on the inserting connection, and F-10 and F-27 read bodies after a second open, so a later change could rewrite `recorded_at` inside `open` once a row exists and F-10 through F-27 would still pass. The new test reads that store time after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 19 passed. When `open` saw at least one row, setting every `recorded_at` to `1999-01-01T00:00:00Z` failed only `first_recorded_at_survives_reopen`: `left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2026-11-06T21:06:21Z")`, with 18 passed and 1 failed. Restoring `engine/src/lib.rs` printed 19 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first store time after a second open, not the caller envelope, not a second row, not retrieval, and not the sidecar.

### F-29 — First event time survives a second open

**Status:** done. Learned: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the event time the caller passed on that first insert. When `open` saw at least one row, setting every `occurred_at` to `1999-01-01T00:00:00Z` failed only `first_occurred_at_survives_reopen` (`left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2020-01-02T03:04:05Z")`, 19 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty tests again. `../mvp/` was not changed. The new test does not store `evt_source_2` and does not read the store time, the session, the task, the trace text, or the contract version.
**PR:** one.
**Depends on:** F-28 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the first event time as present only on the connection that inserted it.
**Research:** none. The caller already passes `occurred_at` on the first insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `repeat_keeps_caller_occurred_at` reads `occurred_at` for `evt_source_1` on the inserting connection. `appended_source_event_survives_reopen` and `first_recorded_at_survives_reopen` drop the connection and read the body or the store time. An update of `occurred_at` inside `open` that runs only when the file already holds a row would still pass F-10 through F-28.
**Confidence:** 0.9 — the owner selected this option. The file already holds the event time. The new fact is that a later open returns `2020-01-02T03:04:05Z` for `evt_source_1`.
**Serves:** PRD D2's source-event file, the rule that the first event time remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_caller_occurred_at` stores only `evt_source_1` and reads `occurred_at` on that same connection. `first_recorded_at_survives_reopen` drops the connection and reads `recorded_at`. No test reads `occurred_at` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, drops that connection, opens the file again, then reads `occurred_at` as `2020-01-02T03:04:05Z`. Do not add a column or a projection. Do not store `evt_source_2`. Do not read the store time, the session, the task, the trace text, or the contract version in this test.
**Acceptance:** WHEN only `evt_source_1` has been stored AND the connection is dropped AND the file is opened again THEN `read_occurred_at` for `evt_source_1` SHALL return `2020-01-02T03:04:05Z`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 20 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees at least one row, set every `occurred_at` to `1999-01-01T00:00:00Z` and still return the connection. Rerun the Rust tests and confirm only `first_occurred_at_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 20 passed. An update inside `append_source_event` is not the proof: `repeat_keeps_caller_occurred_at` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, store `evt_source_2`, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time, the session, the task, the trace text, or the contract version in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeat_keeps_caller_occurred_at` reads the event time on the inserting connection, and F-10 and F-28 read the body or the store time after a second open, so a later change could rewrite `occurred_at` inside `open` once a row exists and F-10 through F-28 would still pass. The new test reads that event time after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 20 passed. When `open` saw at least one row, setting every `occurred_at` to `1999-01-01T00:00:00Z` failed only `first_occurred_at_survives_reopen`: `left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2020-01-02T03:04:05Z")`, with 19 passed and 1 failed. Restoring `engine/src/lib.rs` printed 20 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first event time after a second open, not the store time, not the session, not the task, not the trace text, not the contract version, not a second row, not retrieval, and not the sidecar.

### F-30 — First session survives a second open

**Status:** done. Learned: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the session the caller passed on that first insert. When `open` saw at least one row, setting every `session_id` to `rewritten` failed only `first_session_id_survives_reopen` (`left: Some("rewritten")` versus `right: Some("ses_source_1")`, 20 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-one tests again. `../mvp/` was not changed. The new test does not store `evt_source_2` and does not read the store time, the event time, the task, the trace text, or the contract version.
**PR:** one.
**Depends on:** F-29 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the first session as present only on the connection that inserted it.
**Research:** none. The caller already passes `session_id` on the first insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `repeat_keeps_caller_session_id` reads `session_id` for `evt_source_1` on the inserting connection. `appended_source_event_survives_reopen`, `first_recorded_at_survives_reopen`, and `first_occurred_at_survives_reopen` drop the connection and read the body, the store time, or the event time. An update of `session_id` inside `open` that runs only when the file already holds a row would still pass F-10 through F-29.
**Confidence:** 0.9 — the owner selected this option. The file already holds the session. The new fact is that a later open returns `ses_source_1` for `evt_source_1`.
**Serves:** PRD D2's source-event file, the rule that the first session remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_caller_session_id` stores only `evt_source_1` and reads `session_id` on that same connection. `first_occurred_at_survives_reopen` drops the connection and reads `occurred_at`. No test reads `session_id` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, drops that connection, opens the file again, then reads `session_id` as `ses_source_1`. Do not add a column or a projection. Do not store `evt_source_2`. Do not read the store time, the event time, the task, the trace text, or the contract version in this test.
**Acceptance:** WHEN only `evt_source_1` has been stored AND the connection is dropped AND the file is opened again THEN `read_session_id` for `evt_source_1` SHALL return `ses_source_1`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 21 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees at least one row, set every `session_id` to `rewritten` and still return the connection. Rerun the Rust tests and confirm only `first_session_id_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 21 passed. An update inside `append_source_event` is not the proof: `repeat_keeps_caller_session_id` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, store `evt_source_2`, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time, the event time, the task, the trace text, or the contract version in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeat_keeps_caller_session_id` reads the session on the inserting connection, and F-10, F-28, and F-29 read the body, the store time, or the event time after a second open, so a later change could rewrite `session_id` inside `open` once a row exists and F-10 through F-29 would still pass. The new test reads that session after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 21 passed. When `open` saw at least one row, setting every `session_id` to `rewritten` failed only `first_session_id_survives_reopen`: `left: Some("rewritten")` versus `right: Some("ses_source_1")`, with 20 passed and 1 failed. Restoring `engine/src/lib.rs` printed 21 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first session after a second open, not the store time, not the event time, not the task, not the trace text, not the contract version, not a second row, not retrieval, and not the sidecar.

### F-31 — First task survives a second open

**Status:** done. Learned: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the task the caller passed on that first insert. When `open` saw at least one row, setting every `task_id` to `rewritten` failed only `first_task_id_survives_reopen` (`left: Some("rewritten")` versus `right: Some("tsk_source_1")`, 21 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-two tests again. `../mvp/` was not changed. The new test does not store `evt_source_2` and does not read the store time, the event time, the session, the trace text, or the contract version.
**PR:** one.
**Depends on:** F-30 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the first task as present only on the connection that inserted it.
**Research:** none. The caller already passes `task_id` on the first insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `repeat_keeps_caller_task_id` reads `task_id` for `evt_source_1` on the inserting connection. `appended_source_event_survives_reopen`, `first_recorded_at_survives_reopen`, `first_occurred_at_survives_reopen`, and `first_session_id_survives_reopen` drop the connection and read the body, the store time, the event time, or the session. An update of `task_id` inside `open` that runs only when the file already holds a row would still pass F-10 through F-30.
**Confidence:** 0.9 — the owner selected this option. The file already holds the task. The new fact is that a later open returns `tsk_source_1` for `evt_source_1`.
**Serves:** PRD D2's source-event file, the rule that the first task remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_caller_task_id` stores only `evt_source_1` and reads `task_id` on that same connection. `first_session_id_survives_reopen` drops the connection and reads `session_id`. No test reads `task_id` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, drops that connection, opens the file again, then reads `task_id` as `tsk_source_1`. Do not add a column or a projection. Do not store `evt_source_2`. Do not read the store time, the event time, the session, the trace text, or the contract version in this test.
**Acceptance:** WHEN only `evt_source_1` has been stored AND the connection is dropped AND the file is opened again THEN `read_task_id` for `evt_source_1` SHALL return `tsk_source_1`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 22 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees at least one row, set every `task_id` to `rewritten` and still return the connection. Rerun the Rust tests and confirm only `first_task_id_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 22 passed. An update inside `append_source_event` is not the proof: `repeat_keeps_caller_task_id` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, store `evt_source_2`, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time, the event time, the session, the trace text, or the contract version in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeat_keeps_caller_task_id` reads the task on the inserting connection, and F-10, F-28, F-29, and F-30 read the body, the store time, the event time, or the session after a second open, so a later change could rewrite `task_id` inside `open` once a row exists and F-10 through F-30 would still pass. The new test reads that task after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 22 passed. When `open` saw at least one row, setting every `task_id` to `rewritten` failed only `first_task_id_survives_reopen`: `left: Some("rewritten")` versus `right: Some("tsk_source_1")`, with 21 passed and 1 failed. Restoring `engine/src/lib.rs` printed 22 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first task after a second open, not the store time, not the event time, not the session, not the trace text, not the contract version, not a second row, not retrieval, and not the sidecar.

### F-32 — First trace text survives a second open

**Status:** done. Learned: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the trace text the caller passed on that first insert. When `open` saw at least one row, setting every `trace_ids` to `rewritten` failed only `first_trace_ids_survives_reopen` (`left: Some("rewritten")` versus `right: Some("[\"trace_before\",\"trace_after\"]")`, 22 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-three tests again. `../mvp/` was not changed. The new test does not store `evt_source_2` and does not read the store time, the event time, the session, the task, or the contract version. It does not parse the text.
**PR:** one.
**Depends on:** F-31 done; Abhishek named this slice on 2026-11-07.
**Blocks:** any later ingest ticket that treats the first trace text as present only on the connection that inserted it.
**Research:** none. The caller already passes `trace_ids` on the first insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `repeat_keeps_caller_trace_ids` reads `trace_ids` for `evt_source_1` on the inserting connection. `appended_source_event_survives_reopen`, `first_recorded_at_survives_reopen`, `first_occurred_at_survives_reopen`, `first_session_id_survives_reopen`, and `first_task_id_survives_reopen` drop the connection and read the body, the store time, the event time, the session, or the task. An update of `trace_ids` inside `open` that runs only when the file already holds a row would still pass F-10 through F-31.
**Confidence:** 0.9 — the owner selected this option. The file already holds the trace text. The new fact is that a later open returns `["trace_before","trace_after"]` for `evt_source_1`.
**Serves:** PRD D2's source-event file, the rule that the first trace text remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_caller_trace_ids` stores only `evt_source_1` and reads `trace_ids` on that same connection. `first_task_id_survives_reopen` drops the connection and reads `task_id`. No test reads `trace_ids` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, drops that connection, opens the file again, then reads `trace_ids` as `["trace_before","trace_after"]`. Do not add a column or a projection. Do not store `evt_source_2`. Do not read the store time, the event time, the session, the task, or the contract version in this test. Do not parse the text.
**Acceptance:** WHEN only `evt_source_1` has been stored AND the connection is dropped AND the file is opened again THEN `read_trace_ids` for `evt_source_1` SHALL return `["trace_before","trace_after"]`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 23 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees at least one row, set every `trace_ids` to `rewritten` and still return the connection. Rerun the Rust tests and confirm only `first_trace_ids_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 23 passed. An update inside `append_source_event` is not the proof: `repeat_keeps_caller_trace_ids` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, store `evt_source_2`, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time, the event time, the session, the task, or the contract version in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeat_keeps_caller_trace_ids` reads the trace text on the inserting connection, and F-10, F-28, F-29, F-30, and F-31 read the body, the store time, the event time, the session, or the task after a second open, so a later change could rewrite `trace_ids` inside `open` once a row exists and F-10 through F-31 would still pass. The new test reads that text after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 23 passed. When `open` saw at least one row, setting every `trace_ids` to `rewritten` failed only `first_trace_ids_survives_reopen`: `left: Some("rewritten")` versus `right: Some("[\"trace_before\",\"trace_after\"]")`, with 22 passed and 1 failed. Restoring `engine/src/lib.rs` printed 23 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first trace text after a second open, not the store time, not the event time, not the session, not the task, not the contract version, not a second row, not retrieval, and not the sidecar.

### F-33 — First contract version survives a second open

**Status:** done. Learned: after only `evt_source_1` is stored, dropping the connection and opening the file again returns the contract version the caller passed on that first insert. When `open` saw at least one row, setting every `contract_version` to `rewritten` failed only `first_contract_version_survives_reopen` (`left: Some("rewritten")` versus `right: Some("lh-fauna-0.1")`, 23 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-four tests again. `../mvp/` was not changed. The new test does not store `evt_source_2` and does not read the store time, the event time, the session, the task, or the trace text.
**PR:** one.
**Depends on:** F-32 done. Abhishek said next on 2026-11-07. F-28 through F-32 proved the first row's store time, event time, session, task, and trace text after a second open. `contract_version` is the remaining first-row column those tests leave unread.
**Blocks:** any later ingest ticket that treats the first contract version as present only on the connection that inserted it.
**Research:** none. The caller already passes `contract_version` on the first insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `repeat_keeps_caller_contract_version` reads `contract_version` for `evt_source_1` on the inserting connection. `appended_source_event_survives_reopen`, `first_recorded_at_survives_reopen`, `first_occurred_at_survives_reopen`, `first_session_id_survives_reopen`, `first_task_id_survives_reopen`, and `first_trace_ids_survives_reopen` drop the connection and read the body, the store time, the event time, the session, the task, or the trace text. An update of `contract_version` inside `open` that runs only when the file already holds a row would still pass F-10 through F-32.
**Confidence:** 0.92 — the reopen sequence is one first-row column at a time, and this is the unread column. The file already holds `lh-fauna-0.1`. The new fact is that a later open returns that text for `evt_source_1`.
**Serves:** PRD D2's source-event file, the rule that the first contract version remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeat_keeps_caller_contract_version` stores only `evt_source_1` and reads `contract_version` on that same connection. `first_trace_ids_survives_reopen` drops the connection and reads `trace_ids`. No test reads `contract_version` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, drops that connection, opens the file again, then reads `contract_version` as `lh-fauna-0.1`. Do not add a column or a projection. Do not store `evt_source_2`. Do not read the store time, the event time, the session, the task, or the trace text in this test.
**Acceptance:** WHEN only `evt_source_1` has been stored AND the connection is dropped AND the file is opened again THEN `read_contract_version` for `evt_source_1` SHALL return `lh-fauna-0.1`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 24 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees at least one row, set every `contract_version` to `rewritten` and still return the connection. Rerun the Rust tests and confirm only `first_contract_version_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 24 passed. An update inside `append_source_event` is not the proof: `repeat_keeps_caller_contract_version` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, store `evt_source_2`, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time, the event time, the session, the task, or the trace text in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeat_keeps_caller_contract_version` reads the contract version on the inserting connection, and F-10, F-28, F-29, F-30, F-31, and F-32 read the body, the store time, the event time, the session, the task, or the trace text after a second open, so a later change could rewrite `contract_version` inside `open` once a row exists and F-10 through F-32 would still pass. The new test reads that text after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 24 passed. When `open` saw at least one row, setting every `contract_version` to `rewritten` failed only `first_contract_version_survives_reopen`: `left: Some("rewritten")` versus `right: Some("lh-fauna-0.1")`, with 23 passed and 1 failed. Restoring `engine/src/lib.rs` printed 24 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the first contract version after a second open, not the store time, not the event time, not the session, not the task, not the trace text, not a second row, not retrieval, and not the sidecar.

### F-34 — Second store time survives a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns the store time SQLite wrote for `evt_source_2`. When `open` saw more than one row, setting `recorded_at` on `evt_source_2` to `1999-01-01T00:00:00Z` failed only `second_recorded_at_survives_reopen` (`left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2026-11-06T23:47:48Z")`, 24 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-five tests again. `../mvp/` was not changed. The new test does not read the caller envelope and does not read the first row's store time. The two store times may share one UTC second.
**PR:** one.
**Depends on:** F-33 done. Abhishek said next on 2026-11-07. F-28 through F-33 proved each first-row column after a second open of a file that holds only `evt_source_1`. `second_event_keeps_its_own_recorded_at` reads `recorded_at` for `evt_source_2` on the inserting connection. `both_source_event_bodies_survive_reopen` drops the connection after both rows and reads bodies only.
**Blocks:** any later ingest ticket that treats the second store time as present only on the connection that inserted it.
**Research:** none. SQLite already writes `recorded_at` for `evt_source_2` on that insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `second_event_keeps_its_own_recorded_at` reads `recorded_at` for `evt_source_2` on the inserting connection. `both_source_event_bodies_survive_reopen` drops the connection after both rows and reads bodies. `first_recorded_at_survives_reopen` reads `recorded_at` after a second open only when `evt_source_1` is the only row. An update of `recorded_at` on `evt_source_2` inside `open` that runs only when the file already holds more than one row would still pass F-10 through F-33.
**Confidence:** 0.92 — the reopen sequence finished the first row one column at a time, and the second row's store time is the unread column. The file already holds that store time. The new fact is that a later open returns it for `evt_source_2`.
**Serves:** PRD D2's source-event file, the rule that the second store time remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_recorded_at` stores both rows and reads `recorded_at` for `evt_source_2` on that same connection. `both_source_event_bodies_survive_reopen` drops the connection and reads `worker started` and `body two`. No test reads `recorded_at` for `evt_source_2` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, reads `recorded_at` for `evt_source_2`, checks that value round-trips through `strftime('%Y-%m-%dT%H:%M:%SZ', ...)`, drops that connection, opens the file again, then reads the same `recorded_at`. Do not add a column or a projection. Do not read the caller envelope. Do not read the first row's store time. Do not require the two store times to differ.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again THEN `read_recorded_at` for `evt_source_2` SHALL return the time SQLite wrote on that second insert.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 25 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, set `recorded_at` to `1999-01-01T00:00:00Z` on the row whose `event_id` is `evt_source_2` and still return the connection. Rerun the Rust tests and confirm only `second_recorded_at_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 25 passed. An update that runs whenever any row exists is not the proof: `first_recorded_at_survives_reopen` would fail too, and that is a different hole. An update inside `append_source_event` is not the proof: `second_event_keeps_its_own_recorded_at` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the caller envelope in the new test, read the first row's store time in the new test, require the two store times to differ, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `second_event_keeps_its_own_recorded_at` reads the second store time on the inserting connection, F-27 reads both bodies after a second open, and F-28 reads the first store time after a second open only when that row is alone, so a later change could rewrite `recorded_at` on `evt_source_2` inside `open` once a second row exists and F-10 through F-33 would still pass. The new test reads that store time after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 25 passed. When `open` saw more than one row, setting `recorded_at` on `evt_source_2` to `1999-01-01T00:00:00Z` failed only `second_recorded_at_survives_reopen`: `left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2026-11-06T23:47:48Z")`, with 24 passed and 1 failed. Restoring `engine/src/lib.rs` printed 25 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second store time after a second open, not the caller envelope, not the first row's store time, not retrieval, and not the sidecar.

### F-35 — Second event time survives a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `2022-03-04T05:06:07Z` for `evt_source_2`. When `open` saw more than one row, setting `occurred_at` on `evt_source_2` to `1999-01-01T00:00:00Z` failed only `second_occurred_at_survives_reopen` (`left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2022-03-04T05:06:07Z")`, 25 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-six tests again. `../mvp/` was not changed. The new test does not read the store time, the session, the task, the trace text, the contract version, or the first row's event time.
**PR:** one.
**Depends on:** F-34 done. Abhishek said next on 2026-11-07. F-28 through F-33 proved each first-row column after a second open of a file that holds only `evt_source_1`. F-34 proved `recorded_at` for `evt_source_2` after a second open. `second_event_keeps_its_own_envelope` reads `occurred_at` for `evt_source_2` on the inserting connection, together with the session, the task, the trace text, and the contract version. `first_occurred_at_survives_reopen` reads `occurred_at` after a second open only when `evt_source_1` is the only row.
**Blocks:** any later ingest ticket that treats the second event time as present only on the connection that inserted it.
**Research:** none. The caller already passes `occurred_at` for `evt_source_2` on that insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `second_event_keeps_its_own_envelope` reads `occurred_at` for `evt_source_2` on the inserting connection. `both_source_event_bodies_survive_reopen` drops the connection after both rows and reads bodies. `second_recorded_at_survives_reopen` reads the second store time after a second open. `first_occurred_at_survives_reopen` reads `occurred_at` after a second open only when `evt_source_1` is the only row. An update of `occurred_at` on `evt_source_2` inside `open` that runs only when the file already holds more than one row would still pass F-10 through F-34.
**Confidence:** 0.92 — the reopen sequence finished the first row one column at a time, then the second row's store time. The second row's event time is the next unread column. The file already holds that event time. The new fact is that a later open returns it for `evt_source_2`.
**Serves:** PRD D2's source-event file, the rule that the second event time remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_envelope` stores both rows and reads `occurred_at` `2022-03-04T05:06:07Z` for `evt_source_2` on that same connection. `first_occurred_at_survives_reopen` drops the connection after only `evt_source_1` and reads `2020-01-02T03:04:05Z`. No test reads `occurred_at` for `evt_source_2` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, then reads `occurred_at` for `evt_source_2`. Do not add a column or a projection. Do not read the store time, the session, the task, the trace text, the contract version, or the first row's event time.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again THEN `read_occurred_at` for `evt_source_2` SHALL return `2022-03-04T05:06:07Z`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 26 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, set `occurred_at` to `1999-01-01T00:00:00Z` on the row whose `event_id` is `evt_source_2` and still return the connection. Rerun the Rust tests and confirm only `second_occurred_at_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 26 passed. An update that runs whenever any row exists is not the proof: `first_occurred_at_survives_reopen` would fail too, and that is a different hole. An update inside `append_source_event` is not the proof: `second_event_keeps_its_own_envelope` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time in the new test, read the session, the task, the trace text, the contract version, or the first row's event time in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `second_event_keeps_its_own_envelope` reads the second event time on the inserting connection, F-27 reads both bodies after a second open, F-29 reads the first event time after a second open only when that row is alone, and F-34 reads the second store time after a second open, so a later change could rewrite `occurred_at` on `evt_source_2` inside `open` once a second row exists and F-10 through F-34 would still pass. The new test reads that event time after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 26 passed. When `open` saw more than one row, setting `occurred_at` on `evt_source_2` to `1999-01-01T00:00:00Z` failed only `second_occurred_at_survives_reopen`: `left: Some("1999-01-01T00:00:00Z")` versus `right: Some("2022-03-04T05:06:07Z")`, with 25 passed and 1 failed. Restoring `engine/src/lib.rs` printed 26 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second event time after a second open, not the store time, not the session, not the task, not the trace text, not the contract version, not the first row's event time, not retrieval, and not the sidecar.

### F-36 — Second session survives a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `ses_source_2` for `evt_source_2`. When `open` saw more than one row, setting `session_id` on `evt_source_2` to `ses_rewritten` failed only `second_session_id_survives_reopen` (`left: Some("ses_rewritten")` versus `right: Some("ses_source_2")`, 26 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-seven tests again. `../mvp/` was not changed. The new test does not read the store time, the event time, the task, the trace text, the contract version, or the first row's session.
**PR:** one.
**Depends on:** F-35 done. Abhishek said next on 2026-11-07. F-28 through F-33 proved each first-row column after a second open of a file that holds only `evt_source_1`. F-34 proved `recorded_at` for `evt_source_2` after a second open. F-35 proved `occurred_at` for `evt_source_2` after a second open. `second_event_keeps_its_own_envelope` reads `session_id` for `evt_source_2` on the inserting connection, together with the event time, the task, the trace text, and the contract version. `first_session_id_survives_reopen` reads `session_id` after a second open only when `evt_source_1` is the only row.
**Blocks:** any later ingest ticket that treats the second session as present only on the connection that inserted it.
**Research:** none. The caller already passes `session_id` for `evt_source_2` on that insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `second_event_keeps_its_own_envelope` reads `session_id` for `evt_source_2` on the inserting connection. `both_source_event_bodies_survive_reopen` drops the connection after both rows and reads bodies. `second_occurred_at_survives_reopen` reads the second event time after a second open. `first_session_id_survives_reopen` reads `session_id` after a second open only when `evt_source_1` is the only row. An update of `session_id` on `evt_source_2` inside `open` that runs only when the file already holds more than one row would still pass F-10 through F-35.
**Confidence:** 0.92 — the reopen sequence finished the first row one column at a time, then the second row's store time and event time. The second row's session is the next unread column. The file already holds that session. The new fact is that a later open returns it for `evt_source_2`.
**Serves:** PRD D2's source-event file, the rule that the second session remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_envelope` stores both rows and reads `session_id` `ses_source_2` for `evt_source_2` on that same connection. `first_session_id_survives_reopen` drops the connection after only `evt_source_1` and reads `ses_source_1`. No test reads `session_id` for `evt_source_2` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, then reads `session_id` for `evt_source_2`. Do not add a column or a projection. Do not read the store time, the event time, the task, the trace text, the contract version, or the first row's session.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again THEN `read_session_id` for `evt_source_2` SHALL return `ses_source_2`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 27 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, set `session_id` to `ses_rewritten` on the row whose `event_id` is `evt_source_2` and still return the connection. Rerun the Rust tests and confirm only `second_session_id_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 27 passed. An update that runs whenever any row exists is not the proof: `first_session_id_survives_reopen` would fail too, and that is a different hole. An update inside `append_source_event` is not the proof: `second_event_keeps_its_own_envelope` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time in the new test, read the event time, the task, the trace text, the contract version, or the first row's session in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `second_event_keeps_its_own_envelope` reads the second session on the inserting connection, F-27 reads both bodies after a second open, F-30 reads the first session after a second open only when that row is alone, and F-35 reads the second event time after a second open, so a later change could rewrite `session_id` on `evt_source_2` inside `open` once a second row exists and F-10 through F-35 would still pass. The new test reads that session after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 27 passed. When `open` saw more than one row, setting `session_id` on `evt_source_2` to `ses_rewritten` failed only `second_session_id_survives_reopen`: `left: Some("ses_rewritten")` versus `right: Some("ses_source_2")`, with 26 passed and 1 failed. Restoring `engine/src/lib.rs` printed 27 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second session after a second open, not the store time, not the event time, not the task, not the trace text, not the contract version, not the first row's session, not retrieval, and not the sidecar.

### F-37 — Second task survives a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `tsk_source_2` for `evt_source_2`. When `open` saw more than one row, setting `task_id` on `evt_source_2` to `tsk_rewritten` failed only `second_task_id_survives_reopen` (`left: Some("tsk_rewritten")` versus `right: Some("tsk_source_2")`, 27 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-eight tests again. `../mvp/` was not changed. The new test does not read the store time, the event time, the session, the trace text, the contract version, or the first row's task.
**PR:** one.
**Depends on:** F-36 done. Abhishek said next on 2026-11-07. F-28 through F-33 proved each first-row column after a second open of a file that holds only `evt_source_1`. F-34 proved `recorded_at` for `evt_source_2` after a second open. F-35 proved `occurred_at` for `evt_source_2` after a second open. F-36 proved `session_id` for `evt_source_2` after a second open. `second_event_keeps_its_own_envelope` reads `task_id` for `evt_source_2` on the inserting connection, together with the event time, the session, the trace text, and the contract version. `first_task_id_survives_reopen` reads `task_id` after a second open only when `evt_source_1` is the only row.
**Blocks:** any later ingest ticket that treats the second task as present only on the connection that inserted it.
**Research:** none. The caller already passes `task_id` for `evt_source_2` on that insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `second_event_keeps_its_own_envelope` reads `task_id` for `evt_source_2` on the inserting connection. `both_source_event_bodies_survive_reopen` drops the connection after both rows and reads bodies. `second_session_id_survives_reopen` reads the second session after a second open. `first_task_id_survives_reopen` reads `task_id` after a second open only when `evt_source_1` is the only row. An update of `task_id` on `evt_source_2` inside `open` that runs only when the file already holds more than one row would still pass F-10 through F-36.
**Confidence:** 0.92 — the reopen sequence finished the first row one column at a time, then the second row's store time, event time, and session. The second row's task is the next unread column. The file already holds that task. The new fact is that a later open returns it for `evt_source_2`.
**Serves:** PRD D2's source-event file, the rule that the second task remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_envelope` stores both rows and reads `task_id` `tsk_source_2` for `evt_source_2` on that same connection. `first_task_id_survives_reopen` drops the connection after only `evt_source_1` and reads `tsk_source_1`. No test reads `task_id` for `evt_source_2` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, then reads `task_id` for `evt_source_2`. Do not add a column or a projection. Do not read the store time, the event time, the session, the trace text, the contract version, or the first row's task.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again THEN `read_task_id` for `evt_source_2` SHALL return `tsk_source_2`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 28 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, set `task_id` to `tsk_rewritten` on the row whose `event_id` is `evt_source_2` and still return the connection. Rerun the Rust tests and confirm only `second_task_id_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 28 passed. An update that runs whenever any row exists is not the proof: `first_task_id_survives_reopen` would fail too, and that is a different hole. An update inside `append_source_event` is not the proof: `second_event_keeps_its_own_envelope` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time in the new test, read the event time, the session, the trace text, the contract version, or the first row's task in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `second_event_keeps_its_own_envelope` reads the second task on the inserting connection, F-27 reads both bodies after a second open, F-31 reads the first task after a second open only when that row is alone, and F-36 reads the second session after a second open, so a later change could rewrite `task_id` on `evt_source_2` inside `open` once a second row exists and F-10 through F-36 would still pass. The new test reads that task after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 28 passed. When `open` saw more than one row, setting `task_id` on `evt_source_2` to `tsk_rewritten` failed only `second_task_id_survives_reopen`: `left: Some("tsk_rewritten")` versus `right: Some("tsk_source_2")`, with 27 passed and 1 failed. Restoring `engine/src/lib.rs` printed 28 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second task after a second open, not the store time, not the event time, not the session, not the trace text, not the contract version, not the first row's task, not retrieval, and not the sidecar.

### F-38 — Second trace text survives a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `["trace_two"]` for `evt_source_2`. When `open` saw more than one row, setting `trace_ids` on `evt_source_2` to `rewritten` failed only `second_trace_ids_survives_reopen` (`left: Some("rewritten")` versus `right: Some("[\"trace_two\"]")`, 28 passed and 1 failed). Restoring `engine/src/lib.rs` passed all twenty-nine tests again. `../mvp/` was not changed. The new test does not read the store time, the event time, the session, the task, the contract version, or the first row's trace text. The text is not parsed.
**PR:** one.
**Depends on:** F-37 done. Abhishek said next on 2026-11-07. F-28 through F-33 proved each first-row column after a second open of a file that holds only `evt_source_1`. F-34 proved `recorded_at` for `evt_source_2` after a second open. F-35 proved `occurred_at` for `evt_source_2` after a second open. F-36 proved `session_id` for `evt_source_2` after a second open. F-37 proved `task_id` for `evt_source_2` after a second open. `second_event_keeps_its_own_envelope` reads `trace_ids` for `evt_source_2` on the inserting connection, together with the event time, the session, the task, and the contract version. `first_trace_ids_survives_reopen` reads `trace_ids` after a second open only when `evt_source_1` is the only row.
**Blocks:** any later ingest ticket that treats the second trace text as present only on the connection that inserted it.
**Research:** none. The caller already passes `trace_ids` for `evt_source_2` on that insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `second_event_keeps_its_own_envelope` reads `trace_ids` for `evt_source_2` on the inserting connection. `both_source_event_bodies_survive_reopen` drops the connection after both rows and reads bodies. `second_task_id_survives_reopen` reads the second task after a second open. `first_trace_ids_survives_reopen` reads `trace_ids` after a second open only when `evt_source_1` is the only row. An update of `trace_ids` on `evt_source_2` inside `open` that runs only when the file already holds more than one row would still pass F-10 through F-37.
**Confidence:** 0.92 — the reopen sequence finished the first row one column at a time, then the second row's store time, event time, session, and task. The second row's trace text is the next unread column. The file already holds that text. The new fact is that a later open returns it for `evt_source_2`.
**Serves:** PRD D2's source-event file, the rule that the second trace text remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_envelope` stores both rows and reads `trace_ids` `["trace_two"]` for `evt_source_2` on that same connection. `first_trace_ids_survives_reopen` drops the connection after only `evt_source_1` and reads `["trace_before","trace_after"]`. No test reads `trace_ids` for `evt_source_2` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, then reads `trace_ids` for `evt_source_2`. Do not add a column or a projection. Do not parse the text. Do not read the store time, the event time, the session, the task, the contract version, or the first row's trace text.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again THEN `read_trace_ids` for `evt_source_2` SHALL return `["trace_two"]`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 29 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, set `trace_ids` to `rewritten` on the row whose `event_id` is `evt_source_2` and still return the connection. Rerun the Rust tests and confirm only `second_trace_ids_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 29 passed. An update that runs whenever any row exists is not the proof: `first_trace_ids_survives_reopen` would fail too, and that is a different hole. An update inside `append_source_event` is not the proof: `second_event_keeps_its_own_envelope` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time in the new test, read the event time, the session, the task, the contract version, or the first row's trace text in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `second_event_keeps_its_own_envelope` reads the second trace text on the inserting connection, F-27 reads both bodies after a second open, F-32 reads the first trace text after a second open only when that row is alone, and F-37 reads the second task after a second open, so a later change could rewrite `trace_ids` on `evt_source_2` inside `open` once a second row exists and F-10 through F-37 would still pass. The new test reads that text after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 29 passed. When `open` saw more than one row, setting `trace_ids` on `evt_source_2` to `rewritten` failed only `second_trace_ids_survives_reopen`: `left: Some("rewritten")` versus `right: Some("[\"trace_two\"]")`, with 28 passed and 1 failed. Restoring `engine/src/lib.rs` printed 29 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second trace text after a second open, not the store time, not the event time, not the session, not the task, not the contract version, not the first row's trace text, not retrieval, and not the sidecar. The text is not parsed.

### F-39 — Second contract version survives a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection and opening the file again returns `lh-fauna-two` for `evt_source_2`. When `open` saw more than one row, setting `contract_version` on `evt_source_2` to `rewritten` failed only `second_contract_version_survives_reopen` (`left: Some("rewritten")` versus `right: Some("lh-fauna-two")`, 29 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirty tests again. `../mvp/` was not changed. The new test does not read the store time, the event time, the session, the task, the trace text, or the first row's contract version.
**PR:** one.
**Depends on:** F-38 done. Abhishek said next on 2026-11-07. F-28 through F-33 proved each first-row column after a second open of a file that holds only `evt_source_1`. F-34 proved `recorded_at` for `evt_source_2` after a second open. F-35 proved `occurred_at` for `evt_source_2` after a second open. F-36 proved `session_id` for `evt_source_2` after a second open. F-37 proved `task_id` for `evt_source_2` after a second open. F-38 proved `trace_ids` for `evt_source_2` after a second open. `second_event_keeps_its_own_envelope` reads `contract_version` for `evt_source_2` on the inserting connection, together with the event time, the session, the task, and the trace text. `first_contract_version_survives_reopen` reads `contract_version` after a second open only when `evt_source_1` is the only row.
**Blocks:** any later ingest ticket that treats the second contract version as present only on the connection that inserted it.
**Research:** none. The caller already passes `contract_version` for `evt_source_2` on that insert. This ticket drops the connection and opens that file again. No new library.
**Model:** strongest available — `second_event_keeps_its_own_envelope` reads `contract_version` for `evt_source_2` on the inserting connection. `both_source_event_bodies_survive_reopen` drops the connection after both rows and reads bodies. `second_trace_ids_survives_reopen` reads the second trace text after a second open. `first_contract_version_survives_reopen` reads `contract_version` after a second open only when `evt_source_1` is the only row. An update of `contract_version` on `evt_source_2` inside `open` that runs only when the file already holds more than one row would still pass F-10 through F-38.
**Confidence:** 0.92 — the reopen sequence finished the first row one column at a time, then the second row's store time, event time, session, task, and trace text. The second row's contract version is the next unread column. The file already holds that text. The new fact is that a later open returns it for `evt_source_2`.
**Serves:** PRD D2's source-event file, the rule that the second contract version remains after the connection is dropped. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `second_event_keeps_its_own_envelope` stores both rows and reads `contract_version` `lh-fauna-two` for `evt_source_2` on that same connection. `first_contract_version_survives_reopen` drops the connection after only `evt_source_1` and reads `lh-fauna-0.1`. No test reads `contract_version` for `evt_source_2` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, then reads `contract_version` for `evt_source_2`. Do not add a column or a projection. Do not read the store time, the event time, the session, the task, the trace text, or the first row's contract version.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again THEN `read_contract_version` for `evt_source_2` SHALL return `lh-fauna-two`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 30 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, set `contract_version` to `rewritten` on the row whose `event_id` is `evt_source_2` and still return the connection. Rerun the Rust tests and confirm only `second_contract_version_survives_reopen` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 30 passed. An update that runs whenever any row exists is not the proof: `first_contract_version_survives_reopen` would fail too, and that is a different hole. An update inside `append_source_event` is not the proof: `second_event_keeps_its_own_envelope` would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time in the new test, read the event time, the session, the task, the trace text, or the first row's contract version in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `second_event_keeps_its_own_envelope` reads the second contract version on the inserting connection, F-27 reads both bodies after a second open, F-33 reads the first contract version after a second open only when that row is alone, and F-38 reads the second trace text after a second open, so a later change could rewrite `contract_version` on `evt_source_2` inside `open` once a second row exists and F-10 through F-38 would still pass. The new test reads that version after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 30 passed. When `open` saw more than one row, setting `contract_version` on `evt_source_2` to `rewritten` failed only `second_contract_version_survives_reopen`: `left: Some("rewritten")` versus `right: Some("lh-fauna-two")`, with 29 passed and 1 failed. Restoring `engine/src/lib.rs` printed 30 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second contract version after a second open, not the store time, not the event time, not the session, not the task, not the trace text, not the first row's contract version, not retrieval, and not the sidecar.

### F-40 — Repeat after a second open reports already stored

**Status:** done. Learned: after only `evt_source_1` is stored, dropping the connection, opening the file again, and appending that same event_id returns `AlreadyStored` and leaves `worker started`. When `open` saw at least one row, rebuilding `source_event` without a primary key on `event_id` failed only `repeat_after_reopen_reports_already_stored` (`ON CONFLICT clause does not match any PRIMARY KEY or UNIQUE constraint`, 30 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirty-one tests again. `../mvp/` was not changed. The new test does not store `evt_source_2` and does not read the store time, the event time, the session, the task, the trace text, or the contract version.
**PR:** one.
**Depends on:** F-39 done. Abhishek said next on 2026-11-07. F-28 through F-39 read every stored column after a second open. `first_append_reports_stored_and_repeat_reports_already_stored` returns `AlreadyStored` for `evt_source_1` on the inserting connection. No test appends that id after the connection is dropped.
**Blocks:** any later ingest ticket that treats the repeat rule as true only on the connection that inserted the row.
**Research:** none. The insert already uses `ON CONFLICT(event_id) DO NOTHING`. This ticket drops the connection and appends the same id on the next open. No new library.
**Model:** strongest available — the repeat report is proved on the inserting connection. The reopen tests only read. Rebuilding `source_event` inside `open` without the `event_id` primary key once a row exists would still pass F-10 through F-39, because those tests never append after a second open.
**Confidence:** 0.88 — the column checks are finished, and a projection schema is still unspecified. The next unproved fact on this table is the repeat report after a second open. The file already holds the row. The new fact is that a later open still returns `AlreadyStored` and keeps `worker started`.
**Serves:** PRD FR-1's one-logical-event half for this table only, across a dropped connection. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `first_append_reports_stored_and_repeat_reports_already_stored` appends `evt_source_1` twice on one connection and expects `AlreadyStored` with body `worker started`. `appended_source_event_survives_reopen` drops the connection and reads that body. No test appends `evt_source_1` after that second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, drops that connection, opens the file again, appends `evt_source_1` / `worker started again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, and reads body `worker started`. Do not add a column or a projection. Do not store `evt_source_2`. Do not read the store time, the event time, the session, the task, the trace text, or the contract version.
**Acceptance:** WHEN `evt_source_1` has been stored AND the connection is dropped AND the file is opened again AND `evt_source_1` is appended again THEN `append_source_event` SHALL return `AlreadyStored` AND `read_source_event` SHALL return `worker started`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 31 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees at least one row, rebuild `source_event` without a primary key on `event_id`, copy the rows, and still return the connection. Rerun the Rust tests and confirm only `repeat_after_reopen_reports_already_stored` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 31 passed. An update inside `append_source_event` is not the proof: `first_append_reports_stored_and_repeat_reports_already_stored` would fail too, and that is a different hole. A rewrite of a column inside `open` is not the proof: a reopen read test would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, store `evt_source_2` in the new test, read the store time, the event time, the session, the task, the trace text, or the contract version in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `first_append_reports_stored_and_repeat_reports_already_stored` returns `AlreadyStored` on the inserting connection, and F-10 reads the body after a second open, so a later change could drop the `event_id` primary key inside `open` once a row exists and F-10 through F-39 would still pass. The new test appends that id after the second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 31 passed. When `open` saw at least one row, rebuilding `source_event` without a primary key on `event_id` failed only `repeat_after_reopen_reports_already_stored`: `ON CONFLICT clause does not match any PRIMARY KEY or UNIQUE constraint`, with 30 passed and 1 failed. Restoring `engine/src/lib.rs` printed 31 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the repeat report after a second open, not the store time, not the event time, not the session, not the task, not the trace text, not the contract version, not a second row, not retrieval, and not the sidecar.

### F-41 — Second event repeat after a second open reports already stored

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns `AlreadyStored` and leaves `body two` and `worker started`. The table stays at two rows. When `open` saw more than one row, rebuilding `source_event` without a primary key on `event_id` failed only `repeat_second_event_after_reopen_reports_already_stored` (`ON CONFLICT clause does not match any PRIMARY KEY or UNIQUE constraint`, 31 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirty-two tests again. `../mvp/` was not changed. The new test does not read the store time, the event time, the session, the task, the trace text, or the contract version.
**PR:** one.
**Depends on:** F-40 done. Abhishek said next on 2026-11-07. `repeated_second_event_id_keeps_its_first_body` returns `AlreadyStored` for `evt_source_2` on the inserting connection and leaves `body two` and `worker started`. `repeat_after_reopen_reports_already_stored` returns `AlreadyStored` after a second open only when `evt_source_1` is the only row. No test appends `evt_source_2` after the connection is dropped.
**Blocks:** any later ingest ticket that treats the second id's repeat rule as true only on the connection that inserted it, or only when that id is the only row.
**Research:** none. The insert already uses `ON CONFLICT(event_id) DO NOTHING`. This ticket drops the connection after both rows and appends `evt_source_2` on the next open. No new library.
**Model:** strongest available — the second-id repeat is proved on the inserting connection. The reopen repeat is proved only for a file that holds `evt_source_1` alone. Rebuilding `source_event` inside `open` without the `event_id` primary key once more than one row exists would still pass F-10 through F-40, because those tests never append `evt_source_2` after a second open.
**Confidence:** 0.92 — F-22 already keeps `body two` on the inserting connection, and F-40 already returns `AlreadyStored` after a second open of one row. The file already holds both rows. The new fact is that a later open still returns `AlreadyStored` for `evt_source_2` and keeps both bodies.
**Serves:** PRD FR-1's one-logical-event half for this table only, across a dropped connection, for a second id. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeated_second_event_id_keeps_its_first_body` appends `evt_source_2` twice on one connection and expects `AlreadyStored`, body `body two`, body `worker started`, and 2 rows. `repeat_after_reopen_reports_already_stored` drops the connection after only `evt_source_1` and appends that id again. No test appends `evt_source_2` after a second open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, appends `evt_source_2` / `body two again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, reads body `body two` for `evt_source_2`, reads body `worker started` for `evt_source_1`, and counts 2 rows. Do not add a column or a projection. Do not read the store time, the event time, the session, the task, the trace text, or the contract version.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again AND `evt_source_2` is appended again THEN `append_source_event` SHALL return `AlreadyStored` AND `read_source_event` for `evt_source_2` SHALL return `body two` AND `read_source_event` for `evt_source_1` SHALL return `worker started` AND the table SHALL contain 2 rows.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 32 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, rebuild `source_event` without a primary key on `event_id`, copy the rows, and still return the connection. Rerun the Rust tests and confirm only `repeat_second_event_after_reopen_reports_already_stored` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 32 passed. An update inside `append_source_event` is not the proof: `repeated_second_event_id_keeps_its_first_body` would fail too, and that is a different hole. Rebuilding the table whenever any row exists is not the proof: `repeat_after_reopen_reports_already_stored` would fail too, and that is a different hole. A rewrite of a column inside `open` is not the proof: a reopen read test would fail too, and that is a different hole.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body`, `recorded_at`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, or `contract_version` on a later open, read the store time, the event time, the session, the task, the trace text, or the contract version in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeated_second_event_id_keeps_its_first_body` returns `AlreadyStored` for `evt_source_2` on the inserting connection, and F-40 returns `AlreadyStored` after a second open only when `evt_source_1` is the only row, so a later change could drop the `event_id` primary key inside `open` once a second row exists and F-10 through F-40 would still pass. The new test appends `evt_source_2` after that second open.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 32 passed. When `open` saw more than one row, rebuilding `source_event` without a primary key on `event_id` failed only `repeat_second_event_after_reopen_reports_already_stored`: `ON CONFLICT clause does not match any PRIMARY KEY or UNIQUE constraint`, with 31 passed and 1 failed. Restoring `engine/src/lib.rs` printed 32 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second id's repeat after a second open, not the store time, not the event time, not the session, not the task, not the trace text, not the contract version, not retrieval, and not the sidecar.

### F-42 — Second event envelope survives a repeat after a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns `AlreadyStored` and leaves `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two`. `evt_source_1` keeps `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`. When `open` saw more than one row, marking that connection and then writing those five columns from a zero-change append of `evt_source_2` failed only `repeat_second_event_after_reopen_keeps_its_first_envelope` (`left: Some("2021-06-07T08:09:10Z")` versus `right: Some("2022-03-04T05:06:07Z")`, 32 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirty-three tests again. `../mvp/` was not changed. The new test does not read the store time.
**PR:** one.
**Depends on:** F-41 done. Abhishek said next on 2026-11-07. `repeated_second_event_id_keeps_its_first_envelope` keeps those five fields on the inserting connection. `repeat_second_event_after_reopen_reports_already_stored` appends `evt_source_2` after a second open and reads only the bodies.
**Blocks:** any later ingest ticket that treats the second id's caller envelope as free to rewrite on a repeat after the inserting connection is gone.
**Research:** none. The insert already uses `ON CONFLICT(event_id) DO NOTHING`. This ticket drops the connection after both rows and reads the five caller fields after appending `evt_source_2` on the next open. No new library.
**Model:** strongest available — the second-id envelope is proved on the inserting connection. The reopen repeat is proved only for the bodies. Writing those five columns from a zero-change append of `evt_source_2` only on a connection opened after more than one row already existed would still pass F-10 through F-41.
**Confidence:** 0.92 — F-23 already keeps those five fields on the inserting connection, and F-41 already returns `AlreadyStored` after a second open of both rows. The new fact is that a later open still keeps `evt_source_2`'s first envelope and `evt_source_1`'s five fields.
**Serves:** PRD FR-1's one-logical-event half for this table only, across a dropped connection, for a second id's caller envelope. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeated_second_event_id_keeps_its_first_envelope` appends `evt_source_2` twice on one connection and reads the five fields. `repeat_second_event_after_reopen_reports_already_stored` drops the connection after both rows and reads only the bodies. No test reads the five fields after appending `evt_source_2` on a later open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, drops that connection, opens the file again, appends `evt_source_2` / `body two again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, then reads `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two` for `evt_source_2`, and reads `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1` for `evt_source_1`. Do not add a column or a projection. Do not read the store time.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again AND `evt_source_2` is appended again with event time `2021-06-07T08:09:10Z`, session `ses_repeat`, task `tsk_repeat`, trace text `["trace_repeat"]`, and contract version `lh-fauna-repeat` THEN `append_source_event` SHALL return `AlreadyStored` AND `read_occurred_at`, `read_session_id`, `read_task_id`, `read_trace_ids`, and `read_contract_version` for `evt_source_2` SHALL return `2022-03-04T05:06:07Z`, `ses_source_2`, `tsk_source_2`, `["trace_two"]`, and `lh-fauna-two` AND the same five reads for `evt_source_1` SHALL return `2020-01-02T03:04:05Z`, `ses_source_1`, `tsk_source_1`, `["trace_before","trace_after"]`, and `lh-fauna-0.1`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 33 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, mark that connection, and when a later append of `evt_source_2` changes zero rows, write `occurred_at`, `session_id`, `task_id`, `trace_ids`, and `contract_version` from that call and still return already stored. Rerun the Rust tests and confirm only `repeat_second_event_after_reopen_keeps_its_first_envelope` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 33 passed. An update of those five columns on every zero-change append of `evt_source_2` is not the proof: `repeated_second_event_id_keeps_its_first_envelope` would fail too, and that is a different hole. Rewriting those columns inside `open` whenever more than one row exists is not the proof: `second_occurred_at_survives_reopen` would fail too, and that is a different hole. A body-only check is not the proof: `repeat_second_event_after_reopen_reports_already_stored` would still pass.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite `body` or `recorded_at` on a later open, read the store time in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeated_second_event_id_keeps_its_first_envelope` reads the five fields only on the inserting connection, and F-41 reads only the bodies after a second open, so a later change could write those five columns from a zero-change append of `evt_source_2` only on a connection opened after more than one row existed and F-10 through F-41 would still pass. The new test reads them after that later append.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 33 passed. When `open` saw more than one row, marking that connection and then writing those five columns from a zero-change append of `evt_source_2` failed only `repeat_second_event_after_reopen_keeps_its_first_envelope`: `left: Some("2021-06-07T08:09:10Z")` versus `right: Some("2022-03-04T05:06:07Z")`, with 32 passed and 1 failed. Restoring `engine/src/lib.rs` printed 33 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks the second id's caller envelope after a repeat on a later open, not the store time, not retrieval, and not the sidecar.

### F-43 — Second event store time survives a repeat after a second open

**Status:** done. Learned: after `evt_source_1` and `evt_source_2` are stored, dropping the connection, opening the file again, and appending `evt_source_2` returns `AlreadyStored` and leaves the `recorded_at` SQLite wrote for `evt_source_2`. `evt_source_1` keeps the `recorded_at` from its own first insert. The two store times may share one UTC second. When `open` saw more than one row, marking that connection and then setting `recorded_at` to `rewritten` on a zero-change append of `evt_source_2` failed only `repeat_second_event_after_reopen_keeps_its_first_recorded_at` (`left: Some("rewritten")` versus `right: Some("2026-11-07T03:52:32Z")`, 33 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirty-four tests again. `../mvp/` was not changed. The new test does not read the caller envelope.
**PR:** one.
**Depends on:** F-42 done. Abhishek said next on 2026-11-07. `repeated_second_event_id_keeps_its_first_recorded_at` keeps both store times on the inserting connection. `second_recorded_at_survives_reopen` reads `evt_source_2`'s store time after a second open and does not append again. `repeat_second_event_after_reopen_keeps_its_first_envelope` appends `evt_source_2` after a second open and does not read the store time.
**Blocks:** any later ingest ticket that treats the second id's store time as free to rewrite on a repeat after the inserting connection is gone.
**Research:** none. The insert already uses `ON CONFLICT(event_id) DO NOTHING`, and `recorded_at` stays on the column default. This ticket drops the connection after both rows and reads both store times after appending `evt_source_2` on the next open. No new library.
**Model:** strongest available — the second-id store time is proved on the inserting connection, and a later open is proved only when nothing is appended. Setting `recorded_at` to `rewritten` on a zero-change append of `evt_source_2` only when `open` already saw more than one row would still pass F-10 through F-42.
**Confidence:** 0.92 — F-24 already keeps both store times on the inserting connection, F-34 already reads the second store time after a second open, and F-42 already returns `AlreadyStored` after appending `evt_source_2` on that later open. The new fact is that the later append still leaves both first store times in place. The two times may share one UTC second.
**Serves:** PRD FR-1's one-logical-event half for this table only, across a dropped connection, for a second id's store time. It does not exit D2.
**Files:** `engine/src/lib.rs`, `docs/steps.md`, `PRD.md`, `DECISIONS.md`, `.claude/CLAUDE.md`. `mvp/` and `contract/` are not part of this PR.
**Today:** `repeated_second_event_id_keeps_its_first_recorded_at` appends `evt_source_2` twice on one connection and reads both store times. `second_recorded_at_survives_reopen` drops the connection after both rows and reads `evt_source_2`'s store time without appending. `repeat_second_event_after_reopen_keeps_its_first_envelope` appends `evt_source_2` on a later open and reads the five caller fields. No test reads the store times after appending `evt_source_2` on a later open.
**Change:** Add a test that appends `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1`, expects `Stored`, reads `recorded_at` for `evt_source_1`, appends `evt_source_2` / `body two` / `2022-03-04T05:06:07Z` / `ses_source_2` / `tsk_source_2` / `["trace_two"]` / `lh-fauna-two`, expects `Stored`, reads `recorded_at` for `evt_source_2`, drops that connection, opens the file again, appends `evt_source_2` / `body two again` / `2021-06-07T08:09:10Z` / `ses_repeat` / `tsk_repeat` / `["trace_repeat"]` / `lh-fauna-repeat`, expects `AlreadyStored`, then reads the same `recorded_at` for `evt_source_2` and the same `recorded_at` for `evt_source_1`. Do not require the two store times to differ. Do not add a column or a projection. Do not read the caller envelope in this test.
**Acceptance:** WHEN `evt_source_1` and `evt_source_2` have been stored AND the connection is dropped AND the file is opened again AND `evt_source_2` is appended again with body `body two again` THEN `append_source_event` SHALL return `AlreadyStored` AND `read_recorded_at` for `evt_source_2` SHALL return the store time captured on that row's first insert AND `read_recorded_at` for `evt_source_1` SHALL return the store time captured on that row's first insert.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 34 Rust tests passed and `7 passed` for pytest, both exit 0. After the commit, when `open` sees more than one row, mark that connection, and when a later append of `evt_source_2` changes zero rows, set that row's `recorded_at` to `rewritten` and still return already stored. Rerun the Rust tests and confirm only `repeat_second_event_after_reopen_keeps_its_first_recorded_at` fails. Restore that file with `git checkout -- engine/src/lib.rs` and rerun to 34 passed. An update of `recorded_at` on every zero-change append of `evt_source_2` is not the proof: `repeated_second_event_id_keeps_its_first_recorded_at` would fail too, and that is a different hole. Rewriting `recorded_at` inside `open` whenever more than one row exists is not the proof: `second_recorded_at_survives_reopen` would fail too, and that is a different hole. Copying the first row's store time onto the second row is not the proof: both inserts may share one UTC second, so that copy can leave the captured string unchanged. An envelope-only check is not the proof: `repeat_second_event_after_reopen_keeps_its_first_envelope` would still pass.
**Must not:** edit `mvp/` or `contract/`, add a column, parse `trace_ids`, add a child table or a projection, add SQLx, add retrieval, open a socket, compute an embedding, make a paid or model call, rewrite the caller envelope or `body` on a later open, read the caller envelope in the new test, migrate an older file, or add a GitHub landing README.
**Patch or fix:** Fix — `repeated_second_event_id_keeps_its_first_recorded_at` reads both store times only on the inserting connection, `second_recorded_at_survives_reopen` reads the second store time without appending, and F-42 reads the caller envelope after a second open, so a later change could set `recorded_at` to `rewritten` on a zero-change append of `evt_source_2` only when `open` already saw more than one row and F-10 through F-42 would still pass. The new test reads both store times after that later append.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 34 passed. When `open` saw more than one row, marking that connection and then setting `recorded_at` to `rewritten` on a zero-change append of `evt_source_2` failed only `repeat_second_event_after_reopen_keeps_its_first_recorded_at`: `left: Some("rewritten")` versus `right: Some("2026-11-07T03:52:32Z")`, with 33 passed and 1 failed. Restoring `engine/src/lib.rs` printed 34 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks both store times after a repeat on a later open, not the caller envelope, not retrieval, and not the sidecar.

### F-44 — A repeat does not refresh the store time

**Status:** done. Learned: after `evt_source_1` is stored, setting `recorded_at` to `2000-01-01T00:00:00Z` through the test connection and appending that same id again returns `AlreadyStored` and leaves `2000-01-01T00:00:00Z`. The insert statement was not changed. After the commit, an insert that changed zero rows wrote `recorded_at` from `strftime('%Y-%m-%dT%H:%M:%SZ','now')` and still returned already stored. That failed only `repeat_does_not_refresh_recorded_at` (`left: Some("2026-11-09T12:14:41Z")` versus `right: Some("2000-01-01T00:00:00Z")`, 34 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirty-five tests again. `../mvp/` and `../contract/` were not changed. The new test does not reopen the file and does not store `evt_source_2`.
**PR:** one.
**Depends on:** F-43 done. On 2026-11-07 a review added one line to a scratch copy of `../engine/src/lib.rs`: after an insert that changes zero rows, set that row's `recorded_at` to SQLite's current time and still return `AlreadyStored`. All 34 Rust tests passed (one run). `recorded_at` has one-second resolution and each test finishes inside one second, so the refreshed text equals the captured text. F-43's own break used the sentinel `rewritten`, which no real bug writes.
**Blocks:** F-45 and every later ticket that treats `recorded_at` as the first store time. It also closes the source-event lattice: repeating `evt_source_1` after a second open beside `evt_source_2`, and the store time and caller fields after a reopen-and-repeat of a lone `evt_source_1`, run the same `ON CONFLICT(event_id) DO NOTHING` statement as F-11..F-43 and get no ticket.
**Research:** none.
**Model:** sonnet — one test from this brief.
**Confidence:** 0.90 — the refresh bug was run against the suite and passed it. Setting a known old value first makes the new check independent of timing.
**Serves:** FR-1 for this table; the "Store time" decision in `../DECISIONS.md`.
**Files:** `../engine/src/lib.rs`, `steps.md`, `../DECISIONS.md` (one sentence under "Store time"), `../.claude/CLAUDE.md` (one bullet). `../mvp/` and `../contract/` are not part of this PR.
**Today:** F-13, F-24, F-26, and F-43 capture `recorded_at` and compare it after a repeat within the same second. No test starts from a store time that differs from the current second.
**Change:** add the test `repeat_does_not_refresh_recorded_at`. Open a fresh file. Append `evt_source_1` / `worker started` / `2020-01-02T03:04:05Z` / `ses_source_1` / `tsk_source_1` / `["trace_before","trace_after"]` / `lh-fauna-0.1` and expect `Stored`. Through the test connection run `UPDATE source_event SET recorded_at = '2000-01-01T00:00:00Z' WHERE event_id = 'evt_source_1'`. Append `evt_source_1` again with body `worker started again` and the repeat envelope used by F-40, and expect `AlreadyStored`. Read `recorded_at` and expect `2000-01-01T00:00:00Z`. Do not change `append_source_event`.
**Acceptance:** WHEN `evt_source_1` is stored AND its `recorded_at` is set to `2000-01-01T00:00:00Z` through the test connection AND `evt_source_1` is appended again THEN `append_source_event` SHALL return `AlreadyStored` AND `read_recorded_at` SHALL return `2000-01-01T00:00:00Z`.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
```

Pass means 35 Rust tests passed and `7 passed`, both exit 0. After the commit, add to `append_source_event`, after an insert that changes zero rows, `UPDATE source_event SET recorded_at = strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE event_id = ?1`, and keep returning `AlreadyStored`. Rerun and confirm only `repeat_does_not_refresh_recorded_at` fails. Restore with `git checkout -- engine/src/lib.rs` and rerun to 35 passed.
**Must not:** change the insert statement, add a column, add a sleep, add reopen or second-row variants, edit `../mvp/` or `../contract/`, or add a dependency.
**Patch or fix:** Fix — the store-time proofs at `../engine/src/lib.rs` (F-13, F-24, F-26, F-43) compare values captured inside one second, so a refresh-on-repeat bug passes them. The new test starts from a store time no current clock can produce.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 35 passed. After the commit, writing `recorded_at` from `strftime('%Y-%m-%dT%H:%M:%SZ','now')` on a zero-change insert failed only `repeat_does_not_refresh_recorded_at`: `left: Some("2026-11-09T12:14:41Z")` versus `right: Some("2000-01-01T00:00:00Z")`, with 34 passed and 1 failed. Restoring `engine/src/lib.rs` printed 35 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. This checks a store time no current clock can produce. It does not reopen the file, store a second row, or change the insert.

### F-45 — Source events carry kind, principal, audience, and trust

**Status:** done. Learned: appending `evt_source_1` with kind `lh.observation`, principal `prn_abhishek`, audience `light-harness`, and trust `observed`, then appending that same id with kind `other.kind`, principal `prn_other`, audience `claude-code`, and trust `untrusted`, returns `AlreadyStored` and `read_event_meta` returns `lh.observation`, `prn_abhishek`, `light-harness`, and `observed`. Existing tests build events through one helper that sets kind `test.event`, principal `prn_test`, audience `aud_test`, and trust `Observed`. No existing assertion changed. After the commit, binding `audience` from `principal_id` in the insert failed only `repeat_keeps_first_kind_scope_and_trust` (`left: "prn_abhishek"` versus `right: "light-harness"`, 35 passed and 1 failed). Restoring `engine/src/lib.rs` passed all thirty-six tests again. `../mvp/` and `../contract/` were not changed. Older files are not migrated.
**PR:** one.
**Depends on:** F-44 done; ADR-015.
**Blocks:** F-46 and every intention slice in `intentions-v1.md`; later case 7 scope work in Rust.
**Research:** none.
**Model:** sonnet, high effort — a mechanical signature change across the existing tests plus one new test. Stop and report if any existing assertion would have to change; none should.
**Confidence:** 0.85 — the change is mechanical. The risk is a test helper that hides a field; the break check below catches that.
**Serves:** PRD §6 (every memory carries scope and trust), FR-27 (scope and provenance), ADR-015, `intentions-v1.md` §4.
**Files:** `../engine/src/lib.rs`, `steps.md`, `../DECISIONS.md`, `../PRD.md` (§10 one sentence), `../.claude/CLAUDE.md` (one bullet).
**Today:** `append_source_event` takes eight positional values. The table has no `kind`, `principal_id`, `audience`, or `source_trust`.
**Change:**
- Add `pub enum SourceTrust { Verified, Observed, Untrusted }`, stored as the text `verified`, `observed`, or `untrusted`.
- Add `pub struct NewSourceEvent<'a>` holding `event_id`, `body`, `occurred_at`, `session_id`, `task_id`, `trace_ids`, `contract_version`, `kind`, `principal_id`, `audience`, and `source_trust`.
- Change `append_source_event` to take `&NewSourceEvent`. Keep `ON CONFLICT(event_id) DO NOTHING` and the `AppendReport` result.
- Add four columns in `open`: `kind TEXT NOT NULL`, `principal_id TEXT NOT NULL`, `audience TEXT NOT NULL`, and `source_trust TEXT NOT NULL CHECK (source_trust IN ('verified','observed','untrusted'))`.
- Add `read_event_meta(conn, event_id) -> Option<EventMeta>` returning those four values.
- Existing tests build events through one helper that sets kind `test.event`, principal `prn_test`, audience `aud_test`, and trust `Observed`. Every existing assertion stays as it is.
- Add the test `repeat_keeps_first_kind_scope_and_trust`.
- Files written before this ticket are not migrated.
**Acceptance:** WHEN an event is appended with kind `lh.observation`, principal `prn_abhishek`, audience `light-harness`, and trust `observed` AND the same event_id is appended again with kind `other.kind`, principal `prn_other`, audience `claude-code`, and trust `untrusted` THEN the second append SHALL return `AlreadyStored` AND `read_event_meta` SHALL return `lh.observation`, `prn_abhishek`, `light-harness`, and `observed`.
**Verify:** the same two commands as F-44. Pass means 36 Rust tests passed and `7 passed`. After the commit, bind `audience` from the `principal_id` field in the insert. Rerun and confirm only `repeat_keeps_first_kind_scope_and_trust` fails. Restore and rerun to 36 passed.
**Must not:** change an existing assertion, add a dependency, add an intention table, parse `body` or `trace_ids`, read a clock, add retrieval, migrate older files, or edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — new capability, not a workaround. Source events today cannot carry the scope and trust that PRD §6 requires on every memory; this adds them at the source.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 36 passed. After the commit, binding `audience` from `principal_id` in the insert failed only `repeat_keeps_first_kind_scope_and_trust`: `left: "prn_abhishek"` versus `right: "light-harness"`, with 35 passed and 1 failed. Restoring `engine/src/lib.rs` printed 36 passed again, and `python3 -m pytest contract/ -q` printed `7 passed`. Existing assertions were not changed. This does not add an intention table, parse `body` or `trace_ids`, or migrate older files.

### F-46 — Create an intention and read it back

**Status:** done. Learned: the transaction call is `Connection::unchecked_transaction(&self)` (rusqlite 0.41.1, transaction.rs line 478). It takes `&Connection`, the transaction it returns derefs to `Connection` (line 233) and rolls back when dropped (line 128), so every public signature in this ticket held and nothing was escalated. It fails at run time if the caller already holds a transaction. `intend` with words `Deploy`, `staging`, `deploy` on event `evt_int_1` returns `Created`, and `get_intention` for `prn_abhishek` and `claude-code` returns state `dormant`, words `deploy staging`, and created trust `untrusted`. The same id sent again with words `rollback`, another body, and trust `verified` returns `AlreadyStored` and leaves the record and the stored body unchanged. Six distinct words return `Invalid` and leave no `source_event` and no `intention` row. Reading as `light-harness` or as `prn_other` returns `None`. A time is valid only when `strftime` returns the same text, which refuses `2026-02-30T09:00:00Z`, a space in place of the `T`, a missing seconds field, and `+00:00`. Engine tests are 41 and contract tests are `7 passed`. Existing tests were not changed: the section 19 block check printed `locked-ok`. Registered 2026-11-07; amended 2026-11-09 by `prd/P01-intentions.md`.
**PR:** one.
**Depends on:** F-45 done; ADR-015; `intentions-v1.md` §5, §6, and §9.
**Blocks:** F-52 (create-time guards, planned 2026-11-09), F-47 (word cue), F-48 (due list), F-49 (ack, cancel, and re-arm), F-50 (rebuild).
**Research:** lookup — confirm in the installed rusqlite 0.41.1 source which transaction call fits a `&Connection` or `&mut Connection` signature, and cite that file and line in the PR.
**Model:** sonnet, high effort — the brief fixes the tables, validation, and tests. Escalate to the strongest model if the transaction API forces a different public signature than the one below.
**Confidence:** 0.80 — the rules are fixed by ADR-015 and the spec; this is the first projection table, so the shape is new code, not a copy of an existing pattern.
**Serves:** Success 1, FR-27, FR-1 for intention requests, NFR-5 for the read, ADR-015.
**Files:** `../engine/src/lib.rs`, `steps.md`, `../DECISIONS.md`, `../PRD.md` (§10 one sentence), `../.claude/CLAUDE.md` (one bullet), `intentions-v1.md` (status line only).
**Today:** no intention table, no `intend`, no `get_intention`.
**Change:**
- In `open`, create `intention_spec` and `intention`:
  - `intention_spec` (append-only): `event_id TEXT PRIMARY KEY`, `words TEXT`, `due_at TEXT`, `expires_at TEXT`, `task_scope TEXT`. Checks: exactly one of `words` and `due_at` is set; `expires_at` is null unless `words` is set; `task_scope` is null unless `words` is set.
  - `intention` (projection): `intention_id TEXT PRIMARY KEY`, `principal_id`, `audience`, `task_scope`, `text`, `words`, `due_at`, `expires_at`, `created_trust`, `created_occurred_at`, `state TEXT NOT NULL CHECK (state IN ('dormant','fired','acked','cancelled'))`, and `fired_by_event_id`.
- Add `pub enum IntentionCue<'a> { Words { words: &'a [&'a str], task_scope: Option<&'a str>, expires_at: Option<&'a str> }, DueAt { due_at: &'a str } }`.
- Add `pub fn intend(conn, event: &NewSourceEvent, cue: &IntentionCue) -> Result<IntendReport, IntentionError>` with `IntendReport::{Created, AlreadyStored}` and `IntentionError::{Invalid(&'static str), Sql(rusqlite::Error)}`.
- Validate before any write; on failure return `Invalid` and write nothing:
  - kind is `intention.create`;
  - body is 1–4096 bytes;
  - after lowercasing and removing duplicates (keeping first-seen order), there are 1–5 words, each 1–64 characters, every character a letter or digit (`char::is_alphanumeric`);
  - every time matches `YYYY-MM-DDTHH:MM:SSZ` and survives `strftime('%Y-%m-%dT%H:%M:%SZ', ?)` unchanged.
- In one transaction: append the source event. If it returns `Stored`, insert the `intention_spec` row and the `intention` row with state `dormant`, words joined by single spaces, `created_trust` and `created_occurred_at` taken from the event. If it returns `AlreadyStored`, write nothing else and return `AlreadyStored`.
- Add `pub fn get_intention(conn, principal_id, audience, intention_id) -> Result<Option<IntentionRecord>, rusqlite::Error>` returning every `intention` column, or `None` when no intention with that id belongs to that principal and audience.
- Tests:
  - `intend_stores_a_dormant_word_intention`: words `Deploy`, `staging`, `deploy`; trust `Untrusted`.
  - `repeat_intend_changes_nothing`: the same event_id with words `rollback`.
  - `six_words_store_nothing`.
  - `intend_stores_a_time_intention`: `due_at` `2026-11-10T09:00:00Z`.
  - `other_pair_cannot_read_intention`: after `evt_int_1` is created for `prn_abhishek` and `claude-code`, reading it as `prn_abhishek` and `light-harness` returns `None`, and reading it as `prn_other` and `claude-code` returns `None`.
**Acceptance:**
- WHEN `intend` is called with event_id `evt_int_1`, kind `intention.create`, body `run the migration check`, principal `prn_abhishek`, audience `claude-code`, trust `untrusted`, and words `Deploy`, `staging`, `deploy` THEN it SHALL return `Created` AND `get_intention("prn_abhishek", "claude-code", "evt_int_1")` SHALL return state `dormant`, words `deploy staging`, created trust `untrusted`, principal `prn_abhishek`, and audience `claude-code`.
- WHEN `evt_int_1` is sent again with words `rollback` THEN it SHALL return `AlreadyStored` AND the record SHALL be unchanged.
- WHEN a request has six distinct words THEN it SHALL return `Invalid` AND no `source_event` and no `intention` row SHALL exist for its event_id.
- WHEN `evt_int_1` is read with audience `light-harness` or with principal `prn_other` THEN `get_intention` SHALL return `None`.
**Verify:** the same two commands as F-44. Pass means 41 Rust tests passed and `7 passed`. After the commit, make three separate breaks, restoring between them:
1. On `AlreadyStored`, update `intention.words` from the new call. Confirm only `repeat_intend_changes_nothing` fails.
2. Raise the word limit to six. Confirm only `six_words_store_nothing` fails.
3. Drop the audience condition from the `get_intention` query. Confirm only `other_pair_cannot_read_intention` fails.

Restore and rerun to 41 passed.
**Must not:** match events (F-47), list due intentions (F-48), accept ack or cancel (F-49), add a rebuild (F-50), read a clock, add a dependency (no serde), add embeddings or any model call, write intention fields from free text, or edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — new capability, not a workaround. FR-27 has no store in the Rust engine; this adds the first projection with provenance written only from source events.
**Confidence after:** 0.85 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 41 passed and `python3 -m pytest contract/ -q` printed `7 passed`; clippy printed no warning. After the commit, three breaks each failed exactly one test, 40 passed and 1 failed: updating `intention.words` on `AlreadyStored` failed `repeat_intend_changes_nothing` (`words: Some("rollback")` against `Some("deploy staging")`); a word limit of six failed `six_words_store_nothing`; dropping the audience condition from the `get_intention` query failed `other_pair_cannot_read_intention` (`Some(...)` against `None`; the parameter was kept as `?3 IS NOT NULL`, because removing the condition and leaving three bound values makes SQLite reject every call and fail many tests). Restoring printed 41 passed. **Gap:** the five tests do not pin eight rules. Twelve hand-made mutants, not cargo-mutants (not installed), had four caught (repeats kept, no lowercase, hard-coded trust, no commit) and eight survive: no kind check, no body size check, a non-alphanumeric word allowed, no 64-character limit, an empty word list allowed, a time check that always passes, `expires_at` dropped, and `task_scope` dropped. A throwaway probe test, not committed, ran each of those rules plus the 4096-byte, 64-character and leap-day edges, and all behaved correctly today and wrote nothing on `Invalid`. The suite is fixed at 41 by this ticket's Verify line, so the missing tests need their own test-only step before F-52. This does not match events, fire, list due items, accept ack or cancel, add a cap or duplicate guard, add an outcome table, or rebuild. **Left open because the spec is silent (found by `/code-review`, medium):** an `event_id` already used by a non-intention event, or by another pair's event, returns `AlreadyStored` and creates no intention, so the caller sees a success that never fires; and `task_scope` is not validated, so an empty string is stored. Both need an owner or reviewer decision, not a guess; F-52 (outcomes and refusals) is the likely place.

### F-54 — Pin the eight create checks F-46 left untested

**Status:** done. Learned: all eight tests passed on their first run (49 Rust tests), so no expected message was mistyped and every rule behaved as F-46's probe said. Each of the eight breaks failed only its own test (`48 passed; 1 failed`). `/code-review` found that the body-size and word-length tests used only ASCII, so a switch between bytes and characters would pass; each now has one two-byte-character case. The new words (`deploy`, `staging`, `stag-ing`, `zzz…`) and bodies are not on F-52's common-word list, so F-52 does not have to touch these tests. One helper, `assert_nothing_stored`, was added next to them; it is not a test, so the count is 49. rustfmt is not installed in this toolchain, so formatting was not checked. Registered 2026-11-09 from memo O-008 and the PR #53 senior review. The id came from a scan, not from reading this file: every local and remote branch, every worktree including uncommitted files, every open and closed PR, and the project memo were searched for `F-<number>`, and the highest was F-53.
**PR:** one.
**Depends on:** F-46 done (PR #53, `c282988`).
**Blocks:** F-52, which rewrites `check_words` and must not silently break these rules.
**Research:** none.
**Model:** sonnet, high effort — tests only, from this brief.
**Senior review:** not required — no production line changes, and each new test is proved by its own break below.
**Confidence:** 0.92 — every rule exists in `intend` today (`../engine/src/lib.rs` lines 695–740, `check_words` 639–662, `check_time` 666–681), and a throwaway probe during F-46 ran each one and saw it hold. The risk is only a mistyped expected message, which the first run shows.
**Serves:** FR-27; `intentions-v1.md` §5 and §6; `prd/P00-foundation.md` rule 7 (malformed is not stored, and the error names the field).
**Files:** `../engine/src/lib.rs` (tests only, at the end of `mod tests`), `steps.md`, `../.claude/CLAUDE.md` (one bullet).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {` — every existing test stays byte for byte. New tests go at the end of the block, just before its closing `}`.
**Today:** 41 Rust tests. The five F-46 intention tests do not pin eight rules: of twelve hand-made mutants, eight survived (the F-46 **Confidence after** line lists them).
**Change:** add eight tests at the end of `mod tests`, using the existing helpers `create_event` and `intention_path`. Each case uses its own event_id. For every `Invalid` case, assert the exact message with `matches!(result, Err(IntentionError::Invalid("<message>")))`, assert `read_source_event` returns `None` for that event_id, and assert `get_intention(&conn, "prn_abhishek", "claude-code", <id>)` returns `None`. Build an event with another kind by struct update: `NewSourceEvent { kind: "lh.observation", ..create_event(...) }`.
1. `intend_refuses_another_kind` — `evt_kind`, kind `lh.observation`, words `deploy`, `staging` → `Invalid("kind: must be intention.create")`.
2. `intend_checks_body_size` — words `deploy`. Body `""` (`evt_body_0`) → `Invalid("body: must be 1 to 4096 bytes")`. Body of 4097 `x` (`evt_body_4097`) → the same. Body of 4096 `x` (`evt_body_4096`) → `Created`.
3. `intend_refuses_a_word_with_a_symbol` — `evt_symbol`, words `deploy`, `stag-ing` → `Invalid("words: each word must be 1 to 64 letters or digits")`.
4. `intend_checks_word_length` — one word of 65 `z` (`evt_len_65`) → the message in case 3. One word of 64 `z` (`evt_len_64`) → `Created`, and `get_intention` returns that word in `words`.
5. `intend_refuses_no_words` — words `[]` (`evt_words_none`) → `Invalid("words: give 1 to 5 distinct words")`. Words `[""]` (`evt_words_empty`) → the message in case 3.
6. `intend_refuses_an_impossible_time` — `DueAt { due_at: "2026-02-30T09:00:00Z" }` (`evt_due_bad`) → `Invalid("due_at: must be a UTC time like 2026-11-10T09:00:00Z")`. Words `deploy` with `expires_at: Some("2026-11-10 09:00:00Z")` (`evt_expiry_bad`) → `Invalid("expires_at: must be a UTC time like 2026-11-10T09:00:00Z")`.
7. `intend_stores_expires_at` — `evt_expiry`, words `deploy`, `expires_at: Some("2026-11-17T09:00:00Z")` → `Created`. `get_intention` returns `expires_at` `Some("2026-11-17T09:00:00Z")`.
8. `intend_stores_task_scope` — `evt_task`, words `deploy`, `task_scope: Some("tsk_deploy")` → `Created`. `get_intention` returns `task_scope` `Some("tsk_deploy")`.
**Acceptance:**
- WHEN `intend` gets kind `lh.observation`, an empty or 4097-byte body, a word with a symbol, a 65-character word, no words, an empty word, the time `2026-02-30T09:00:00Z`, or the expiry `2026-11-10 09:00:00Z` THEN it SHALL return `Invalid` with the message that names that field AND store no source event and no intention.
- WHEN `intend` gets a 4096-byte body or a 64-character word THEN it SHALL return `Created`.
- WHEN `intend` gets `expires_at` `2026-11-17T09:00:00Z` or `task_scope` `tsk_deploy` THEN `get_intention` SHALL return that value.
**Verify:** the same two commands as F-44. Pass means 49 Rust tests passed and `7 passed`, and the section 19 block check against `origin/main` prints `locked-ok`. The eight tests pass on their first run, because they pin today's behaviour and this step adds no code. After the commit, make eight breaks, restoring with `git checkout -- engine/src/lib.rs` between them. Each must fail only its own test, with 48 passed and 1 failed:
1. delete the kind check in `intend` → only `intend_refuses_another_kind`;
2. delete the body size check → only `intend_checks_body_size`;
3. delete `|| !lower.chars().all(char::is_alphanumeric)` → only `intend_refuses_a_word_with_a_symbol`;
4. delete `|| length > INTENTION_WORD_MAX_CHARS` → only `intend_checks_word_length`;
5. delete `kept.is_empty() ||` → only `intend_refuses_no_words`;
6. make `check_time` return `Ok(())` as its first line → only `intend_refuses_an_impossible_time`;
7. bind `None::<&str>` in place of `checked.expires_at` in the `intention` insert → only `intend_stores_expires_at`;
8. bind `None::<&str>` in place of `checked.task_scope` in the `intention` insert → only `intend_stores_task_scope`.

Restore and rerun to 49 passed.
**Must not:** change any line outside `mod tests`, edit or reorder an existing test, change a message, fix the cost of `check_words` (F-52 does), add a dependency, or edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — closes the gap in F-46's **Confidence after** line: eight create rules had no test that fails when the rule is removed.
**Confidence after:** 0.95 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 49 passed and `python3 -m pytest contract/ -q` printed `7 passed`; clippy printed no issues; the section 19 block check printed `locked-ok` and the diff to `engine/src/lib.rs` is 269 added lines and none removed. After the commit, the eight breaks each failed exactly the one named test with `48 passed; 1 failed`, and restoring left no diff. `/code-review` (medium) gave six findings. **Fixed**, because the acceptance says "byte" and "character": the body and word-length tests now each have a two-byte-character case, proved by two more breaks that each failed only their own test (count body characters instead of bytes; count word bytes instead of characters). **Wrong:** it said the 5-word cap has no test; deleting `kept.len() > INTENTION_MAX_WORDS` fails only F-46's `six_words_store_nothing`. **Left open (P3, memo O-012):** the symbol test uses only a hyphen, so narrowing `is_alphanumeric` to letters only would pass; `due_at` and `expires_at` are each tested with one kind of bad time, not both; the new tests, like F-46's, delete their temp database only when they pass. Also open: rustfmt was not run (not installed), and the repo has no CI.

### F-52 — Malformed creates store nothing

**Status:** done. Learned: before the code the seven tests did not compile (`CommonWord`, `COMMON_WORDS`, and `AppendError` did not exist); after it all seven passed on the first run, 56 Rust tests in all. Each of the seven breaks failed only its own test (`55 passed; 1 failed`). The planner's scratch run saw 41 tests; main has 49 after F-54, and all 49 old tests passed without an edit, so no F-46 or F-54 test had to change. None of the words in those tests is on the common-word list. The list in source and the licence notice were checked by script against the live Snowball files on 2026-11-09: the file is 4556 bytes with the same sha256, the 124 letter-or-digit entries match in file order, and the notice matches the licence page word for word (230 words). `Option::is_some_and` raised no clippy warning. The word check now ends at the sixth distinct word (break 7 proves the order), which is the fix for review P6; the time for 20,000 words was not measured again. rustfmt is not installed, so formatting was not checked. Filled 2026-11-09 from `prd/P01-intentions.md` §9, memo O-009, and the PR #53 senior review. P01 first planned F-52 as "create-time guards and the outcome table". At filling it was split along `prd/P00-foundation.md` rule 7. Requests that are malformed store nothing: F-52. Policy refusals that are stored (duplicate, cap, and the `intention_outcome` table): F-55, planned in `prd/P01-intentions.md` §9.
**PR:** one.
**Depends on:** F-54 done.
**Blocks:** F-55; F-47 (word matching runs inside `append_source_event`, and spec §5 condition 1 relies on `intention.` events arriving only through intention calls).
**Research:** lookup — done by the planner on 2026-11-09; nothing is left for the builder.
- Source: the Snowball English stop list, https://snowballstem.org/algorithms/english/stop.txt (read live 2026-11-09: 4556 bytes, sha256 `06b8b14bbe6f6e0b64c0830813819416d96a71bec1655668d83b3e602a651db6`, 174 entries). The same file is `algorithms/english/stop.txt` in github.com/snowballstem/snowball-website (last changed 2025-03-03, commit `ce80856`).
- Licence: 3-clause BSD, https://snowballstem.org/license.html (read live 2026-11-09), "Copyright (c) 2001, Dr Martin Porter, Copyright (c) 2002, Richard Boulton." The Apache Software Foundation lists BSD 3-clause in Category A, which Apache-2.0 works may include (https://www.apache.org/legal/resolved.html, read live 2026-11-09). The engine is Apache-2.0 (`../engine/Cargo.toml` line 6).
- Notice in source: condition 1 needs the notice kept in source, so it goes in a comment above the list.
- Notice in binaries: condition 2 needs the notice in a binary's documentation. No FAUNA binary is distributed yet, so this is logged for P10 in the memo, not built here.
**Model:** sonnet, high effort — the brief fixes every rule, message, test, and break.
**Senior review:** required — it changes what the write path accepts: `append_source_event` refuses a kind, and `intend` refuses an event_id held by another pair. It also brings third-party text in under a licence. Opus 5.5, in a fresh session, reads the PR before merge.
**Confidence:** 0.88 — every rule and message is fixed here, and the code it touches was read (`../engine/src/lib.rs` lines 337–366, 544–561, 593–602, 639–662, 695–777). On 2026-11-09 the planner applied changes 5–7 to a scratch copy, which was not committed. With the new `AppendError` type, the prefix refusal, and the ownership rule in place, all 41 existing tests compiled and passed. The new tests and the word-list rewrite were not run.
**Serves:** FR-1, FR-27, NFR-5; `prd/P00-foundation.md` rules 5 and 7; `intentions-v1.md` §5, §6, and §12 C; ADR-015 addendum.
**Files:** `../engine/src/lib.rs`, `steps.md`, `../.claude/CLAUDE.md` (one bullet), `intentions-v1.md` (status line only), `prd/P01-intentions.md` (§9 state column only).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`, which includes F-54's eight tests.
**Today:** 49 Rust tests after F-54.
- `intend` accepts any focal word, including `the`.
- `task_scope` is stored unchecked: `Some("")` and a 1,000,000-byte value are both stored (review P3). Under spec §5 condition 3, `Some("")` matches only events with an empty `task_id`, so the reminder may never fire.
- When the append reports `AlreadyStored`, `intend` returns `AlreadyStored` (`../engine/src/lib.rs` line 743), whatever the stored event is. Three cases reach this: another pair's create (review P1); a same-pair `lh.observation` (P2); and a bare `intention.create` written by `append_source_event` (P2b). In each case no intention exists for the caller, but the caller hears success.
- `append_source_event` accepts kinds that start with `intention.`.
- `check_words` reads every word before counting. In a release build, 20,000 words take 318 ms to come back `Invalid` (review P6).
**Change:**
1. **Common-word list.** Add `const COMMON_WORDS: &[&str]` holding these 124 words in this order: the entries of the Snowball list that are only letters or digits, in file order. Its 50 contractions (`i'm` … `how's`) are left out because a focal word cannot contain an apostrophe (spec §5).

   ```
   i me my myself we our ours ourselves you your yours yourself yourselves he him his himself she her hers herself it its itself they them their theirs themselves what which who whom this that these those am is are was were be been being have has had having do does did doing would should could ought cannot a an the and but if or because as until while of at by for with about against between into through during before after above below to from up down in out on off over under again further then once here there when where why how all any both each few more most other some such no nor not only own same so than too very
   ```

   Directly above the list, add a comment holding five things:
   - the source URL;
   - the date read, 2026-11-09;
   - the sha256 above;
   - "the 50 contractions are left out";
   - the full 3-clause BSD notice copied from https://snowballstem.org/license.html: both copyright lines, the three conditions, and the disclaimer.
2. Add `IntentionError::CommonWord(&'static str)`. It holds the list entry that matched. Its doc comment: a focal word is on the common-word list, and nothing was stored.
3. **Rewrite `check_words` as one pass over the words in the order given.** For each word:
   1. Lowercase it.
   2. If it is empty, over 64 characters, or has a character that is not a letter or digit, return `Invalid("words: each word must be 1 to 64 letters or digits")`.
   3. If it is in `COMMON_WORDS`, return `CommonWord(<that entry>)`.
   4. If it is new and five distinct words are already kept, return `Invalid("words: give 1 to 5 distinct words")` at once.
   5. Otherwise keep it if it is new.

   After the loop, if no word was kept, return `Invalid("words: give 1 to 5 distinct words")`. Otherwise return the kept words joined by single spaces, as today.
4. **`task_scope`.** Add `const INTENTION_TASK_SCOPE_MAX_BYTES: usize = 256;`. In `intend`, for a `Words` cue whose `task_scope` is `Some(s)`, return `Invalid("task_scope: must be 1 to 256 bytes")` unless `s` is 1 to 256 bytes. Check it before the transaction, after the words and `expires_at`. Nothing else about `task_scope` is checked or changed, because spec §5 condition 3 compares it exactly with `task_id`.
5. **Split the insert out of `append_source_event`.** Move today's statement, unchanged, into a private `fn insert_source_event(conn: &Connection, event: &NewSourceEvent<'_>) -> Result<AppendReport, rusqlite::Error>`.
6. **Refuse the reserved prefix.** Add `#[derive(Debug)] pub enum AppendError { Invalid(&'static str), Sql(rusqlite::Error) }` and `impl From<rusqlite::Error> for AppendError`. `append_source_event` now returns `Result<AppendReport, AppendError>`. When `event.kind.starts_with("intention.")`, it returns `Invalid("kind: the intention. prefix is reserved for intention calls")` and writes nothing. Otherwise it calls `insert_source_event`. The match is case-sensitive, because the spec names the prefix exactly.
7. **The caller must own the event_id.** In `intend`, inside the transaction, call `insert_source_event`, not `append_source_event`. When it returns `AlreadyStored`, read the stored row with `read_event_meta(&tx, event.event_id)`. Return `Ok(IntendReport::AlreadyStored)` only when that row's kind is `intention.create` and its principal and audience equal the request's. Otherwise, including `None`, return `Err(IntentionError::Invalid("event_id: already used"))`. Nothing is written, and the dropped transaction rolls back. Use `Option::is_some_and` for the comparison: clippy warns on `map_or(false, ...)`, as it did in the scratch copy.
8. Update the doc comments of `append_source_event`, `intend`, `IntendReport`, and `IntentionError` to say the above.
9. **Tests.** Add seven, at the end of `mod tests`. A test that needs `AppendError` or `COMMON_WORDS` imports it with a `use super::...;` inside its own body (section 19).
   - `common_focal_word_stores_nothing` — `evt_common`, words `deploy`, `The` → `Err(IntentionError::CommonWord("the"))`; no source event; no intention.
   - `common_word_list_is_the_snowball_list` — `COMMON_WORDS` has 124 entries, the first is `i`, the last is `very`, no two are equal, and every entry is non-empty and all ASCII lowercase letters.
   - `task_scope_must_be_1_to_256_bytes` — words `deploy`.
     - `Some("")` (`evt_scope_0`) → `Invalid("task_scope: must be 1 to 256 bytes")`, nothing stored.
     - 257 `t` (`evt_scope_257`) → the same, nothing stored.
     - 256 `t` (`evt_scope_256`) → `Created`, and `get_intention` returns that `task_scope`.
   - `another_pairs_event_id_is_refused`
     - `intend` `evt_x` as principal `prn_other`, audience `light-harness`, body `check the logs`, words `deploy` → `Created`.
     - `intend` `evt_x` from `create_event` (`prn_abhishek`, `claude-code`), words `rollback` → `Invalid("event_id: already used")`.
     - `get_intention("prn_abhishek", "claude-code", "evt_x")` → `None`.
     - `get_intention("prn_other", "light-harness", "evt_x")` still returns words `deploy` and text `check the logs`.
   - `event_id_of_another_kind_is_refused`
     - `append_source_event` `evt_y` with kind `lh.observation`, principal `prn_abhishek`, audience `claude-code` → `Stored`.
     - `intend` `evt_y`, words `deploy` → `Invalid("event_id: already used")`.
     - `get_intention` → `None`, and `read_event_meta` still says `lh.observation`.
   - `append_refuses_reserved_kind`
     - `append_source_event` with `create_event("evt_raw", "raw create", SourceTrust::Observed)` (kind `intention.create`) → `Err(AppendError::Invalid(_))`, and `read_source_event` → `None`.
     - Then `intend` `evt_raw`, words `deploy` → `Created`, because the id was never taken.
   - `sixth_distinct_word_stops_the_check` — words `alpha`, `bravo`, `charlie`, `delta`, `echo`, `foxtrot`, `stag-ing` → `Invalid("words: give 1 to 5 distinct words")`. Today the seventh word's symbol is reported first, so this test fails before the change.
**Acceptance:**
- WHEN `intend` gets words `deploy`, `The` THEN it SHALL return `CommonWord("the")` AND store no source event and no intention.
- WHEN `task_scope` is empty or 257 bytes THEN `intend` SHALL return `Invalid("task_scope: must be 1 to 256 bytes")` AND store nothing; WHEN it is 256 bytes THEN `intend` SHALL return `Created`.
- WHEN `evt_x` is already a create of `prn_other` and `light-harness` AND `prn_abhishek` and `claude-code` send a create with `evt_x` THEN `intend` SHALL return `Invalid("event_id: already used")` AND the `prn_other` intention SHALL be unchanged AND `prn_abhishek` SHALL read `None`.
- WHEN `evt_y` is stored as `lh.observation` of the same pair AND a create uses `evt_y` THEN `intend` SHALL return `Invalid("event_id: already used")` AND no intention SHALL exist for `evt_y`.
- WHEN `append_source_event` gets kind `intention.create` THEN it SHALL return `AppendError::Invalid` AND store nothing.
- WHEN a sixth distinct word is reached THEN `intend` SHALL return `Invalid("words: give 1 to 5 distinct words")` without checking later words.
- WHEN a pair repeats its own create THEN `intend` SHALL still return `AlreadyStored` (the locked test `repeat_intend_changes_nothing`).
**Verify:** the same two commands as F-44, plus `cargo clippy --manifest-path engine/Cargo.toml --quiet`. Pass means:
- 56 Rust tests passed and `7 passed`;
- clippy prints no warning;
- the section 19 block check against `origin/main` prints `locked-ok`.

Write the seven tests first. They fail, or do not compile, until the code exists. After the commit, make seven breaks, restoring with `git checkout -- engine/src/lib.rs` between them. Each must fail only its own test, with 55 passed and 1 failed:
1. delete the `COMMON_WORDS` check in `check_words` → only `common_focal_word_stores_nothing`;
2. delete `"very"` from `COMMON_WORDS` → only `common_word_list_is_the_snowball_list`;
3. delete the `task_scope` check → only `task_scope_must_be_1_to_256_bytes`;
4. in the `AlreadyStored` branch, drop the principal and audience comparison and keep the kind comparison → only `another_pairs_event_id_is_refused`;
5. drop the kind comparison and keep the principal and audience comparison → only `event_id_of_another_kind_is_refused`;
6. delete the prefix check in `append_source_event` → only `append_refuses_reserved_kind`;
7. move the five-word check back to after the loop → only `sixth_distinct_word_stops_the_check`.

Restore and rerun to 56 passed.
**Must not:**
- add the outcome table, the duplicate check, or the cap (F-55);
- match events (F-47);
- change the `source_event` insert statement or any table;
- change an existing message;
- trim, lowercase, or otherwise normalise `task_scope`;
- add a dependency or read a clock;
- expose `read_source_event` or `read_event_meta` any further (memo O-010; P10 owns the adapter). Calling `read_event_meta` inside `intend` is fine;
- add a NOTICE file (no binary is distributed);
- edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — removes the three causes in memo O-009 and adds the owner's common-word rule (ADR-015 addendum C):
- `intend` treated any stored event_id as its own repeat (`../engine/src/lib.rs` line 743);
- `task_scope` passed through unchecked (line 724);
- the reserved prefix was not enforced at `append_source_event` (line 337).
**Confidence after:** 0.92 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 56 passed (49 old, 7 new) and `python3 -m pytest contract/ -q` printed `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet` printed nothing; the section 19 block check printed `locked-ok`, and the diff to `engine/src/lib.rs` adds 357 lines and removes 10, all of them production lines outside `mod tests`. After the commit, the seven breaks each failed exactly the one named test with `55 passed; 1 failed`, and restoring left no diff. `/code-review` (medium) gave eight findings; none was fixed. **Rules the ticket fixed (not defects of the build):** a same-pair repeat with another payload returns `AlreadyStored` (acceptance bullet 7 and the locked test `repeat_intend_changes_nothing`); the prefix match is case-sensitive (Change 6); the guard sits in `append_source_event` and a table CHECK is barred (Must not: change any table); the check order is fixed (Change 3); the notice sits in source (Change 1). **Dropped:** the linear scan over 124 entries is not a cost worth a change. **Logged as memo O-013 (P2):** `task_scope` content other than length is unchecked (Change 4 bars normalising it); the list is the Snowball list only, so words such as `will` or `just` are accepted; a future writer that calls the private insert skips the prefix guard. Not run: rustfmt (not installed), a new timing of 20,000 words, and any CI (the repo has none). Confidence is not higher because the senior review has not read the PR: the open edge is that a taken `event_id` is visible to any caller as `Invalid("event_id: already used")`, which O-009 decided and which relies on adapters using unguessable ids.

### F-55 — Duplicate and cap refusals are stored with their outcome

**Status:** done. Learned: before the code the seven tests did not compile (10 errors, all of them the missing `IntentionRefusal` and `IntendReport::Refused`); after it all seven passed on the first run, 63 Rust tests in all (about half a second). All 56 old tests passed without an edit, so `IntendReport` losing `Copy` broke nothing. Breaks 1–10 each failed only the one named test (`62 passed; 1 failed`), and break 11 failed exactly the three named tests (`60 passed; 3 failed`). Clippy printed nothing. The diff to `../engine/src/lib.rs` adds 145 production lines and removes 11, and adds 315 lines inside `mod tests`. rustfmt is not installed, so formatting was not checked by a tool; the code follows the brief's snippets. The planner's choices are unchanged. Filled 2026-11-10 after F-52 merged (PR #56, `0236bac`), from `prd/P01-intentions.md` §9, `intentions-v1.md` §6 and §12 B, ADR-016, and `prd/P00-foundation.md` rules 7 and 8. The planner applied exactly this change and these seven tests to a scratch copy of `0236bac`, which was not committed. All 56 existing tests compiled and passed without an edit, the seven new tests passed (63 in all, 1.5 seconds), clippy printed nothing, and each break in **Verify** failed exactly the tests it names. Choices the spec does not make are marked *(planner)*; they are open to owner objection.
**PR:** one.
**Depends on:** F-52 done (PR #56, `0236bac`).
**Blocks:** F-56 (it adds tests at the end of the same `mod tests`, so it goes next); F-53; F-47; F-49 (it adds the ack, cancel, and re-arm reasons and the 7-day half of the duplicate rule to this table); F-50 (rebuild replays these rows).
**Research:** none. Every rule is in the spec, ADR-016, and P00; the planner's scratch run compiled every rusqlite call used below.
**Model:** sonnet, high effort — the brief fixes the table, the order of the checks, every message, test, and break.
**Senior review:** required — it adds a table (`intention_outcome`, the shape of stored data), and it stores requests that policy refuses. Opus 5.5, in a fresh session, reads the PR before merge.
**Confidence:** 0.90 — the scratch run above. Not higher because the owner has not seen the *(planner)* choices.
**Serves:** FR-1, FR-27, NFR-6; `prd/P00-foundation.md` rules 7, 8, and 9; ADR-016; `intentions-v1.md` §6 and §12 B; ADR-015 addendum B.
**Files:** `../engine/src/lib.rs`, `steps.md`, `../.claude/CLAUDE.md` (one bullet), `intentions-v1.md` (status line and §10 only), `prd/P01-intentions.md` (§9 state column only).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`, which includes the F-54 and F-52 tests.
**Today:** 56 Rust tests after F-52.
- `intend` creates every well-formed request. Ten identical reminders give ten intentions, and a pair has no limit.
- No table records why a request was or was not taken, so a later rebuild (F-50) would have to decide again under whatever policy holds then (ADR-016).
- `IntendReport` has only `Created` and `AlreadyStored`, and derives `Copy` (`../engine/src/lib.rs` lines 613–623). `intend` is lines 814–912; its repeat branch is lines 869–880.
**Change:**
1. **Table.** In `open`, after `intention`, add:

   ```sql
   CREATE TABLE IF NOT EXISTS intention_outcome (
       event_id TEXT PRIMARY KEY,
       outcome TEXT NOT NULL CHECK (outcome IN ('accepted','refused')),
       reason TEXT,
       existing_intention_id TEXT,
       CHECK ((outcome = 'accepted') = (reason IS NULL)),
       CHECK ((reason IS 'duplicate') = (existing_intention_id IS NOT NULL))
   );
   ```

   Nothing in this step updates or deletes a row. `reason` has no list of allowed values, so F-49 can add its reasons without a schema change *(planner)*.
2. **Types.** `IntendReport` gains `Refused(IntentionRefusal)` and derives `Debug, Clone, PartialEq, Eq`. It loses `Copy`, because a refusal holds a `String`; the scratch run showed no existing test needs `Copy`. Add `const INTENTION_ACTIVE_CAP: i64 = 200;` next to the other limits, and:

   ```rust
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub enum IntentionRefusal {
       Duplicate { existing: String },
       OverCap,
   }
   ```

3. **Policy check.** Add a private `fn policy_refusal(conn: &Connection, event: &NewSourceEvent<'_>, checked: &CheckedCue<'_>) -> Result<Option<IntentionRefusal>, rusqlite::Error>`. It runs two checks, in this order, and returns `None` when neither refuses. The duplicate comes first, so a request that is both names the existing intention *(planner)*.
   1. **Duplicate.** Read `intention_id, text, words, task_scope, due_at` from `intention` `WHERE principal_id = ?1 AND audience = ?2 AND state IN ('dormant','fired') ORDER BY intention_id`. The first row where all four of these hold is the duplicate, and the check returns `Duplicate { existing: <its intention_id> }`:
      - its `text` and the request's body are equal after `str::trim` and then `to_lowercase` on both;
      - its `words` and the request's checked words, each split at single spaces into a list and sorted, are equal (both `None` for a time cue), so the order of the words does not matter;
      - its `task_scope` equals the request's (`None` equals `None`);
      - its `due_at` equals the request's (`None` equals `None`).

      `expires_at` is not compared, because spec §12 B names only the words, `task_scope`, and `due_at` *(planner)*.
   2. **Cap.** `SELECT COUNT(*) FROM intention WHERE principal_id = ?1 AND audience = ?2 AND state IN ('dormant','fired')`. When the count is 200 or more, return `OverCap`.
4. **`intend`, a new request.** After the `intention_spec` insert, call `policy_refusal(&tx, event, &checked)`.
   - `Some(refusal)`: insert into `intention_outcome` the `event_id`, `'refused'`, the reason (`'duplicate'` with `existing_intention_id`, or `'over_cap'` with `NULL`); commit; return `Ok(IntendReport::Refused(refusal))`. The source event and the `intention_spec` row stay, so the attempt is auditable, and no `intention` row is written (P00 rule 7).
   - `None`: insert the `intention` row as today, then insert `event_id`, `'accepted'` into `intention_outcome`; commit; return `Created`.
5. **`intend`, a repeat of its own create.** Where the F-52 ownership check passes, call a private `fn read_refusal(conn: &Connection, event_id: &str) -> Result<Option<IntentionRefusal>, rusqlite::Error>`. It runs `SELECT reason, existing_intention_id FROM intention_outcome WHERE event_id = ?1 AND outcome = 'refused'` with `.optional()`, and maps `("duplicate", Some(id))` to `Duplicate { existing: id }` and any other row to `OverCap`. Return `Refused(<it>)` when it is `Some`, and `AlreadyStored` when it is `None`: an accepted create, or one stored before this step. Nothing is written either way. *(planner: a caller that retries after a lost reply hears the first answer, not a success for a reminder that does not exist, for the same reason as F-52's ownership rule.)*
6. Update the doc comments of `IntendReport`, `IntentionRefusal`, and `intend` to say the above. The last line of `intend`'s comment no longer says it does not check a cap or duplicate.
7. **Tests.** Add seven at the end of `mod tests`, with three helpers next to them. The helpers are not tests:
   - `read_outcome(conn, event_id) -> Option<(String, Option<String>, Option<String>)>` reads `outcome, reason, existing_intention_id`, importing `rusqlite::OptionalExtension` inside its body;
   - `word_cue(words) -> IntentionCue` has no `task_scope` and no `expires_at`;
   - `fill_to_cap(conn)` creates `evt_cap_0` … `evt_cap_199` for `prn_abhishek` and `claude-code` with body `check the queue` and the one word `w0` … `w199`, and asserts `Created` each time.

   A test that names `IntentionRefusal` imports it with `use super::IntentionRefusal;` inside its body. Each test builds its events with `create_event`, uses its own `intention_path` name, and deletes its file at the end.
   1. `accepted_create_records_its_outcome` — `evt_ok`, body `run the migration check`, words `deploy`, `staging` → `Created`; `read_outcome` → `("accepted", None, None)`.
   2. `duplicate_create_is_refused_and_stored` — `evt_dup_a` (`run the migration check`; `deploy`, `staging`) → `Created`. Then `evt_dup_b` with body `  Run the Migration check ` (two spaces before, one after), trust `Untrusted`, and words `Staging`, `deploy` → `Refused(Duplicate { existing: "evt_dup_a" })`. Then:
      - `read_source_event` for `evt_dup_b` returns that body exactly as sent;
      - `intention_spec.words` for `evt_dup_b` is `staging deploy` (read with a direct query);
      - `get_intention` for `evt_dup_b` → `None`;
      - `read_outcome` → `("refused", Some("duplicate"), Some("evt_dup_a"))`.
   3. `near_duplicates_are_created` — after `evt_near_a` (`run the migration check`; `deploy`, `staging`), each of these returns `Created`:
      - the same with `task_scope` `tsk_deploy` (`evt_near_scope`);
      - body `check the logs` (`evt_near_text`);
      - the one word `deploy` (`evt_near_words`);
      - the same request from principal `prn_other` and audience `light-harness` (`evt_near_pair`).
   4. `duplicate_time_intention_is_refused` — `evt_time_a`, `call the vendor back`, `due_at` `2026-11-10T09:00:00Z` → `Created`; `evt_time_b`, the same → `Refused(Duplicate { existing: "evt_time_a" })`; `evt_time_c`, the same with `2026-11-11T09:00:00Z` → `Created`.
   5. `create_over_the_cap_is_refused_and_stored` — `fill_to_cap`. Then `evt_cap_over`, `check the queue`, word `overflow` → `Refused(OverCap)`; `read_source_event` returns `check the queue`; `get_intention` → `None`; `read_outcome` → `("refused", Some("over_cap"), None)`. Then `evt_cap_other`, the same body and word, from `prn_other` and `light-harness` → `Created`.
   6. `duplicate_is_named_before_the_cap` — `fill_to_cap`; then `evt_cap_again`, `check the queue`, word `w0` → `Refused(Duplicate { existing: "evt_cap_0" })`.
   7. `repeat_of_refused_create_returns_its_refusal` — `evt_rep_a` (`run the migration check`; `deploy`, `staging`) → `Created`; `evt_rep_b`, the same → `Refused(Duplicate { existing: "evt_rep_a" })`; `evt_rep_b` again with the one word `rollback` → that same `Refused`; `get_intention` for `evt_rep_b` → `None`.
**Acceptance:**
- WHEN a create is accepted THEN `intention_outcome` SHALL hold `accepted` for its event_id.
- WHEN an active intention of the same pair has the same text after trimming and lowercasing, the same word set in any order, the same `task_scope`, and the same `due_at` THEN `intend` SHALL return `Refused(Duplicate)` naming that intention AND SHALL store the source event, its `intention_spec` row, and an outcome `refused`, `duplicate`, with that id AND SHALL write no intention.
- WHEN only the `task_scope`, the text, the word set, the `due_at`, or the pair differs THEN `intend` SHALL return `Created`.
- WHEN a pair already has 200 active intentions THEN a create that is not a duplicate SHALL return `Refused(OverCap)` AND be stored with an outcome `refused`, `over_cap` AND another pair's create SHALL still return `Created`.
- WHEN a create is both a duplicate and over the cap THEN `intend` SHALL return `Duplicate`.
- WHEN a pair repeats a refused create THEN `intend` SHALL return the recorded refusal AND write nothing; WHEN it repeats an accepted create THEN `intend` SHALL still return `AlreadyStored` (the locked test `repeat_intend_changes_nothing`).
**Verify:** the same two commands as F-44, plus `cargo clippy --manifest-path engine/Cargo.toml --quiet`. Pass means:
- 63 Rust tests passed and `7 passed`;
- clippy prints no warning;
- the section 19 block check against `origin/main` prints `locked-ok`.

Write the seven tests first. They do not compile until `IntentionRefusal` exists. After the commit, make eleven breaks, restoring with `git checkout -- engine/src/lib.rs` between them. Breaks 1–10 must each fail only the named test, with 62 passed and 1 failed:
1. delete the `accepted` outcome insert → only `accepted_create_records_its_outcome`;
2. do not sort the two word lists before comparing → only `duplicate_create_is_refused_and_stored`;
3. compare the bodies without `trim` and `to_lowercase` → only `duplicate_create_is_refused_and_stored`;
4. drop the `task_scope` comparison → only `near_duplicates_are_created`;
5. in the duplicate query, replace `principal_id = ?1 AND audience = ?2` with `?1 IS NOT NULL AND ?2 IS NOT NULL` → only `near_duplicates_are_created`;
6. drop the `due_at` comparison → only `duplicate_time_intention_is_refused`;
7. delete the cap check → only `create_over_the_cap_is_refused_and_stored`;
8. run a copy of the cap check before the duplicate scan → only `duplicate_is_named_before_the_cap`;
9. make break 5's replacement in the count query instead → only `create_over_the_cap_is_refused_and_stored`;
10. on a repeat of the pair's own create, return `AlreadyStored` without calling `read_refusal` → only `repeat_of_refused_create_returns_its_refusal` (the compiler warns that `read_refusal` is unused; that is expected).

Break 11: on a refusal, return without `tx.commit()`. Exactly three tests fail (60 passed, 3 failed): `duplicate_create_is_refused_and_stored`, `create_over_the_cap_is_refused_and_stored`, and `repeat_of_refused_create_returns_its_refusal`, because each relies on the refused request being stored. No other test may fail.

Restore and rerun to 63 passed.
**Must not:**
- apply the 7-day window to acknowledged or cancelled intentions (F-49; neither state can be reached yet);
- add ack, cancel, or re-arm, or their outcome reasons (F-49);
- match events or add `intention_word` (F-47), or add `seq` (F-53);
- change `source_event`, `intention_spec`, `intention`, or any existing message;
- make the cap or the duplicate rule a setting (spec §12 B: a setting comes when a consumer needs another number, and recorded outcomes keep history right when it changes);
- add an index, a dependency, or a clock read;
- make `read_refusal` or any outcome read public (memo O-010);
- edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — builds the owner's duplicate and cap rules (ADR-015 addendum B) and the outcome record ADR-016 requires. No workaround.
**Confidence after:** 0.92 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 63 passed (56 old, 7 new) and `python3 -m pytest contract/ -q` printed `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet` printed nothing; the section 19 block check printed `locked-ok`. After the commit, breaks 1–10 each failed exactly the one named test with `62 passed; 1 failed`, break 11 failed exactly the three named tests with `60 passed; 3 failed`, and restoring left no diff. `/code-review` (medium) found no defect in how the rules are implemented and gave five findings. **Fixed:** the `open` doc comment now names `intention_outcome`. **Already true of the branch:** the review read only the first commit, which had no docs; the docs are in the second. **Rules the ticket fixed (not defects of the build):** a repeat of a refused create returns the recorded refusal without comparing the new body or words (Change 5 and test 7); `read_refusal` maps every refusal that is not a duplicate to `OverCap` (Change 5); the duplicate scan and the count are two queries over the pair's active rows (Change 3). **Logged as memo O-015 (P2):** the second of those, because F-49 adds reasons to this table and must make `read_refusal` name its own; and the first, for F-50. Not run: rustfmt (not installed) and any CI (the repo has none). Confidence is not higher because the senior review has not read the PR, and the *(planner)* choices (duplicate before cap, `expires_at` not compared, a repeat hears the first answer) are still open to owner objection.

### F-56 — Contraction pieces are common words

**Status:** done. Learned: before the production code the three tests did not compile (2 errors, both the missing `CONTRACTION_PIECES`); after it all three passed on the first run, 66 Rust tests in all (about half a second), and `7 passed` on the contract tests. All 63 old tests passed without an edit. Breaks 1–3 each failed only the one named test (`65 passed; 1 failed`), and restoring left no diff. Clippy printed nothing. The diff to `../engine/src/lib.rs` adds 16 production lines and removes 2, and adds 62 lines inside `mod tests`. rustfmt is not installed, so formatting was not checked by a tool; the code follows the brief's snippets. The planner's list, order, and tests were used as written. Registered and filled 2026-11-10 from memo O-014 and decision D-055: the PR #56 senior review found the gap, and the owner chose option (a). The id came from a scan of every local and remote branch, every worktree, every PR title and body, and the project memo; the highest was F-55. The planner applied this change and the three tests below to the same scratch copy as F-55, after F-55's change: 66 tests passed, and each break below failed only its own test.
**PR:** one.
**Depends on:** F-55 done. It needs nothing from F-55's code, but both add tests at the end of the same `mod tests`, so they go one at a time, and the counts below assume F-55's 63.
**Blocks:** F-47, where matching starts.
**Research:** lookup — done by the planner on 2026-11-10. https://snowballstem.org/algorithms/english/stop.txt, read live: 4556 bytes, sha256 `06b8b14bbe6f6e0b64c0830813819416d96a71bec1655668d83b3e602a651db6`, the same file F-52 used. Its 50 contractions, split at every character that is not a letter or digit, give 25 pieces that are not among the 124 words of `COMMON_WORDS`. A script derived them; they are listed in Change 1.
**Model:** sonnet, high effort — the brief fixes the list, the tests, and the breaks.
**Senior review:** not required — it refuses 25 more focal words through the existing `CommonWord` path. It changes no access rule, table, secret handling, deletion, or yardstick, and the third test checks the list against all 50 Snowball contractions.
**Confidence:** 0.95 — the scratch run above, and the list was derived by script from the live file.
**Serves:** FR-27; `intentions-v1.md` §5; ADR-015 addendum C and its 2026-11-10 addendum; memo D-055.
**Files:** `../engine/src/lib.rs`, `steps.md`, `../.claude/CLAUDE.md` (one bullet), `intentions-v1.md` (status line and §10 only), `prd/P01-intentions.md` (§9 state column only).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`, which includes F-55's tests. `common_word_list_is_the_snowball_list` stays as it is, so `COMMON_WORDS` keeps its 124 entries, and the pieces go in a list of their own.
**Today:** 63 Rust tests after F-55. `intend` accepts `s`, `t`, `ll`, `don`, and the 21 other pieces below as focal words. Spec §5 splits `it's` into `it` and `s`, so once F-47 matches events, a reminder on `s` would fire on almost every event of its pair.
**Change:**
1. Directly below `COMMON_WORDS`, add `const CONTRACTION_PIECES: &[&str]` holding these 25 entries in this order (the order in which each first appears in the Snowball file):

   ```
   m re s ve d ll isn t aren wasn weren hasn haven hadn doesn don didn won wouldn shan shouldn can couldn mustn let
   ```

   Directly above it, add a comment saying three things:
   - these words are FAUNA's own addition (owner decision 2026-11-10, memo D-055), not part of the Snowball list;
   - they are the pieces of Snowball's 50 left-out contractions, split as spec §5 splits event text, that are not already in `COMMON_WORDS`;
   - `can`, `won`, and `let` are also ordinary words, and are refused on purpose.
2. In `check_words`, right after the `COMMON_WORDS` check, return `CommonWord(<that entry>)` when the lowercased word is in `CONTRACTION_PIECES`. Update `check_words`'s doc comment to name both lists.
3. **Tests.** Add three at the end of `mod tests`. A test that needs `COMMON_WORDS` or `CONTRACTION_PIECES` imports it with a `use super::...;` inside its own body.
   - `contraction_piece_stores_nothing` — `evt_piece`, body `remind me`, words `deploy`, `S` → `Err(IntentionError::CommonWord("s"))`; then `assert_nothing_stored(&conn, "evt_piece")`.
   - `contraction_pieces_are_fauna_list` — 25 entries, the first `m` and the last `let`; each is non-empty and all ASCII lowercase letters, appears once, and is not in `COMMON_WORDS`.
   - `every_snowball_contraction_splits_into_listed_words` — a const inside the test holds the 50 contractions in file order, and the test asserts there are 50:

     ```
     i'm you're he's she's it's we're they're i've you've we've they've i'd you'd he'd she'd we'd they'd i'll you'll he'll she'll we'll they'll isn't aren't wasn't weren't hasn't haven't hadn't doesn't don't didn't won't wouldn't shan't shouldn't can't couldn't mustn't let's that's who's what's here's there's when's where's why's how's
     ```

     Split each at every character that is not alphanumeric (`split(|c: char| !c.is_alphanumeric())`). Every non-empty piece must be in `COMMON_WORDS` or `CONTRACTION_PIECES`, and the failure message names the piece and its contraction. This is the "always" property, checked over all 50.
**Acceptance:**
- WHEN `intend` gets words `deploy`, `S` THEN it SHALL return `CommonWord("s")` AND store no source event and no intention.
- WHEN any of the 50 Snowball contractions is split as spec §5 splits event text THEN every piece SHALL be in `COMMON_WORDS` or `CONTRACTION_PIECES`.
- WHEN the locked test `common_word_list_is_the_snowball_list` runs THEN it SHALL still pass with 124 entries.
**Verify:** the same two commands as F-44, plus `cargo clippy --manifest-path engine/Cargo.toml --quiet`. Pass means:
- 66 Rust tests passed and `7 passed`;
- clippy prints no warning;
- the section 19 block check against `origin/main` prints `locked-ok`.

Write the three tests first. They do not compile until `CONTRACTION_PIECES` exists. After the commit, make three breaks, restoring with `git checkout -- engine/src/lib.rs` between them. Each must fail only the named test, with 65 passed and 1 failed:
1. delete the `CONTRACTION_PIECES` check in `check_words` → only `contraction_piece_stores_nothing`;
2. add `"the"` after `"let"` → only `contraction_pieces_are_fauna_list`;
3. change `"don"` to `"dont"` → only `every_snowball_contraction_splits_into_listed_words`.

Restore and rerun to 66 passed.
**Must not:** change `COMMON_WORDS` or its comment; change the `CommonWord` variant or any message; refuse any word beyond these 25; add a dependency; edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — closes memo O-014. Spec §5's own split turns 25 contraction pieces into focal words that would fire on nearly every prose event.
**Confidence after:** 0.95 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 66 passed (63 old, 3 new) and `python3 -m pytest contract/ -q` printed `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet` printed nothing; the section 19 block check printed `locked-ok`. After the commit, the three breaks each failed exactly the one named test with `65 passed; 1 failed`, and restoring left no diff. `/code-review` (medium) gave five findings; none was fixed. **Rules the ticket fixed (not defects of the build):** `can`, `won`, and `let` are refused on purpose (Change 1 and memo D-055); the F-52 ticket and its `.claude/CLAUDE.md` bullet still say 124, which was true for F-52, and the new F-56 bullet gives the 149; the first and last entries and the count of 25 are pinned (Change 3); the scan is a second linear pass and the `CommonWord` variant is not touched (Must not). **Logged as memo O-018 (P2):** the third test splits the contractions with an inline rule because no event-text splitter exists yet, so F-47 must run the 50 contractions through its own splitter; and the doc comment on `IntentionError::CommonWord` still says "common-word list" although the entry can now come from `CONTRACTION_PIECES`. Not run: rustfmt (not installed), cargo-mutants (not installed), and any CI (the repo has none). Confidence is not higher because the third test cannot see the real splitter until F-47 writes it.

### F-57 — Pin five duplicate and cap test gaps F-55 left

**Status:** done. Learned: the seven tests passed on the first run, as the ticket said they would, because the code was already right: 73 Rust tests in all (about 0.9 seconds) and `7 passed` on the contract tests. All 66 old tests passed without an edit. Breaks 1–14 each failed only the one named test (`72 passed; 1 failed`), and restoring left no diff and 73 passed again. Clippy printed nothing, also with `--all-targets`. The diff to `../engine/src/lib.rs` adds 265 lines, all inside `mod tests`, and removes none; no production line changed. rustfmt is not installed, so formatting was not checked by a tool; the helper and the tests are the planner's, as written. Registered and filled 2026-11-10 from memo O-016: the PR #58 senior review found that 12 of 14 hand mutants of F-55's code passed all 63 tests of that time, although probes showed the code right at each point. The id came from a scan of every local and remote branch, every worktree, every PR title and body, and the project memo; the highest was F-56. The planner applied exactly this helper and these seven tests to a scratch copy of `da5b5ba`, which was not committed. All 66 existing tests passed, the seven new ones passed (73 in all, about 1.3 seconds), clippy printed nothing (also with `--all-targets`), and each break in **Verify** failed only its named test with `72 passed; 1 failed`.
**PR:** one.
**Depends on:** F-56 done (PR #59, `da5b5ba`).
**Blocks:** F-58, which uses this step's `set_state` helper and adds its tests after these, so its counts assume 73.
**Research:** none. The gaps and their mutants are in memo O-016; the scratch run checked every test and break.
**Model:** sonnet, high effort — the brief gives the helper, every test value, and every break.
**Senior review:** not required — tests only: no production line changes, and each test is proved by its own break, as for F-54.
**Confidence:** 0.95 — the scratch run above.
**Serves:** FR-27; `intentions-v1.md` §12 B; ADR-015 addendum B; `prd/P01-intentions.md` rule 7; memo O-016.
**Files:** `../engine/src/lib.rs` (tests only, at the end of `mod tests`), `steps.md`, `../.claude/CLAUDE.md` (one bullet), `intentions-v1.md` (status line and §10 only), `prd/P01-intentions.md` (§9 lead sentence and state column only).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`, which includes the F-55 and F-56 tests.
**Today:** 66 Rust tests after F-56. `policy_refusal` (`../engine/src/lib.rs` lines 837–893) runs F-55's duplicate scan and cap count. `intend`'s repeat branch (from line 998) checks that the stored event is this pair's own create before it reads a recorded refusal. The code is right at five points that no test would notice breaking:
1. Both queries filter on `principal_id = ?1 AND audience = ?2`, and no test varies one half of the pair alone. Dropping one half passes all 66 tests. A `light-harness` create would then be refused as a duplicate of a `claude-code` intention, and be told that intention's id.
2. No test replays a refused create's `event_id` from another pair. Reading the recorded refusal before the ownership check passes all 66, and would tell pair B pair A's intention id.
3. No test pins which states the scan and the count read. Only `dormant` rows exist today, so `state = 'dormant'`, or no state filter at all, passes.
4. No test gives `expires_at`, so comparing it in the duplicate scan passes.
5. Every test stores an already trimmed, lowercased, sorted request first, so normalising only the incoming request passes.
**Change:** tests only. No production line changes.
1. **Helper.** At the end of `mod tests`, add this helper. It is not a test:

   ```rust
       /// Not a test. Sets `intention_id`'s state directly, because no call can
       /// fire, acknowledge, or cancel yet (F-47, F-49). A `fired` row also gets
       /// `fired_by_event_id` `evt_trigger`, as a real fire records one.
       fn set_state(conn: &rusqlite::Connection, intention_id: &str, state: &str) {
           let fired_by = (state == "fired").then_some("evt_trigger");
           let changed = conn
               .execute(
                   "UPDATE intention SET state = ?1, fired_by_event_id = ?2
                    WHERE intention_id = ?3",
                   (state, fired_by, intention_id),
               )
               .expect("set state");
           assert_eq!(changed, 1, "no intention {intention_id}");
       }
   ```

   A later step that ties a state to another column (a `CHECK`, say) keeps the rows this helper writes valid, or changes these tests as its own step (section 19).
2. **Tests.** Add seven after the helper. Each uses F-55's helpers (`create_event`, `word_cue`, `fill_to_cap`, `read_outcome`), has its own `intention_path` name, and deletes its file at the end. A test that names `IntentionRefusal` imports it with `use super::IntentionRefusal;` inside its body. Unless a line says otherwise, a request is `create_event(<id>, <body>, SourceTrust::Observed)`: principal `prn_abhishek`, audience `claude-code`, `occurred_at` `2026-11-09T10:00:00Z`. "The migration request" means body `run the migration check` with `word_cue(&["deploy", "staging"])`. To change one field, use `NewSourceEvent { audience: "light-harness", ..create_event(...) }`, as `near_duplicates_are_created` does.
   1. `duplicate_needs_the_same_principal_and_audience` (gap 1). `evt_half_a`, the migration request → `Created`. `evt_half_audience`, the migration request with only `audience: "light-harness"` changed → `Created`. `evt_half_principal`, the migration request with only `principal_id: "prn_other"` changed → `Created`.
   2. `cap_counts_only_the_same_principal_and_audience` (gap 1). `fill_to_cap`. Then `evt_cap_audience`, body `check the queue`, `word_cue(&["overflow"])`, with only `audience: "light-harness"` changed → `Created`. Then `evt_cap_principal`, the same with only `principal_id: "prn_other"` changed → `Created`.
   3. `another_pair_cannot_replay_a_refused_create` (gap 2). `evt_rr_a`, the migration request → `Created`. `evt_rr_b`, the migration request → `Refused(Duplicate { existing: "evt_rr_a" })`. Then `evt_rr_b` again, the migration request from `prn_other` and `light-harness` → `Err(IntentionError::Invalid("event_id: already used"))`, checked with `matches!`. `read_outcome` for `evt_rr_b` is still `("refused", Some("duplicate"), Some("evt_rr_a"))`.
   4. `fired_intention_blocks_a_duplicate` (gap 3). `evt_fired_a`, the migration request → `Created`. `set_state(&conn, "evt_fired_a", "fired")`. `evt_fired_b`, the migration request → `Refused(Duplicate { existing: "evt_fired_a" })`.
   5. `cap_counts_fired_but_not_acked_or_cancelled` (gap 3). `fill_to_cap`. `set_state` `evt_cap_0` to `fired`; `evt_cap_over`, body `check the queue`, word `overflow` → `Refused(OverCap)`. `set_state` `evt_cap_1` to `acked`; `evt_cap_after_ack`, `check the queue`, word `spare` → `Created`. `set_state` `evt_cap_2` to `cancelled`; `evt_cap_after_cancel`, `check the queue`, word `extra` → `Created`.
   6. `expires_at_is_not_compared` (gap 4). `evt_exp_a`, the migration body and words with `expires_at` `2026-12-01T00:00:00Z` → `Created`. `evt_exp_b`, the same with `expires_at` `2026-12-31T00:00:00Z` → `Refused(Duplicate { existing: "evt_exp_a" })`. `evt_exp_c`, the migration request with no `expires_at` → the same refusal. Both expiry times are after the request's `occurred_at`, so this test stays true after F-58, which skips only a reminder that has already expired.
   7. `stored_side_is_normalised_too` (gap 5). `evt_norm_a`, body `  Run the Migration check ` (two spaces before, one after), words `Staging`, `deploy` → `Created`. Then `evt_norm_b`, the migration request → `Refused(Duplicate { existing: "evt_norm_a" })`.

   How acknowledged and cancelled intentions take part in the duplicate scan is not pinned here, because F-49 adds the 7-day window for them *(planner)*.
**Acceptance:**
- WHEN only the audience, or only the principal, of an otherwise identical create differs THEN `intend` SHALL return `Created`, both against a duplicate and at the cap.
- WHEN another pair sends the `event_id` of a refused create THEN `intend` SHALL return `Invalid("event_id: already used")` AND SHALL NOT name the existing intention.
- WHEN an identical intention is `fired` THEN a create SHALL be refused as its duplicate; a `fired` intention SHALL count toward the cap, and `acked` and `cancelled` ones SHALL NOT.
- WHEN only `expires_at` differs and neither time has passed THEN the create SHALL be refused as a duplicate.
- WHEN the stored intention's text and words differ from the new request's only in case, outer spaces, or word order THEN the create SHALL be refused as a duplicate.
**Verify:** the same two commands as F-44, plus `cargo clippy --manifest-path engine/Cargo.toml --quiet`. Pass means:
- 73 Rust tests passed and `7 passed`;
- clippy prints no warning;
- the section 19 block check against `origin/main` prints `locked-ok`;
- `git diff origin/main -- engine/src/lib.rs` adds lines only after `mod tests {` and removes none.

The seven tests pass as soon as they are written, because the code is already right; the breaks are the proof. After the commit, make fourteen breaks in production code, restoring with `git checkout -- engine/src/lib.rs` between them. Each must fail only the named test, with 72 passed and 1 failed:
1. in the duplicate query, replace `audience = ?2` with `?2 IS NOT NULL` → only `duplicate_needs_the_same_principal_and_audience`;
2. in the duplicate query, replace `principal_id = ?1` with `?1 IS NOT NULL` → only that same test;
3. make break 1's replacement in the count query instead → only `cap_counts_only_the_same_principal_and_audience`;
4. make break 2's replacement in the count query instead → only that same test;
5. in `intend`, right after `if insert_source_event(&tx, event)? == AppendReport::AlreadyStored {`, add `if let Some(refusal) = read_refusal(&tx, event.event_id)? { return Ok(IntendReport::Refused(refusal)); }`, so the refusal is read before the ownership check → only `another_pair_cannot_replay_a_refused_create`;
6. in the duplicate query, `state IN ('dormant','fired')` becomes `state = 'dormant'` → only `fired_intention_blocks_a_duplicate`;
7. the same in the count query → only `cap_counts_fired_but_not_acked_or_cancelled`;
8. delete ` AND state IN ('dormant','fired')` from the count query → only that same test;
9. the count query's list becomes `('dormant','fired','acked')` → only that same test;
10. the count query's list becomes `('dormant','fired','cancelled')` → only that same test;
11. select `expires_at` as a sixth column in the duplicate query, and add `&& row.get::<_, Option<String>>(5)?.as_deref() == checked.expires_at` after the `due_at` comparison → only `expires_at_is_not_compared`;
12. on the stored side only, `text.trim().to_lowercase()` becomes `text.to_lowercase()` → only `stored_side_is_normalised_too`;
13. on the stored side only, it becomes `text.trim()` → only that same test;
14. on the stored side only, `words.as_deref().map(sorted_words)` becomes `words.as_deref().map(|w| w.split(' ').collect::<Vec<_>>())` → only that same test.

Restore and rerun to 73 passed.
**Must not:** change any production line; edit, skip, or delete an existing test; pin how acknowledged or cancelled intentions take part in the duplicate scan (F-49); add a dependency; edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — closes memo O-016. Each of its five gaps gets a test that fails when its guard is broken.
**Confidence after:** 0.93 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 73 passed (66 old, 7 new) and `python3 -m pytest contract/ -q` printed `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet` printed nothing (also with `--all-targets`); the section 19 block check printed `locked-ok`; the diff to `../engine/src/lib.rs` removes no line and adds none before `mod tests {`. After the commit, the 14 breaks each failed exactly the one named test with `72 passed; 1 failed`, and restoring left no diff and 73 passed. `/code-review` (medium) gave seven findings; none was fixed. **Logged as memo O-021 (P2):** `another_pair_cannot_replay_a_refused_create` changes the principal and the audience together, so a mutant that compares only one half in the ownership check (`intend`'s repeat branch, from line 998) still passes, although the code compares both. A later test-only step adds two replays that change one half each, with two breaks. It is not here because F-58's counts assume exactly 73 tests and this ticket fixed the test's contents. **Known and in the ticket (not defects of the build):** `set_state` clears `fired_by_event_id` for `acked` and `cancelled` rows, which a real acknowledgement would keep (Change 1 says a later step that ties a state to another column keeps these rows valid or changes the tests as its own step); acked and cancelled rows are not pinned in the duplicate scan (F-49 adds the 7-day window); both `expires_at` times in test 6 are after the request's `occurred_at` on purpose; temp database files are removed only when a test passes, as in every older test in this module; the seven tests repeat their set-up lines as the ticket lays them out. Not run: rustfmt (not installed), cargo-mutants (not installed), and any CI (the repo has none). Confidence is not higher because O-021's half-pair gap in the replay test is open.

### F-58 — An expired reminder no longer blocks its renewal

**Status:** done. Learned: the tests behaved as the ticket said. Before the production change `76 passed; 3 failed`, and the three that failed were `expired_reminder_does_not_block_its_renewal`, `reminder_expiring_at_the_request_time_does_not_block`, and `expired_reminder_still_counts_toward_the_cap`; after it 79 Rust tests passed (about 2.1 seconds) and `7 passed` on the contract tests. All 73 old tests passed without an edit. Breaks 1–6 each failed exactly the tests the ticket names (`78 passed; 1 failed`, or `76 passed; 3 failed` for breaks 2 and 5), and restoring left no diff and 79 passed again. Clippy printed nothing, also with `--all-targets`, and the section 19 block check printed `locked-ok`. The diff to `../engine/src/lib.rs` adds 213 lines inside `mod tests` and removes none; the production change adds 27 lines and removes 5 (doc comments and the one `SELECT` line). rustfmt is not installed, so formatting was not checked by a tool; the tests and the change are the planner's, as written. `/code-review` (medium) gave seven findings; none was fixed (see **Confidence after**). Registered and filled 2026-11-10 from memo O-019. On memo O-017 item 6, Abhishek chose option (a) (decision D-056): a reminder that has expired should not block a new one, and it still counts toward the cap. This planner PR updated the spec first: `intentions-v1.md` §5 and §12 B, ADR-015's addendum of 2026-11-10, and `prd/P01-intentions.md` rules 7 and 10. The id came from the same scan as F-57. The planner applied exactly this change and these six tests to the scratch copy, after F-57's tests. Before the production change, exactly three of the new tests failed (`76 passed; 3 failed`: the two renewal tests and the cap test). After it, 79 passed (about 1.7 seconds), clippy printed nothing (also with `--all-targets`), and each break in **Verify** failed exactly the tests it names. Choices the decision does not make are marked *(planner)*; they are open to owner objection. Senior review (Opus 5.5, fresh subagent) approved head `6772be7` with no blocking finding and five non-blocking ones (memo O-022); at Abhishek's word the builder fixed all five on the same branch. Commit `ace900c` adds three tests, tests only: `live_renewal_blocks_a_second_renewal` (finding 1), `request_time_one_character_off_the_form_skips_nothing` (finding 2), and `duplicate_names_the_lowest_of_two_live_matches` (finding 5). Commit `97680a4` changes two doc comments (findings 3 and 4). After them: 82 Rust tests pass, `7 passed` on the contract tests, clippy prints nothing (also `--all-targets`), `locked-ok`. Five more breaks, each failing only the named new test (81 passed; 1 failed): `continue` to `break`; the `strftime` check replaced by a length-and-`Z` check; the form check made case-blind; the form check made to trim; `ORDER BY intention_id DESC`. Restoring left no diff. The second read (Opus 5.5, fresh subagent) approved head `0d15c6c` with no blocking finding and three non-blocking ones (memo O-023); at Abhishek's word the builder fixed all three on the same branch. Commit `fddc294` adds two tests, tests only: `duplicate_names_the_lowest_id_even_when_a_higher_one_was_stored_first` (the `ORDER BY` gap) and `request_time_in_the_form_but_not_a_real_date_skips_nothing` (the real-date gap, with `2026-11-31T10:00:00Z`, `2027-02-30T10:00:00Z`, and `2026-13-01T10:00:00Z`). Commit `bacfdba` rewords two doc comments and `.claude/CLAUDE.md` to say a real UTC date is needed. This docs commit sets the **Verify** counts to 84. After them: 84 Rust tests pass, `7 passed` on the contract tests, clippy prints nothing (also `--all-targets`), `locked-ok`. Two more breaks, each failing only its new test (83 passed; 1 failed): `ORDER BY intention_id` removed; the `strftime` check replaced by a check of the exact shape alone. Restoring left no diff. The third read (Opus 5.5, fresh subagent) approved head `dd04f76` with no blocking finding and one non-blocking one (memo O-024): the `2026-02-30T10:00:00Z` case is before the old expiry `2026-11-05`, so it could not catch the exact-shape mutant on its own. At Abhishek's word the builder fixed it in commit `4fdcebf`, a test input only: the case is now `2027-02-30T10:00:00Z`. With only that case left in the loop, the exact-shape mutant fails the test (83 passed; 1 failed); restoring left no diff. After it: 84 Rust tests pass, `7 passed` on the contract tests, clippy prints nothing (also `--all-targets`), `locked-ok`. The approvals on `6772be7`, `0d15c6c` and `dd04f76` do not cover the new head: a fresh reviewer must read it before merge.
**PR:** one.
**Depends on:** F-57 done. It adds `set_state`, and the counts below assume its 73 tests.
**Blocks:** nothing in code. F-53's ticket is filled after this step merges, so its test counts are exact.
**Research:** none. The rule is decision D-056. The way a time is checked is `check_time`'s (`../engine/src/lib.rs` lines 818–835), and the scratch run used it.
**Model:** sonnet, high effort — the brief gives every line of the change, the tests, and the breaks.
**Senior review:** required — it changes what the write path accepts: a create that F-55 refuses as a duplicate is now stored as an intention. Opus 5.5, in a fresh session, reads the PR before merge.
**Confidence:** 0.88 — the scratch run above. Not higher because two *(planner)* choices are open to owner objection: a fired reminder past its `expires_at` still blocks, and a request time in any other form skips nothing.
**Serves:** FR-27; `intentions-v1.md` §5 (Expiry) and §12 B; ADR-015 addendum of 2026-11-10 (owner answer on memo O-017 item 6); `prd/P01-intentions.md` rules 7 and 10; memo D-056.
**Files:** `../engine/src/lib.rs`, `steps.md`, `../.claude/CLAUDE.md` (one bullet), `intentions-v1.md` (status line and §10 only), `prd/P01-intentions.md` (§9 lead sentence and state column only).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`, which includes F-57's tests. F-57's `expires_at_is_not_compared` must still pass; its expiry times are after the request's `occurred_at`.
**Today:** 73 Rust tests after F-57. `policy_refusal` (`../engine/src/lib.rs` lines 837–893; F-57 does not move them) scans the pair's `dormant` and `fired` intentions for a duplicate and never reads `expires_at`. Spec §5 keeps a word intention `dormant` after its `expires_at` passes (expired without its cue) until a trusted ack. So the same reminder sent again with a new expiry is refused as a duplicate of the expired one. Nothing is lost, but the agent cannot renew its reminder.
**Change:**
1. **Request time.** In `policy_refusal`, right after `let wanted_words = ...;`, read the request's own time the way `check_time` checks a time:

   ```rust
       let normal: Option<String> = conn.query_row(
           "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
           (event.occurred_at,),
           |row| row.get(0),
       )?;
       let request_time = normal.filter(|time| time.as_str() == event.occurred_at);
   ```

   `request_time` is the request's `occurred_at` when that is UTC text in the form `YYYY-MM-DDTHH:MM:SSZ`, and `None` otherwise. A request time in any other form (`2026-11-09T10:00:00+00:00`, a date alone) skips nothing, and F-55's rule applies as before. Nothing is decided from a clock (P00 rule 6). *(planner: `intend` does not check `occurred_at`, which is caller text; memo O-020 asks the owner whether it should.)*
2. **Duplicate scan.** Select two more columns: `SELECT intention_id, text, words, task_scope, due_at, expires_at, state`. In the loop, after `let due_at ...`, skip a row that has expired, before the four comparisons:

   ```rust
           let expires_at: Option<String> = row.get(5)?;
           let state: String = row.get(6)?;
           let expired = state == "dormant"
               && matches!(
                   (expires_at.as_deref(), request_time.as_deref()),
                   (Some(expires), Some(now)) if expires <= now
               );
           if expired {
               continue;
           }
   ```

   Comparing the two as text is right, because both are in the one form. Only a `dormant` row is skipped. A `fired` one fired before its expiry and stays in the due list until acknowledged, so it still blocks *(planner: spec §5 calls only a dormant one "expired without its cue", and D-056's reason names an expired, unfired reminder)*. Leave the `WHERE` clause and the `ORDER BY` as they are.
3. **Cap.** No change. The count still reads every `dormant` and `fired` row, so an expired reminder keeps its slot until it is acknowledged (spec §5).
4. **Doc comments.** In `policy_refusal`'s comment, after "`expires_at` is not compared.", add: "A `dormant` intention whose `expires_at` is at or before the request's `occurred_at` has expired without its cue and is skipped (memo D-056). The request's time is used only when it is UTC text in the form `YYYY-MM-DDTHH:MM:SSZ`; in any other form nothing is skipped." Under item 2 (the cap), add: "An expired intention still counts." In `IntentionRefusal`'s comment, after "and the same `due_at`.", add "A dormant intention whose `expires_at` is at or before the request's `occurred_at` is not matched.", and make the `OverCap` sentence "`OverCap` means the pair already has 200 active intentions, expired ones included."
5. **Tests.** Add six at the end of `mod tests`, after F-57's, with the same conventions as F-57 (its "the migration request" included). "An old request" means the migration body and words with `occurred_at: "2026-11-01T10:00:00Z"` (set with `NewSourceEvent { occurred_at: ..., ..create_event(...) }`) and `expires_at` `2026-11-05T00:00:00Z`. A request with no other time has `create_event`'s `occurred_at`, `2026-11-09T10:00:00Z`.
   1. `expired_reminder_does_not_block_its_renewal`. `evt_renew_a`, an old request → `Created`. `evt_renew_b`, the migration body and words with `expires_at` `2026-11-20T00:00:00Z` → `Created`. `read_outcome` for `evt_renew_b` → `("accepted", None, None)`. `get_intention` for `evt_renew_a` still has state `dormant` and `expires_at` `2026-11-05T00:00:00Z`.
   2. `reminder_expiring_at_the_request_time_does_not_block`. `evt_edge_a`, an old request but with `expires_at` `2026-11-09T10:00:00Z`, exactly the next request's time → `Created`. `evt_edge_b`, the migration request → `Created`.
   3. `unexpired_reminder_still_blocks`. `evt_live_a`, an old request but with `expires_at` `2026-11-09T10:00:01Z`, one second after the next request's time → `Created`. `evt_live_b`, the migration request → `Refused(Duplicate { existing: "evt_live_a" })`.
   4. `expired_reminder_still_counts_toward_the_cap`. 200 old-style requests `evt_old_0` … `evt_old_199`, body `check the queue`, the one word `w0` … `w199`, `occurred_at` `2026-11-01T10:00:00Z`, `expires_at` `2026-11-05T00:00:00Z`, each → `Created`. Then `evt_cap_renew`, body `check the queue`, `word_cue(&["w0"])` → `Refused(OverCap)`, not a duplicate of `evt_old_0`. `read_outcome` for it → `("refused", Some("over_cap"), None)`.
   5. `request_time_in_another_form_skips_nothing`. `evt_form_a`, an old request → `Created`. `evt_form_b`, the migration request with `occurred_at: "2026-11-09T10:00:00+00:00"` → `Refused(Duplicate { existing: "evt_form_a" })`.
   6. `fired_reminder_past_its_expiry_still_blocks`. `evt_fx_a`, an old request → `Created`. `set_state(&conn, "evt_fx_a", "fired")`. `evt_fx_b`, the migration request → `Refused(Duplicate { existing: "evt_fx_a" })`.
**Acceptance:**
- WHEN a `dormant` intention of the pair matches a create but its `expires_at` is at or before the create's `occurred_at` THEN `intend` SHALL return `Created` AND SHALL leave the old intention as it was.
- WHEN its `expires_at` is after the create's `occurred_at`, OR the create's `occurred_at` is not in the form `YYYY-MM-DDTHH:MM:SSZ`, OR the matching intention is `fired` THEN `intend` SHALL return `Refused(Duplicate)` as before.
- WHEN a pair holds 200 active intentions and they have expired THEN a create SHALL return `Refused(OverCap)`.
**Verify:** the same two commands as F-44, plus `cargo clippy --manifest-path engine/Cargo.toml --quiet`. Pass means:
- 84 Rust tests passed and `7 passed` (79 with the six tests of the first build; the senior-review follow-ups add three tests and then two);
- clippy prints no warning;
- the section 19 block check against `origin/main` prints `locked-ok`.

Write the six tests first. Before the production change exactly three fail, with 76 passed and 3 failed: `expired_reminder_does_not_block_its_renewal`, `reminder_expiring_at_the_request_time_does_not_block`, and `expired_reminder_still_counts_toward_the_cap`. After the commit, make six breaks, restoring with `git checkout -- engine/src/lib.rs` between them. Each must fail exactly the tests named, and no other:
1. `expires <= now` becomes `expires < now` → only `reminder_expiring_at_the_request_time_does_not_block` (78 passed, 1 failed);
2. the match arm `(Some(expires), Some(now)) if expires <= now` becomes `(Some(_), _)`, so every dormant reminder with an expiry is skipped → exactly `unexpired_reminder_still_blocks`, `request_time_in_another_form_skips_nothing`, and F-57's `expires_at_is_not_compared` (76 passed, 3 failed);
3. the `request_time` line becomes `let request_time = normal.map(|_| event.occurred_at.to_string());`, so the time is compared in any form → only `request_time_in_another_form_skips_nothing` (78 passed, 1 failed);
4. leave expired reminders out of the cap too: add `AND NOT (state = 'dormant' AND expires_at IS NOT NULL AND expires_at <= ?3)` to the count query and pass `event.occurred_at` as its third parameter → only `expired_reminder_still_counts_toward_the_cap` (78 passed, 1 failed);
5. delete `if expired { continue; }` → exactly `expired_reminder_does_not_block_its_renewal`, `reminder_expiring_at_the_request_time_does_not_block`, and `expired_reminder_still_counts_toward_the_cap` (76 passed, 3 failed; the compiler warns that `expired` is unused, which is expected);
6. drop `state == "dormant" &&`, so a fired reminder is skipped too → only `fired_reminder_past_its_expiry_still_blocks` (78 passed, 1 failed; a warning that `state` is unused is expected).

Restore and rerun to 84 passed. (The `passed` counts in the six breaks above are for the six-test build; with the five follow-up tests each is 5 higher.)
**Must not:**
- change the cap count or `INTENTION_ACTIVE_CAP`;
- change how a fired, acknowledged, or cancelled intention takes part in the scan (F-49 adds the 7-day window);
- write to the old intention, or add a state or a column;
- read a clock, or make the rule a setting;
- check or refuse `occurred_at` (memo O-020 is the owner's call);
- touch `CommonWord`'s doc comment (memo O-018 puts it in F-47);
- change any existing message, or add a dependency or an index;
- edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — builds decision D-056: the duplicate rule no longer counts a reminder that has already expired, so the agent can renew it.
**Confidence after:** 0.9 — `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` printed 79 passed (73 old, 6 new) and `python3 -m pytest contract/ -q` printed `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet` printed nothing (also with `--all-targets`); the section 19 block check printed `locked-ok`. Before the production change exactly the three named tests failed (`76 passed; 3 failed`). After the commit the 6 breaks each failed exactly the tests named, and restoring left no diff and 79 passed. `/code-review` (medium) gave seven findings; none was fixed, because none ties to an acceptance line or is a security major. (1) The cap still counts an expired reminder, so a pair holding 200 expired ones is refused `OverCap` until a trusted ack closes them; spec §5 and D-056 say so and acceptance line 3 tests it, and F-49 builds the ack. (2) A request time in another form, such as fractional seconds, skips nothing and the create is refused as a duplicate; the ticket and memo O-020 choose this. (3) `occurred_at` is caller text, so a caller can pick whether its own reminders count as expired; this is memo O-020, and the cap bounds it. (4) The `strftime` check repeats `check_time`'s query; the ticket gives these lines. (5) An expired reminder stays `dormant` beside its renewal; spec §5 condition 6 stops it firing, and F-47 must keep that condition. (6) A `fired` reminder past its expiry still blocks, a planner choice open to owner objection. (7) The six tests repeat their set-up, as F-57's do. Not run: rustfmt (not installed), cargo-mutants (not installed), any test CI (none exists). Update after the review: the five review findings are fixed (see **Status**); confidence stays 0.9, because the production lines are the ones already reviewed and the new commits are tests and comments only; the open owner notes (fired past expiry, memo O-020, cap through renewals, F-47 double notice) are unchanged. Update after the second read: the three findings in memo O-023 are fixed (see **Status**); confidence stays 0.9, because no production line has changed since `6772be7`. Update after the third read: the one finding in memo O-024 is fixed (see **Status**); confidence stays 0.9, because the change is one test input.

### F-53 — Source events carry an append sequence

**Status:** done. Learned: the tests behaved as the ticket said. Before the schema change `84 passed; 2 failed`, and both new tests failed with `no such column: seq`; after it 86 Rust tests passed (about 2.2 seconds) and `7 passed` on the contract tests. All 84 old tests passed without an edit. Breaks 1–3 each failed exactly what the ticket names (break 1: only `deleted_last_seq_is_not_reused`, `85 passed; 1 failed`; break 2: only `repeat_keeps_its_seq_and_append_order`, `85 passed; 1 failed`, `left: Some(2)`, `right: Some(1)`; break 3: `11 passed; 75 failed`, 75 lines of `ON CONFLICT clause does not match any PRIMARY KEY or UNIQUE constraint`), and restoring left no diff and 86 passed again. Clippy printed nothing, also with `--all-targets`, and the section 19 block check against `origin/main` printed `locked-ok`. The diff to `../engine/src/lib.rs` is production +25 / −2 and tests +121 inside `mod tests`, none removed, as planned. rustfmt is not installed, so formatting was not checked by a tool; the change and tests are the planner's, as written. Built 2026-11-10 in PR #64 from `3aa5d3e`. Found while planning (kept): a repeat that stores nothing still uses up a sequence number, so `seq` has gaps (memo F-048; P00 §4). `/code-review` (medium) gave five findings; none was fixed (see **Confidence after**).
**PR:** one.
**Depends on:** F-58 done (PR #62, `6ebc89b`); the counts below assume its 84 tests.
**Blocks:** F-47 (an event cues only intentions created before it, in `seq` order: `prd/P01-intentions.md` rule 3) and F-50 (rebuild replays the log in `seq` order: P00 rule 10). Both read `seq`; this step does not.
**Research:** none. Why `AUTOINCREMENT`, and why not the hidden row number: sqlite.org/autoinc.html and sqlite.org/lang_vacuum.html, read live 2026-11-09 (P00 rule 2 and §4). Everything else was run here (see **Status**).
**Model:** sonnet, high effort — the brief gives every changed line, both tests, and the breaks.
**Senior review:** required — it moves the primary key of `source_event`, the log every PRD orders by (the shape of stored data). Opus 5.5, in a fresh session, reads the PR before merge. Then Grok 4.7 gives a second opinion (`prd/index.md`, "Who builds and who reviews") with the standalone message in the working standard's section 14a; if Grok is billed per token, that use needs Abhishek's go first (the $0 spend ceiling).
**Confidence:** 0.92 — the scratch run above. Not higher because two *(planner)* choices are open to objection: `seq` may skip numbers, and a file written before this step is neither checked nor migrated.
**Serves:** P00 rule 2 and §4; ADR-016 (`../DECISIONS.md`); NFR-6 through F-50; P01 rule 3 through F-47.
**Files:** `../engine/src/lib.rs` (the module comment at the top, `open`, one new reader, two tests), `steps.md` (this ticket and the Status paragraph at the top), `../.claude/CLAUDE.md` (one bullet), `prd/P00-foundation.md` (the F-53 row in §9 only).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 84 tests. The two new tests go at the end of that block, and each imports `read_event_seq` inside its own body, as F-55's tests import `IntentionRefusal`, so the `use super::{...}` list at the top of the block is not edited.
**Today:** 84 Rust tests after F-58. `open` (`../engine/src/lib.rs` lines 190–241) creates `source_event` with `event_id TEXT PRIMARY KEY`. The table has only SQLite's hidden row number, which a `VACUUM` may renumber (P00 rule 2) and which may reuse a deleted last row's number (P00 §4). So nothing records the order in which rows were appended; `recorded_at` has one-second resolution and is audit only. The module comment at the top of the file (lines 1–11) lists the table's columns without `seq`. `insert_source_event` (lines 379–408) writes every source event, including the `intention.create` events `intend` writes, with `ON CONFLICT(event_id) DO NOTHING`. Nothing reads an order yet. A file written before this step keeps its old table after it, because `CREATE TABLE IF NOT EXISTS` leaves an existing table as it is: appends still work, and `read_event_seq` fails with `no such column: seq`. P00 §4 calls such files development files and does not migrate them; no production file exists, because the sidecar is not started *(planner: no check is added)*.
**Change:**
1. **Schema.** In `open`, replace the first column line of `source_event`, `event_id TEXT PRIMARY KEY,`, with these two lines:

   ```sql
               seq INTEGER PRIMARY KEY AUTOINCREMENT,
               event_id TEXT NOT NULL UNIQUE,
   ```

   Leave every other column as it is, and leave the three intention tables (`intention_spec` and `intention_outcome` keep `event_id TEXT PRIMARY KEY`; `intention` keeps `intention_id TEXT PRIMARY KEY`). `UNIQUE` is what keeps `ON CONFLICT(event_id) DO NOTHING` working, because a conflict target must match a primary key or a unique constraint. `AUTOINCREMENT` is what stops a deleted last row's number being given again (sqlite.org/autoinc.html). Leave `insert_source_event` unchanged: it does not name `seq`, so SQLite sets it.
2. **Module comment.** At the top of `../engine/src/lib.rs`, line 4 lists the columns. Add `seq` in front of `event_id`, so this line:

   ```rust
   //! Light Harness sidecar. The table has `event_id`, `body`, `recorded_at`,
   ```

   becomes:

   ```rust
   //! Light Harness sidecar. The table has `seq`, `event_id`, `body`, `recorded_at`,
   ```

   Then, right after line 11 (`//! altered.`), add these four lines:

   ```rust
   //! `seq` is the primary key, set by SQLite on the first insert, and
   //! `event_id` is unique. A later row gets a larger `seq`, and no number is
   //! reused, even after a row is deleted. Numbers may skip. Files written
   //! before `seq` existed are not altered.
   ```

   Commit this with the schema change.
3. **Reader.** Right after `read_event_meta` (it ends with `.optional()` and `}`, just before "The one cue an intention carries."), add:

   ```rust
   /// Return the append sequence stored for `event_id`, or `None` when that id
   /// is absent. SQLite sets `seq` on the first insert. A later row gets a
   /// larger number, and no number is reused, even after a row is deleted.
   /// Numbers may skip: a repeat that stores nothing still uses one up. This is
   /// an internal reader for tests: it takes no principal or audience, so no
   /// adapter may expose it.
   pub fn read_event_seq(
       conn: &Connection,
       event_id: &str,
   ) -> Result<Option<i64>, rusqlite::Error> {
       conn.query_row(
           "SELECT seq FROM source_event WHERE event_id = ?1",
           (event_id,),
           |row| row.get(0),
       )
       .optional()
   }
   ```

4. **Tests.** Add these two at the end of `mod tests`, after F-58's last test (`request_time_in_the_form_but_not_a_real_date_skips_nothing`), exactly as written. They use the block's own `test_event`, `TRACE_TEXT`, and `CONTRACT_VERSION`. No test asserts a particular number, because numbers may skip:

   ```rust
       #[test]
       fn repeat_keeps_its_seq_and_append_order() {
           use super::read_event_seq;
           let path = std::env::temp_dir().join(format!(
               "fauna-engine-seq-order-{}.sqlite",
               std::process::id()
           ));
           let _ = std::fs::remove_file(&path);
           let conn = open(&path).expect("open");
           let first = append_source_event(
               &conn,
               &test_event(
                   "evt_seq_a",
                   "worker started",
                   "2020-01-02T03:04:05Z",
                   "ses_source_1",
                   "tsk_source_1",
                   TRACE_TEXT,
                   CONTRACT_VERSION,
               ),
           )
           .expect("append a");
           assert_eq!(first, AppendReport::Stored);
           let seq_a = read_event_seq(&conn, "evt_seq_a")
               .expect("read seq a")
               .expect("seq a stored");
           let second = append_source_event(
               &conn,
               &test_event(
                   "evt_seq_b",
                   "body two",
                   "2022-03-04T05:06:07Z",
                   "ses_source_2",
                   "tsk_source_2",
                   r#"["trace_two"]"#,
                   "lh-fauna-two",
               ),
           )
           .expect("append b");
           assert_eq!(second, AppendReport::Stored);
           let again = append_source_event(
               &conn,
               &test_event(
                   "evt_seq_a",
                   "worker started again",
                   "2021-06-07T08:09:10Z",
                   "ses_repeat",
                   "tsk_repeat",
                   r#"["trace_repeat"]"#,
                   "lh-fauna-repeat",
               ),
           )
           .expect("append a again");
           assert_eq!(again, AppendReport::AlreadyStored);
           let seq_b = read_event_seq(&conn, "evt_seq_b")
               .expect("read seq b")
               .expect("seq b stored");
           assert_eq!(
               read_event_seq(&conn, "evt_seq_a").expect("read seq a again"),
               Some(seq_a)
           );
           assert!(seq_a < seq_b, "seq_a {seq_a} must be less than seq_b {seq_b}");
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn deleted_last_seq_is_not_reused() {
           use super::read_event_seq;
           let path = std::env::temp_dir().join(format!(
               "fauna-engine-seq-reuse-{}.sqlite",
               std::process::id()
           ));
           let _ = std::fs::remove_file(&path);
           let conn = open(&path).expect("open");
           for (event_id, body) in [("evt_seq_a", "worker started"), ("evt_seq_b", "body two")] {
               let report = append_source_event(
                   &conn,
                   &test_event(
                       event_id,
                       body,
                       "2020-01-02T03:04:05Z",
                       "ses_source_1",
                       "tsk_source_1",
                       TRACE_TEXT,
                       CONTRACT_VERSION,
                   ),
               )
               .expect("append");
               assert_eq!(report, AppendReport::Stored);
           }
           let seq_b = read_event_seq(&conn, "evt_seq_b")
               .expect("read seq b")
               .expect("seq b stored");
           let deleted = conn
               .execute("DELETE FROM source_event WHERE event_id = 'evt_seq_b'", [])
               .expect("delete the last row");
           assert_eq!(deleted, 1);
           let third = append_source_event(
               &conn,
               &test_event(
                   "evt_seq_c",
                   "body three",
                   "2020-01-02T03:04:05Z",
                   "ses_source_1",
                   "tsk_source_1",
                   TRACE_TEXT,
                   CONTRACT_VERSION,
               ),
           )
           .expect("append c");
           assert_eq!(third, AppendReport::Stored);
           let seq_c = read_event_seq(&conn, "evt_seq_c")
               .expect("read seq c")
               .expect("seq c stored");
           assert!(
               seq_c > seq_b,
               "seq_c {seq_c} must be greater than the deleted seq_b {seq_b}"
           );
           let _ = std::fs::remove_file(&path);
       }
   ```

5. **Docs**, in a separate commit. In `../.claude/CLAUDE.md`, after the F-58 bullet, add: "- F-53: `source_event` has `seq INTEGER PRIMARY KEY AUTOINCREMENT`, set by SQLite on the first insert, and `event_id` is `NOT NULL UNIQUE`, so a repeat still meets `ON CONFLICT(event_id) DO NOTHING` and keeps its first `seq`. A later row gets a larger `seq`, and a deleted row's number is never given again. Numbers may skip: a repeat that stores nothing still uses one up. `read_event_seq` is an internal reader for tests. That slice adds no rule that reads `seq`, no migration of older files, and no index beyond the one `UNIQUE` makes." In `prd/P00-foundation.md` §9, in the F-53 row's state cell, replace the words "ready, ticket in" with "done, PR #(its number), ticket in", keep the link, and delete everything after the link in that cell (" (filled 2026-11-10 after F-58 merged); must merge before F-47 and F-50"), so the cell reads like the F-44 and F-45 rows. At the top of this file, in the Status paragraph, replace "F-53 (source events carry an append sequence, `prd/P00-foundation.md`) was filled and is ready. Build order now: F-53, then F-47." with "F-53 (source events carry an append sequence) is done. Build order now: F-47 (its ticket is filled after F-53 merges)." In this ticket, set **Status** to done with what was learned, and add **Confidence after**.
**Acceptance:**
- WHEN `evt_seq_a` then `evt_seq_b` are appended AND `evt_seq_a` is appended again THEN the repeat SHALL return `AlreadyStored` AND `read_event_seq` for `evt_seq_a` SHALL return the number it returned before the repeat AND that number SHALL be less than `evt_seq_b`'s.
- WHEN the row with the highest `seq` is deleted through the test connection AND a new event is appended THEN the new row's `seq` SHALL be greater than the deleted row's.
- WHEN the 84 existing tests run THEN each SHALL pass without an edit.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets
```

Pass means:
- 86 Rust tests passed and `7 passed`;
- clippy prints no warning;
- the section 19 block check against `origin/main` prints `locked-ok`.

Write the two tests and `read_event_seq` first, and commit them. Before the schema change both new tests fail with `no such column: seq`, with 84 passed and 2 failed. Commit the schema change and the module comment, and check that 86 pass. Then make three breaks, restoring with `git checkout -- engine/src/lib.rs` between them. Each must fail exactly what is named, and no other test:
1. drop `AUTOINCREMENT` (the line becomes `seq INTEGER PRIMARY KEY,`) → only `deleted_last_seq_is_not_reused` (85 passed, 1 failed): SQLite gives the new row the deleted row's number;
2. in `read_event_seq`, read `"SELECT MAX(seq) FROM source_event WHERE ?1 IS NOT NULL"` → only `repeat_keeps_its_seq_and_append_order` (85 passed, 1 failed; `left: Some(2)`, `right: Some(1)`);
3. drop `UNIQUE` (the line becomes `event_id TEXT NOT NULL,`) → 75 tests fail, each with `ON CONFLICT clause does not match any PRIMARY KEY or UNIQUE constraint` (11 passed, 75 failed). This shows the existing tests guard the unique `event_id`, which the old primary key gave for free.

Restore and rerun to 86 passed.
**Must not:**
- change `insert_source_event`, its `ON CONFLICT(event_id) DO NOTHING`, or any existing reader;
- change the intention tables, `intend`, `get_intention`, or any message;
- add `ORDER BY seq` or any rule that reads `seq` (F-47 and F-50 do);
- test or assume that `seq` starts at 1 or has no gaps;
- migrate, check, or refuse a file written before this step, or add a schema version (P00 §4);
- add an index (`UNIQUE` makes its own), a column, a setting, or a dependency;
- wrap `read_event_seq` in an adapter or a tool, or give it a scope (P00 §5; P10 checks this);
- touch `CommonWord`'s doc comment (memo O-018 puts it in F-47), reword F-58's **Status** (memo O-025), or add the replay tests of memo O-021;
- edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — builds P00 rule 2 (ADR-016): the log gets an explicit order that a repeat, a `VACUUM`, or a deletion cannot change, in place of SQLite's hidden row number.
**Confidence after:** 0.92 — `cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1` printed 86 passed (84 old, 2 new) and `python3 -m pytest contract/ -q` printed `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets` printed nothing; the section 19 block check printed `locked-ok`. Before the schema change exactly the two new tests failed (`84 passed; 2 failed`), and the 3 breaks each failed exactly what is named. Not higher because the two *(planner)* choices stay open to objection. The senior review (a fresh Opus 5.5 session, 2026-11-10) approved head `446ab7b` with six non-blocking notes (memo O-027; PR comment `issuecomment-6771446915`), and PR #64 merged as `27523b9`. `/code-review` (medium, fresh subagent, 2026-11-10) gave five findings; none was fixed, none ties to an acceptance line or a security major, and all are in memo O-026: (1) a file written before F-53 keeps its old table, `open` succeeds, and `read_event_seq` fails with `no such column: seq` (the planner's choice; **Must not** bars a check); (2) the register says done while PR #64 is open (the docs ride in the step's PR, as in every earlier step); (3) no test pins that a repeat uses up a number, and a failed assertion skips the test's `remove_file` (the ticket bars testing for gaps; the other tests clean up the same way); (4) deleting a `source_event` row leaves its intention rows, because the schema has no foreign keys (the old key had none either, so not new); (5) the CLAUDE.md bullet sits after F-58 as the ticket says, in a list that is already out of order.

### F-47 — A later event of the same pair fires a dormant word reminder once

**Status:** done. Learned: the tests and the change behaved as the ticket said. After commit 1 (the two replay tests) `88 passed`; after commit 2 (helpers, tests, `event_words`, `WORD_LOOKUP_SQL`, `fire_word_cues`, not yet called) `91 passed; 12 failed`, and the 12 were exactly the ones the ticket names, with the compiler warning that the three new items were unused; after commit 3 (the append wired in, `intend` writing the index, three doc comments) 103 Rust tests passed (about 19 seconds, most of it the 10,000-reminder test) and `7 passed` on the contract tests. All 86 old tests passed without an edit: the section 19 block check against `origin/main` printed `locked-ok`, and the diff to `../engine/src/lib.rs` removes 10 lines, all production (eight doc-comment lines, the `);",` that closed `open`'s SQL, and the old one-line body of `append_source_event`), none inside `mod tests`. Clippy printed nothing with `--all-targets`. The 16 breaks each failed exactly the tests the ticket names (breaks 1, 2, 4, 6 to 16: `102 passed; 1 failed`; break 3: `100 passed; 3 failed`; break 5: `101 passed; 2 failed`), with the expected `unused variable` warnings on breaks 6, 8, and 9, and restoring left no diff and 103 passed again. Built 2026-11-10 in PR #66 from `5ceb3bc`. Two carry-forward doc fixes from memo O-030 rode in the docs commit: `prd/P01-intentions.md` line 108 now reads "F-57, F-58, and F-47 are done", and the F-47 row of `intentions-v1.md` §10 says the fire records the firing event's id (`fired_by_event_id`) and the trust is read from the log through it. rustfmt and cargo-mutants are not installed, so formatting and mutation testing were not run. Not done, on purpose: the miss and lure sets (F-59); O-030 nits 3 to 5 and the `T24:00:00Z` edge case. Merged 2026-11-11 as PR #66 (`4dbabeb`), on Abhishek's word, after the Opus 5.5 senior review, in a fresh session, approved head `3fbc4a4` (https://github.com/abhisheksharma001/fauna-memory/pull/66#issuecomment-6777514773); 103 Rust tests passed on merged main. The review judged its nine notes non-blocking. Note N1 (no test pins the rollback when the fire step fails) is now an F-59 test. Its probe also showed that the engine's bundled SQLite 3.54.1 rolls `T24:00:00Z` to the next day's `T00:00:00Z`, so the engine refuses that form and only Python's `sqlite3` returns it unchanged (memo O-030).
**PR:** one.
**Depends on:** F-53 done (PR #64, `27523b9`): the matcher compares `seq`. F-56 done (PR #59): no reminder can wait on a contraction piece such as `s` or `t`. The counts below assume F-53's 86 tests.
**Blocks:** F-48 (the due list returns fired reminders); F-49 (ack, cancel, and re-arm must keep `intention_word` in step with the state: a dormant reminder that is acknowledged or cancelled leaves the index, and a re-armed one goes back in; and condition 4 must then compare with the re-arm request's `seq`, not the create's, so only events after the re-arm fire it again, spec §8); F-50 (rebuild replays the log in `seq` order through `fire_word_cues` and must reproduce `intention_word`); F-59 (the miss and lure sets run against this matcher). F-49 and F-50 also write `intention_word`, so each must copy `principal_id` and `audience` from the `intention` row and test that a row it writes never fires across pairs: only the word lookup checks the pair, and the fetch and update after it use the intention id alone (senior review of PR #65, finding 3). P10's adapters must send `occurred_at` as `YYYY-MM-DDTHH:MM:SSZ`, because a JavaScript `toISOString()` value with milliseconds fires nothing that expires, and must not call `append_source_event` inside a transaction of their own, which now fails with `cannot start a transaction within a transaction` (same review, finding 4).
**Research:** none. Everything was run on the scratch clone (SQLite 3.54.1, bundled by rusqlite 0.41.1, P00 §4). The `SEARCH` wording of `EXPLAIN QUERY PLAN` was seen in that run. That a rolled-back repeat uses no `seq` number and a committed one uses one was checked on 2026-11-10 with Python's `sqlite3` (SQLite 3.54.0): after `a`, `b`, a repeat of `a` rolled back, then `c` got 3; a repeat of `a` committed, then `d` got 5.
**Model:** sonnet, high effort — the brief gives every changed line, every test, and every break.
**Senior review:** required — it adds a table (`intention_word`), puts every consumer append inside a transaction that can write intention rows, and its word lookup is the rule that keeps one principal's or audience's events from firing another's reminders (access). Opus 5.5, in a fresh session, reads the PR before merge. The Grok 4.7 second opinion that `prd/P01-intentions.md` §9 used to book for F-47 was for the miss and lure sets, which this ticket leaves out, so it moved with them to F-59.
**Confidence:** 0.88 — the scratch run above, repeated by the Opus senior review of PR #65 (103 passed; 9 of the 16 breaks failed exactly what they name), and the owner confirmed the four *(planner)* choices (memo O-028). Not higher because 7 breaks were run only by the planner, and formatting and mutation testing were run by no one (`rustfmt` and `cargo-mutants` are not installed).
**Serves:** FR-27, FR-28; Success 1; `intentions-v1.md` §5 and §12 refinements 1 and 4; `prd/P01-intentions.md` rules 2, 3, and 4 and the word-index line of §6; P00 rule 2 (log order is `seq`).
**Files:** `../engine/src/lib.rs` (the `use` lines, `open`, `append_source_event`, three new items after it, the doc comments of `read_event_seq` and `IntentionError`, `intend`, and tests), `steps.md` (this ticket's **Status** and the Status paragraph at the top), `../.claude/CLAUDE.md` (one new bullet and one sentence of the F-53 bullet), `prd/P00-foundation.md` (one sentence of §4), `prd/P01-intentions.md` (the F-47 row of §9), `intentions-v1.md` (the status line and the first sentence of §10).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 86 tests and their helpers. The new helpers and tests go at the end of that block, after F-53's last test (`deleted_last_seq_is_not_reused`). A test that needs an item the block does not import yet (`fire_word_cues`, `event_words`, `WORD_LOOKUP_SQL`, `IntentionRefusal`, `COMMON_WORDS`, `CONTRACTION_PIECES`) imports it inside its own body, so no `use` list in the block is edited. `set_state`'s doc comment still says no call can fire yet; it is inside the locked block, so leave it.
**Today:**
- 86 Rust tests after F-53.
- `open` (`../engine/src/lib.rs` lines 194–246) creates `source_event`, `intention_spec`, `intention`, and `intention_outcome`. `intention` already has `state` (`dormant`, `fired`, `acked`, `cancelled`) and `fired_by_event_id`; only `intend` (`dormant`, `NULL`) and the test helper `set_state` write them.
- `append_source_event` (lines 369–379) refuses an `intention.` kind and then calls `insert_source_event` with no transaction of its own. No code splits event text into words, and no reminder ever fires.
- `intend` (lines 994–1112) keeps an accepted word cue's words only in `intention.words` (lowercased, repeats dropped, joined with single spaces by `check_words`). Its doc comment ends "This does not match events or fire anything." (line 993). Its repeat branch (the `ours` check, lines 1050–1054) compares kind, principal, and audience; F-57's `another_pair_cannot_replay_a_refused_create` changes principal and audience together, so a check of only one half would still pass it (memo O-021).
- F-56's `every_snowball_contraction_splits_into_listed_words` splits the 50 Snowball contractions with its own inline rule, because no event splitter exists yet (memo O-018 item 1).
- `IntentionError`'s doc comments (lines 682 and 687) say "common-word list", but since F-56 the match can come from `CONTRACTION_PIECES` too (memo O-018 item 2).
- `read_event_seq`'s doc comment (line 613), the F-53 bullet of `../.claude/CLAUDE.md`, and `prd/P00-foundation.md` §4 say a repeat that stores nothing uses up a `seq` number. That is true of `append_source_event` and not of a repeated `intend`, which rolls its transaction back (memo O-027 item 1; see **Research**). This step keeps `append_source_event` committing when it stores nothing, so its repeats still use a number.
- A file written before F-53 has no `seq` column; `open` succeeds and appends work. After this step an append to such a file fails with `no such column: seq` as soon as one of the event's words is in the word index, and nothing is stored (memo O-026 item 1, O-027 item 4). A file written between F-53 and this step gets an empty `intention_word` table at `open`, so a reminder created in it before this step never fires; F-50's rebuild is what fills the index from the log. Both are development files, which P00 §4 does not migrate *(planner: no check is added)*.
- A consumer event's `occurred_at` is caller text that nothing checks (memo O-020). `expires_at` is checked at create by `check_time`, so it is always in the form `YYYY-MM-DDTHH:MM:SSZ`, and two times in that form compare correctly as text.
**Change:**
1. **Import.** After `use rusqlite::{Connection, OptionalExtension};` (line 129) add one line, so the imports read:

   ```rust
   use rusqlite::{Connection, OptionalExtension};
   use std::collections::BTreeSet;
   use std::path::Path;
   ```

2. **The word index.** In `open`'s doc comment, replace these two lines (133–134):

   ```rust
   /// It also creates `intention_spec` and `intention` (F-46), and
   /// `intention_outcome` (F-55).
   ```

   with:

   ```rust
   /// It also creates `intention_spec` and `intention` (F-46),
   /// `intention_outcome` (F-55), and `intention_word` (F-47).
   ```

   In the SQL of `open`, line 243 (`        );",`) closes both the `intention_outcome` table and the SQL text. Split it: keep `        );` there, add the lines below after it, and end the last of them with the `",` that closed the text, so it reads `        ) WITHOUT ROWID;",`:

   ```sql
           CREATE TABLE IF NOT EXISTS intention_word (
               principal_id TEXT NOT NULL,
               audience TEXT NOT NULL,
               word TEXT NOT NULL,
               intention_id TEXT NOT NULL,
               PRIMARY KEY (principal_id, audience, word, intention_id)
           ) WITHOUT ROWID;
   ```

   One row per focal word of a dormant word intention. The primary key starts with the pair and the word, so looking up one word of one pair reads only that word's rows. `WITHOUT ROWID` stores the table in that key's order, so no second index is needed.
3. **Matching inside the append.** Replace the last two lines of `append_source_event`'s doc comment and its body (lines 367–379, from "/// `Connection::execute` returns how many rows" to the function's closing `}`) with the text below. It wraps the insert in a transaction, calls the matcher only when the insert stored the row, and commits in both cases, so a repeat still uses up a `seq` number as it does today. The three new items follow right after the function, before `insert_source_event`'s doc comment:

   ```rust
   /// `Connection::execute` returns how many rows SQLite changed. A conflict
   /// that does nothing changes zero rows, so the caller hears `AlreadyStored`.
   ///
   /// When this call stores the event, it also fires every dormant word
   /// intention the event cues (`fire_word_cues`), in the same transaction, so
   /// the event and its fires are written together or not at all. A repeat
   /// fires nothing. The transaction comes from
   /// `Connection::unchecked_transaction`, as in `intend`, so this fails with
   /// `Sql` when the caller already has a transaction open.
   pub fn append_source_event(
       conn: &Connection,
       event: &NewSourceEvent<'_>,
   ) -> Result<AppendReport, AppendError> {
       if event.kind.starts_with("intention.") {
           return Err(AppendError::Invalid(
               "kind: the intention. prefix is reserved for intention calls",
           ));
       }
       let tx = conn.unchecked_transaction()?;
       let report = insert_source_event(&tx, event)?;
       if report == AppendReport::Stored {
           fire_word_cues(&tx, event)?;
       }
       tx.commit()?;
       Ok(report)
   }

   /// The pieces of `body` that a word cue is matched against (spec section 5):
   /// `body` is split at every character that is not a letter or digit
   /// (`char::is_alphanumeric`, the test `check_words` uses), empty pieces are
   /// dropped, each piece is lowercased, and a repeated piece is kept once. An
   /// apostrophe, straight or curly, splits like any other symbol, so `it's`
   /// gives `it` and `s`.
   fn event_words(body: &str) -> BTreeSet<String> {
       body.split(|c: char| !c.is_alphanumeric())
           .filter(|piece| !piece.is_empty())
           .map(str::to_lowercase)
           .collect()
   }

   /// The word-index lookup: the intentions of one principal and audience that
   /// wait on one word. It reads only that word's rows (the primary key starts
   /// with these three columns), so its cost does not grow with how many
   /// intentions are held.
   const WORD_LOOKUP_SQL: &str = "SELECT intention_id FROM intention_word
        WHERE principal_id = ?1 AND audience = ?2 AND word = ?3";

   /// Fire every dormant word intention that the stored `event` cues, inside the
   /// caller's open transaction (spec section 5). An intention is cued when all
   /// of these hold:
   ///
   /// 1. the event is not an `intention.` kind: only `append_source_event` calls
   ///    this, and it refuses those kinds;
   /// 2. the event has the intention's principal and audience: the word index is
   ///    read only for that pair;
   /// 3. if the intention has a `task_scope`, the event's `task_id` equals it;
   /// 4. the intention's create request has a smaller `seq` than the event;
   /// 5. the intention is `dormant`;
   /// 6. if the intention has `expires_at`, the event's `occurred_at` is before
   ///    it. The event time is used only when it is a real UTC date and time in
   ///    the form `YYYY-MM-DDTHH:MM:SSZ` (SQLite's `strftime` gives back the same
   ///    text); in any other form the event cannot be shown to be before the
   ///    expiry, so it fires nothing that expires;
   ///
   /// and every word of the intention is among `event_words(event.body)`. A
   /// fired intention gets state `fired` and `fired_by_event_id`, and its rows
   /// leave the word index, which holds dormant intentions only. The trigger's
   /// trust is the event's own `source_trust`, kept in the log under
   /// `fired_by_event_id`. One event may fire several intentions.
   ///
   /// Returns how many word-index rows it read, so a test can check that the
   /// cost follows the event's words, not how many intentions are held.
   fn fire_word_cues(
       conn: &Connection,
       event: &NewSourceEvent<'_>,
   ) -> Result<usize, rusqlite::Error> {
       let pieces = event_words(event.body);
       let mut candidates: BTreeSet<String> = BTreeSet::new();
       let mut index_rows_read = 0;
       let mut lookup = conn.prepare(WORD_LOOKUP_SQL)?;
       for piece in &pieces {
           let mut rows = lookup.query((event.principal_id, event.audience, piece.as_str()))?;
           while let Some(row) = rows.next()? {
               index_rows_read += 1;
               candidates.insert(row.get(0)?);
           }
       }
       if candidates.is_empty() {
           return Ok(index_rows_read);
       }
       let event_seq: i64 = conn.query_row(
           "SELECT seq FROM source_event WHERE event_id = ?1",
           (event.event_id,),
           |row| row.get(0),
       )?;
       let normal: Option<String> = conn.query_row(
           "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
           (event.occurred_at,),
           |row| row.get(0),
       )?;
       let event_time = normal.filter(|time| time.as_str() == event.occurred_at);
       for intention_id in candidates {
           let row: Option<(String, Option<String>, Option<String>, i64)> = conn
               .query_row(
                   "SELECT i.words, i.task_scope, i.expires_at, s.seq
                    FROM intention i JOIN source_event s ON s.event_id = i.intention_id
                    WHERE i.intention_id = ?1 AND i.state = 'dormant'",
                   (&intention_id,),
                   |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
               )
               .optional()?;
           let Some((words, task_scope, expires_at, created_seq)) = row else {
               continue;
           };
           if !words.split(' ').all(|word| pieces.contains(word)) {
               continue;
           }
           if task_scope.is_some_and(|scope| scope != event.task_id) {
               continue;
           }
           if created_seq >= event_seq {
               continue;
           }
           if let Some(expires) = expires_at {
               if !event_time.as_ref().is_some_and(|time| *time < expires) {
                   continue;
               }
           }
           conn.execute(
               "UPDATE intention SET state = 'fired', fired_by_event_id = ?2
                WHERE intention_id = ?1",
               (&intention_id, event.event_id),
           )?;
           for word in words.split(' ') {
               conn.execute(
                   "DELETE FROM intention_word
                    WHERE principal_id = ?1 AND audience = ?2 AND word = ?3 AND intention_id = ?4",
                   (event.principal_id, event.audience, word, &intention_id),
               )?;
           }
       }
       Ok(index_rows_read)
   }
   ```

   Why each part *(planner, where the spec is silent)*:
   - The split uses `char::is_alphanumeric`, the same test `check_words` uses for a focal word, so a word that can be stored is a word that can be found. A straight or curly apostrophe splits like any other symbol (memo O-018 item 1).
   - Condition 4 (`created_seq >= event_seq`) cannot fail on the live path, because the matcher runs only when an event is appended and the reminder must already exist. It is kept because F-50's rebuild runs the same matcher over old events; the test calls `fire_word_cues` directly on an earlier event to prove it.
   - Condition 6 uses the event's `occurred_at` only when SQLite's `strftime` gives it back unchanged, as F-58 does for a create. In any other form (`2026-11-10T11:00:00+00:00`, fractional seconds, a space instead of `T`) the event cannot be shown to be before the expiry, so it fires nothing that has an `expires_at` (the owner confirmed this, memo O-028 Q2). Nothing is lost: a reminder that does not fire shows up as expired without its cue once its `expires_at` passes (F-48). A reminder without `expires_at` fires on such an event as usual (memo O-020; the owner's choice there is about create requests and does not change this).
   - A fired reminder leaves `intention_word`, because the index holds dormant word intentions only (`prd/P01-intentions.md` §4); the `state = 'dormant'` check is the second guard, for states F-49 writes. Expired reminders stay in the index until acknowledged, so they are still read and skipped; the cap of 200 per pair bounds that.
   - The trigger's trust is not copied: `fired_by_event_id` names the event, and the log keeps that event's `source_trust` unchanged. F-48 joins it into the due item. A new column would also need `IntentionRecord` to change, which a locked test builds field by field.
   - `fire_word_cues` returns how many word-index rows it read, for the cost test; `append_source_event` ignores it.
4. **`read_event_seq`'s doc comment** (memo O-027 item 1). Replace:

   ```rust
   /// is absent. SQLite sets `seq` on the first insert. A later row gets a
   /// larger number, and no number is reused, even after a row is deleted.
   /// Numbers may skip: a repeat that stores nothing still uses one up. This is
   /// an internal reader for tests: it takes no principal or audience, so no
   ```

   with:

   ```rust
   /// is absent. SQLite sets `seq` on the first insert. A later row gets a
   /// larger number, and no stored row's number is given to another row, even
   /// after a row is deleted. Numbers may skip. This is
   /// an internal reader for tests: it takes no principal or audience, so no
   ```

5. **`IntentionError`'s doc comments** (memo O-018 item 2). Replace:

   ```rust
   /// `CommonWord` holds the common-word list entry that a focal word matched,
   /// and nothing was stored. `Sql` is a database error.
   ```

   with:

   ```rust
   /// `CommonWord` holds the entry of `COMMON_WORDS` or `CONTRACTION_PIECES`
   /// that a focal word matched, and nothing was stored. `Sql` is a database
   /// error.
   ```

   and replace:

   ```rust
       /// A focal word is on the common-word list, and nothing was stored.
       CommonWord(&'static str),
   ```

   with:

   ```rust
       /// A focal word is on `COMMON_WORDS` or `CONTRACTION_PIECES`, and nothing
       /// was stored.
       CommonWord(&'static str),
   ```

   The variant, its text, and every message stay as they are.
6. **`intend` writes the index.** In its doc comment, replace the line `/// This does not match events or fire anything.` (line 993) with:

   ```rust
   /// An accepted word cue also writes one `intention_word` row per word, so
   /// later events can find it. This does not match events: a create's own text
   /// never cues a reminder (spec section 5, condition 1).
   ```

   In its body, right before the accepted outcome insert (`"INSERT INTO intention_outcome (event_id, outcome) VALUES (?1, 'accepted')"`, line 1107), add:

   ```rust
       if let Some(words) = &checked.words {
           for word in words.split(' ') {
               tx.execute(
                   "INSERT INTO intention_word (principal_id, audience, word, intention_id)
                    VALUES (?1, ?2, ?3, ?4)",
                   (event.principal_id, event.audience, word, event.event_id),
               )?;
           }
       }
   ```

   A refused create and a time cue write no index row. Nothing else in `intend` changes.
7. **The two replay tests of memo O-021**, in their own commit, at the end of `mod tests` after `deleted_last_seq_is_not_reused`, exactly as written. Each changes one half of the pair:

   ```rust
       #[test]
       fn same_principal_other_audience_cannot_replay_a_refused_create() {
           use super::IntentionRefusal;
           let path = intention_path("replay-refused-audience");
           let conn = open(&path).expect("open");
           let first = intend(
               &conn,
               &create_event("evt_ra_a", "run the migration check", SourceTrust::Observed),
               &word_cue(&["deploy", "staging"]),
           )
           .expect("first intend");
           assert_eq!(first, IntendReport::Created);
           let refused = intend(
               &conn,
               &create_event("evt_ra_b", "run the migration check", SourceTrust::Observed),
               &word_cue(&["deploy", "staging"]),
           )
           .expect("refused intend");
           assert_eq!(
               refused,
               IntendReport::Refused(IntentionRefusal::Duplicate {
                   existing: "evt_ra_a".to_string()
               })
           );
           let replay = intend(
               &conn,
               &NewSourceEvent {
                   audience: "light-harness",
                   ..create_event("evt_ra_b", "run the migration check", SourceTrust::Observed)
               },
               &word_cue(&["deploy", "staging"]),
           );
           assert!(matches!(
               replay,
               Err(IntentionError::Invalid("event_id: already used"))
           ));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn same_audience_other_principal_cannot_replay_a_refused_create() {
           use super::IntentionRefusal;
           let path = intention_path("replay-refused-principal");
           let conn = open(&path).expect("open");
           let first = intend(
               &conn,
               &create_event("evt_rp_a", "run the migration check", SourceTrust::Observed),
               &word_cue(&["deploy", "staging"]),
           )
           .expect("first intend");
           assert_eq!(first, IntendReport::Created);
           let refused = intend(
               &conn,
               &create_event("evt_rp_b", "run the migration check", SourceTrust::Observed),
               &word_cue(&["deploy", "staging"]),
           )
           .expect("refused intend");
           assert_eq!(
               refused,
               IntendReport::Refused(IntentionRefusal::Duplicate {
                   existing: "evt_rp_a".to_string()
               })
           );
           let replay = intend(
               &conn,
               &NewSourceEvent {
                   principal_id: "prn_other",
                   ..create_event("evt_rp_b", "run the migration check", SourceTrust::Observed)
               },
               &word_cue(&["deploy", "staging"]),
           );
           assert!(matches!(
               replay,
               Err(IntentionError::Invalid("event_id: already used"))
           ));
           let _ = std::fs::remove_file(&path);
       }
   ```

8. **The F-47 helpers and tests**, after the two replay tests, exactly as written. The helpers are `cue_event` (a consumer event of the pair `create_event` uses), `append_new`, `create_words`, `fire_state`, `dormant`, and `fired_by`. The cost test creates 10,000 reminders through `intend` (the target's pair holds 200, the cap; the rest sit in other audiences, 200 each) and turns off syncing to disk on its own test file to save time; it takes about 17 seconds in a debug build:

   ```rust
       /// Not a test. A consumer event of `prn_abhishek` on `claude-code`, the
       /// pair `create_event` uses, on task `tsk_int` at `2026-11-10T10:00:00Z`,
       /// observed.
       fn cue_event<'a>(event_id: &'a str, body: &'a str) -> NewSourceEvent<'a> {
           NewSourceEvent {
               event_id,
               body,
               occurred_at: "2026-11-10T10:00:00Z",
               session_id: "ses_int",
               task_id: "tsk_int",
               trace_ids: "[]",
               contract_version: CONTRACT_VERSION,
               kind: "lh.observation",
               principal_id: "prn_abhishek",
               audience: "claude-code",
               source_trust: SourceTrust::Observed,
           }
       }

       /// Not a test. Appends `event` and checks that this call stored it.
       fn append_new(conn: &rusqlite::Connection, event: &NewSourceEvent<'_>) {
           let report = append_source_event(conn, event).expect("append");
           assert_eq!(report, AppendReport::Stored);
       }

       /// Not a test. Creates a word intention of `prn_abhishek` on `claude-code`
       /// and checks that it was created.
       fn create_words(
           conn: &rusqlite::Connection,
           event_id: &str,
           body: &str,
           cue: &IntentionCue<'_>,
       ) {
           let report = intend(conn, &create_event(event_id, body, SourceTrust::Observed), cue)
               .expect("intend");
           assert_eq!(report, IntendReport::Created);
       }

       /// Not a test. The state and `fired_by_event_id` of an intention of
       /// `prn_abhishek` on `claude-code`.
       fn fire_state(conn: &rusqlite::Connection, intention_id: &str) -> (String, Option<String>) {
           let record = get_intention(conn, "prn_abhishek", "claude-code", intention_id)
               .expect("get")
               .expect("record");
           (record.state, record.fired_by_event_id)
       }

       /// Not a test. `("dormant", None)`.
       fn dormant() -> (String, Option<String>) {
           ("dormant".to_string(), None)
       }

       /// Not a test. `("fired", Some(event_id))`.
       fn fired_by(event_id: &str) -> (String, Option<String>) {
           ("fired".to_string(), Some(event_id.to_string()))
       }

       #[test]
       fn later_event_with_every_word_fires_once() {
           let path = intention_path("cue-fires-once");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_cue_1", "check the migration", &word_cue(&["deploy", "staging"]));
           assert_eq!(fire_state(&conn, "evt_cue_1"), dormant());
           append_new(
               &conn,
               &NewSourceEvent {
                   source_trust: SourceTrust::Untrusted,
                   ..cue_event("evt_cue_e1", "Deploying? No: DEPLOY to Staging, now.")
               },
           );
           assert_eq!(fire_state(&conn, "evt_cue_1"), fired_by("evt_cue_e1"));
           let trigger = read_event_meta(&conn, "evt_cue_e1")
               .expect("meta")
               .expect("trigger stored");
           assert_eq!(trigger.source_trust, "untrusted");
           append_new(&conn, &cue_event("evt_cue_e2", "deploy staging again"));
           assert_eq!(fire_state(&conn, "evt_cue_1"), fired_by("evt_cue_e1"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn event_missing_a_word_does_not_fire() {
           let path = intention_path("cue-all-words");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_all_1", "check the migration", &word_cue(&["deploy", "staging"]));
           append_new(&conn, &cue_event("evt_all_e1", "deploy to production"));
           append_new(&conn, &cue_event("evt_all_e2", "deployment of staging"));
           assert_eq!(fire_state(&conn, "evt_all_1"), dormant());
           append_new(&conn, &cue_event("evt_all_e3", "staging, then deploy"));
           assert_eq!(fire_state(&conn, "evt_all_1"), fired_by("evt_all_e3"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn other_audience_event_does_not_fire() {
           let path = intention_path("cue-other-audience");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_aud_1", "check the migration", &word_cue(&["deploy", "staging"]));
           append_new(
               &conn,
               &NewSourceEvent {
                   audience: "light-harness",
                   ..cue_event("evt_aud_e1", "deploy staging")
               },
           );
           assert_eq!(fire_state(&conn, "evt_aud_1"), dormant());
           append_new(&conn, &cue_event("evt_aud_e2", "deploy staging"));
           assert_eq!(fire_state(&conn, "evt_aud_1"), fired_by("evt_aud_e2"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn other_principal_event_does_not_fire() {
           let path = intention_path("cue-other-principal");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_prn_1", "check the migration", &word_cue(&["deploy", "staging"]));
           append_new(
               &conn,
               &NewSourceEvent {
                   principal_id: "prn_other",
                   ..cue_event("evt_prn_e1", "deploy staging")
               },
           );
           assert_eq!(fire_state(&conn, "evt_prn_1"), dormant());
           append_new(&conn, &cue_event("evt_prn_e2", "deploy staging"));
           assert_eq!(fire_state(&conn, "evt_prn_1"), fired_by("evt_prn_e2"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn scoped_intention_fires_only_on_its_task() {
           let path = intention_path("cue-task");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_task_1",
               "run the migration check",
               &IntentionCue::Words {
                   words: &["deploy", "staging"],
                   task_scope: Some("tsk_deploy"),
                   expires_at: None,
               },
           );
           append_new(&conn, &cue_event("evt_task_e1", "deploy staging"));
           assert_eq!(fire_state(&conn, "evt_task_1"), dormant());
           append_new(
               &conn,
               &NewSourceEvent {
                   task_id: "tsk_deploy",
                   ..cue_event("evt_task_e2", "deploy staging")
               },
           );
           assert_eq!(fire_state(&conn, "evt_task_1"), fired_by("evt_task_e2"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn event_at_or_after_expiry_does_not_fire() {
           let path = intention_path("cue-expiry");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_exp_1",
               "run the migration check",
               &IntentionCue::Words {
                   words: &["deploy", "staging"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T12:00:00Z"),
               },
           );
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-10T12:00:00Z",
                   ..cue_event("evt_exp_e1", "deploy staging")
               },
           );
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-10T12:00:01Z",
                   ..cue_event("evt_exp_e2", "deploy staging")
               },
           );
           assert_eq!(fire_state(&conn, "evt_exp_1"), dormant());
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-10T11:59:59Z",
                   ..cue_event("evt_exp_e3", "deploy staging")
               },
           );
           assert_eq!(fire_state(&conn, "evt_exp_1"), fired_by("evt_exp_e3"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn event_time_in_another_form_fires_nothing_that_expires() {
           let path = intention_path("cue-expiry-form");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_form_1",
               "run the migration check",
               &IntentionCue::Words {
                   words: &["deploy"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T12:00:00Z"),
               },
           );
           create_words(&conn, "evt_form_2", "check the dashboards", &word_cue(&["staging"]));
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-10T11:00:00+00:00",
                   ..cue_event("evt_form_e1", "deploy staging")
               },
           );
           assert_eq!(fire_state(&conn, "evt_form_1"), dormant());
           assert_eq!(fire_state(&conn, "evt_form_2"), fired_by("evt_form_e1"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn earlier_event_does_not_fire_a_later_intention() {
           use super::fire_word_cues;
           let path = intention_path("cue-seq");
           let conn = open(&path).expect("open");
           let early = cue_event("evt_seq_early", "deploy staging");
           append_new(&conn, &early);
           create_words(&conn, "evt_seq_1", "check the migration", &word_cue(&["deploy", "staging"]));
           assert_eq!(fire_state(&conn, "evt_seq_1"), dormant());
           fire_word_cues(&conn, &early).expect("match the earlier event again");
           assert_eq!(fire_state(&conn, "evt_seq_1"), dormant());
           append_new(&conn, &cue_event("evt_seq_late", "deploy staging"));
           assert_eq!(fire_state(&conn, "evt_seq_1"), fired_by("evt_seq_late"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn create_text_never_cues() {
           let path = intention_path("cue-create-text");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_own_1", "check the migration", &word_cue(&["deploy", "staging"]));
           create_words(&conn, "evt_own_2", "deploy staging went out", &word_cue(&["release"]));
           assert_eq!(fire_state(&conn, "evt_own_1"), dormant());
           assert_eq!(fire_state(&conn, "evt_own_2"), dormant());
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn only_a_dormant_intention_fires() {
           let path = intention_path("cue-states");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_st_acked", "check the queue", &word_cue(&["deploy"]));
           create_words(&conn, "evt_st_cancelled", "check the logs", &word_cue(&["deploy"]));
           create_words(&conn, "evt_st_fired", "check the alerts", &word_cue(&["deploy"]));
           create_words(&conn, "evt_st_dormant", "check the disk", &word_cue(&["deploy"]));
           set_state(&conn, "evt_st_acked", "acked");
           set_state(&conn, "evt_st_cancelled", "cancelled");
           set_state(&conn, "evt_st_fired", "fired");
           append_new(&conn, &cue_event("evt_st_e1", "deploy"));
           assert_eq!(fire_state(&conn, "evt_st_acked"), ("acked".to_string(), None));
           assert_eq!(fire_state(&conn, "evt_st_cancelled"), ("cancelled".to_string(), None));
           assert_eq!(fire_state(&conn, "evt_st_fired"), fired_by("evt_trigger"));
           assert_eq!(fire_state(&conn, "evt_st_dormant"), fired_by("evt_st_e1"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn fired_intention_leaves_the_word_index() {
           let path = intention_path("cue-index");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_idx_1", "check the migration", &word_cue(&["deploy", "staging"]));
           create_words(&conn, "evt_idx_2", "check the graphs", &word_cue(&["deploy", "rollback"]));
           let index_rows = |intention_id: &str| -> i64 {
               conn.query_row(
                   "SELECT COUNT(*) FROM intention_word WHERE intention_id = ?1",
                   (intention_id,),
                   |row| row.get(0),
               )
               .expect("count index rows")
           };
           assert_eq!(index_rows("evt_idx_1"), 2);
           assert_eq!(index_rows("evt_idx_2"), 2);
           append_new(&conn, &cue_event("evt_idx_e1", "deploy staging"));
           assert_eq!(fire_state(&conn, "evt_idx_1"), fired_by("evt_idx_e1"));
           assert_eq!(index_rows("evt_idx_1"), 0);
           assert_eq!(index_rows("evt_idx_2"), 2);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn repeated_event_fires_nothing() {
           let path = intention_path("cue-repeat");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_rep_1", "check the migration", &word_cue(&["deploy"]));
           append_new(&conn, &cue_event("evt_rep_e1", "worker started"));
           let again = append_source_event(&conn, &cue_event("evt_rep_e1", "deploy staging"))
               .expect("append again");
           assert_eq!(again, AppendReport::AlreadyStored);
           assert_eq!(fire_state(&conn, "evt_rep_1"), dormant());
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn one_event_fires_several_intentions() {
           let path = intention_path("cue-several");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_sev_1", "check the queue", &word_cue(&["deploy"]));
           create_words(&conn, "evt_sev_2", "check the logs", &word_cue(&["staging"]));
           create_words(&conn, "evt_sev_3", "check the alerts", &word_cue(&["deploy", "staging"]));
           append_new(&conn, &cue_event("evt_sev_e1", "deploy staging"));
           assert_eq!(fire_state(&conn, "evt_sev_1"), fired_by("evt_sev_e1"));
           assert_eq!(fire_state(&conn, "evt_sev_2"), fired_by("evt_sev_e1"));
           assert_eq!(fire_state(&conn, "evt_sev_3"), fired_by("evt_sev_e1"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn matcher_reads_the_same_index_rows_from_10_to_10000_held() {
           use super::{fire_word_cues, WORD_LOOKUP_SQL};
           let path = intention_path("cue-flat");
           let conn = open(&path).expect("open");
           conn.execute_batch("PRAGMA synchronous = OFF; PRAGMA journal_mode = MEMORY;")
               .expect("faster test writes");
           create_words(
               &conn,
               "evt_flat_target",
               "run the migration check",
               &word_cue(&["deploy", "staging"]),
           );
           let mut held = 1;
           let mut index_rows_read = Vec::new();
           for (round, size) in [10, 100, 1_000, 10_000].into_iter().enumerate() {
               while held < size {
                   // The cap is 200 per pair: the target's pair takes 199 more,
                   // and the rest go to other audiences, 200 each.
                   let audience = if held < 200 {
                       "claude-code".to_string()
                   } else {
                       format!("aud_flat_{}", held / 200)
                   };
                   let event_id = format!("evt_flat_{held}");
                   let word = format!("f{held}");
                   let words = [word.as_str()];
                   let report = intend(
                       &conn,
                       &NewSourceEvent {
                           audience: &audience,
                           ..create_event(&event_id, "check the queue", SourceTrust::Observed)
                       },
                       &word_cue(&words),
                   )
                   .expect("filler");
                   assert_eq!(report, IntendReport::Created);
                   held += 1;
               }
               let event_id = format!("evt_flat_probe_{round}");
               let probe = cue_event(&event_id, "deploy to production");
               append_new(&conn, &probe);
               index_rows_read.push(fire_word_cues(&conn, &probe).expect("match"));
           }
           assert_eq!(index_rows_read, vec![1, 1, 1, 1]);
           assert_eq!(fire_state(&conn, "evt_flat_target"), dormant());
           let mut plan = conn
               .prepare(&format!("EXPLAIN QUERY PLAN {WORD_LOOKUP_SQL}"))
               .expect("plan");
           let details: Vec<String> = plan
               .query_map(("prn_abhishek", "claude-code", "deploy"), |row| row.get(3))
               .expect("plan rows")
               .collect::<Result<_, _>>()
               .expect("plan details");
           assert!(
               !details.is_empty() && details.iter().all(|detail| detail.starts_with("SEARCH")),
               "the word lookup must search the index, not scan: {details:?}"
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn every_snowball_contraction_splits_through_event_words() {
           use super::{event_words, COMMON_WORDS, CONTRACTION_PIECES};
           const CONTRACTIONS: &str = "i'm you're he's she's it's we're they're i've you've we've \
               they've i'd you'd he'd she'd we'd they'd i'll you'll he'll she'll we'll they'll \
               isn't aren't wasn't weren't hasn't haven't hadn't doesn't don't didn't won't \
               wouldn't shan't shouldn't can't couldn't mustn't let's that's who's what's here's \
               there's when's where's why's how's";
           let contractions: Vec<&str> = CONTRACTIONS.split_whitespace().collect();
           assert_eq!(contractions.len(), 50);
           for contraction in contractions {
               let curly = contraction.replace('\'', "\u{2019}");
               for form in [contraction.to_string(), curly] {
                   let pieces = event_words(&form);
                   assert_eq!(pieces.len(), 2, "{form} must split into two pieces: {pieces:?}");
                   for piece in &pieces {
                       assert!(
                           COMMON_WORDS.contains(&piece.as_str())
                               || CONTRACTION_PIECES.contains(&piece.as_str()),
                           "piece {piece} of {form} is on neither list"
                       );
                   }
               }
           }
       }
   ```

9. **Docs**, in a separate commit:
   - `../.claude/CLAUDE.md`: after the F-53 bullet, add: "- F-47: `append_source_event` now stores an event and fires its word reminders in one transaction. When it stores an event, every dormant word intention of the same principal and audience fires when all its words appear in the event text (split at every character that is not a letter or digit, lowercased), its `task_scope` (if any) equals the event's task, its create request has a smaller `seq`, and its `expires_at` (if any) is after the event's `occurred_at` written as `YYYY-MM-DDTHH:MM:SSZ`. A fired intention gets `fired` and `fired_by_event_id` and leaves the new `intention_word` index; the trigger's trust stays in the log. A repeat fires nothing, and a create's own text never cues. That slice adds no column to an existing table and does not list due items, ack, cancel, re-arm, or rebuild." In the F-53 bullet, replace "Numbers may skip: a repeat that stores nothing still uses one up." with "Numbers may skip, and no stored row's number is given to another row."
   - `prd/P00-foundation.md` §4: replace "A repeat that stores nothing still uses one up:" with "No stored row's number is given to another row. A repeat through `append_source_event`, which commits even when it stores nothing, still uses one up:", and after "(SQLite 3.54.1, bundled by rusqlite 0.41.1; run on a scratch copy of `6ebc89b` with the F-53 schema, 2026-11-10)." add " A repeated `intend` rolls its transaction back and uses none (memo O-027)."
   - `prd/P01-intentions.md` §9, the F-47 row's state cell: replace "ready, ticket in" with "done, PR #(its number), ticket in", keep the link, and delete everything after the link in that cell, so it reads like the F-58 row.
   - `intentions-v1.md`: in the status line, after "the rule F-58 added is marked *(F-58)*." add " F-47 (a later event of the same pair fires a dormant word reminder once, through a word index) is done."; in §10, replace "F-56, F-57, and F-58 are done." with "F-56, F-57, F-58, and F-47 are done."
   - This file: in the Status paragraph at the top, replace "F-47 (a later event of the same pair fires a dormant word reminder once) was filled and is ready. Build order now: F-47, then F-59 (the miss and lure sets, tests only; the owner's choice on memo O-028), then F-48." with "F-47 (a later event of the same pair fires a dormant word reminder once) is done. Build order now: F-59 (its ticket is filled after F-47 merges), then F-48." Then set this ticket's **Status** to done with what was learned.
**Acceptance:**
- WHEN an event of the same principal and audience, appended after a dormant word intention's create request, contains every focal word as a whole word (case ignored, split at every character that is not a letter or digit) THEN `append_source_event` SHALL return `Stored` AND the intention SHALL be `fired` with `fired_by_event_id` that event's id.
- WHEN that event's `source_trust` is `untrusted` THEN it SHALL still fire the intention AND `read_event_meta` for `fired_by_event_id` SHALL return `untrusted`.
- WHEN a second matching event is appended after the fire THEN `fired_by_event_id` SHALL still name the first event.
- WHEN the event lacks a focal word as a whole word, OR comes from another audience, OR from another principal, OR has a `task_id` other than the intention's `task_scope` THEN the intention SHALL stay `dormant`.
- WHEN the intention has `expires_at` AND the event's `occurred_at` is at or after it, OR is not in the form `YYYY-MM-DDTHH:MM:SSZ` THEN the intention SHALL stay `dormant`; an intention without `expires_at` SHALL fire on the same event.
- WHEN the matcher runs on an event appended before the intention's create request THEN the intention SHALL stay `dormant`.
- WHEN an `intention.create` request's text contains another reminder's focal words THEN that reminder SHALL stay `dormant`.
- WHEN a matching event is appended to an `acked`, `cancelled`, or `fired` intention THEN its state and `fired_by_event_id` SHALL not change.
- WHEN an already stored event is appended again THEN `append_source_event` SHALL return `AlreadyStored` AND fire nothing.
- WHEN one event cues several dormant intentions THEN each SHALL fire with that event's id.
- WHEN an intention fires THEN its `intention_word` rows SHALL be removed AND another intention's rows SHALL stay.
- WHEN 10, 100, 1,000, and 10,000 word intentions are held THEN the matcher SHALL read the same number of word-index rows for the same event (one) AND the word lookup's query plan SHALL contain only `SEARCH` steps.
- WHEN each of Snowball's 50 contractions, with a straight or a curly apostrophe, goes through `event_words` THEN it SHALL give two pieces, each on `COMMON_WORDS` or `CONTRACTION_PIECES`.
- WHEN a refused create's `event_id` is sent again by the same principal on another audience, OR by another principal on the same audience THEN `intend` SHALL return `Invalid("event_id: already used")`.
- WHEN the 86 existing tests run THEN each SHALL pass without an edit.
**Verify:** from the repo root, run:

```bash
cargo test --manifest-path engine/Cargo.toml --quiet -- --test-threads=1
python3 -m pytest contract/ -q
cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets
```

Pass means:
- 103 Rust tests passed (86 old, 2 replay, 15 F-47) and `7 passed`; the run takes about 20 to 40 seconds, most of it the 10,000-reminder test;
- clippy prints no warning;
- the section 19 block check against `origin/main` prints `locked-ok`.

Build it in four commits:
1. The two replay tests (Change 7). They pass at once, `88 passed`, because `intend` is already right; breaks 1 and 2 below are their proof.
2. The F-47 helpers and tests (Change 8), with Change 1, Change 2, and the three new items of Change 3 (`event_words`, `WORD_LOOKUP_SQL`, `fire_word_cues`) so the tests compile, but not the new `append_source_event` body and not Change 6. Then run the tests: `91 passed; 12 failed`. The 12 are every new test that needs a fire or an index row: `later_event_with_every_word_fires_once`, `event_missing_a_word_does_not_fire`, `other_audience_event_does_not_fire`, `other_principal_event_does_not_fire`, `scoped_intention_fires_only_on_its_task`, `event_at_or_after_expiry_does_not_fire`, `event_time_in_another_form_fires_nothing_that_expires`, `earlier_event_does_not_fire_a_later_intention`, `only_a_dormant_intention_fires`, `fired_intention_leaves_the_word_index`, `one_event_fires_several_intentions`, and `matcher_reads_the_same_index_rows_from_10_to_10000_held`. `create_text_never_cues`, `repeated_event_fires_nothing`, and `every_snowball_contraction_splits_through_event_words` already pass, and the compiler warns that `event_words`, `WORD_LOOKUP_SQL`, and `fire_word_cues` are never used, which is expected at this commit. Commit this state.
3. The rest of Changes 3 to 6. Now 103 pass.
4. The docs (Change 9).

Then make 16 breaks, one at a time, restoring with `git checkout -- engine/src/lib.rs` between them. Each must fail exactly what is named and no other test (`102 passed; 1 failed` unless another count is given). A compiler warning about an unused variable is expected where noted.
1. In `intend`'s repeat branch, delete the line `&& meta.principal_id == event.principal_id` → only `same_audience_other_principal_cannot_replay_a_refused_create`.
2. In the same place, delete the line `&& meta.audience == event.audience` → only `same_principal_other_audience_cannot_replay_a_refused_create`.
3. In `fire_word_cues`, change `.all(|word| pieces.contains(word))` to `.any(|word| pieces.contains(word))` → `event_missing_a_word_does_not_fire`, `fired_intention_leaves_the_word_index`, and `matcher_reads_the_same_index_rows_from_10_to_10000_held` (`100 passed; 3 failed`): a reminder fires on one of its words.
4. In `WORD_LOOKUP_SQL`, delete `AND audience = ?2` → only `other_audience_event_does_not_fire`.
5. In `WORD_LOOKUP_SQL`, delete `principal_id = ?1 AND ` → `other_principal_event_does_not_fire` and `matcher_reads_the_same_index_rows_from_10_to_10000_held` (`101 passed; 2 failed`): without the principal the lookup no longer starts with the primary key's first column, so the cost test's query-plan check fails.
6. Delete the three lines `if task_scope.is_some_and(|scope| scope != event.task_id) { continue; }` → only `scoped_intention_fires_only_on_its_task` (warning: `task_scope` unused).
7. Change `*time < expires` to `*time <= expires` → only `event_at_or_after_expiry_does_not_fire`.
8. Change `let event_time = normal.filter(|time| time.as_str() == event.occurred_at);` to `let event_time = Some(event.occurred_at.to_string());` → only `event_time_in_another_form_fires_nothing_that_expires` (warning: `normal` unused).
9. Delete the three lines `if created_seq >= event_seq { continue; }` → only `earlier_event_does_not_fire_a_later_intention` (warnings: `event_seq` and `created_seq` unused).
10. In `intend`, add the line `fire_word_cues(&tx, event)?;` right before `if let Some(refusal) = policy_refusal(&tx, event, &checked)? {` → only `create_text_never_cues`.
11. In `fire_word_cues`, delete ` AND i.state = 'dormant'` → only `only_a_dormant_intention_fires`.
12. In the `DELETE FROM intention_word` loop, change `for word in words.split(' ') {` to `for word in words.split(' ').take(0) {` → only `fired_intention_leaves_the_word_index`.
13. In `append_source_event`, replace the three lines `if report == AppendReport::Stored { fire_word_cues(&tx, event)?; }` with `fire_word_cues(&tx, event)?;` → only `repeated_event_fires_nothing`: a repeat with other text would fire a reminder from text that was never stored.
14. Add the line `break;` right after the `DELETE FROM intention_word` loop's closing `}`, inside the loop over candidates → only `one_event_fires_several_intentions`.
15. In `WORD_LOOKUP_SQL`, change `AND word = ?3` to `AND ?3 IS NOT NULL`, so every index row of the pair is read (a scan by another name) → only `matcher_reads_the_same_index_rows_from_10_to_10000_held`: the rows it reads grow with the reminders held instead of staying at one.
16. In `event_words`, change `!c.is_alphanumeric()` to `!c.is_alphanumeric() && c != '\u{2019}'`, so a curly apostrophe no longer splits → only `every_snowball_contraction_splits_through_event_words`.

Restore and rerun to 103 passed.
**Must not:**
- add the miss and lure sets of spec §12 refinement 5 (they are F-59, a test-only step after this one, with the Grok 4.7 second opinion; the owner's choice, memo O-028 Q1);
- add a column to `intention` or any other existing table, change `IntentionRecord`, or copy the trigger's trust anywhere (the owner's choice, memo O-028 Q4: it stays in the log under `fired_by_event_id`);
- change `insert_source_event`, `check_words`, `check_time`, `policy_refusal`, `read_refusal`, `COMMON_WORDS`, `CONTRACTION_PIECES`, or any message;
- run the matcher on a repeat, from `intend`, or on an `intention.` request;
- check, refuse, or rewrite an event's `occurred_at` in `append_source_event` (memo O-020 is the owner's call), or read a clock;
- do arithmetic on `seq` (no `seq + 1`, no counting rows between two numbers): numbers may skip, and only their order counts (memo O-027, planner choice a);
- migrate, check, or refuse a file written before F-53 or before this step, or fill `intention_word` from rows that already exist (F-50 rebuilds; P00 §4);
- add ack, cancel, re-arm, the due list, `next_due_at`, the `expired_unfired` flag, or rebuild (F-48, F-49, F-50);
- add an index on `intention` or fix `intend`'s whole-table duplicate scan (found while planning; its own step if wanted), or add any other index, setting, or dependency;
- wrap `fire_word_cues`, `event_words`, `read_event_seq`, or `read_event_meta` in an adapter or a tool, or give them a scope (P00 §5; P10 checks this);
- reword F-58's **Status** (memo O-025);
- edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — builds spec §5's word cue and §12 refinement 1's word index: a reminder that waited on words now fires once on the first later event of its own pair that holds them all, and the lookup reads only the event's own words.

### F-59 — Miss and lure sets for the word matcher (tests only)

**Status:** done (PR #68). Learned: the whole ticket ran as written, and every value held. 107 Rust tests passed (103 old, 4 new), `python3 -m pytest contract/ -q` printed `7 passed`, clippy printed nothing with `--all-targets`, and the diff to `engine/src/lib.rs` is 111 added lines and none removed, all after F-47's last test. Published rates: exact 5 of 5 under both rules; miss set "all words" 0 of 9 and "any one word" 2 of 9; lure set "all words" 6 of 9 and "any one word" 9 of 9. P01 §7's falsifier is not met and the all-words rule stays. The five breaks each failed exactly the tests the ticket names: break 1 `106 passed; 1 failed`, break 2 `105; 2`, break 3 `102; 5`, break 4 `105; 2`, break 5 `106; 1`. Memo O-031 is still open: its two cases are pinned as misses here, and its fix step must flip them. Grok 4.7 did not read the sets (no go given when it is billed); Opus 5.5 in a fresh session reviews the build PR instead. Registered 2026-11-10 from the owner's answer to memo O-028 Q1 (decision D-057 Q1). Filled 2026-11-11, after F-47 merged (PR #66, `4dbabeb`). The whole step was run on a scratch copy of `4dbabeb` before this brief was written: 107 Rust tests passed, clippy printed nothing with `--all-targets`, and each of the five breaks below failed exactly the tests it names.
**PR:** one.
**Depends on:** F-47 done (PR #66, `4dbabeb`): the sets run against its matcher and its `event_words`. The counts below assume F-47's 103 tests.
**Blocks:** nothing uses these tests. F-48 comes next in build order. A later fix of memo O-031 will flip the two miss-set cases marked "(memo O-031)" and must change their expected values in its own step (working standard, section 19).
**Research:** none. On 2026-11-11, standalone `rustc` 1.98.0 confirmed how the two O-031 cases split (see **Today**). The PR #66 senior review used a trigger to show that the rollback holds when a fire fails, and the scratch run used a stronger trigger, on the delete from `intention_word`.
**Model:** sonnet, high effort — the brief gives every line of code and every expected value.
**Senior review:** required — the sets are the yardstick that P01 §7's falsifier reads ("the yardstick a proof test measures with", `prd/index.md`). Opus 5.5, in a fresh session, reviews this ticket before it merges, so the sets are fixed before anyone builds them. On the build PR, Grok 4.7 reads the sets and the diff before merge, if Abhishek gives his go when it is billed per token. Without that go, Opus 5.5 reads the build PR in a fresh session, and the PR says the other-company check was not done.
**Confidence:** 0.92 — the scratch run above. It is not higher because the words in the sets are the planner's choice, and no model from another company has read them yet.
**Serves:** `intentions-v1.md` §12 refinement 5; `prd/P01-intentions.md` §7 (the "All focal words must appear" row and the falsifier) and §8 (accented forms belong to the measured miss set); memo O-031 (its two Unicode cases, and review note N1 from the PR #66 senior review).
**Files:** `../engine/src/lib.rs` (tests only, at the end of `mod tests`); `steps.md` (the Status paragraph at the top, and this ticket's **Status**); `prd/P01-intentions.md` (one new paragraph in §7, plus the lead sentence of §9 and its F-59 row); `intentions-v1.md` (the status line, the done-slices sentence of §10, and one sentence at the end of §12 refinement 5); `../.claude/CLAUDE.md` (one bullet).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 103 tests and their helpers. The new struct, helper, and tests go at the end of that block, after F-47's last test (`every_snowball_contraction_splits_through_event_words`). `run_set` imports `event_words` inside its own body, as F-47's tests do, so no `use` list in the block is edited.
**Today:**
- After F-47 there are 103 Rust tests. `event_words` (`../engine/src/lib.rs` line 408) splits an event's text at every character that is not a letter or digit, then lowercases each piece. `fire_word_cues` (line 447) fires a reminder only when **every** one of its words is among those pieces (`.all(...)`, line 489).
- No test runs a fixed set of inflected, paraphrased, or lure events. Nothing computes the rival rule "any one word", and no miss or false-alarm rate has been published, although P01 §7 and spec §12 refinement 5 ask for both rules' rates.
- Memo O-031, confirmed with `rustc` 1.98.0 on 2026-11-11: `DEPLOY İSTANBUL` gives the pieces `deploy` and `i\u{307}stanbul`, because `İ` (U+0130) lowercases to `i` plus a combining dot (U+0307) that is not split off once the word is one piece. So the cue `istanbul` never matches. In the NFD text `cafe\u{301}`, the accent U+0301 is not a letter, so the text splits into `cafe` and the cue `café` (NFC, U+00E9) misses. Both fail by missing a fire, never by firing for another pair. `intend` cannot store either cue in the other form: `check_words` refuses a word that holds U+0307 or U+0301, because neither is alphanumeric.
- **Found while planning (memo O-031):** the fix O-031 suggests, lowercasing before the split, does not fix `İ`. Lowercasing first gives `i`, U+0307, `stanbul`, and the split at U+0307 gives `i` and `stanbul`, so the cue still misses. A fix must drop U+0307 after lowercasing, or fold case in some other way. That is for the fix step, not this one.
- `append_source_event` (lines 384–400) inserts the event and fires its cues inside one transaction. The PR #66 senior review (https://github.com/abhisheksharma001/fauna-memory/pull/66#issuecomment-6777514773, note N1) found that no test pins what happens when the fire step fails. Its probe, a trigger that refuses the update, showed the event absent, the intention still dormant, and the index rows kept.
**Change:** tests only. No production line changes.
1. **Helper.** At the end of `mod tests`, after `every_snowball_contraction_splits_through_event_words`, add this struct and this helper. Neither is a test:

   ```rust
       /// Not a test. One event of a miss or lure set (spec §12 refinement 5): a
       /// reminder's words, an event body, and whether FAUNA's rule ("all words")
       /// and the rival rule ("any one word") fire on it today.
       struct SetCase {
           label: &'static str,
           words: &'static [&'static str],
           body: &'static str,
           all_fires: bool,
           any_fires: bool,
       }

       /// Not a test. Runs each case in its own file: creates the reminder with
       /// `create_words`, appends the event with `cue_event`, and compares FAUNA's
       /// fire with `all_fires`. The rival rule is computed here on the same
       /// `event_words` pieces and compared with `any_fires`. Prints one line per
       /// case (seen with `--nocapture`) and returns how many cases fired under
       /// each rule: (all words, any one word).
       fn run_set(set: &str, cases: &[SetCase]) -> (usize, usize) {
           use super::event_words;
           let (mut all_count, mut any_count) = (0, 0);
           for (n, case) in cases.iter().enumerate() {
               let path = intention_path(&format!("set-{set}-{n}"));
               let conn = open(&path).expect("open");
               create_words(&conn, "evt_set_r", "check the set reminder", &word_cue(case.words));
               append_new(&conn, &cue_event("evt_set_e", case.body));
               let all_fired = fire_state(&conn, "evt_set_r") == fired_by("evt_set_e");
               let pieces = event_words(case.body);
               let any_fired = case.words.iter().any(|word| pieces.contains(*word));
               println!("{set} | {} | all words: {all_fired} | any one word: {any_fired}", case.label);
               assert_eq!(all_fired, case.all_fires, "{set} / {}: all words", case.label);
               assert_eq!(any_fired, case.any_fires, "{set} / {}: any one word", case.label);
               all_count += usize::from(all_fired);
               any_count += usize::from(any_fired);
               drop(conn);
               let _ = std::fs::remove_file(&path);
           }
           (all_count, any_count)
       }
   ```

   `run_set` gives each case its own file, so a case's reminder can be fired only by that case's event, and the duplicate rule (same words, same text) never meets a reminder from an earlier case. The rival rule is computed in the test from the same `event_words` pieces the engine uses, so the two rules differ only in "all" against "any" *(planner: the rival is not added to the engine, because this step changes no production line)*.
2. **Tests.** Add these four after the helper. The first three run the sets; the fourth is review note N1. Its trigger refuses the delete from `intention_word` that comes after the fire's `UPDATE`, so the fire has half happened when it fails: without the transaction, the event would stay stored and the reminder `fired`. Copy each value exactly. Escapes such as `\u{e9}` and `\u{301}` are there on purpose: they fix whether a character is one code point or a letter plus a combining mark, which a copy and paste could otherwise change.

   ```rust
       #[test]
       fn exact_cues_fire_under_both_rules() {
           let cases = [
               SetCase { label: "same word", words: &["invoice"], body: "send the invoice today", all_fires: true, any_fires: true },
               SetCase { label: "capitals and punctuation", words: &["deploy", "staging"], body: "DEPLOY to Staging, now.", all_fires: true, any_fires: true },
               SetCase { label: "other order", words: &["deploy", "staging"], body: "staging first, then deploy", all_fires: true, any_fires: true },
               SetCase { label: "symbols around the words", words: &["deploy", "staging"], body: "(deploy)/[staging]", all_fires: true, any_fires: true },
               SetCase { label: "accented word in the same form", words: &["caf\u{e9}"], body: "meet at the caf\u{e9}", all_fires: true, any_fires: true },
           ];
           assert_eq!(run_set("exact", &cases), (5, 5));
       }

       #[test]
       fn miss_set_rates_for_both_rules() {
           let cases = [
               SetCase { label: "plural", words: &["invoice"], body: "the invoices are ready", all_fires: false, any_fires: false },
               SetCase { label: "past tense", words: &["invoice"], body: "we invoiced the client", all_fires: false, any_fires: false },
               SetCase { label: "paraphrase", words: &["invoice"], body: "send the client their bill", all_fires: false, any_fires: false },
               SetCase { label: "first word inflected", words: &["deploy", "staging"], body: "deployed to staging", all_fires: false, any_fires: true },
               SetCase { label: "both words inflected", words: &["deploy", "staging"], body: "deploying the staged build", all_fires: false, any_fires: false },
               SetCase { label: "first word paraphrased", words: &["deploy", "staging"], body: "ship it to staging", all_fires: false, any_fires: true },
               SetCase { label: "both words paraphrased", words: &["deploy", "staging"], body: "push the release to pre-prod", all_fires: false, any_fires: false },
               SetCase { label: "dotted capital I (memo O-031)", words: &["istanbul"], body: "DEPLOY \u{130}STANBUL", all_fires: false, any_fires: false },
               SetCase { label: "decomposed accent (memo O-031)", words: &["caf\u{e9}"], body: "meet at the cafe\u{301}", all_fires: false, any_fires: false },
           ];
           assert_eq!(run_set("miss", &cases), (0, 2));
       }

       #[test]
       fn lure_set_rates_for_both_rules() {
           let cases = [
               SetCase { label: "one word, other sense", words: &["deploy", "staging"], body: "the theatre is staging a new play", all_fires: false, any_fires: true },
               SetCase { label: "both words, other sense", words: &["deploy", "staging"], body: "the army will deploy troops from the staging area", all_fires: true, any_fires: true },
               SetCase { label: "after don't", words: &["deploy", "staging"], body: "don't deploy to staging yet", all_fires: true, any_fires: true },
               SetCase { label: "after don't, curly apostrophe", words: &["invoice"], body: "don\u{2019}t send the invoice", all_fires: true, any_fires: true },
               SetCase { label: "inside quoted text", words: &["deploy", "staging"], body: "the old guide says \"deploy to staging\"", all_fires: true, any_fires: true },
               SetCase { label: "quoted word", words: &["invoice"], body: "the word \"invoice\" comes from the French \"envoyer\"", all_fires: true, any_fires: true },
               SetCase { label: "one word only", words: &["deploy", "staging"], body: "deploy to production", all_fires: false, any_fires: true },
               SetCase { label: "one word, other sense (bank)", words: &["bank", "transfer"], body: "we walked along the river bank", all_fires: false, any_fires: true },
               SetCase { label: "both words, other senses", words: &["bank", "transfer"], body: "the transfer window shuts on the bank holiday", all_fires: true, any_fires: true },
           ];
           assert_eq!(run_set("lure", &cases), (6, 9));
       }

       #[test]
       fn failing_fire_rolls_back_the_append() {
           let path = intention_path("cue-rollback");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_rb_1", "check the migration", &word_cue(&["deploy", "staging"]));
           conn.execute_batch(
               "CREATE TRIGGER fail_fire BEFORE DELETE ON intention_word
                BEGIN SELECT RAISE(ABORT, 'fire refused by test'); END;",
           )
           .expect("trigger");
           let result = append_source_event(&conn, &cue_event("evt_rb_e1", "deploy to staging"));
           assert!(result.is_err(), "the append must fail when its fire fails");
           assert_eq!(read_source_event(&conn, "evt_rb_e1").expect("read"), None);
           assert_eq!(fire_state(&conn, "evt_rb_1"), dormant());
           let index_rows: i64 = conn
               .query_row(
                   "SELECT COUNT(*) FROM intention_word WHERE intention_id = 'evt_rb_1'",
                   [],
                   |row| row.get(0),
               )
               .expect("count");
           assert_eq!(index_rows, 2);
           conn.execute_batch("DROP TRIGGER fail_fire;").expect("drop trigger");
           append_new(&conn, &cue_event("evt_rb_e1", "deploy to staging"));
           assert_eq!(fire_state(&conn, "evt_rb_1"), fired_by("evt_rb_e1"));
           let _ = std::fs::remove_file(&path);
       }
   ```

   What the sets hold *(planner; Grok 4.7 is to read them, see **Senior review**)*:
   - **Exact set** (5 events). Each event holds every word of its reminder in the stored form, so both rules must fire on all five. P01 §7 says exact cues must deliver 100%, so a miss here would be a bug.
   - **Miss set** (9 events). A reader would want each to fire: plurals, other tenses, paraphrases, and the two memo O-031 Unicode forms. Today "all words" fires on none of them (miss rate 9 of 9) and "any one word" fires on 2 (miss rate 7 of 9).
   - **Lure set** (9 events). None should fire. Each uses a reminder's word in another sense, after "don't", inside quoted text, or alone (spec §12 refinement 5). "All words" fires on 6 (false-alarm rate 6 of 9), and "any one word" fires on all 9.
   - P01 §7's falsifier ("any one word" shows no more false alarms than "all words" on the lure set, and fewer misses) is **not met**. "Any one word" misses fewer (7 against 9) but raises more false alarms (9 against 6), so the all-words rule stays. This result is built in, not found: "any one word" fires on every event that "all words" fires on, so it can never raise fewer false alarms, and the falsifier could be met only by a lure set with no event holding part of a reminder's words. What the sets measure is the size of the gap: three lures hold only part of a reminder's words, and five of the nine miss cases have one-word reminders, where the two rules are the same.
   - Neither rate is a pass/fail gate (spec §12 refinement 5). The tests pin each case's outcome today, so any change to the matcher shows up as a failing case, and its expected value then changes in a step of its own.
3. **Docs**, after the tests pass. Write `<n>` as the PR number.
   - `prd/P01-intentions.md` §7: after the paragraph that starts "Exact-cue fixtures must deliver 100%", add this paragraph:

     > **Published (F-59, PR #<n>).** Exact cues: 5 of 5 fired under both rules. Miss set, 9 events a reader would expect to fire: "all words" fired on 0 (miss rate 9/9) and "any one word" on 2 (7/9). Lure set, 9 events that should not fire: "all words" fired on 6 (false-alarm rate 6/9) and "any one word" on 9 (9/9). The falsifier below is not met: "any one word" misses less but raises more false alarms, so the all-words rule stays. That outcome is built in, because "any one word" fires on every event "all words" fires on; the sets measure the size of the gap, not its direction. Each lure that "all words" fires holds all the reminder's words, used in another sense, after "don't", or inside quotes, which literal matching cannot tell apart. Two of the nine misses are memo O-031's Unicode cases (`İ`, and an accent written as a separate mark). The sets are the tests `exact_cues_fire_under_both_rules`, `miss_set_rates_for_both_rules`, and `lure_set_rates_for_both_rules` in `engine/src/lib.rs`.
   - `prd/P01-intentions.md` §9: in the lead sentence, "F-56, F-57, F-58, and F-47 are done" becomes "F-56, F-57, F-58, F-47, and F-59 are done". In the F-59 row, the state cell becomes `done, PR #<n>, ticket in [`../steps.md`](../steps.md#f-59--miss-and-lure-sets-for-the-word-matcher-tests-only)`.
   - `intentions-v1.md`: in the status line (line 3), right after "F-47 (a later event of the same pair fires a dormant word reminder once, through a word index) is done." add " F-59 (the miss and lure sets, tests only) is done; the rates are in [`prd/P01-intentions.md`](prd/P01-intentions.md) §7." In §10, replace "F-56, F-57, F-58, and F-47 are done." with "F-56, F-57, F-58, F-47, and F-59 are done." At the end of §12 refinement 5, add "*(F-59)* The rates are published in P01 §7."
   - `../.claude/CLAUDE.md`: after the F-47 bullet, add: "- F-59: tests only. Three tests run fixed exact, miss, and lure sets through the engine (\"all words\") and through a rival rule computed in the test (\"any one word\"), and pin each case's outcome; a fourth pins that a failing fire rolls back the whole append. No production line changed."
   - `steps.md`: in the Status paragraph at the top, replace "F-59 (the miss and lure sets for the word matcher, tests only) is ready. Build order now: F-59, then F-48." with "F-59 (the miss and lure sets for the word matcher, tests only) is done. Build order now: F-48 (its ticket is filled after F-59 merges)." Then set this ticket's **Status** to done, with what was learned.
**Acceptance:**
- WHEN an event holds every word of a reminder in its stored form, whatever the case, word order, or the symbols around it THEN both rules SHALL fire on it (5 of 5).
- WHEN the miss set runs THEN "all words" SHALL fire on none of its 9 events AND "any one word" SHALL fire on exactly "first word inflected" and "first word paraphrased" AND both O-031 Unicode cases SHALL miss under both rules.
- WHEN the lure set runs THEN "all words" SHALL fire on exactly the 6 lures that hold every word of their reminder AND "any one word" SHALL fire on all 9.
- WHEN the fire step fails inside `append_source_event` THEN the call SHALL return an error AND the event SHALL NOT be stored AND the reminder SHALL stay dormant with both of its index rows; WHEN the same event is appended again after the failure is removed THEN it SHALL be stored and SHALL fire the reminder.
**Verify:** `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, `python3 -m pytest contract/ -q`, and `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets`. Pass means:
- 107 Rust tests passed (103 old, 4 new), and `7 passed`;
- clippy prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`;
- `git diff origin/main -- engine/src/lib.rs` adds lines only after F-47's last test and removes none.

To see the published lines, run `cargo test --manifest-path engine/Cargo.toml both_rules -- --nocapture --test-threads=1`. It prints one line per case, such as `lure | after don't | all words: true | any one word: true`. Copy them into the PR body.

The four tests pass as soon as they are written, because they pin what the code does today, so the breaks are the proof. After the commit, make five breaks in production code, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Each must fail exactly the tests named, with the first failing case named in the panic message:
1. In `append_source_event`, replace the six lines from `let tx = conn.unchecked_transaction()?;` to `tx.commit()?;` with `let report = insert_source_event(conn, event)?; if report == AppendReport::Stored { fire_word_cues(conn, event)?; }`, so there is no transaction → `106 passed; 1 failed`: only `failing_fire_rolls_back_the_append`.
2. In `event_words`, `.map(str::to_lowercase)` becomes `.map(str::to_string)` → `105 passed; 2 failed`: `exact_cues_fire_under_both_rules` (`exact / capitals and punctuation: all words`) and F-47's `later_event_with_every_word_fires_once`.
3. In `fire_word_cues`, `.all(|word| pieces.contains(word))` becomes `.any(|word| pieces.contains(word))` → `102 passed; 5 failed`: `miss_set_rates_for_both_rules` (`miss / first word inflected: all words`), `lure_set_rates_for_both_rules` (`lure / one word, other sense: all words`), and F-47's `event_missing_a_word_does_not_fire`, `fired_intention_leaves_the_word_index`, and `matcher_reads_the_same_index_rows_from_10_to_10000_held`.
4. In `event_words`, `.map(str::to_lowercase)` becomes `.map(|piece| { let lower = piece.to_lowercase(); lower.strip_suffix('s').map(str::to_string).unwrap_or(lower) })`, a crude stemmer → `105 passed; 2 failed`: `miss_set_rates_for_both_rules` (`miss / plural: all words`) and F-47's `every_snowball_contraction_splits_through_event_words` (the piece `s` becomes empty).
5. In `event_words`, `.map(str::to_lowercase)` becomes `.map(|piece| piece.to_lowercase().replace('\u{307}', ""))`, the first half of an O-031 fix → `106 passed; 1 failed`: only `miss_set_rates_for_both_rules` (`miss / dotted capital I (memo O-031): all words`).

Restore and rerun to 107 passed. The `café` case has no break: no change made with the standard library alone makes the NFD form match, which is why O-031 says its fix needs a new dependency.
**Must not:** change any production line; edit, skip, or delete an existing test; change a set's words, events, or expected values. If a value differs from this ticket, stop and report it as a finding, and do not edit it to pass. Do not fix memo O-031 or add a dependency (such as `unicode-normalization`). Do not add the rival rule to the engine. Do not edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — publishes spec §12 refinement 5's rates for both rules (decision D-057 Q1) and pins review note N1. Memo O-031's matcher fix stays open, in its own step.

### F-48 — The due list, the time cue, and next_due_at

**Status:** done (PR #70). Learned: the ticket ran as written, and every value held. 121 Rust tests passed (107 old, 14 new), `python3 -m pytest contract/ -q` printed `7 passed`, and clippy printed nothing with `--all-targets`. The budget test printed 1,000 bytes handed over at 10, 100, and 200 held, against 3,000, 30,000, and 60,000 if every reminder went in. The owner answered choice 3 on 2026-11-11: `next_due_at` takes `after` (P01 §10 D3).
**PR:** one.
**Depends on:** F-47 done (PR #66, `4dbabeb`) and F-59 done (PR #68, `d1c93c8`). The counts below assume F-59's 107 tests.
**Blocks:** F-49 (ack, cancel, re-arm: the due list is what an ack removes an item from, and F-49 replaces the `set_state` calls in F-48's tests with real acks; *correction 2026-11-12, F-49 ticket: F-48's tests are locked, so F-49 leaves those calls as they are and adds new tests with real acks instead*); F-50 (rebuild compares rows, not this list); P10's adapters (they print this list).
**Research:** none. The whole step was run on a scratch copy of `origin/main` (`d1c93c8`) on 2026-11-11 before this brief was written: 121 tests passed (107 old, 14 new), clippy printed nothing with `--all-targets`, `python3 -m pytest contract/ -q` printed `7 passed`, and each break below failed exactly the tests it names. A fresh Opus 5.5 review of this ticket (round 1, 2026-11-11) found two unpinned behaviours (another principal in `next_due_at`, the trigger's trust taken from the create); the tests and breaks 19 to 22 were added for them and the whole run repeated. A second fresh review (round 2, same day) found that pair isolation was tested only on time reminders, and that the read-only proof skipped the expired path and a full page; the tests now cover both, breaks 23 to 27 were added, and the run was repeated again. The owner then chose a `next_due_at` that takes `after` (P01 §10 D3); `next_due_at`, its test, the read-only test, and breaks 12, 14, 17, 19, 20, and 28 to 30 were rewritten for it, and the whole run was repeated a third time. A third fresh Opus 5.5 review of that rewrite (2026-11-11) approved it with text changes: the host must pass the same time as `after` that it passed as `now`; they were applied.
**Model:** sonnet, high effort — the brief gives every line of code and every expected value.
**Senior review:** required — Opus 5.5, in a fresh session, on the build PR. The PRD row said "not required: the budget and the order have exact tests". The planner raises it because this is the first call that hands reminder text to a consumer, and it must keep pairs apart and write nothing *(planner, open to objection; P01 §9 and `index.md` say so)*. No second opinion from another company is asked for.
**Confidence:** 0.90 — the scratch run above. It is not higher because the order key for a fired reminder is the planner's choice, and the owner has not ruled on it.
**Serves:** `intentions-v1.md` §7 (states and delivery, the token budget) and §12 refinement 6 (time cues, `next_due_at`); `prd/P01-intentions.md` §3 rules 5, 9, and 10, §5 (the API), §6 (the budget and nothing-due lines), and §7 (the "Due list under a budget" row); FR-27..30, FR-63; contract case 9.
**Files:** `../engine/src/lib.rs` (one new block of production code after `get_intention`, and new tests at the end of `mod tests`); `steps.md` (the Status paragraph at the top, and this ticket's **Status**); `prd/P01-intentions.md` (one new paragraph in §7, plus the lead sentence of §9 and its F-48 row); `intentions-v1.md` (the status line, the done-slices sentence of §10, §7); `../.claude/CLAUDE.md` (one bullet).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 107 tests and their helpers. The new `use` line, helpers, and tests go at the end of that block, after F-59's last test (`failing_fire_rolls_back_the_append`). The helpers `create_event`, `create_words`, `cue_event`, `append_new`, `fire_state`, `dormant`, `word_cue`, `intention_path`, and `set_state` already exist; use them and do not redefine any.
**Today:**
- After F-59 there are 107 Rust tests. `intend` stores a time cue (`IntentionCue::DueAt`) and a word cue with an optional `expires_at`. `get_intention` (`../engine/src/lib.rs` line 1268) returns one intention to its own pair. Nothing lists what is due: no `list_due_intentions`, no `next_due_at`, no `DueItem`.
- The `intention` table (line 223) holds `state` (`dormant`, `fired`, `acked`, `cancelled`), `text`, `words`, `due_at`, `expires_at`, `created_trust`, `created_occurred_at`, `task_scope`, and `fired_by_event_id`. A time cue has `due_at` and no `expires_at`; a word cue has `words` and may have `expires_at`. The `intention` table itself does not check this; it holds because `intend` copies the cue from `intention_spec`, whose checks (line 213) require it. So `COALESCE(due_at, expires_at)` is the one pending time of a dormant intention. Both columns are checked to be real UTC times in the form `YYYY-MM-DDTHH:MM:SSZ` at create time (`check_time`, line 987), so comparing them as text is the same as comparing them as times.
- The trigger's trust is not copied into the intention (memo O-028 Q4; spec §12 refinement 4). It is read from `source_event` through `fired_by_event_id`. P01 §5 says a due item carries that trust, so the list joins the log for it.
- No ack, cancel, or re-arm exists yet (F-49). A test that needs an `acked` or `cancelled` row sets the state with the existing helper `set_state` (F-57). The query keeps only `fired` and `dormant` rows, so such rows are never listed.
- `intention` has no index but its primary key. The due query reads the whole table. The cap of 200 active intentions per pair keeps the answer small; the scan itself is the same kind as `intend`'s whole-table duplicate scan, and fixing either is its own step if wanted (see **Must not**).
- Found in round 1 review, not fixed here (for F-49 and P10): P01 §2 says an expired reminder is "never revived by a late cue". The due list calls a word reminder `ExpiredUnfired` by the caller's `now`, but F-47 fires by the event's `occurred_at`. So an event delivered late, with `occurred_at` before `expires_at`, can turn a reminder already shown as expired into `Fired`. F-48 does not change firing. Filed as P01 §10 D4 and memo O-032, so F-49's planner must answer it.
**Choices (planner, open to the owner's objection; a reviewer or Abhishek may change any of them before the build):**
1. **Due time, for the order.** Oldest due first (P01 §5) needs one time per item. It is `due_at` for a time reminder, `expires_at` for an expired word reminder, and, for a fired one, the `occurred_at` of the event that fired it. They are compared as text, then `intention_id`. A fired reminder's trigger `occurred_at` is not checked to be a real time (memo O-020 is the owner's call), so an odd form sorts by its text; the order stays the same on every call. A fired reminder whose trigger event is not in the log (possible after P08's erasure) has no trigger time, so SQLite sorts it first, and its `fired_by_trust` is `None`; a test pins this. Sorting fired reminders by fire order (`seq`) instead would need no format check, but needs a column, which this step must not add.
2. **A bad `now` is an error.** `now` must be a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`, checked with `check_time`. Anything else returns `IntentionError::Invalid("now: must be a UTC time like 2026-11-10T09:00:00Z")`. Guessing would hide or show reminders silently.
3. **`next_due_at` takes `after`** (owner, 2026-11-11, P01 §10 D3; the plan PR already changed P01 §5 and spec §12 refinement 6 to match). It returns the earliest `due_at` or `expires_at` strictly after `after` among the pair's `dormant` intentions, or `None`. A host passes as `after` the same time it passed as `now` to the due-list read this follows, reading its clock once: a time at or before it is already due and is on that page, so the answer is the next time still to come, even while a due reminder waits for its ack. A later `after` would skip a reminder due in between (review 3); an earlier one is safe and only returns a time that is already due. A bad `after` returns `IntentionError::Invalid("after: must be a UTC time like 2026-11-10T09:00:00Z")`, as a bad `now` does, so the return type is `Result<Option<String>, IntentionError>`. *Both ticket reviews rated the earlier no-clock form major: until F-49's ack exists, a host timer set from it would fire at once, every time.*
4. **The item carries `fired_by_trust`** (P01 §5), though spec §7's list names only `fired_by_event_id`; spec §7 gains one sentence.
5. **No `expires_at` on the item.** Spec §7 does not list it, and an expired item says so with its reason. If a consumer needs the time, it reads `get_intention`.
6. **Defaults are constants.** Rust has no default arguments, so `DUE_DEFAULT_MAX_ITEMS` (5) and `DUE_DEFAULT_PREVIEW_BYTES` (200) are public constants, and the call takes the two numbers as plain arguments. Spec §7 says "defaults"; the adapters in P10 pass the constants.
7. **The budget is measured at 10, 100, and 200 held.** P01 §7 names 10, 100, and 1,000, but one pair may hold at most 200 active reminders, so the test stops at the cap.
**Change:**
1. **Production code.** In `../engine/src/lib.rs`, between the end of `get_intention` and `#[cfg(test)]`, add this block. Copy it exactly. It adds no `use` line, no dependency, and no column, and it changes no existing line.

   ```rust
   /// Why an intention is on the due list (spec section 7).
   ///
   /// `Fired` is a word reminder that a later event cued. `TimeDue` is a time
   /// reminder whose `due_at` is at or before the caller's `now`. `ExpiredUnfired`
   /// is a dormant word reminder whose `expires_at` is at or before `now`: it
   /// ended without its cue.
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DueReason {
       Fired,
       TimeDue,
       ExpiredUnfired,
   }

   /// One due reminder, as the due list hands it to a consumer.
   ///
   /// `preview` is the reminder text cut to the caller's `preview_bytes` at a
   /// character boundary, and `truncated` says whether anything was cut off; the
   /// full text comes from `get_intention`. `words` or `due_at` is the cue.
   /// `fired_by_event_id` and `fired_by_trust` are set only for `Fired`; the
   /// trust is read from that event in the log. `created_occurred_at` and
   /// `created_trust` come from the create request. The item has no lease,
   /// approval, action, executor, or command field (FR-30, contract case 9).
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct DueItem {
       pub intention_id: String,
       pub reason: DueReason,
       pub preview: String,
       pub truncated: bool,
       pub words: Option<String>,
       pub due_at: Option<String>,
       pub fired_by_event_id: Option<String>,
       pub fired_by_trust: Option<String>,
       pub created_occurred_at: String,
       pub created_trust: String,
       pub principal_id: String,
       pub audience: String,
       pub task_scope: Option<String>,
   }

   /// One page of the due list: at most `max_items` items, and how many more were
   /// due but left out.
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct DuePage {
       pub items: Vec<DueItem>,
       pub left_out: usize,
   }

   /// The defaults of spec section 7. `list_due_intentions` takes the numbers as
   /// arguments; an adapter that has no setting of its own passes these.
   pub const DUE_DEFAULT_MAX_ITEMS: usize = 5;
   pub const DUE_DEFAULT_PREVIEW_BYTES: usize = 200;

   /// `text` cut to at most `preview_bytes` bytes at a character boundary, and
   /// whether anything was cut off.
   fn cut_preview(text: &str, preview_bytes: usize) -> (String, bool) {
       if text.len() <= preview_bytes {
           return (text.to_string(), false);
       }
       let mut end = preview_bytes;
       while !text.is_char_boundary(end) {
           end -= 1;
       }
       (text[..end].to_string(), true)
   }

   /// The intentions of one principal and audience that are due at `now`, oldest
   /// due first, then by `intention_id`. The due time is the time cue's `due_at`,
   /// the expiry of an expired word reminder, or, for a fired one, the
   /// `occurred_at` of the event that fired it; the times are compared as text.
   /// `state` is `fired`, or `dormant` with `due_at` or `expires_at` at or before
   /// `now`. Acknowledged and cancelled intentions are never listed. A fired
   /// intention whose trigger event is not in the log has no trigger time and no
   /// trigger trust; SQLite sorts its missing time first.
   const DUE_SQL: &str = "SELECT i.intention_id, i.state, i.text, i.words, i.due_at,
               i.fired_by_event_id, f.source_trust, i.created_occurred_at,
               i.created_trust, i.principal_id, i.audience, i.task_scope
        FROM intention i LEFT JOIN source_event f ON f.event_id = i.fired_by_event_id
        WHERE i.principal_id = ?1 AND i.audience = ?2
          AND (i.state = 'fired'
               OR (i.state = 'dormant'
                   AND (i.due_at <= ?3 OR i.expires_at <= ?3)))
        ORDER BY CASE WHEN i.state = 'fired' THEN f.occurred_at
                      WHEN i.due_at IS NOT NULL THEN i.due_at
                      ELSE i.expires_at END,
                 i.intention_id";

   /// List what is due for `principal_id` and `audience` at the caller's `now`
   /// (spec section 7). `now` must be a real UTC time in the form
   /// `YYYY-MM-DDTHH:MM:SSZ`, otherwise the call returns `Invalid` naming `now`.
   /// The page holds at most `max_items` items, each with its text cut to
   /// `preview_bytes`, and `left_out` counts the due items that did not fit. It
   /// reads no clock and writes nothing: no event, no state. An item stays
   /// on the list on every call until it leaves `fired` or `dormant` (F-49 adds
   /// the ack that moves it).
   pub fn list_due_intentions(
       conn: &Connection,
       principal_id: &str,
       audience: &str,
       now: &str,
       max_items: usize,
       preview_bytes: usize,
   ) -> Result<DuePage, IntentionError> {
       check_time(conn, now, "now: must be a UTC time like 2026-11-10T09:00:00Z")?;
       let mut statement = conn.prepare(DUE_SQL)?;
       let mut rows = statement.query((principal_id, audience, now))?;
       let mut items = Vec::new();
       let mut due = 0;
       while let Some(row) = rows.next()? {
           due += 1;
           if items.len() == max_items {
               continue;
           }
           let state: String = row.get(1)?;
           let due_at: Option<String> = row.get(4)?;
           let reason = if state == "fired" {
               DueReason::Fired
           } else if due_at.is_some() {
               DueReason::TimeDue
           } else {
               DueReason::ExpiredUnfired
           };
           let text: String = row.get(2)?;
           let (preview, truncated) = cut_preview(&text, preview_bytes);
           items.push(DueItem {
               intention_id: row.get(0)?,
               reason,
               preview,
               truncated,
               words: row.get(3)?,
               due_at,
               fired_by_event_id: row.get(5)?,
               fired_by_trust: row.get(6)?,
               created_occurred_at: row.get(7)?,
               created_trust: row.get(8)?,
               principal_id: row.get(9)?,
               audience: row.get(10)?,
               task_scope: row.get(11)?,
           });
       }
       Ok(DuePage {
           left_out: due - items.len(),
           items,
       })
   }

   /// The earliest `due_at` or `expires_at` strictly after `after` among the
   /// `dormant` intentions of one principal and audience, or `None`, so a host can
   /// set one timer instead of polling (spec section 12, refinement 6). A host
   /// passes as `after` the same time it passed as `now` to the due-list read this
   /// follows, reading its clock once: a time at or before it is already due and is
   /// on that page, so it is skipped, and the answer is the next time still to
   /// come. A later `after` would skip a time due in between; an earlier one is
   /// safe and only returns a time that is already due. A fired, acknowledged, or cancelled intention has no pending time.
   /// `after` must be a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`,
   /// otherwise the call returns `Invalid` naming `after`. It writes nothing.
   pub fn next_due_at(
       conn: &Connection,
       principal_id: &str,
       audience: &str,
       after: &str,
   ) -> Result<Option<String>, IntentionError> {
       check_time(conn, after, "after: must be a UTC time like 2026-11-10T09:00:00Z")?;
       let next = conn.query_row(
           "SELECT MIN(COALESCE(due_at, expires_at)) FROM intention
            WHERE principal_id = ?1 AND audience = ?2 AND state = 'dormant'
              AND COALESCE(due_at, expires_at) > ?3",
           (principal_id, audience, after),
           |row| row.get(0),
       )?;
       Ok(next)
   }
   ```

   What it does, in plain terms: `DUE_SQL` picks every intention of the pair that is `fired`, or `dormant` with `due_at` or `expires_at` at or before `now`; a `dormant` row with neither time, an `acked` row, and a `cancelled` row never match. The loop counts every due row and builds an item only for the first `max_items`, so `left_out` is the count minus the items. `cut_preview` cuts the text at a character boundary at or below `preview_bytes`. Neither call writes.
2. **Tests.** At the end of `mod tests`, after `failing_fire_rolls_back_the_append`, add this block. It starts with the `use` line, then three helpers, then fourteen tests. Copy each value exactly. The escapes `\u{e9}` and `\u{1f600}` are there on purpose: they fix how many bytes a character takes.

   ```rust
       use super::{
           list_due_intentions, next_due_at, DueItem, DuePage, DueReason, DUE_DEFAULT_MAX_ITEMS,
           DUE_DEFAULT_PREVIEW_BYTES,
       };

       /// Not a test. Creates a time intention of `prn_abhishek` on `claude-code`
       /// and checks that it was created.
       fn create_time(conn: &rusqlite::Connection, event_id: &str, body: &str, due_at: &str) {
           let report = intend(
               conn,
               &create_event(event_id, body, SourceTrust::Observed),
               &IntentionCue::DueAt { due_at },
           )
           .expect("intend");
           assert_eq!(report, IntendReport::Created);
       }

       /// Not a test. The due page of `prn_abhishek` on `claude-code` at `now`,
       /// with the default budget.
       fn due_page(conn: &rusqlite::Connection, now: &str) -> DuePage {
           list_due_intentions(
               conn,
               "prn_abhishek",
               "claude-code",
               now,
               DUE_DEFAULT_MAX_ITEMS,
               DUE_DEFAULT_PREVIEW_BYTES,
           )
           .expect("list")
       }

       /// Not a test. The `(intention_id, reason)` of each item, in page order.
       fn due_order(page: &DuePage) -> Vec<(&str, DueReason)> {
           page.items
               .iter()
               .map(|item| (item.intention_id.as_str(), item.reason))
               .collect()
       }

       #[test]
       fn due_list_is_empty_when_nothing_is_due() {
           let path = intention_path("due-empty");
           let conn = open(&path).expect("open");
           assert_eq!(
               due_page(&conn, "2026-11-11T09:00:00Z"),
               DuePage { items: vec![], left_out: 0 }
           );
           create_words(&conn, "evt_de_w", "check the migration", &word_cue(&["deploy", "staging"]));
           create_time(&conn, "evt_de_t", "call the vendor back", "2026-11-12T09:00:00Z");
           assert_eq!(
               due_page(&conn, "2026-11-11T09:00:00Z"),
               DuePage { items: vec![], left_out: 0 }
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn fired_word_reminder_is_listed_on_every_call_until_it_leaves_fired() {
           let path = intention_path("due-fired");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_df_1", "check the migration", &word_cue(&["deploy", "staging"]));
           append_new(&conn, &cue_event("evt_df_e1", "deploy to staging"));
           let first = due_page(&conn, "2026-11-11T09:00:00Z");
           assert_eq!(due_order(&first), vec![("evt_df_1", DueReason::Fired)]);
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z"), first);
           assert_eq!(due_page(&conn, "2026-11-30T09:00:00Z"), first);
           // Any `now`, even one before the trigger's `occurred_at`.
           assert_eq!(due_page(&conn, "2026-11-01T00:00:00Z"), first);
           set_state(&conn, "evt_df_1", "acked");
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
           set_state(&conn, "evt_df_1", "cancelled");
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn time_reminder_is_due_at_its_time_and_after() {
           let path = intention_path("due-time");
           let conn = open(&path).expect("open");
           create_time(&conn, "evt_dt_1", "call the vendor back", "2026-11-11T09:00:00Z");
           assert_eq!(due_page(&conn, "2026-11-11T08:59:59Z").items, vec![]);
           let at = due_page(&conn, "2026-11-11T09:00:00Z");
           assert_eq!(due_order(&at), vec![("evt_dt_1", DueReason::TimeDue)]);
           let after = due_page(&conn, "2026-11-12T00:00:00Z");
           assert_eq!(due_order(&after), vec![("evt_dt_1", DueReason::TimeDue)]);
           assert_eq!(due_page(&conn, "2026-11-11T08:59:59Z").items, vec![]);
           assert_eq!(fire_state(&conn, "evt_dt_1"), dormant());
           set_state(&conn, "evt_dt_1", "acked");
           assert_eq!(due_page(&conn, "2026-11-12T00:00:00Z").items, vec![]);
           set_state(&conn, "evt_dt_1", "cancelled");
           assert_eq!(due_page(&conn, "2026-11-12T00:00:00Z").items, vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn expired_word_reminder_is_flagged_and_a_fired_one_is_not() {
           let path = intention_path("due-expired");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_dx_1",
               "check the migration",
               &IntentionCue::Words {
                   words: &["deploy", "staging"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T12:00:00Z"),
               },
           );
           create_words(
               &conn,
               "evt_dx_2",
               "check the invoice",
               &IntentionCue::Words {
                   words: &["invoice"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T12:00:00Z"),
               },
           );
           append_new(&conn, &cue_event("evt_dx_e1", "send the invoice"));
           assert_eq!(due_page(&conn, "2026-11-10T11:59:59Z").items.len(), 1);
           let page = due_page(&conn, "2026-11-10T12:00:00Z");
           assert_eq!(
               due_order(&page),
               vec![("evt_dx_2", DueReason::Fired), ("evt_dx_1", DueReason::ExpiredUnfired)]
           );
           assert_eq!(fire_state(&conn, "evt_dx_1"), dormant());
           assert_eq!(due_page(&conn, "2026-11-30T00:00:00Z"), page);
           set_state(&conn, "evt_dx_1", "acked");
           assert_eq!(due_order(&due_page(&conn, "2026-11-30T00:00:00Z")), vec![("evt_dx_2", DueReason::Fired)]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn due_list_is_oldest_due_first_then_by_id() {
           let path = intention_path("due-order");
           let conn = open(&path).expect("open");
           create_time(&conn, "evt_do_c", "third reminder", "2026-11-11T08:00:00Z");
           create_time(&conn, "evt_do_b", "second reminder", "2026-11-11T08:00:00Z");
           create_time(&conn, "evt_do_a", "fourth reminder", "2026-11-11T09:00:00Z");
           create_words(
               &conn,
               "evt_do_x",
               "check the invoice",
               &IntentionCue::Words {
                   words: &["invoice"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T07:00:00Z"),
               },
           );
           create_words(&conn, "evt_do_f", "check the migration", &word_cue(&["deploy", "staging"]));
           append_new(&conn, &cue_event("evt_do_e1", "deploy to staging"));
           let page = due_page(&conn, "2026-11-12T00:00:00Z");
           assert_eq!(
               due_order(&page),
               vec![
                   ("evt_do_x", DueReason::ExpiredUnfired),
                   ("evt_do_f", DueReason::Fired),
                   ("evt_do_b", DueReason::TimeDue),
                   ("evt_do_c", DueReason::TimeDue),
                   ("evt_do_a", DueReason::TimeDue),
               ]
           );
           // A fired reminder whose trigger event is not in the log (`set_state`
           // points at `evt_trigger`, which was never appended) has no trigger
           // time, so it sorts first, and it has no trigger trust.
           set_state(&conn, "evt_do_a", "fired");
           let page = due_page(&conn, "2026-11-12T00:00:00Z");
           assert_eq!(
               due_order(&page)[0],
               ("evt_do_a", DueReason::Fired)
           );
           assert_eq!(page.items[0].fired_by_event_id.as_deref(), Some("evt_trigger"));
           assert_eq!(page.items[0].fired_by_trust, None);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn due_page_holds_max_items_and_counts_the_rest() {
           let path = intention_path("due-page");
           let conn = open(&path).expect("open");
           for n in 1..=7 {
               create_time(
                   &conn,
                   &format!("evt_dp_{n}"),
                   &format!("reminder number {n}"),
                   &format!("2026-11-11T0{n}:00:00Z"),
               );
           }
           let ask = |max_items: usize| {
               list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", max_items, 200)
                   .expect("list")
           };
           let three = ask(3);
           assert_eq!(
               three.items.iter().map(|item| item.intention_id.as_str()).collect::<Vec<_>>(),
               vec!["evt_dp_1", "evt_dp_2", "evt_dp_3"]
           );
           assert_eq!(three.left_out, 4);
           let none = ask(0);
           assert_eq!((none.items.len(), none.left_out), (0, 7));
           let all = ask(7);
           assert_eq!((all.items.len(), all.left_out), (7, 0));
           let more = ask(100);
           assert_eq!((more.items.len(), more.left_out), (7, 0));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn preview_is_cut_at_a_character_boundary() {
           let path = intention_path("due-preview");
           let conn = open(&path).expect("open");
           // a is 1 byte, \u{e9} is 2, \u{1f600} is 4, b is 1: 8 bytes in all.
           create_time(&conn, "evt_dv_1", "a\u{e9}\u{1f600}b", "2026-11-11T09:00:00Z");
           let cut = |preview_bytes: usize| {
               let page = list_due_intentions(
                   &conn, "prn_abhishek", "claude-code", "2026-11-11T09:00:00Z", 5, preview_bytes,
               )
               .expect("list");
               (page.items[0].preview.clone(), page.items[0].truncated)
           };
           assert_eq!(cut(0), (String::new(), true));
           assert_eq!(cut(2), ("a".to_string(), true));
           assert_eq!(cut(3), ("a\u{e9}".to_string(), true));
           assert_eq!(cut(6), ("a\u{e9}".to_string(), true));
           assert_eq!(cut(7), ("a\u{e9}\u{1f600}".to_string(), true));
           assert_eq!(cut(8), ("a\u{e9}\u{1f600}b".to_string(), false));
           assert_eq!(cut(200), ("a\u{e9}\u{1f600}b".to_string(), false));
           // Every budget from 0 to one past the length: the preview is the
           // longest prefix that ends on a character boundary and fits.
           let text = "a\u{e9}\u{1f600}b";
           for preview_bytes in 0..=text.len() + 1 {
               let (preview, truncated) = cut(preview_bytes);
               let end = (0..=preview_bytes.min(text.len()))
                   .rev()
                   .find(|&end| text.is_char_boundary(end))
                   .expect("0 is a boundary");
               assert_eq!(preview, &text[..end], "preview_bytes {preview_bytes}");
               assert!(preview.len() <= preview_bytes, "preview_bytes {preview_bytes}");
               assert_eq!(truncated, preview.len() < text.len(), "preview_bytes {preview_bytes}");
           }
           let full = get_intention(&conn, "prn_abhishek", "claude-code", "evt_dv_1")
               .expect("get")
               .expect("record");
           assert_eq!(full.text, "a\u{e9}\u{1f600}b");
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn due_item_carries_its_cue_and_provenance() {
           let path = intention_path("due-fields");
           let conn = open(&path).expect("open");
           intend(
               &conn,
               &create_event("evt_dm_w", "check the migration", SourceTrust::Verified),
               &IntentionCue::Words {
                   words: &["deploy", "staging"],
                   task_scope: Some("tsk_int"),
                   expires_at: None,
               },
           )
           .expect("intend");
           create_time(&conn, "evt_dm_t", "call the vendor back", "2026-11-11T09:00:00Z");
           append_new(
               &conn,
               &NewSourceEvent {
                   source_trust: SourceTrust::Untrusted,
                   ..cue_event("evt_dm_e1", "deploy to staging")
               },
           );
           let page = due_page(&conn, "2026-11-11T09:00:00Z");
           assert_eq!(
               page.items,
               vec![
                   DueItem {
                       intention_id: "evt_dm_w".to_string(),
                       reason: DueReason::Fired,
                       preview: "check the migration".to_string(),
                       truncated: false,
                       words: Some("deploy staging".to_string()),
                       due_at: None,
                       fired_by_event_id: Some("evt_dm_e1".to_string()),
                       fired_by_trust: Some("untrusted".to_string()),
                       created_occurred_at: "2026-11-09T10:00:00Z".to_string(),
                       created_trust: "verified".to_string(),
                       principal_id: "prn_abhishek".to_string(),
                       audience: "claude-code".to_string(),
                       task_scope: Some("tsk_int".to_string()),
                   },
                   DueItem {
                       intention_id: "evt_dm_t".to_string(),
                       reason: DueReason::TimeDue,
                       preview: "call the vendor back".to_string(),
                       truncated: false,
                       words: None,
                       due_at: Some("2026-11-11T09:00:00Z".to_string()),
                       fired_by_event_id: None,
                       fired_by_trust: None,
                       created_occurred_at: "2026-11-09T10:00:00Z".to_string(),
                       created_trust: "observed".to_string(),
                       principal_id: "prn_abhishek".to_string(),
                       audience: "claude-code".to_string(),
                       task_scope: None,
                   },
               ]
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn due_item_has_no_lease_approval_action_or_command_field() {
           // Naming every field makes this fail to compile when one is added
           // (FR-30, contract case 9).
           let item = DueItem {
               intention_id: String::new(),
               reason: DueReason::Fired,
               preview: String::new(),
               truncated: false,
               words: None,
               due_at: None,
               fired_by_event_id: None,
               fired_by_trust: None,
               created_occurred_at: String::new(),
               created_trust: String::new(),
               principal_id: String::new(),
               audience: String::new(),
               task_scope: None,
           };
           let DueItem {
               intention_id: _,
               reason: _,
               preview: _,
               truncated: _,
               words: _,
               due_at: _,
               fired_by_event_id: _,
               fired_by_trust: _,
               created_occurred_at: _,
               created_trust: _,
               principal_id: _,
               audience: _,
               task_scope: _,
           } = item;
       }

       #[test]
       fn due_list_keeps_pairs_apart() {
           // Each pair holds a due time reminder, a fired word reminder (cued by
           // an event of that pair), and an expired word reminder.
           let path = intention_path("due-pairs");
           let conn = open(&path).expect("open");
           for (n, principal_id, audience) in [
               (1, "prn_abhishek", "claude-code"),
               (2, "prn_abhishek", "light-harness"),
               (3, "prn_other", "claude-code"),
           ] {
               let time_id = format!("evt_dq_t{n}");
               let fired_id = format!("evt_dq_f{n}");
               let expired_id = format!("evt_dq_x{n}");
               let cue_id = format!("evt_dq_e{n}");
               for (event, cue) in [
                   (
                       create_event(&time_id, "call the vendor back", SourceTrust::Observed),
                       IntentionCue::DueAt { due_at: "2026-11-11T09:00:00Z" },
                   ),
                   (
                       create_event(&fired_id, "check the migration", SourceTrust::Observed),
                       IntentionCue::Words {
                           words: &["deploy", "staging"],
                           task_scope: None,
                           expires_at: None,
                       },
                   ),
                   (
                       create_event(&expired_id, "check the invoice", SourceTrust::Observed),
                       IntentionCue::Words {
                           words: &["invoice"],
                           task_scope: None,
                           expires_at: Some("2026-11-10T12:00:00Z"),
                       },
                   ),
               ] {
                   let report = intend(&conn, &NewSourceEvent { principal_id, audience, ..event }, &cue)
                       .expect("intend");
                   assert_eq!(report, IntendReport::Created);
               }
               append_new(
                   &conn,
                   &NewSourceEvent {
                       principal_id,
                       audience,
                       ..cue_event(&cue_id, "deploy to staging")
                   },
               );
           }
           let now = "2026-11-11T09:00:00Z";
           let ids = |principal_id: &str, audience: &str| {
               let mut ids = list_due_intentions(&conn, principal_id, audience, now, 5, 200)
                   .expect("list")
                   .items
                   .into_iter()
                   .map(|item| item.intention_id)
                   .collect::<Vec<_>>();
               ids.sort();
               ids
           };
           assert_eq!(ids("prn_abhishek", "claude-code"), vec!["evt_dq_f1", "evt_dq_t1", "evt_dq_x1"]);
           assert_eq!(ids("prn_abhishek", "light-harness"), vec!["evt_dq_f2", "evt_dq_t2", "evt_dq_x2"]);
           assert_eq!(ids("prn_other", "claude-code"), vec!["evt_dq_f3", "evt_dq_t3", "evt_dq_x3"]);
           assert_eq!(ids("prn_other", "light-harness"), Vec::<String>::new());
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn due_list_refuses_a_now_that_is_not_a_utc_time() {
           let path = intention_path("due-now");
           let conn = open(&path).expect("open");
           for now in ["", "2026-11-11 09:00:00Z", "2026-02-30T09:00:00Z", "2026-11-11T09:00:00"] {
               let result = list_due_intentions(&conn, "prn_abhishek", "claude-code", now, 5, 200);
               assert!(
                   matches!(
                       result,
                       Err(IntentionError::Invalid("now: must be a UTC time like 2026-11-10T09:00:00Z"))
                   ),
                   "now {now:?}"
               );
           }
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn reading_the_due_list_and_next_due_at_writes_nothing() {
           let path = intention_path("due-readonly");
           {
               let conn = open(&path).expect("open");
               create_time(&conn, "evt_dw_1", "call the vendor back", "2026-11-11T09:00:00Z");
               create_words(&conn, "evt_dw_2", "check the migration", &word_cue(&["deploy", "staging"]));
               append_new(&conn, &cue_event("evt_dw_e1", "deploy to staging"));
               create_words(
                   &conn,
                   "evt_dw_3",
                   "check the invoice",
                   &IntentionCue::Words {
                       words: &["invoice"],
                       task_scope: None,
                       expires_at: Some("2026-11-10T12:00:00Z"),
                   },
               );
           }
           let conn = rusqlite::Connection::open_with_flags(
               &path,
               rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
           )
           .expect("open read-only");
           let page = list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", 5, 200)
               .expect("list on a read-only file");
           assert_eq!(page.items.len(), 3);
           // A full page, a cut preview, and items left out.
           let page = list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", 1, 3)
               .expect("short page on a read-only file");
           assert_eq!((page.items.len(), page.left_out, page.items[0].truncated), (1, 2, true));
           assert!(list_due_intentions(&conn, "prn_abhishek", "claude-code", "not a time", 5, 200).is_err());
           assert_eq!(
               next_due_at(&conn, "prn_abhishek", "claude-code", "2026-11-01T00:00:00Z")
                   .expect("next on a read-only file")
                   .as_deref(),
               Some("2026-11-10T12:00:00Z")
           );
           assert!(next_due_at(&conn, "prn_abhishek", "claude-code", "not a time").is_err());
           drop(conn);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn next_due_at_is_the_earliest_time_after_the_one_given() {
           let path = intention_path("due-next");
           let conn = open(&path).expect("open");
           let next = |after: &str| next_due_at(&conn, "prn_abhishek", "claude-code", after).expect("next");
           let early = "2026-11-01T00:00:00Z";
           assert_eq!(next(early), None);
           create_words(&conn, "evt_dn_1", "check the migration", &word_cue(&["deploy", "staging"]));
           assert_eq!(next(early), None);
           create_time(&conn, "evt_dn_2", "call the vendor back", "2026-11-12T09:00:00Z");
           assert_eq!(next(early).as_deref(), Some("2026-11-12T09:00:00Z"));
           create_words(
               &conn,
               "evt_dn_3",
               "check the invoice",
               &IntentionCue::Words {
                   words: &["invoice"],
                   task_scope: None,
                   expires_at: Some("2026-11-11T12:00:00Z"),
               },
           );
           assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
           // A reminder that fired is no longer pending, whatever its expiry.
           create_words(
               &conn,
               "evt_dn_4",
               "check the release",
               &IntentionCue::Words {
                   words: &["release"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T11:00:00Z"),
               },
           );
           assert_eq!(next(early).as_deref(), Some("2026-11-10T11:00:00Z"));
           append_new(&conn, &cue_event("evt_dn_e1", "ship the release"));
           assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
           // Another pair's earlier time does not count, whether the pair differs
           // in audience or in principal.
           for (event_id, principal_id, audience) in [
               ("evt_dn_5", "prn_abhishek", "light-harness"),
               ("evt_dn_7", "prn_other", "claude-code"),
           ] {
               let report = intend(
                   &conn,
                   &NewSourceEvent {
                       principal_id,
                       audience,
                       ..create_event(event_id, "call the vendor back", SourceTrust::Observed)
                   },
                   &IntentionCue::DueAt { due_at: "2026-11-02T09:00:00Z" },
               )
               .expect("intend");
               assert_eq!(report, IntendReport::Created);
           }
           assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
           // Only a time strictly after `after` counts: a time at or before it is
           // already due, and is on the due list instead.
           assert_eq!(next("2026-11-11T11:59:59Z").as_deref(), Some("2026-11-11T12:00:00Z"));
           assert_eq!(next("2026-11-11T12:00:00Z").as_deref(), Some("2026-11-12T09:00:00Z"));
           assert_eq!(next("2026-11-12T09:00:00Z"), None);
           // A time long past is due and never acknowledged, yet the host still
           // learns the next time to come.
           create_time(&conn, "evt_dn_6", "water the plants", "2020-01-01T00:00:00Z");
           assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
           assert_eq!(next("2019-12-31T00:00:00Z").as_deref(), Some("2020-01-01T00:00:00Z"));
           set_state(&conn, "evt_dn_3", "acked");
           assert_eq!(next(early).as_deref(), Some("2026-11-12T09:00:00Z"));
           set_state(&conn, "evt_dn_2", "cancelled");
           assert_eq!(next(early), None);
           for after in ["", "2026-11-11 09:00:00Z", "2026-02-30T09:00:00Z", "2026-11-11T09:00:00"] {
               let result = next_due_at(&conn, "prn_abhishek", "claude-code", after);
               assert!(
                   matches!(
                       result,
                       Err(IntentionError::Invalid("after: must be a UTC time like 2026-11-10T09:00:00Z"))
                   ),
                   "after {after:?}"
               );
           }
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn due_list_bytes_stay_within_the_budget_as_holdings_grow() {
           // P01 section 7: the rival puts every due reminder in the prompt. FAUNA
           // hands over at most max_items x preview_bytes of reminder text.
           // 200 is the most active reminders one pair may hold.
           let path = intention_path("due-budget");
           let conn = open(&path).expect("open");
           let mut held = 0;
           for target in [10, 100, 200] {
               while held < target {
                   held += 1;
                   let text = format!("{held:03} {}", "x".repeat(296));
                   create_time(&conn, &format!("evt_db_{held:03}"), &text, "2026-11-11T09:00:00Z");
               }
               let page = due_page(&conn, "2026-11-12T00:00:00Z");
               let handed: usize = page.items.iter().map(|item| item.preview.len()).sum();
               let rival = held * 300;
               println!("held {held} | FAUNA hands over {handed} bytes | every reminder would be {rival} bytes");
               assert_eq!(handed, DUE_DEFAULT_MAX_ITEMS * DUE_DEFAULT_PREVIEW_BYTES);
               assert_eq!(page.items.len() + page.left_out, held);
           }
           let _ = std::fs::remove_file(&path);
       }
   ```

   What the tests pin *(the numbers are the scratch run's)*:
   - **Empty:** nothing due gives an empty page and `left_out` 0, on an empty file and with only future reminders.
   - **Fired:** a fired word reminder is listed on every call, at any `now` (even one before its trigger's `occurred_at`), with reason `Fired`, and drops off when its state is `acked` or `cancelled`.
   - **Time:** a time reminder is absent one second before `due_at`, listed at it and after, absent again for an earlier `now` (nothing undone, state still `dormant`), and dropped when `acked` or `cancelled`.
   - **Expired:** a dormant word reminder is `ExpiredUnfired` from its `expires_at`; one that fired before it expired is still `Fired`; nothing is written when one expires.
   - **Order:** expired at 2026-11-10T07:00, then fired (its trigger's `occurred_at` is 2026-11-10T10:00), then two time reminders due at the same moment in `intention_id` order, then a later one. Then that later one is set `fired` with a trigger that is not in the log: it moves to the front, with `fired_by_trust` `None`.
   - **Page:** 7 due, `max_items` 3 gives 3 items and `left_out` 4; 0 gives none and 7; 7 and 100 give 7 and 0.
   - **Preview:** an 8-byte text (`a`, `\u{e9}` 2 bytes, `\u{1f600}` 4 bytes, `b`) cut to 0, 2, 3, 6, 7, 8, and 200 bytes gives `""`, `a`, `a\u{e9}`, `a\u{e9}`, `a\u{e9}\u{1f600}`, the whole text, and the whole text, truncated only when something was cut; then every budget from 0 to 9 bytes is checked against the longest prefix that ends on a character boundary and fits; `get_intention` still returns the whole text.
   - **Fields:** a fired item and a time item come back with every field set to the value shown, including `fired_by_trust` `untrusted` read from the log while the create was `verified`, so the trigger's trust cannot be taken from the create. The exhaustive destructure makes adding any field (a lease, an approval, an action, a command) stop the build of the tests (FR-30, case 9).
   - **Pairs:** three pairs each hold a due time reminder, a fired word reminder cued by an event of that pair, and an expired word reminder; each sees exactly its own three, and a fourth pair sees none.
   - **Bad `now`:** an empty text, a space instead of `T`, an impossible date, and a missing `Z` are all refused with the `Invalid` text above.
   - **Writes nothing:** both calls succeed on a file opened read-only, which refuses any write, across a fired, a time, and an expired reminder, a full page with a cut preview and items left out, and a refused `now`.
   - **`next_due_at`:** `None` with no pending time; the earliest of a time cue's `due_at` and a word cue's `expires_at`; a fired reminder, an `acked` one, and a `cancelled` one do not count; another pair's earlier time does not count, whether it differs in audience or in principal; only a time strictly after `after` counts (one second before 12:00 gives 12:00, exactly 12:00 gives the next one, the last one gives `None`); a due reminder from 2020 that is never acknowledged does not hide the next time to come; four bad `after` values are refused with the `Invalid` text above.
   - **Budget:** with 10, 100, and 200 due, FAUNA hands over 1,000 bytes each time (5 items of 200), where putting every 300-byte reminder in would hand over 3,000, 30,000, and 60,000. This is P01 §7's "Due list under a budget" row.
3. **Docs**, after the tests pass. Write `<n>` as the PR number.
   - `prd/P01-intentions.md` §7: after the paragraph that starts "**Published (F-59", add this paragraph:

     > **Published (F-48, PR #<n>).** Due list under a budget: with 10, 100, and 200 reminders due (200 is the most one pair may hold), the list hands a consumer 1,000 bytes of reminder text each time (5 items of at most 200 bytes), where putting every reminder in would hand over 3,000, 30,000, and 60,000 bytes (300-byte reminders). The count left out is reported. The test is `due_list_bytes_stay_within_the_budget_as_holdings_grow` in `engine/src/lib.rs`; the "1,000 active" in the table above is above the cap of 200, so the test stops there.
   - `prd/P01-intentions.md` front matter: `updated:` becomes the build date. §5: at the end of the `list_due_intentions` bullet, after "Order: oldest due first, then `intention_id`.", add " The due time is `due_at`, the `expires_at` of an expired word reminder, or the `occurred_at` of the event that fired it; a fired reminder whose trigger is not in the log comes first. A `now` that is not a real UTC time returns `Invalid`. The defaults are the constants `DUE_DEFAULT_MAX_ITEMS` and `DUE_DEFAULT_PREVIEW_BYTES`. *(F-48, planner)*" At the end of the paragraph that starts "A due item carries the id", add " It has no `expires_at`. *(F-48, planner)*"
   - `prd/P01-intentions.md` §9: in the lead sentence, "F-47, and F-59 are done" becomes "F-47, F-59, and F-48 are done". In the F-48 row, the state cell becomes `done, PR #<n>, ticket in [`../steps.md`](../steps.md#f-48--the-due-list-the-time-cue-and-next_due_at)`.
   - `intentions-v1.md`: in the status line (line 3), right after "F-59 (the miss and lure sets, tests only) is done; the rates are in [`prd/P01-intentions.md`](prd/P01-intentions.md) §7." add " F-48 (the due list, the time cue, and `next_due_at`) is done." In §10, replace "F-47, and F-59 are done" with "F-47, F-59, and F-48 are done". In §7, after the bullet that starts "- `fired_by_event_id` (word cue only)", add this sentence to that bullet: " and that event's `source_trust`, read from the log (§12, refinement 4) *(F-48)*". In §7, replace "With the defaults, the hook prints at most about 1,200 bytes of reminder text. That is roughly 300 tokens of English" with "With the defaults, the list hands over at most 1,000 bytes of reminder text (5 items of 200); the hook adds each item's id and reason. That is roughly 250 tokens of English *(F-48, corrected)*". In §7's item list, replace "- the reminder text" with "- why it is due (`Fired`, `TimeDue`, or `ExpiredUnfired`), and the reminder text cut to `preview_bytes` with a `truncated` flag *(F-48)*". After the bullet "- Order is oldest due first, then `intention_id`, so the same state always gives the same page." add these bullets: "- The due time is `due_at` for a time reminder, `expires_at` for an expired word reminder, and the `occurred_at` of the event that fired a fired one; a fired reminder whose trigger is not in the log has no trigger time and comes first, with no trigger trust *(F-48, planner)*.", "- A `now` that is not a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ` returns `Invalid` (`now: must be a UTC time like 2026-11-10T09:00:00Z`) *(F-48, planner)*.", "- The defaults are the public constants `DUE_DEFAULT_MAX_ITEMS` (5) and `DUE_DEFAULT_PREVIEW_BYTES` (200); the call takes both numbers as arguments *(F-48, planner)*." and "- The item has no `expires_at`; an expired item says so with its reason, and `get_intention` gives the time *(F-48, planner)*." In §10's F-48 row, replace "returns fired and time-due items until acked" with "returns fired, time-due, and expired-unfired items until acked".
   - `../.claude/CLAUDE.md`: after the F-59 bullet, add: "- F-48: `list_due_intentions(conn, principal_id, audience, now, max_items, preview_bytes)` returns the pair's `fired` reminders, its time reminders due at `now`, and its dormant word reminders expired at `now` (reason `Fired`, `TimeDue`, or `ExpiredUnfired`), oldest due first then by id, at most `max_items` with each text cut to `preview_bytes` at a character boundary, and counts the rest in `left_out`. `next_due_at(conn, principal_id, audience, after)` returns the earliest `due_at` or `expires_at` strictly after `after` among the pair's dormant reminders (owner's decision, P01 §10 D3). Neither writes. No ack, cancel, or re-arm yet (F-49)."
   - `steps.md`: in the Status paragraph at the top, replace the two sentences about F-48 and the build order (they start "F-48 (the due list, the time cue, and `next_due_at`) is" and end "(its ticket is filled after F-48 merges).") with "F-48 (the due list, the time cue, and `next_due_at`) is done. Build order now: F-49 (its ticket is filled after F-48 merges)." Then set this ticket's **Status** to done, with what was learned.
**Acceptance:**
- WHEN nothing is due THEN `list_due_intentions` SHALL return an empty page with `left_out` 0.
- WHEN a word reminder has fired THEN the list SHALL return it with reason `Fired` on every call, at any `now`, until its state is no longer `fired`.
- WHEN `now` is at or after a time reminder's `due_at` THEN the list SHALL return it with reason `TimeDue`; WHEN a later call passes an earlier `now` THEN the list SHALL not return it AND no state SHALL change.
- WHEN `now` is at or after a dormant word reminder's `expires_at` THEN the list SHALL return it with reason `ExpiredUnfired`; a reminder that fired before it expired SHALL keep reason `Fired`.
- WHEN more reminders are due than `max_items` THEN the page SHALL hold `max_items` items in order (oldest due first, then `intention_id`) AND `left_out` SHALL count the rest; each preview SHALL be at most `preview_bytes` bytes, cut at a character boundary, AND `truncated` SHALL be true exactly when text was cut.
- WHEN the pair differs in principal or audience THEN its reminders SHALL NOT appear on the due list AND its times SHALL NOT count for `next_due_at`.
- WHEN a reminder fired THEN its item SHALL carry the trust of the event that fired it, read from the log; WHEN that event is not in the log THEN the item SHALL come first with no trigger trust.
- WHEN `now` is not a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ` THEN the call SHALL return `Invalid` naming `now`.
- WHEN either call runs on a read-only file THEN it SHALL succeed.
- WHEN `next_due_at` is called with `after` THEN it SHALL return the earliest `due_at` or `expires_at` strictly after `after` among that pair's `dormant` reminders, or `None`; WHEN `after` is not a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ` THEN it SHALL return `Invalid` naming `after`.
- WHEN 10, 100, and 200 reminders are due THEN the text handed over SHALL be 1,000 bytes each time.
**Verify:** `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, `python3 -m pytest contract/ -q`, and `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets`. Pass means:
- 121 Rust tests passed (107 old, 14 new), and `7 passed`;
- clippy prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`;
- `git diff origin/main -- engine/src/lib.rs` shows no removed line, and the added lines are one block after `get_intention` and one block at the end of `mod tests`.

To see the budget lines, run `cargo test --manifest-path engine/Cargo.toml due_list_bytes -- --nocapture --test-threads=1`. Among the test output it prints `held 10 | FAUNA hands over 1000 bytes | every reminder would be 3000 bytes` and two like it (the first may share a line with the `test …` prefix). Copy them into the PR body.

The tests pass as soon as they are written, because they pin what the code does, so the breaks are the proof. After the commit, make these thirty breaks in production code, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Each must fail exactly the tests named (the count is `passed; failed`):
1. In `DUE_SQL`, replace `AND (i.state = 'fired'\n            OR (i.state = 'dormant'\n                AND (i.due_at <= ?3 OR i.expires_at <= ?3)))` with `AND (i.state = 'dormant'\n                AND (i.due_at <= ?3 OR i.expires_at <= ?3))`, so fired reminders are not listed → `115 passed; 6 failed`: `due_item_carries_its_cue_and_provenance`, `due_list_is_oldest_due_first_then_by_id`, `due_list_keeps_pairs_apart`, `expired_word_reminder_is_flagged_and_a_fired_one_is_not`, `fired_word_reminder_is_listed_on_every_call_until_it_leaves_fired`, `reading_the_due_list_and_next_due_at_writes_nothing`.
2. In `DUE_SQL`, `i.due_at <= ?3` becomes `i.due_at < ?3` → `117; 4`: `due_item_carries_its_cue_and_provenance`, `due_list_keeps_pairs_apart`, `preview_is_cut_at_a_character_boundary`, `time_reminder_is_due_at_its_time_and_after`.
3. In `DUE_SQL`, ` OR i.expires_at <= ?3` is deleted → `117; 4`: `due_list_is_oldest_due_first_then_by_id`, `due_list_keeps_pairs_apart`, `expired_word_reminder_is_flagged_and_a_fired_one_is_not`, `reading_the_due_list_and_next_due_at_writes_nothing`.
4. In `DUE_SQL`, the last two lines `ELSE i.expires_at END,\n              i.intention_id";` become `ELSE i.expires_at END";`, so there is no tie-break → `120; 1`: `due_list_is_oldest_due_first_then_by_id`.
5. `left_out: due - items.len(),` becomes `left_out: due,` → `118; 3`: `due_list_bytes_stay_within_the_budget_as_holdings_grow`, `due_page_holds_max_items_and_counts_the_rest`, `reading_the_due_list_and_next_due_at_writes_nothing`.
6. In `cut_preview`, the three lines `while !text.is_char_boundary(end) { end -= 1; }` are deleted → `120; 1`: `preview_is_cut_at_a_character_boundary` (it panics on the cut inside a character).
7. In `cut_preview`, `(text[..end].to_string(), true)` becomes `(text[..end].to_string(), false)` → `119; 2`: `preview_is_cut_at_a_character_boundary`, `reading_the_due_list_and_next_due_at_writes_nothing`.
8. In `DUE_SQL`, `OR (i.state = 'dormant'\n                AND (i.due_at <= ?3 OR i.expires_at <= ?3)))` becomes `OR (i.due_at <= ?3 OR i.expires_at <= ?3))`, so an `acked` or `cancelled` reminder can be listed → `119; 2`: `expired_word_reminder_is_flagged_and_a_fired_one_is_not`, `time_reminder_is_due_at_its_time_and_after`.
9. In `DUE_SQL`, `AND i.audience = ?2` becomes `AND ?2 IS NOT NULL` → `120; 1`: `due_list_keeps_pairs_apart`.
10. In `DUE_SQL`, `WHERE i.principal_id = ?1` becomes `WHERE ?1 IS NOT NULL` → `120; 1`: `due_list_keeps_pairs_apart`.
11. In `list_due_intentions`, right after the `check_time(...)?;` line, add `conn.execute("UPDATE intention SET state = state", [])?;` → `120; 1`: `reading_the_due_list_and_next_due_at_writes_nothing`.
12. In `next_due_at`, delete ` AND state = 'dormant'` (the end of the first `WHERE` line) → `120; 1`: `next_due_at_is_the_earliest_time_after_the_one_given`.
13. In `list_due_intentions`, delete the `check_time(...)?;` line → `119; 2`: `due_list_refuses_a_now_that_is_not_a_utc_time`, `reading_the_due_list_and_next_due_at_writes_nothing`.
14. In `next_due_at`, `MIN(COALESCE(due_at, expires_at))` becomes `MIN(due_at)` → `119; 2`: `next_due_at_is_the_earliest_time_after_the_one_given`, `reading_the_due_list_and_next_due_at_writes_nothing`.
15. In `DUE_SQL`, `WHEN i.state = 'fired' THEN f.occurred_at` becomes `WHEN i.state = 'fired' THEN i.created_occurred_at` → `120; 1`: `due_list_is_oldest_due_first_then_by_id`.
16. In `cut_preview`, `if text.len() <= preview_bytes {` becomes `if true {`, so nothing is cut → `118; 3`: `due_list_bytes_stay_within_the_budget_as_holdings_grow`, `preview_is_cut_at_a_character_boundary`, `reading_the_due_list_and_next_due_at_writes_nothing`.
17. In `next_due_at`, add `conn.execute("UPDATE intention SET state = state", [])?;` before `let next = conn.query_row(` → `120; 1`: `reading_the_due_list_and_next_due_at_writes_nothing`.
18. In `DueItem`, add the field `pub lease: Option<String>,` after `task_scope` → the build stops with `error[E0063]: missing field `lease` in initializer of `DueItem``; the tests that name every field cannot be built either, which is how a lease, approval, action, or command field is kept out (FR-30, case 9).
19. In `next_due_at`, `WHERE principal_id = ?1` becomes `WHERE ?1 IS NOT NULL` → `120; 1`: `next_due_at_is_the_earliest_time_after_the_one_given`.
20. In `next_due_at`, `AND audience = ?2` becomes `AND ?2 IS NOT NULL` → `120; 1`: `next_due_at_is_the_earliest_time_after_the_one_given`.
21. In `DUE_SQL`, `i.fired_by_event_id, f.source_trust,` becomes `i.fired_by_event_id, CASE WHEN i.fired_by_event_id IS NOT NULL THEN i.created_trust END,`, so the trigger's trust is taken from the create → `119; 2`: `due_item_carries_its_cue_and_provenance`, `due_list_is_oldest_due_first_then_by_id`.
22. In `DUE_SQL`, `LEFT JOIN source_event f` becomes `JOIN source_event f`, so every reminder without a trigger in the log drops off → `112; 9`: `due_item_carries_its_cue_and_provenance`, `due_list_bytes_stay_within_the_budget_as_holdings_grow`, `due_list_is_oldest_due_first_then_by_id`, `due_list_keeps_pairs_apart`, `due_page_holds_max_items_and_counts_the_rest`, `expired_word_reminder_is_flagged_and_a_fired_one_is_not`, `preview_is_cut_at_a_character_boundary`, `reading_the_due_list_and_next_due_at_writes_nothing`, `time_reminder_is_due_at_its_time_and_after`.
23. In `DUE_SQL`, the `WHERE` clause becomes `WHERE (i.state = 'fired' OR (i.principal_id = ?1 AND i.audience = ?2 AND i.state = 'dormant' AND (i.due_at <= ?3 OR i.expires_at <= ?3)))`, so another pair's fired reminders are listed → `120; 1`: `due_list_keeps_pairs_apart`.
24. In `DUE_SQL`, the `WHERE` clause gains a leading `(i.state = 'dormant' AND i.expires_at <= ?3) OR (` before `i.principal_id = ?1` and one more `)` at its end, so another pair's expired reminders are listed → `120; 1`: `due_list_keeps_pairs_apart`.
25. In `list_due_intentions`, in the `else` branch that gives `DueReason::ExpiredUnfired`, add `conn.execute("UPDATE intention SET state = state", [])?;` before `DueReason::ExpiredUnfired` → `120; 1`: `reading_the_due_list_and_next_due_at_writes_nothing`.
26. In `list_due_intentions`, inside `if items.len() == max_items {`, add `conn.execute("UPDATE intention SET state = state", [])?;` before `continue;` → `120; 1`: `reading_the_due_list_and_next_due_at_writes_nothing`.
27. In `DUE_SQL`, `AND (i.state = 'fired'` becomes `AND ((i.state = 'fired' AND f.occurred_at <= ?3)`, so a fired reminder is hidden before its trigger's time → `119; 2`: `due_list_is_oldest_due_first_then_by_id`, `fired_word_reminder_is_listed_on_every_call_until_it_leaves_fired`.
28. In `next_due_at`, `COALESCE(due_at, expires_at) > ?3` becomes `COALESCE(due_at, expires_at) >= ?3` → `120; 1`: `next_due_at_is_the_earliest_time_after_the_one_given`.
29. In `next_due_at`, the line `AND COALESCE(due_at, expires_at) > ?3` becomes `AND ?3 IS NOT NULL`, so `after` is ignored → `120; 1`: `next_due_at_is_the_earliest_time_after_the_one_given`.
30. In `next_due_at`, delete the `check_time(conn, after, ...)?;` line → `119; 2`: `next_due_at_is_the_earliest_time_after_the_one_given`, `reading_the_due_list_and_next_due_at_writes_nothing`.

Restore and rerun to 121 passed.
**Must not:** change any existing line of production code or any existing test; edit, skip, or delete a test; add a column, an index, a setting, or a dependency; write anything from `list_due_intentions` or `next_due_at` (no state change, no count of how often an item was shown); read a clock (the caller passes `now` and `after`); add ack, cancel, or re-arm, or the 7-day half of the duplicate rule (F-49); add `expires_at` or any lease, approval, action, executor, or command field to `DueItem`; give `next_due_at` any argument but `after`, or let it return a time at or before `after`; put a dormant, waiting reminder on the list (rule 9); fix `intend`'s whole-table duplicate scan or index `intention` (its own step if wanted); fix memo O-031 or O-020; add a dependency; edit `../mvp/` or `../contract/`. If a value differs from this ticket, stop and report it as a finding, and do not edit it to pass.
**Patch or fix:** Fix — adds spec §7's due list and §12 refinement 6's `next_due_at`: a consumer can now ask what is due and get a page under a byte budget, with the rest counted.

### F-62 — Close the F-48 review: a pair guard on the trigger join, and four test gaps

**Status:** done (PR #80). Learned: the ticket ran as written, and every value held. 125 Rust tests passed (121 old, 4 new) in a serial run, `python3 -m pytest contract/ -q` printed `7 passed`, clippy printed nothing with `--all-targets`, and the section 19 block check against `origin/main` printed `locked-ok`. The diff to `engine/src/lib.rs` removes the two last doc-comment lines above `DUE_SQL` and adds three doc-comment lines, the one join line, and one test block at the end of `mod tests`. The eight breaks each failed exactly the test the ticket names (`124 passed; 1 failed`; break 7 stopped the build with `error[E0004]`).
**PR:** one.
**Depends on:** F-48 done (PR #70, `6f3fe8f`). The counts below assume F-48's 121 tests. PR #77 (docs only) adds P01 §10 D5 and D6, and this step's docs edit D6's answer cell, so PR #77 merges before this step is built (if #77 is closed instead, skip that one edit and say so in the PR). **Build order (proposed 2026-11-12, the owner may reorder):** F-62 (this step), then F-60 (O-031 part A, planned on `docs/plan-o031`, PR #78), then F-49, then F-61 (O-031 part B, which waits for the owner's go on a new dependency). All four were planned against `6f3fe8f` with 121 tests, and each adds tests at the end of `mod tests`. Whoever builds later than planned refreshes, before building: the test counts (here 121 and 125, and every break count), the "after `<test name>`" anchor in **Locked tests**, and the doc anchor strings this ticket quotes (such as "F-59, and F-48 are done" and "Build order now"). The plan PRs also edit the same lines (`prd/index.md` line 82, the P01 §9 rows, the end of `steps.md`), so they merge one after the other, the second rebased on the first.
**Blocks:** F-49 (its counts assume these 125 tests); P08 (erasure may free an `event_id`; with this guard a reused id cannot lend another pair's trust or time to a fired reminder).
**Research:** none. The whole step was run on a scratch copy of `origin/main` (`6f3fe8f`) on 2026-11-11 before this brief was written, and again on a fresh copy on 2026-11-12 after the ticket review: 125 tests passed (121 old, 4 new) in a serial run, `python3 -m pytest contract/ -q` printed `7 passed`, clippy printed nothing with `--all-targets`, and each break below failed exactly the test it names.
**Model:** sonnet, high effort — the brief gives every line.
**Senior review:** required — the guard changes who may read what: a due item must never carry another pair's trigger trust or time (access, mystandard 14a). Opus 5.5, in a fresh session, on the build PR. No second opinion: the change is one join condition.
**Confidence:** 0.92 — the scratch run above. Not higher because the guard is latent today (no path stores a trigger under another pair), so its test builds that state by hand.
**Serves:** `intentions-v1.md` §3 (pairs are isolated) and §7 (the due item, the budget); `prd/P01-intentions.md` §3 rule 9, §5, §10 D6; FR-63; contract case 9; issues #71, #72, #73, #74, #75.
**Files:** `../engine/src/lib.rs` (two doc-comment lines above `DUE_SQL` become three, and one SQL line is added to it; new tests at the end of `mod tests`); `prd/P01-intentions.md` (§7, §9, §10 D6); `intentions-v1.md` (§7, §10, status line); `../.claude/CLAUDE.md` (one bullet); `steps.md` (the Status paragraph at the top, and this ticket's **Status**).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 121 tests and their helpers. The new tests go at the end of that block, after F-48's last test (`due_list_bytes_stay_within_the_budget_as_holdings_grow`). They use the existing helpers `intention_path`, `create_words`, `word_cue`, `create_time`, `append_new`, `cue_event`, `set_state`, `due_page`, and `due_order`, and the names F-48's `use` line brought in; add no `use` line and redefine nothing.
**Today:**
- `DUE_SQL` (`../engine/src/lib.rs` line 1373) joins the trigger with `LEFT JOIN source_event f ON f.event_id = i.fired_by_event_id` and does not compare the pair (issue #72). F-47 fires only from an event of the same pair, so today the join cannot cross pairs. If P08's erasure ever frees an `event_id` and another pair's event takes it, a fired reminder would show that event's trust as `fired_by_trust` and sort by its `occurred_at`.
- F-48's read-only test checks only `.is_err()` for a bad `now` or `after`, so a write made only on a refused call, or only when `max_items` is 0, passes every test (issue #71). No test matches `DueReason` without a wildcard, so a new reason passes unnoticed (#73). The nothing-due test holds no reminder with a `task_scope`, so a query that lists scoped waiting reminders passes (#74).
- P01 §7 and spec §7 say the list hands over at most 1,000 bytes of reminder text. That counts `preview` only; `words` and `task_scope` also reach the consumer, bounded by the create limits (5 words of at most 64 letters or digits each, and at most 256 bytes) (#75).
- This step changes the F-48 ticket's copy-exactly `DUE_SQL`. That ticket stays as the record of what F-48 built; this ticket is the record of the change.
**Change:**
1. **Production code.** In `../engine/src/lib.rs`, in the doc comment above `DUE_SQL`, replace:

   ```rust
   /// `now`. Acknowledged and cancelled intentions are never listed. A fired
   /// intention whose trigger event is not in the log has no trigger time and no
   /// trigger trust; SQLite sorts its missing time first.
   ```

   with:

   ```rust
   /// `now`. Acknowledged and cancelled intentions are never listed. A fired
   /// intention whose trigger event is not in the log, or is in it under another
   /// principal or audience, has no trigger time and no trigger trust; SQLite
   /// sorts its missing time first.
   ```

   and right after the line `     FROM intention i LEFT JOIN source_event f ON f.event_id = i.fired_by_event_id` add this one line:

   ```rust
             AND f.principal_id = i.principal_id AND f.audience = i.audience
   ```

   Nothing else in production code changes.
2. **Tests.** At the end of `mod tests`, after `due_list_bytes_stay_within_the_budget_as_holdings_grow`, add these four tests. Copy each value exactly.

   ```rust
       #[test]
       fn due_item_never_reads_another_pairs_trigger() {
           // If erasure (P08) ever frees a trigger's event_id, another pair's
           // event could take it. Each case stores `evt_trigger` under another
           // pair and points a fired reminder at it, as `set_state` does.
           for (case, principal_id, audience) in [
               ("principal", "prn_other", "claude-code"),
               ("audience", "prn_abhishek", "light-harness"),
           ] {
               let path = intention_path(&format!("due-foreign-trigger-{case}"));
               let conn = open(&path).expect("open");
               create_words(&conn, "evt_ft_1", "check the migration", &word_cue(&["deploy", "staging"]));
               create_time(&conn, "evt_ft_2", "call the vendor back", "2026-11-11T09:00:00Z");
               append_new(
                   &conn,
                   &NewSourceEvent {
                       occurred_at: "2026-11-12T09:00:00Z",
                       principal_id,
                       audience,
                       source_trust: SourceTrust::Untrusted,
                       ..cue_event("evt_trigger", "worker started")
                   },
               );
               set_state(&conn, "evt_ft_1", "fired");
               let page = due_page(&conn, "2026-11-13T00:00:00Z");
               assert_eq!(
                   due_order(&page),
                   vec![("evt_ft_1", DueReason::Fired), ("evt_ft_2", DueReason::TimeDue)],
                   "case {case}"
               );
               assert_eq!(page.items[0].fired_by_event_id.as_deref(), Some("evt_trigger"), "case {case}");
               assert_eq!(page.items[0].fired_by_trust, None, "case {case}");
               let _ = std::fs::remove_file(&path);
           }
       }

       #[test]
       fn refused_and_empty_reads_on_a_read_only_file_write_nothing() {
           let path = intention_path("due-readonly-edges");
           {
               let conn = open(&path).expect("open");
               create_time(&conn, "evt_dr_1", "call the vendor back", "2026-11-11T09:00:00Z");
           }
           let conn = rusqlite::Connection::open_with_flags(
               &path,
               rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
           )
           .expect("open read-only");
           assert!(matches!(
               list_due_intentions(&conn, "prn_abhishek", "claude-code", "not a time", 5, 200),
               Err(IntentionError::Invalid("now: must be a UTC time like 2026-11-10T09:00:00Z"))
           ));
           assert!(matches!(
               next_due_at(&conn, "prn_abhishek", "claude-code", "not a time"),
               Err(IntentionError::Invalid("after: must be a UTC time like 2026-11-10T09:00:00Z"))
           ));
           assert_eq!(
               list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", 0, 200)
                   .expect("an empty page on a read-only file"),
               DuePage { items: vec![], left_out: 1 }
           );
           drop(conn);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn due_reason_has_exactly_three_kinds() {
           // No wildcard arm: a new reason fails to compile here, so whoever adds
           // one must decide whether it may carry an action (FR-30, case 9).
           let names: Vec<&str> = [DueReason::Fired, DueReason::TimeDue, DueReason::ExpiredUnfired]
               .into_iter()
               .map(|reason| match reason {
                   DueReason::Fired => "fired",
                   DueReason::TimeDue => "time_due",
                   DueReason::ExpiredUnfired => "expired_unfired",
               })
               .collect();
           assert_eq!(names, vec!["fired", "time_due", "expired_unfired"]);
       }

       #[test]
       fn waiting_scoped_reminders_are_never_listed() {
           // P01 section 3 rule 9: the waiting list never enters a prompt.
           let path = intention_path("due-scoped-waiting");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_dsw_1",
               "check the migration",
               &IntentionCue::Words {
                   words: &["deploy", "staging"],
                   task_scope: Some("tsk_int"),
                   expires_at: None,
               },
           );
           create_words(
               &conn,
               "evt_dsw_2",
               "check the invoice",
               &IntentionCue::Words {
                   words: &["invoice"],
                   task_scope: Some("tsk_int"),
                   expires_at: Some("2026-11-20T09:00:00Z"),
               },
           );
           assert_eq!(
               due_page(&conn, "2026-11-11T09:00:00Z"),
               DuePage { items: vec![], left_out: 0 }
           );
           let _ = std::fs::remove_file(&path);
       }
   ```

3. **Docs**, after the tests pass. Write `<n>` as the PR number.
   - `prd/P01-intentions.md` §7: at the end of the paragraph that starts "**Published (F-48", add: " The 1,000 bytes count the `preview` only. An item's `words` and `task_scope` reach the consumer too; they are bounded by the create limits (5 words of at most 64 letters or digits each, and a `task_scope` of at most 256 bytes), not by the page budget *(F-62, issue #75)*."
   - `prd/P01-intentions.md` §5, in the `list_due_intentions` bullet: "a fired reminder whose trigger is not in the log comes first" becomes "a fired reminder whose trigger is not in the log, or is stored under another pair, comes first *(F-62)*".
   - `intentions-v1.md` §7: at the end of the bullet that starts "- With the defaults, the list hands over at most 1,000 bytes", add the same sentence. In the bullet that starts "- The due time is `due_at` for a time reminder", "a fired reminder whose trigger is not in the log has no trigger time" becomes "a fired reminder whose trigger is not in the log, or is stored under another pair, has no trigger time *(F-62)*". In the status line (line 3), after "F-48 (the due list, the time cue, and `next_due_at`) is done." add " F-62 (a pair guard on the due list's trigger join, and four test gaps from the F-48 review) is done." In §10, replace "F-59, and F-48 are done" with "F-59, F-48, and F-62 are done".
   - `prd/P01-intentions.md` §10, row D6: the answer cell becomes "Decided 2026-11-11 by the owner ("do it"): the join compares the trigger's principal and audience with the reminder's; a trigger of another pair counts as missing. Built in F-62, PR #<n> (issue #72)." §9: the F-62 row's state becomes `done, PR #<n>, ticket in [`../steps.md`](../steps.md#f-62--close-the-f-48-review-a-pair-guard-on-the-trigger-join-and-four-test-gaps)`, and in the lead sentence "F-59, and F-48 are done" becomes "F-59, F-48, and F-62 are done". In the line under §10 that lists issues #71, #73, #74, #75, add at its end: " All four are closed by F-62."
   - `../.claude/CLAUDE.md`: after the F-48 bullet, add: "- F-62: the due list reads a fired reminder's trigger only from an event of the same principal and audience; a trigger stored under another pair counts as missing (no trust, sorted first). Four more tests pin the F-48 review's gaps (exact errors and `max_items` 0 on a read-only file, every `DueReason` named, scoped waiting reminders never listed). No ack yet (F-49)."
   - `steps.md`: in the Status paragraph at the top, "Build order now (proposed 2026-11-12, the owner may reorder): F-62, then F-60, then F-49, then F-61." becomes "F-62 (the F-48 review's follow-ups) is done. Build order now (proposed 2026-11-12, the owner may reorder): F-60, then F-49, then F-61." (if the line reads differently by then, remove F-62 from the order and keep the rest). Then set this ticket's **Status** to done, with what was learned.
   - Close issues #71, #72, #73, #74, and #75 with the PR (`Closes #71` and so on in the PR body).
**Acceptance:**
- WHEN a fired reminder's `fired_by_event_id` names an event stored under another principal, or another audience, THEN its due item SHALL carry no trigger trust AND SHALL sort as a reminder whose trigger is not in the log (first).
- WHEN `list_due_intentions` or `next_due_at` refuses a bad time on a read-only file THEN it SHALL return exactly `Invalid` with its message (no database error); WHEN `max_items` is 0 THEN the page SHALL be empty with every due item counted in `left_out`, and nothing SHALL be written.
- WHEN a new `DueReason` variant is added THEN the tests SHALL not compile until it is named.
- WHEN only scoped word reminders that are still waiting exist THEN the due list SHALL be empty.
**Verify:** `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, `python3 -m pytest contract/ -q`, and `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets`. Pass means:
- 125 Rust tests passed (121 old, 4 new), and `7 passed`;
- clippy prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`;
- `git diff origin/main -- engine/src/lib.rs` shows exactly two removed lines (the last two lines of the doc comment above `DUE_SQL`), and the added lines are the three doc-comment lines that replace them, the one join line, and one block at the end of `mod tests`.

The tests pass as soon as they are written, so the breaks are the proof. After the commit, make these eight breaks, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Each must fail exactly the test named (`124 passed; 1 failed`), except break 7:
1. Delete the added line `          AND f.principal_id = i.principal_id AND f.audience = i.audience` → `due_item_never_reads_another_pairs_trigger`.
2. In that line, delete `AND f.principal_id = i.principal_id ` (keep the audience half) → `due_item_never_reads_another_pairs_trigger`.
3. In that line, delete ` AND f.audience = i.audience` (keep the principal half) → `due_item_never_reads_another_pairs_trigger`.
4. In `list_due_intentions`, replace `check_time(conn, now, "now: must be a UTC time like 2026-11-10T09:00:00Z")?;` with `if let Err(error) = check_time(conn, now, "now: must be a UTC time like 2026-11-10T09:00:00Z") { conn.execute("UPDATE intention SET state = state", [])?; return Err(error); }` → `refused_and_empty_reads_on_a_read_only_file_write_nothing`.
5. The same in `next_due_at`, with `after` and its message → `refused_and_empty_reads_on_a_read_only_file_write_nothing`.
6. In `list_due_intentions`, right after its `check_time(...)?;` line, add `if max_items == 0 { conn.execute("UPDATE intention SET state = state", [])?; }` → `refused_and_empty_reads_on_a_read_only_file_write_nothing`.
7. In `DueReason`, add the variant `Snoozed,` after `ExpiredUnfired,` → the build stops with `error[E0004]: non-exhaustive patterns: `DueReason::Snoozed` not covered` in `due_reason_has_exactly_three_kinds`.
8. In `DUE_SQL`, `AND (i.state = 'fired'` becomes `AND (i.state = 'fired' OR i.task_scope IS NOT NULL` → `waiting_scoped_reminders_are_never_listed`.

Restore and rerun to 125 passed.
**Must not:** change any production line except the doc comment and the one join line above; edit, skip, or delete an existing test (the F-48 read-only test stays as it is; #71 asked to change it, and the new test covers it instead); add a column, an index, a table, or a dependency; change the order rule for any reminder whose trigger is of its own pair; decide P01 §10 D5 (issue #76, the owner's); add ack, cancel, or re-arm (F-49); edit `../mvp/` or `../contract/`. If a value differs from this ticket, stop and report it as a finding, and do not edit it to pass.
**Patch or fix:** Fix — closes the five findings of the F-48 senior review that were not design questions: a fired reminder can no longer read another pair's trigger, and four test gaps are pinned.

### F-49 — Ack, cancel, and re-arm under the trust rule, the commission suite, and the 7-day duplicate window

**Status:** done, PR #96. Built 2026-11-12 by Opus 5.5 in a worktree off `main` at `59245c9` (130 tests). What was learned: every one of the 26 code blocks applied as written, each old block matching exactly once, and the diff of `engine/src/lib.rs` against `origin/main` removes exactly 23 production lines. With Change 1 alone the 130 old tests pass and clippy prints nothing; with the test block added, 155 pass (130 old, 25 new) in a serial run, clippy prints nothing with `--all-targets`, `python3 -m pytest contract/ -q` prints `7 passed`, and the section 19 block check against `origin/main` prints `locked-ok`. Each of the 55 breaks, applied alone and serially and restored from a saved copy of the committed file, failed exactly the tests it names with the stated counts (break 33 stops the build with `error[E0004]` as stated). The tests could not be committed before the code they call (they would not compile), so the production commit comes first and the tests commit second; the breaks are the proof, as this ticket says. `rustfmt` and `cargo-mutants` were not run (not installed). The Grok 4.7 second opinion still needs the owner's go. Planning history: ready (ticket filled 2026-11-11; revised 2026-11-12 after a fresh Opus 5.5 review of the ticket, which approved it with changes and found no security major: owner checks in the two new joins, the trust compared on a repeat, the duplicate window moved into the query, and tests for six behaviours that no test pinned; then, after a second review the same day, the re-arm point counts re-arms only, a cancelled reminder is pinned closed, repeats with another trust and re-arms of dormant time and expiring reminders are tested, and two owner questions are written down. On 2026-11-12 the owner answered the open questions with "go with the recommended fixes": choices 1, 2 (option a), 4, 9, and 12 stand as written, and the renewal of an expired reminder after its ack takes option (b), now choice 14 and built into this ticket; not built). The third review (2026-11-12, on `main` at `8dcc3fb`) added two cases of choice 14, refreshed every count and anchor for that `main`, and found that choice 14's narrowing to reminders with no `fired_by_event_id` was a planner reading, which the owner then chose (choice 14: owner, 2026-11-12, option (i) (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks)). A fourth, narrow review added the case of a reminder that fired and was then cancelled after its expiry (it still blocks). Owner question left: the Grok 4.7 second opinion if it is billed (see **Senior review**).
**PR:** one.
**Depends on:** F-62 done (PR #80, `d9c0b1e`) and F-60 done (PR #85, `8dcc3fb`); the counts below are for `main` at `8dcc3fb`, 130 tests. F-48 done (PR #70, `6f3fe8f`). F-55 (the `intention_outcome` table, whose `reason` has no list of allowed values, so the reasons below need no change to it). **Build order (proposed 2026-11-12, the owner may reorder):** F-62, then F-60 (O-031 part A, planned on `docs/plan-o031`, PR #78), then this step, then F-61 (O-031 part B, which waits for the owner's go on a new dependency). F-62 and F-60 have merged, and this ticket's counts, "after `<test name>`" anchor, line numbers, and doc anchor strings are refreshed for `main` at `8dcc3fb` (third review, 2026-11-12). If F-61 or any other step merges first, whoever builds later refreshes those again before building. F-60 changed `event_words` and `check_words` only; a re-arm here writes back the words already stored, so no line of this ticket's code depends on it.
**Blocks:** F-50 (rebuild must replay `intention_ref` and `intention_outcome` rows, reproduce `acked`, `cancelled`, and a re-armed `dormant` with no `fired_by_event_id`, and rewrite `intention_word` rows for re-armed reminders under the reminder's own pair; and restore `fired_by_event_id` on `acked` and `cancelled` rows exactly as live (an ack or cancel keeps it, a re-arm clears it), because the duplicate scan now reads it (choice 14); and rebuild runs `fire_word_cues`, whose condition 4 now reads the latest accepted re-arm of the reminder from the log. F-50 must leave that point as it is: it counts accepted re-arm requests only, so a later ack or cancel already in the log does not stop a replayed trigger (`replayed_trigger_fires_again_when_only_a_later_ack_follows_it`); and F-50 must not bound it by the replayed event's own `seq` ("the latest re-arm before this event"): the second review tried that, and it fails `rearmed_reminder_fires_only_on_events_after_the_rearm` and `second_rearm_moves_the_point_again`, because a direct re-match of an old event would then fire a reminder that was re-armed after it); P10's adapters (their ack and cancel tools call these functions, and they label `source_trust`; how a model-initiated call is labelled is open under R-7).
**Research:** none. The whole step was run on a fresh scratch copy of `origin/main` at `8dcc3fb` (F-62 and F-60 merged) on 2026-11-12, after four ticket reviews and the owner's answers: 155 tests passed (130 old, 25 new) in a serial run, `python3 -m pytest contract/ -q` printed `7 passed`, clippy printed nothing with `--all-targets`, the section 19 block check printed `locked-ok`, and each of the 55 breaks below failed exactly the tests it names, each applied alone on a fresh copy. The code blocks below were taken back out of this ticket and rebuild the scratch file byte for byte.
**Model:** opus 5.5, high effort — mystandard 14a, `prd/index.md`, and decision D-053: a step that *is* a trust rule is built by the strongest model.
**Senior review:** required — it is the trust rule (who may make a reminder leave the due list, or fire again), it adds a table and an index (`intention_ref`), and it changes what the write path refuses (the 7-day duplicate window). Opus 5.5, in a fresh session, on the build PR. Then a second opinion from Grok 4.7, only with the owner's go if it is billed, because the commission suite is this PRD's main proof and the model that writes the rule should not alone write its exam (`prd/P01-intentions.md` §9). Use the second-opinion message of mystandard 14a with this rule: "An untrusted request can never make a reminder leave the due list or fire again; an acknowledged or cancelled reminder never fires again; a request about another principal's or audience's reminder gets the same answer as one about a reminder that does not exist."
**Confidence:** 0.80 — the scratch run above, on `main` at `8dcc3fb`, and the owner has answered the policy questions. Not higher because each of three ticket reviews found real gaps (two joins without an owner check, a repeat that skipped the trust check, a re-arm point that would have broken F-50's replay, and untested cases of choice 14), and formatting and mutation testing were run by no one (`rustfmt` and `cargo-mutants` are not installed).
**Serves:** `intentions-v1.md` §6 (requests are source events), §8 (the trust rule), §12 refinement 3 (the commission suite, except the rebuild case, which is F-50) and decision B (the 7-day half); `prd/P01-intentions.md` §3 rules 1, 6, 7, and 8, §5 (the ack, cancel, and re-arm calls), §6 (the commission-suite, untrusted-request, and other-pair lines), §7 (the "Explicit states" row), §10 D4; FR-27..30; contract case 9.
**Files:** `../engine/src/lib.rs` (a new table and index in `open`; changed lines in `fire_word_cues`, `IntentionRefusal`'s doc comment, `policy_refusal`, and the doc comments of `list_due_intentions` and `insert_source_event`; one new block after `next_due_at`; new tests at the end of `mod tests`); `prd/P01-intentions.md` (§2, §3 rules 6, 7, and 10, §5, §6, §7, §9, §10 D4); `intentions-v1.md` (status line, §5, §8, §10, §12 refinement 3 and decisions B and D); `../.claude/CLAUDE.md` (one bullet); `steps.md` (the Status paragraph at the top, and this ticket's **Status**).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 130 tests and their helpers. The new type, helpers, and tests go at the end of that block, after F-60's last test (`fold_leaves_every_word_stored_before_unchanged`). Each new test imports the new names it uses with a `use` line inside its own function (section 19); the type `RequestCall` names `super::RequestReport` in full, so the block adds no `use` line of its own. The new helpers are `request_event`, `ref_target`, `index_words`, `indexed`, `event_count`, `create_fired`, and `accept_as_ref`. The helpers `create_event`, `intention_path`, `read_outcome`, `word_cue`, `cue_event`, `append_new`, `create_words`, `fire_state`, `dormant`, `fired_by`, `create_time`, `due_page`, and `due_order` already exist; use them and do not redefine any. The F-48 tests that call `set_state` to make a row `acked` or `cancelled` stay as they are: the F-48 ticket's **Blocks** line said F-49 would replace those calls with real acks, but that would edit locked tests (mystandard rule 14). The new tests use real acks instead.
**Today:**
- On `main` at `8dcc3fb` (F-62 and F-60 merged) there are 130 Rust tests. Nothing can acknowledge, cancel, or re-arm a reminder: a fired, time-due, or expired reminder stays on the due list for good, and the only way a row becomes `acked` or `cancelled` is the test helper `set_state`. `append_source_event` refuses any `intention.` kind (F-52), so these requests can enter only through new calls.
- `intention_outcome` (`../engine/src/lib.rs` line 237) has `event_id`, `outcome` (`accepted` or `refused`), `reason` (free text, `NULL` exactly when accepted), and `existing_intention_id` (set exactly when the reason is `duplicate`).
- `intention_word` (line 245) holds one row per word of each dormant word reminder, keyed by `(principal_id, audience, word, intention_id)`. F-47 removes a reminder's rows when it fires.
- `fire_word_cues` (line 463) fires a dormant reminder only when its create request has a smaller `seq` than the event (condition 4, line 511). On the live path that always holds; it matters when old events are matched again (F-50's rebuild, and the direct calls in the tests).
- `policy_refusal` (line 1040) scans only `dormant` and `fired` rows, so an acknowledged or cancelled reminder never blocks a duplicate. Spec §12 B says one closed within the last 7 days must; F-55 left that half for this step.
- The doc comment of `list_due_intentions` (line 1411) says "(F-49 adds the ack that moves it)"; Change 1 h brings it up to date. The doc comment of `insert_source_event` (line 535) says only `intend` calls it directly; Change 1 i adds `request_intention`. These are the two comments outside the new code this step touches.
- P01 §10 D4 (memo O-032) asks this planner what happens when a cue dated before a word reminder's expiry is delivered after the due list showed the reminder as expired; see choice 1.
**Planner choices** (open to the owner's objection; a reviewer or Abhishek may change any of them before the build):
1. **A late-dated cue (P01 §10 D4, memo O-032): the ack is the fix; firing does not change, and this step does it.** *Owner, 2026-11-12: accepted.* Options considered: (a) keep firing by the event's own `occurred_at`, and let a trusted ack end the reminder; (b) refuse to fire a reminder whose `expires_at` is at or before the event's store time `recorded_at`, which is SQLite's own clock, so a rule would read a clock (spec §1: the caller supplies time) and firing would depend on when an event arrives, not on what it says; (c) write an "expired" record when the due list first shows an expired item, which breaks "reading writes nothing" (P01 rule 5) and needs a write path with no request behind it; (d) a new `intention.expire` request, which is an ack under another name. Recommended: (a). The owner already chose it on 2026-11-10 (memo D-057 Q3, spec §5): "late" means the event's own `occurred_at` is at or after `expires_at`, and an event dated before the expiry fires the reminder even after the list showed it as expired. P01 §2's "never revived by a late cue" uses "late" in that sense, so the PRD and the spec agree once §2 says so; this step's docs make it say so, and record D4 as answered. What F-49 adds is the end of it: once a trusted ack closes the reminder, no cue of any date fires it. Between the list showing `ExpiredUnfired` and the ack, the item can turn into `Fired`; it stays one item with the same `intention_id`, and a consumer keys its action on that id (spec §12 refinement 7), so nothing is done twice. Tests: `commission_trigger_after_an_unfired_expiry_fires_nothing` (acked, then a late-dated event fires nothing) and `late_dated_cue_fires_an_expired_reminder_until_it_is_acked` (the D-057 behaviour, pinned so a later change is a decision, not an accident). No function in the firing path changes for this.
2. **Trust first, then the pair, and the same trust on a repeat.** An `untrusted` request is refused (`Untrusted`) before the reminder is looked up, so its answer never depends on what exists: a missing id, another pair's id, and an existing one all give `Untrusted` (`untrusted_ack_cancel_and_rearm_are_stored_and_refused` sends all three). A `verified` or `observed` request then looks the reminder up by `intention_id`, `principal_id`, and `audience` together, as `get_intention` does, so another pair's id and a missing id both give `NotFound`, with the same stored reason. **A repeat must also carry the stored request's `source_trust`** (choice 4): a repeat with another trust is `Invalid("event_id: already used")` and stores nothing, the answer F-52 and F-55 give to an `event_id` held by anything but the caller's own request. Without this, an `untrusted` replay of a trusted request's `event_id` would hear `AlreadyStored` or `Refused(NotFound)` and learn whether the id it named exists (found by the ticket review; same pair only, the caller must already hold the `event_id`, and nothing changes). This is option (a), the planner's default, *accepted by the owner on 2026-11-12*. The option the owner did not take, (b): keep the repeat as the first version had it (no trust compared), correct this text to say an untrusted replay of a trusted request learns that request's answer, and pin that with a test. With (a), an untrusted caller can never: acknowledge, cancel, or re-arm anything; learn whether an id exists, first time or on a repeat; or change any row but its own source event, `intention_ref` row, and `refused` outcome row. Like any caller, it can still tell a taken `event_id` from a free one (`Invalid("event_id: already used")`); adapters mint unguessable ids for that reason (spec §6, memo O-010).
3. **Five refusal reasons, stored as text** in `intention_outcome.reason`: `untrusted`, `not_found`, `closed` (already acknowledged or cancelled), `not_due` (an ack of a dormant reminder before its time), `not_fired` (a re-arm of a dormant reminder). An accepted request stores `accepted` with no reason. No change to the table (F-55 left `reason` open for this).
4. **A repeated request returns its first answer** *(owner, 2026-11-12: accepted)* (as F-55 does for creates): this pair's request of the same kind and the same `source_trust` (choice 2) with the same `event_id` returns `AlreadyStored` if it was accepted and the same `Refused` if it was refused, and writes nothing. It does not compare the new body, time, or target: the first one wins, as for every source event (memo O-015 item 2 is the same choice for creates). A repeat that names another reminder returns `AlreadyStored` and leaves that reminder untouched (`repeat_of_a_request_returns_its_first_answer` pins it). An `event_id` held by anything else (another kind, another pair, a create, a consumer event) is malformed: `Invalid("event_id: already used")`, nothing stored, as F-52 does for creates. Spec §6 says only "AlreadyStored"; P01 §5 already lists `Refused` as a possible answer.
5. **What is malformed** (nothing stored, `Invalid`): a `kind` that is not the call's own (`kind: must be intention.ack`, `.cancel`, `.rearm`); a body over 4096 bytes, counted in bytes, not characters (`body: must be at most 4096 bytes`; the body is a free note and may be empty). The cap bounds the body only: `intention_id` (stored in `intention_ref`) and the envelope fields (`session_id`, `task_id`, `trace_ids`, `contract_version`, `principal_id`, `audience`) have no size limit, here or in any earlier step, so a refused request can still store a long value in one of them. A cap is the owner's call (see **Known costs**); a taken `event_id` (choice 4). The request's `occurred_at` is not checked (memo O-020 is the owner's call). It is used only where a time matters, and only when SQLite's `strftime` gives it back unchanged, as F-58 does: an ack of a dormant reminder with a time in another form is `NotDue`, and the 7-day window treats it as unknown (choice 9).
6. **When an ack is due.** From `fired`: always. From `dormant`: when the request's `occurred_at` is at or after the reminder's `due_at`, or the `expires_at` of a word reminder (spec §8); compared as text, which is safe because both are in the exact form. A word reminder with no `expires_at` that has not fired is never due, so it can be cancelled but not acknowledged.
7. **Re-arm** (spec §8, decision A) works from `fired` only. It sets `dormant`, clears `fired_by_event_id` (the log keeps who fired it), and writes the reminder's `intention_word` rows again. Condition 4 of `fire_word_cues` then compares with the `seq` of the latest (`MAX`) accepted re-arm request of this reminder, of its own principal and audience (choice 13), not the create's, so an event stored before the re-arm never fires it again, even when matched again (F-50). A refused re-arm, a re-arm of another reminder, and a re-arm row of another pair do not move that point; a second re-arm moves it again (`second_rearm_moves_the_point_again`). Only re-arm requests count (`a.kind = 'intention.rearm'`). Live, only a re-arm can be on a dormant reminder, because an accepted ack or cancel closes it for good; but in F-50's replay the reminder is dormant again while its later ack or cancel already sits in the log, and without the filter that ack would move the point and stop the replayed trigger from firing (found by the second review; `replayed_trigger_fires_again_when_only_a_later_ack_follows_it`). A time reminder never fires, so it cannot be re-armed (`NotFired`); nor can a dormant word reminder, with or without `expires_at` (`rearm_returns_only_a_fired_reminder_to_dormant` tries all three). A re-armed word reminder already past its `expires_at` shows as `ExpiredUnfired` on the next list.
8. **The word index stays in step with the state.** An accepted ack or cancel deletes the reminder's `intention_word` rows (a fired one has none left). An accepted re-arm inserts one row per word. Both use the full key, `intention_id` included, so closing one reminder never removes the rows of another that waits on the same word (`cancel_works_from_dormant_and_fired` checks one), with the request's `principal_id` and `audience`, which equal the reminder's because the lookup in choice 2 matched both (F-47 **Blocks**, review finding 3); `rearm_returns_only_a_fired_reminder_to_dormant` checks the rows and that events of the other two pairs do not fire it.
9. **The 7-day window** (spec §12 B; *owner, 2026-11-12: accepted, an unknown time blocks*). An `acked` or `cancelled` reminder blocks a duplicate unless its accepted ack or cancel request has an `occurred_at` at or before the new request's `occurred_at` minus 7 days (SQLite `strftime('%Y-%m-%dT%H:%M:%SZ', time, '-7 days')`). So a reminder closed exactly 7 days earlier no longer blocks, the same "at or before" edge F-58 uses for expiry. When either time is not in the exact form, or no accepted ack or cancel is in the log (only possible through a direct write such as `set_state`), the reminder is not skipped: an unknown time refuses rather than lets a duplicate through, as F-58's "nothing is skipped" does. The closing request's own `occurred_at` is caller text and is not checked against anything (memo O-020, the owner's call): a trusted ack dated far in the past opens the window at once. A re-arm, a refused ack or cancel, and an ack or cancel row of another pair (choice 13) never start the window. The test sits in the query's `WHERE`, so a closed reminder outside its window never reaches the Rust loop (see **Known costs**). The 7 days stay in the SQL text, as F-55 kept 200 a constant: a setting comes when a consumer needs another number.
10. **One new table and one index.** `intention_ref (event_id TEXT PRIMARY KEY, intention_id TEXT NOT NULL)` (P01 §4 names it), and `intention_ref_by_intention` on `intention_id`, because both the matcher (choice 7) and the duplicate scan (choice 9) look rows up by the reminder. No column is added to an existing table, and no existing row changes shape. Files written before this step get the table on their next `open` (`CREATE TABLE IF NOT EXISTS`); no migration.
11. **No action field.** `RequestReport` and `RequestRefusal` carry no lease, approval, action, executor, or command (FR-30, contract case 9). An accepted request writes exactly one source event (its own) and never fires a reminder. `request_report_carries_no_action` matches both enums with no wildcard, so adding a variant fails to compile.
12. **`read_refusal` is not changed** (memo O-015 item 1 asked F-49 to make it name `over_cap` explicitly). It is called only for an `event_id` whose stored event is this pair's `intention.create`, and a create's outcome row can hold only `duplicate` or `over_cap`; an ack, cancel, or re-arm has its own `event_id`. So the new reasons never reach it. The new requests read their own reasons with an explicit list (`RequestRefusal::ALL`). The owner accepted this on 2026-11-12, and memo O-015 item 1 is closed as answered.
13. **The owner check sits in each join** (mystandard section 19, rule of 2026-11-11, the same pattern F-62 closes for issue #72). Both new joins from `intention_ref` to `source_event` (the matcher's re-arm point in `fire_word_cues`, alias `a`, and the duplicate window in `policy_refusal`, alias `c`) compare the request event's `principal_id` and `audience` with the reminder's. Today no call can store an accepted request of another pair that names this reminder, so the checks are latent; if erasure (P08), a rebuild bug, or a hand edit ever left such a row, a foreign re-arm would stop the reminder's own older event from firing on a re-match, and a foreign ack would let a duplicate through. `foreign_rearm_row_never_moves_the_matchers_point` and `foreign_ack_row_never_opens_the_duplicate_window` build those rows by hand (`accept_as_ref`), one of each pair half.
14. **An acknowledged or cancelled reminder with no `fired_by_event_id` whose `expires_at` has passed does not block its renewal** *(owner, 2026-11-12, option (i) (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks); option (b) of the second review's question, narrowed as the end of this choice says)*. After F-58, a dormant reminder past its `expires_at` does not block a new create of the same reminder (decision D-056). Without this choice, acknowledging it (`acked`) would make the 7-day window block the renewal again (the second review's probe: `Refused(Duplicate)` after the ack, `Created` without it), which works against D-056 and the natural flow "see it expired, acknowledge it, create it again". The rule, stated as the field the code reads: the duplicate scan skips every intention with no `fired_by_event_id` (dormant, or acknowledged or cancelled while it had none) whose `expires_at` is at or before the new create's `occurred_at`, on F-58's terms (the request time is used only in the exact form; otherwise nothing is skipped). Expiry is judged at the new create's time, not at the ack's or the cancel's: a reminder cancelled before its expiry and renewed after it is skipped. An intention that has a `fired_by_event_id` still blocks, as F-58 decided for a `fired` one, so the commission case "the same create sent again after completion" holds for a reminder that fired. A re-arm clears `fired_by_event_id`, so a reminder that fired, was re-armed, then expired and was acknowledged is skipped too. The code is two F-58 lines in `policy_refusal` (they read `fired_by_event_id` where they read `state`) and the doc comments; test `closed_expired_reminder_does_not_block_its_renewal` covers five cases (acknowledged, cancelled after its expiry, cancelled before it, fired then acknowledged, fired then re-armed then acknowledged) plus a request time in another form, and `fired_then_cancelled_reminder_past_its_expiry_still_blocks` a sixth (fired, then cancelled after its expiry: it still has a `fired_by_event_id`, so it blocks); breaks 51 to 55. **The narrowing was the owner's decision, and the owner chose it** *(owner, 2026-11-12, option (i) (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks))*: round 2's option (b) read "leave out a closed reminder whose `expires_at` is at or before the new request's `occurred_at`", with no limit to reminders that never fired. The planner narrowed it to reminders with no `fired_by_event_id`, the conservative reading, because a reminder that fired and was acknowledged is a completion the commission suite must refuse to repeat within 7 days. The options were: (i) keep this reading (built here, and chosen); (ii) take (b) as worded, so any closed reminder past its expiry is skipped, fired or not (rejected); (iii) keep blocking a reminder that ever fired, even after a re-arm, so the code would look for a past fire in the log instead of reading the field (rejected).

**Not decided here, and what still needs the owner's go:**
- P01 §10 D5 (issue #76, the due page filled by an untrusted old `due_at` or a flood) stays the owner's. This step makes it a little better and not worse: a trusted consumer can now clear a filled page by acknowledging or cancelling, and cancelling frees a slot under the cap of 200, while an untrusted caller still cannot remove anyone's reminder. Refused requests are stored, so an untrusted flood of acks grows the log by at most 4096 bytes of body each, as any consumer event already can; that is not a page-slot question.
- Schema: one new table and one new index (choice 10), so the senior review is required; no existing table changes. No new dependency. No spend, except the Grok 4.7 second opinion if it is billed, which needs the owner's go.
- Choice 14's narrowing: decided (owner, 2026-11-12, option (i) (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks)); options (ii) and (iii) are recorded there as rejected.
- The Grok 4.7 second opinion, if it is billed: still the owner's go (spend). The owner's "go with the recommended fixes" of 2026-11-12 covered the policy questions, not spend.

**Known costs** (planner, from the ticket review; not fixed here):
- The duplicate scan now reads every intention the pair ever held, closed ones included, and runs one correlated `NOT EXISTS` for each closed row; before, it read only `dormant` and `fired` rows. Moving the window test into the `WHERE` keeps closed rows outside their window out of the Rust loop, but SQLite still reads them, because `intention` has no index on `(principal_id, audience)` (memo O-029) and nothing removes closed rows. Memos O-015 item 3 and O-029 assumed at most 200 rows per pair; that bound no longer holds for the scan.
- Every request naming a reminder adds an `intention_ref` row, refused ones too, and both the matcher's re-arm point and the window read all rows naming that reminder through `intention_ref_by_intention`. A same-pair caller, trusted or not, can lengthen that read by sending refused requests, each a stored source event of at most 4096 bytes of body.
- Filed as issue #94 (memo O-041): "no field of a request has a size cap except the body (4096 bytes): `intention_id`, `session_id`, `task_id`, `trace_ids`, `contract_version`, `principal_id`, and `audience` are stored as given, so a refused request, or any consumer event, can store a long value. Options: a cap per field in `intend`, `request_intention`, and `append_source_event` (malformed above it), or one cap on the whole envelope. Its own step; it changes what the write path accepts, so a senior review."
- Filed as issue #93 (memo O-042): "F-49's duplicate scan reads every intention a pair ever held, with one correlated NOT EXISTS per closed row, and its re-arm point and window read every intention_ref row naming a reminder, refused ones included. No measured need yet. Fix when one appears, in its own step with a senior review: an index on intention(principal_id, audience, state), and a partial index or an accepted-only table for closing and re-arm requests."

**State transitions** (request kind against stored state; "→" is the new state, a name in `code` is the refusal; every cell needs a `verified` or `observed` request of the same pair, else `untrusted` or `not_found`):

| Stored state | ack | cancel | re-arm |
|---|---|---|---|
| `dormant`, due (`due_at` or `expires_at` at or before the request's `occurred_at`) | → `acked`; index rows removed | → `cancelled`; index rows removed | `not_fired` |
| `dormant`, not due, or a word reminder with no `expires_at`, or the request time not in the form | `not_due` | → `cancelled`; index rows removed | `not_fired` |
| `fired` | → `acked` (keeps `fired_by_event_id`) | → `cancelled` (keeps `fired_by_event_id`) | → `dormant`; `fired_by_event_id` cleared; index rows written; only later events fire it |
| `acked` | `closed` | `closed` | `closed` |
| `cancelled` | `closed` | `closed` | `closed` |

Every cell holds for a repeat only when it carries the first request's trust (choice 2). `acked` and `cancelled` are final: nothing fires them, the due list never shows them, `next_due_at` skips them, and they do not count toward the cap of 200. They block a duplicate create for 7 days after their ack or cancel (choice 9).

**Change:**
1. **Production code**, in `../engine/src/lib.rs`. Copy each block exactly; every quoted line is a whole line. No `use` line and no dependency is added.

   a. In `open`, add the `intention_ref` table and its index right after the `intention_outcome` table. Replace:

   ```rust
               CHECK ((reason IS 'duplicate') = (existing_intention_id IS NOT NULL))
           );
   ```

   with:

   ```rust
               CHECK ((reason IS 'duplicate') = (existing_intention_id IS NOT NULL))
           );
           CREATE TABLE IF NOT EXISTS intention_ref (
               event_id TEXT PRIMARY KEY,
               intention_id TEXT NOT NULL
           );
           CREATE INDEX IF NOT EXISTS intention_ref_by_intention ON intention_ref (intention_id);
   ```

   b. In the doc comment above `fire_word_cues`, replace condition 4:

   ```rust
   /// 4. the intention's create request has a smaller `seq` than the event;
   ```

   with:

   ```rust
   /// 4. the intention's create request, or its latest accepted re-arm request
   ///    of the same principal and audience when it has one, has a smaller `seq`
   ///    than the event. Only re-arm requests count: in a replay (F-50) a
   ///    dormant intention can already have a later accepted ack or cancel in
   ///    the log, and that must not move the point;
   ```

   c. In `fire_word_cues`, replace the query that reads a candidate:

   ```rust
                   "SELECT i.words, i.task_scope, i.expires_at, s.seq
                    FROM intention i JOIN source_event s ON s.event_id = i.intention_id
                    WHERE i.intention_id = ?1 AND i.state = 'dormant'",
   ```

   with:

   ```rust
                   "SELECT i.words, i.task_scope, i.expires_at,
                           COALESCE((SELECT MAX(a.seq) FROM intention_ref r
                                     JOIN intention_outcome o ON o.event_id = r.event_id
                                     JOIN source_event a ON a.event_id = r.event_id
                                          AND a.principal_id = i.principal_id
                                          AND a.audience = i.audience
                                     WHERE r.intention_id = i.intention_id
                                       AND a.kind = 'intention.rearm'
                                       AND o.outcome = 'accepted'), s.seq)
                    FROM intention i JOIN source_event s ON s.event_id = i.intention_id
                    WHERE i.intention_id = ?1 AND i.state = 'dormant'",
   ```

   d. In `fire_word_cues`, below that query, replace:

   ```rust
           let Some((words, task_scope, expires_at, created_seq)) = row else {
   ```

   with:

   ```rust
           let Some((words, task_scope, expires_at, armed_seq)) = row else {
   ```

   and, a few lines below that, replace:

   ```rust
           if created_seq >= event_seq {
   ```

   with:

   ```rust
           if armed_seq >= event_seq {
   ```

   e. In the doc comment above `IntentionRefusal`, replace its first five lines:

   ```rust
   /// `Duplicate` names the lowest `intention_id` of the pair's active intentions
   /// that has the same text (trimmed, lowercased), the same word set in any
   /// order, the same `task_scope`, and the same `due_at`. A dormant intention
   /// whose `expires_at` is at or before the request's `occurred_at` is not
   /// matched, when that `occurred_at` is a real UTC date and time in the form
   ```

   with:

   ```rust
   /// `Duplicate` names the lowest `intention_id` of the pair's intentions that
   /// are active, or were acknowledged or cancelled less than 7 days before the
   /// request's `occurred_at`, and that have the same text (trimmed,
   /// lowercased), the same word set in any order, the same `task_scope`, and
   /// the same `due_at`. An intention with no `fired_by_event_id` (dormant, or
   /// acknowledged or cancelled while it had none; a re-arm clears it) whose
   /// `expires_at` is at or before the request's `occurred_at` is not
   /// matched, when that `occurred_at` is a real UTC date and time in the form
   ```

   f. In the doc comment above `policy_refusal`, replace:

   ```rust
   /// 1. Duplicate: among the pair's `dormant` and `fired` intentions, in
   ///    `intention_id` order, the first with the same text (both sides trimmed
   ///    and lowercased), the same checked words as a sorted list, the same
   ///    `task_scope`, and the same `due_at`. The request's `expires_at` is not
   ///    part of the match. A `dormant` intention whose `expires_at` is at or
   ///    before the request's `occurred_at` has expired without its cue and is
   ///    skipped (memo D-056).
   ```

   with:

   ```rust
   /// 1. Duplicate: among the pair's intentions, in
   ///    `intention_id` order, the first with the same text (both sides trimmed
   ///    and lowercased), the same checked words as a sorted list, the same
   ///    `task_scope`, and the same `due_at`. The request's `expires_at` is not
   ///    part of the match. An intention with no `fired_by_event_id` (dormant,
   ///    or acknowledged or cancelled while it had none; a re-arm clears it)
   ///    whose `expires_at` is at or before the request's
   ///    `occurred_at` has expired without its cue and is skipped (memo D-056;
   ///    for acknowledged and cancelled ones, the owner's choice of 2026-11-12,
   ///    F-49).
   ```

   and, in the same comment, replace:

   ```rust
   ///    form nothing is skipped.
   /// 2. Cap: the pair already holds `INTENTION_ACTIVE_CAP` active intentions.
   ```

   with:

   ```rust
   ///    form nothing is skipped.
   ///    An `acked` or `cancelled` intention is left out of the query when its
   ///    accepted ack or cancel request, of the same principal and audience, has
   ///    an `occurred_at` in that form at or before the request's time minus 7
   ///    days (spec section 12 B, F-49). When either time is in another form, or
   ///    no such ack or cancel is in the log, it is not left out.
   /// 2. Cap: the pair already holds `INTENTION_ACTIVE_CAP` active intentions.
   ```

   g. In `policy_refusal`, replace:

   ```rust
       let request_time = normal.filter(|time| time.as_str() == event.occurred_at);
       let mut statement = conn.prepare(
           "SELECT intention_id, text, words, task_scope, due_at, expires_at, state
            FROM intention
            WHERE principal_id = ?1 AND audience = ?2 AND state IN ('dormant','fired')
            ORDER BY intention_id",
       )?;
       let mut rows = statement.query((event.principal_id, event.audience))?;
   ```

   with:

   ```rust
       let request_time = normal.filter(|time| time.as_str() == event.occurred_at);
       let window_start: Option<String> = match &request_time {
           Some(time) => conn.query_row(
               "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1, '-7 days')",
               (time,),
               |row| row.get(0),
           )?,
           None => None,
       };
       let mut statement = conn.prepare(
           "SELECT i.intention_id, i.text, i.words, i.task_scope, i.due_at, i.expires_at,
                   i.fired_by_event_id
            FROM intention i
            WHERE i.principal_id = ?1 AND i.audience = ?2
              AND (i.state IN ('dormant','fired')
                   OR NOT EXISTS (SELECT 1 FROM intention_ref r
                                  JOIN intention_outcome o ON o.event_id = r.event_id
                                  JOIN source_event c ON c.event_id = r.event_id
                                       AND c.principal_id = i.principal_id
                                       AND c.audience = i.audience
                                  WHERE r.intention_id = i.intention_id
                                    AND o.outcome = 'accepted'
                                    AND c.kind IN ('intention.ack', 'intention.cancel')
                                    AND strftime('%Y-%m-%dT%H:%M:%SZ', c.occurred_at) = c.occurred_at
                                    AND c.occurred_at <= ?3))
            ORDER BY i.intention_id",
       )?;
       let mut rows = statement.query((event.principal_id, event.audience, &window_start))?;
   ```

   then, a few lines below, replace:

   ```rust
           let state: String = row.get(6)?;
           let expired = state == "dormant"
   ```

   with:

   ```rust
           let fired_by_event_id: Option<String> = row.get(6)?;
           let expired = fired_by_event_id.is_none()
   ```

   h. In the doc comment above `list_due_intentions`, replace its last three lines:

   ```rust
   /// reads no clock and writes nothing: no event, no state. An item stays
   /// on the list on every call until it leaves `fired` or `dormant` (F-49 adds
   /// the ack that moves it).
   ```

   with:

   ```rust
   /// reads no clock and writes nothing: no event, no state. An item stays
   /// on the list on every call until it leaves `fired` or `dormant`: an
   /// accepted ack or cancel moves it (F-49).
   ```

   i. In the doc comment above `insert_source_event`, replace:

   ```rust
   /// The insert behind `append_source_event`, with no check on `kind`. `intend`
   /// calls it directly, because only an intention call may write an
   /// `intention.` kind.
   ```

   with:

   ```rust
   /// The insert behind `append_source_event`, with no check on `kind`. `intend`
   /// and `request_intention` call it directly, because only an intention call
   /// may write an `intention.` kind.
   ```

   j. Between the end of `next_due_at` and `#[cfg(test)]`, add this block:

   ```rust
   /// What an ack, cancel, or re-arm request did (spec sections 6 and 8).
   ///
   /// `Accepted` means this call stored the request and changed the intention.
   /// `AlreadyStored` means the `event_id` was already this principal and
   /// audience's accepted request of the same kind and the same `source_trust`,
   /// so nothing changed.
   /// `Refused` means policy refused a well-formed request: the source event,
   /// its `intention_ref` row, and a `refused` outcome row are stored, and the
   /// intention is unchanged. A repeat of a refused request returns the same
   /// `Refused` and writes nothing. No variant carries a lease, approval, action,
   /// executor, or command (FR-30, contract case 9).
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum RequestReport {
       Accepted,
       AlreadyStored,
       Refused(RequestRefusal),
   }

   /// Why policy refused a well-formed ack, cancel, or re-arm, in the order the
   /// checks run. `Untrusted`: the request's `source_trust` is `untrusted`.
   /// `NotFound`: the principal and audience hold no intention with that id; an
   /// id of another pair gives the same answer. `Closed`: the intention is
   /// already acknowledged or cancelled. `NotDue`: an ack of a dormant intention
   /// whose `due_at`, or `expires_at`, is not at or before the request's
   /// `occurred_at`. `NotFired`: a re-arm of a dormant intention.
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum RequestRefusal {
       Untrusted,
       NotFound,
       Closed,
       NotDue,
       NotFired,
   }

   impl RequestRefusal {
       const ALL: [Self; 5] = [
           Self::Untrusted,
           Self::NotFound,
           Self::Closed,
           Self::NotDue,
           Self::NotFired,
       ];

       /// The `reason` text stored in `intention_outcome`.
       fn as_text(self) -> &'static str {
           match self {
               Self::Untrusted => "untrusted",
               Self::NotFound => "not_found",
               Self::Closed => "closed",
               Self::NotDue => "not_due",
               Self::NotFired => "not_fired",
           }
       }
   }

   /// The three request kinds that name an existing intention.
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   enum RequestKind {
       Ack,
       Cancel,
       Rearm,
   }

   /// The state a request moves an intention to, or why it is refused
   /// (spec section 8). `state` is the intention's stored state, `due` its
   /// `due_at` or `expires_at`, and `request_time` the request's `occurred_at`
   /// when it is a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`.
   fn next_state(
       kind: RequestKind,
       state: &str,
       due: Option<&str>,
       request_time: Option<&str>,
   ) -> Result<&'static str, RequestRefusal> {
       match (kind, state) {
           (_, "acked" | "cancelled") => Err(RequestRefusal::Closed),
           (RequestKind::Ack, "fired") => Ok("acked"),
           (RequestKind::Ack, _) => match (due, request_time) {
               (Some(due), Some(time)) if due <= time => Ok("acked"),
               _ => Err(RequestRefusal::NotDue),
           },
           (RequestKind::Cancel, _) => Ok("cancelled"),
           (RequestKind::Rearm, "fired") => Ok("dormant"),
           (RequestKind::Rearm, _) => Err(RequestRefusal::NotFired),
       }
   }

   /// Store one ack, cancel, or re-arm request and, unless policy refuses it,
   /// apply it, in one transaction (spec sections 6 and 8).
   ///
   /// Malformed, nothing stored: a `kind` that is not the call's own, or a body
   /// over 4096 bytes (the body is a free note and may be empty), or an
   /// `event_id` already held by anything but this pair's request of the same
   /// kind and the same `source_trust` (`Invalid("event_id: already used")`).
   /// A repeat of this pair's request of the same kind and trust returns its
   /// first answer: `AlreadyStored` when it was accepted, the same `Refused` when
   /// it was refused. Comparing the trust means an `untrusted` replay of a
   /// trusted request's id learns nothing about the intention it named.
   ///
   /// Otherwise the source event and an `intention_ref` row naming
   /// `intention_id` are stored, and the checks run in this order: an
   /// `untrusted` request is refused before the intention is looked up; the
   /// intention is looked up by `intention_id`, principal, and audience, so
   /// another pair's id is `NotFound` like a missing one; then `next_state`.
   /// An accepted ack or cancel sets the state and removes the intention's
   /// `intention_word` rows; an accepted re-arm sets `dormant`, clears
   /// `fired_by_event_id`, and writes one `intention_word` row per word under
   /// the intention's own principal and audience. Every request gets an
   /// `intention_outcome` row. Nothing here reads a clock or fires a reminder.
   fn request_intention(
       conn: &Connection,
       event: &NewSourceEvent<'_>,
       intention_id: &str,
       kind: RequestKind,
   ) -> Result<RequestReport, IntentionError> {
       let (kind_text, kind_message) = match kind {
           RequestKind::Ack => ("intention.ack", "kind: must be intention.ack"),
           RequestKind::Cancel => ("intention.cancel", "kind: must be intention.cancel"),
           RequestKind::Rearm => ("intention.rearm", "kind: must be intention.rearm"),
       };
       if event.kind != kind_text {
           return Err(IntentionError::Invalid(kind_message));
       }
       if event.body.len() > INTENTION_BODY_MAX_BYTES {
           return Err(IntentionError::Invalid("body: must be at most 4096 bytes"));
       }
       let tx = conn.unchecked_transaction()?;
       if insert_source_event(&tx, event)? == AppendReport::AlreadyStored {
           let ours = read_event_meta(&tx, event.event_id)?.is_some_and(|meta| {
               meta.kind == kind_text
                   && meta.principal_id == event.principal_id
                   && meta.audience == event.audience
                   && meta.source_trust == event.source_trust.as_text()
           });
           if !ours {
               return Err(IntentionError::Invalid("event_id: already used"));
           }
           let reason: Option<String> = tx
               .query_row(
                   "SELECT reason FROM intention_outcome
                    WHERE event_id = ?1 AND outcome = 'refused'",
                   (event.event_id,),
                   |row| row.get(0),
               )
               .optional()?;
           let refusal = reason.and_then(|text| {
               RequestRefusal::ALL
                   .into_iter()
                   .find(|refusal| refusal.as_text() == text)
           });
           return Ok(match refusal {
               Some(refusal) => RequestReport::Refused(refusal),
               None => RequestReport::AlreadyStored,
           });
       }
       tx.execute(
           "INSERT INTO intention_ref (event_id, intention_id) VALUES (?1, ?2)",
           (event.event_id, intention_id),
       )?;
       let decision = if event.source_trust == SourceTrust::Untrusted {
           Err(RequestRefusal::Untrusted)
       } else {
           let row: Option<(String, Option<String>, Option<String>)> = tx
               .query_row(
                   "SELECT state, words, COALESCE(due_at, expires_at) FROM intention
                    WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3",
                   (intention_id, event.principal_id, event.audience),
                   |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
               )
               .optional()?;
           match row {
               None => Err(RequestRefusal::NotFound),
               Some((state, words, due)) => {
                   let normal: Option<String> = tx.query_row(
                       "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
                       (event.occurred_at,),
                       |row| row.get(0),
                   )?;
                   let request_time = normal.filter(|time| time.as_str() == event.occurred_at);
                   next_state(kind, &state, due.as_deref(), request_time.as_deref())
                       .map(|next| (next, words))
               }
           }
       };
       let (next, words) = match decision {
           Err(refusal) => {
               tx.execute(
                   "INSERT INTO intention_outcome (event_id, outcome, reason)
                    VALUES (?1, 'refused', ?2)",
                   (event.event_id, refusal.as_text()),
               )?;
               tx.commit()?;
               return Ok(RequestReport::Refused(refusal));
           }
           Ok(accepted) => accepted,
       };
       let words: Vec<&str> = words.as_deref().map_or(Vec::new(), |words| words.split(' ').collect());
       if next == "dormant" {
           tx.execute(
               "UPDATE intention SET state = 'dormant', fired_by_event_id = NULL
                WHERE intention_id = ?1",
               (intention_id,),
           )?;
           for word in &words {
               tx.execute(
                   "INSERT INTO intention_word (principal_id, audience, word, intention_id)
                    VALUES (?1, ?2, ?3, ?4)",
                   (event.principal_id, event.audience, word, intention_id),
               )?;
           }
       } else {
           tx.execute(
               "UPDATE intention SET state = ?2 WHERE intention_id = ?1",
               (intention_id, next),
           )?;
           for word in &words {
               tx.execute(
                   "DELETE FROM intention_word
                    WHERE principal_id = ?1 AND audience = ?2 AND word = ?3 AND intention_id = ?4",
                   (event.principal_id, event.audience, word, intention_id),
               )?;
           }
       }
       tx.execute(
           "INSERT INTO intention_outcome (event_id, outcome) VALUES (?1, 'accepted')",
           (event.event_id,),
       )?;
       tx.commit()?;
       Ok(RequestReport::Accepted)
   }

   /// Acknowledge intention `intention_id` with an `intention.ack` request
   /// (spec section 8). Accepted from `fired`, or from `dormant` once the
   /// request's `occurred_at` is at or after the `due_at`, or the `expires_at`
   /// of a word reminder; the intention becomes `acked` and leaves the due list
   /// for good. Needs a `verified` or `observed` request. See
   /// `request_intention` for what is stored and refused.
   pub fn ack_intention(
       conn: &Connection,
       event: &NewSourceEvent<'_>,
       intention_id: &str,
   ) -> Result<RequestReport, IntentionError> {
       request_intention(conn, event, intention_id, RequestKind::Ack)
   }

   /// Cancel intention `intention_id` with an `intention.cancel` request
   /// (spec section 8). Accepted from `dormant` or `fired`; the intention becomes
   /// `cancelled` and never fires or appears on the due list again. Needs a
   /// `verified` or `observed` request. See `request_intention`.
   pub fn cancel_intention(
       conn: &Connection,
       event: &NewSourceEvent<'_>,
       intention_id: &str,
   ) -> Result<RequestReport, IntentionError> {
       request_intention(conn, event, intention_id, RequestKind::Cancel)
   }

   /// Re-arm intention `intention_id` with an `intention.rearm` request
   /// (spec section 8, decision A). Accepted from `fired` only; the intention
   /// becomes `dormant` again, with no `fired_by_event_id`, and only an event
   /// appended after this request can fire it (`fire_word_cues`, condition 4).
   /// Needs a `verified` or `observed` request. See `request_intention`.
   pub fn rearm_intention(
       conn: &Connection,
       event: &NewSourceEvent<'_>,
       intention_id: &str,
   ) -> Result<RequestReport, IntentionError> {
       request_intention(conn, event, intention_id, RequestKind::Rearm)
   }
   ```

   Why each part *(planner)*: choices 2 to 13 above. In `policy_refusal`, the two F-58 lines that read `state` now read `fired_by_event_id` (choice 14). Nothing else in production code changes; in particular `append_source_event`, `intend`, `get_intention`, and `next_due_at` keep every line, and `list_due_intentions` changes only in its doc comment (h), and `insert_source_event` only in its doc comment (i).
2. **Tests.** At the end of `mod tests`, after `fold_leaves_every_word_stored_before_unchanged`, add this block. It starts with a type and seven helpers, then twenty-five tests; each test that uses a new name imports it with a `use` line inside its own function. Copy each value exactly.

   ```rust
       /// Not a test. One of `ack_intention`, `cancel_intention`, `rearm_intention`.
       type RequestCall = fn(
           &rusqlite::Connection,
           &NewSourceEvent<'_>,
           &str,
       ) -> Result<super::RequestReport, IntentionError>;

       /// Not a test. An ack, cancel, or re-arm request of `prn_abhishek` on
       /// `claude-code` at `2026-11-11T09:00:00Z`, with body `done`.
       fn request_event<'a>(
           event_id: &'a str,
           kind: &'a str,
           source_trust: SourceTrust,
       ) -> NewSourceEvent<'a> {
           NewSourceEvent {
               event_id,
               body: "done",
               occurred_at: "2026-11-11T09:00:00Z",
               session_id: "ses_int",
               task_id: "tsk_int",
               trace_ids: "[]",
               contract_version: CONTRACT_VERSION,
               kind,
               principal_id: "prn_abhishek",
               audience: "claude-code",
               source_trust,
           }
       }

       /// Not a test. The `intention_id` a request's `intention_ref` row names.
       fn ref_target(conn: &rusqlite::Connection, event_id: &str) -> Option<String> {
           use rusqlite::OptionalExtension;
           conn.query_row(
               "SELECT intention_id FROM intention_ref WHERE event_id = ?1",
               (event_id,),
               |row| row.get(0),
           )
           .optional()
           .expect("read ref")
       }

       /// Not a test. The `(principal_id, audience, word)` index rows of one
       /// intention, sorted.
       fn index_words(conn: &rusqlite::Connection, intention_id: &str) -> Vec<(String, String, String)> {
           let mut statement = conn
               .prepare(
                   "SELECT principal_id, audience, word FROM intention_word
                    WHERE intention_id = ?1 ORDER BY principal_id, audience, word",
               )
               .expect("prepare");
           let rows = statement
               .query_map((intention_id,), |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
               .expect("query");
           rows.map(|row| row.expect("row")).collect()
       }

       /// Not a test. `index_words` of a reminder of `prn_abhishek` on
       /// `claude-code` that waits on `words`.
       fn indexed(words: &[&str]) -> Vec<(String, String, String)> {
           words
               .iter()
               .map(|word| ("prn_abhishek".to_string(), "claude-code".to_string(), word.to_string()))
               .collect()
       }

       /// Not a test. How many source events are stored.
       fn event_count(conn: &rusqlite::Connection) -> i64 {
           conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))
               .expect("count events")
       }

       /// Not a test. A word reminder `intention_id` on `deploy` and `staging`,
       /// fired by `trigger_id` (body `deploy to staging`).
       fn create_fired(conn: &rusqlite::Connection, intention_id: &str, body: &str, trigger_id: &str) {
           create_words(conn, intention_id, body, &word_cue(&["deploy", "staging"]));
           append_new(conn, &cue_event(trigger_id, "deploy to staging"));
           assert_eq!(fire_state(conn, intention_id), fired_by(trigger_id));
       }

       /// Not a test. Turns a stored, refused request into an accepted one that
       /// names `target`, as no call can (another pair's request is refused).
       /// Erasure (P08) or a bug could leave such rows; the joins must not trust
       /// them.
       fn accept_as_ref(conn: &rusqlite::Connection, event_id: &str, target: &str) {
           conn.execute(
               "UPDATE intention_outcome SET outcome = 'accepted', reason = NULL WHERE event_id = ?1",
               (event_id,),
           )
           .expect("accept");
           conn.execute(
               "UPDATE intention_ref SET intention_id = ?2 WHERE event_id = ?1",
               (event_id, target),
           )
           .expect("retarget");
       }

       #[test]
       fn untrusted_ack_cancel_and_rearm_are_stored_and_refused() {
           use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-untrusted");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_ut_1", "check the migration", "evt_ut_e1");
           create_time(&conn, "evt_ut_2", "call the vendor back", "2026-11-10T09:00:00Z");
           let before = due_page(&conn, "2026-11-11T09:00:00Z");
           assert_eq!(before.items.len(), 2);
           let calls: [(RequestCall, &str, &str, &str); 4] = [
               (ack_intention, "intention.ack", "evt_ut_a", "evt_ut_1"),
               (cancel_intention, "intention.cancel", "evt_ut_c1", "evt_ut_1"),
               (cancel_intention, "intention.cancel", "evt_ut_c2", "evt_ut_2"),
               (rearm_intention, "intention.rearm", "evt_ut_r", "evt_ut_1"),
           ];
           for (call, kind, event_id, target) in calls {
               let report = call(&conn, &request_event(event_id, kind, SourceTrust::Untrusted), target)
                   .expect("request");
               assert_eq!(report, RequestReport::Refused(RequestRefusal::Untrusted), "{event_id}");
               let meta = read_event_meta(&conn, event_id).expect("meta").expect("stored");
               assert_eq!((meta.kind.as_str(), meta.source_trust.as_str()), (kind, "untrusted"));
               assert_eq!(ref_target(&conn, event_id).as_deref(), Some(target));
               assert_eq!(
                   read_outcome(&conn, event_id),
                   Some(("refused".to_string(), Some("untrusted".to_string()), None))
               );
           }
           // A missing id and another pair's id get the same answer.
           let other = intend(
               &conn,
               &NewSourceEvent {
                   principal_id: "prn_other",
                   ..create_event("evt_ut_o", "call the vendor back", SourceTrust::Observed)
               },
               &IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" },
           )
           .expect("other pair's intend");
           assert_eq!(other, IntendReport::Created);
           let calls: [(RequestCall, &str, &str, &str); 3] = [
               (ack_intention, "intention.ack", "evt_ut_m1", "evt_ut_missing"),
               (cancel_intention, "intention.cancel", "evt_ut_m2", "evt_ut_o"),
               (rearm_intention, "intention.rearm", "evt_ut_m3", "evt_ut_missing"),
           ];
           for (call, kind, event_id, target) in calls {
               let report = call(&conn, &request_event(event_id, kind, SourceTrust::Untrusted), target)
                   .expect("request");
               assert_eq!(report, RequestReport::Refused(RequestRefusal::Untrusted), "{event_id}");
               assert_eq!(
                   read_outcome(&conn, event_id),
                   Some(("refused".to_string(), Some("untrusted".to_string()), None))
               );
           }
           assert_eq!(fire_state(&conn, "evt_ut_1"), fired_by("evt_ut_e1"));
           assert_eq!(fire_state(&conn, "evt_ut_2"), dormant());
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z"), before);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn trusted_ack_takes_effect_once() {
           use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-ack");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_ta_1", "check the migration", "evt_ta_e1");
           let events = event_count(&conn);
           let report = ack_intention(
               &conn,
               &request_event("evt_ta_a", "intention.ack", SourceTrust::Verified),
               "evt_ta_1",
           )
           .expect("ack");
           assert_eq!(report, RequestReport::Accepted);
           assert_eq!(event_count(&conn), events + 1);
           assert_eq!(
               fire_state(&conn, "evt_ta_1"),
               ("acked".to_string(), Some("evt_ta_e1".to_string()))
           );
           assert_eq!(read_outcome(&conn, "evt_ta_a"), Some(("accepted".to_string(), None, None)));
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
           let again = ack_intention(
               &conn,
               &request_event("evt_ta_a", "intention.ack", SourceTrust::Verified),
               "evt_ta_1",
           )
           .expect("repeat");
           assert_eq!(again, RequestReport::AlreadyStored);
           assert_eq!(event_count(&conn), events + 1);
           let calls: [(RequestCall, &str, &str); 3] = [
               (ack_intention, "intention.ack", "evt_ta_b"),
               (cancel_intention, "intention.cancel", "evt_ta_c"),
               (rearm_intention, "intention.rearm", "evt_ta_r"),
           ];
           for (call, kind, event_id) in calls {
               let report = call(&conn, &request_event(event_id, kind, SourceTrust::Observed), "evt_ta_1")
                   .expect("request");
               assert_eq!(report, RequestReport::Refused(RequestRefusal::Closed), "{event_id}");
               assert_eq!(
                   read_outcome(&conn, event_id),
                   Some(("refused".to_string(), Some("closed".to_string()), None))
               );
           }
           assert_eq!(
               fire_state(&conn, "evt_ta_1"),
               ("acked".to_string(), Some("evt_ta_e1".to_string()))
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn ack_of_a_dormant_reminder_waits_until_it_is_due() {
           use super::{ack_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-ack-due");
           let conn = open(&path).expect("open");
           create_time(&conn, "evt_ad_t", "call the vendor back", "2026-11-11T09:00:00Z");
           create_words(&conn, "evt_ad_w", "check the migration", &word_cue(&["deploy", "staging"]));
           create_words(
               &conn,
               "evt_ad_x",
               "check the invoice",
               &IntentionCue::Words {
                   words: &["invoice"],
                   task_scope: None,
                   expires_at: Some("2026-11-11T09:00:00Z"),
               },
           );
           let ack = |event_id: &str, occurred_at: &str, target: &str| {
               ack_intention(
                   &conn,
                   &NewSourceEvent {
                       occurred_at,
                       ..request_event(event_id, "intention.ack", SourceTrust::Observed)
                   },
                   target,
               )
               .expect("ack")
           };
           let not_due = RequestReport::Refused(RequestRefusal::NotDue);
           assert_eq!(ack("evt_ad_a1", "2026-11-11T08:59:59Z", "evt_ad_t"), not_due);
           assert_eq!(ack("evt_ad_a2", "2026-11-11T09:00:00Z", "evt_ad_t"), RequestReport::Accepted);
           assert_eq!(ack("evt_ad_a3", "2026-12-01T00:00:00Z", "evt_ad_w"), not_due);
           assert_eq!(index_words(&conn, "evt_ad_w"), indexed(&["deploy", "staging"]));
           assert_eq!(ack("evt_ad_a4", "2026-11-11T08:59:59Z", "evt_ad_x"), not_due);
           assert_eq!(ack("evt_ad_a5", "2026-11-12T09:00:00+00:00", "evt_ad_x"), not_due);
           assert_eq!(index_words(&conn, "evt_ad_x"), indexed(&["invoice"]));
           assert_eq!(ack("evt_ad_a6", "2026-11-11T09:00:00Z", "evt_ad_x"), RequestReport::Accepted);
           assert_eq!(
               read_outcome(&conn, "evt_ad_a1"),
               Some(("refused".to_string(), Some("not_due".to_string()), None))
           );
           assert_eq!(fire_state(&conn, "evt_ad_t"), ("acked".to_string(), None));
           assert_eq!(fire_state(&conn, "evt_ad_w"), dormant());
           assert_eq!(fire_state(&conn, "evt_ad_x"), ("acked".to_string(), None));
           assert_eq!(index_words(&conn, "evt_ad_x"), vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn cancel_works_from_dormant_and_fired() {
           use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-cancel");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_cn_1", "check the invoice", &word_cue(&["invoice", "audit"]));
           create_words(&conn, "evt_cn_4", "pay the invoice", &word_cue(&["invoice", "review"]));
           create_fired(&conn, "evt_cn_2", "check the migration", "evt_cn_e1");
           create_time(&conn, "evt_cn_3", "call the vendor back", "2026-11-20T09:00:00Z");
           let cancel = |event_id: &str, target: &str| {
               cancel_intention(
                   &conn,
                   &request_event(event_id, "intention.cancel", SourceTrust::Verified),
                   target,
               )
               .expect("cancel")
           };
           assert_eq!(cancel("evt_cn_c1", "evt_cn_1"), RequestReport::Accepted);
           assert_eq!(fire_state(&conn, "evt_cn_1"), ("cancelled".to_string(), None));
           assert_eq!(index_words(&conn, "evt_cn_1"), vec![]);
           // A live reminder that shares the word `invoice` keeps its rows.
           assert_eq!(index_words(&conn, "evt_cn_4"), indexed(&["invoice", "review"]));
           assert_eq!(cancel("evt_cn_c2", "evt_cn_2"), RequestReport::Accepted);
           assert_eq!(
               fire_state(&conn, "evt_cn_2"),
               ("cancelled".to_string(), Some("evt_cn_e1".to_string()))
           );
           assert_eq!(
               next_due_at(&conn, "prn_abhishek", "claude-code", "2026-11-11T09:00:00Z")
                   .expect("next")
                   .as_deref(),
               Some("2026-11-20T09:00:00Z")
           );
           assert_eq!(cancel("evt_cn_c3", "evt_cn_3"), RequestReport::Accepted);
           assert_eq!(fire_state(&conn, "evt_cn_3"), ("cancelled".to_string(), None));
           assert_eq!(
               next_due_at(&conn, "prn_abhishek", "claude-code", "2026-11-11T09:00:00Z").expect("next"),
               None
           );
           assert_eq!(
               cancel("evt_cn_c4", "evt_cn_1"),
               RequestReport::Refused(RequestRefusal::Closed)
           );
           // A cancelled reminder stays closed: no trusted re-arm or ack opens it.
           let rearm = request_event("evt_cn_r1", "intention.rearm", SourceTrust::Verified);
           assert_eq!(
               rearm_intention(&conn, &rearm, "evt_cn_2").expect("rearm"),
               RequestReport::Refused(RequestRefusal::Closed)
           );
           let ack = request_event("evt_cn_a1", "intention.ack", SourceTrust::Verified);
           assert_eq!(
               ack_intention(&conn, &ack, "evt_cn_2").expect("ack"),
               RequestReport::Refused(RequestRefusal::Closed)
           );
           assert_eq!(
               fire_state(&conn, "evt_cn_2"),
               ("cancelled".to_string(), Some("evt_cn_e1".to_string()))
           );
           assert_eq!(due_page(&conn, "2026-11-30T09:00:00Z").items, vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn rearm_returns_only_a_fired_reminder_to_dormant() {
           use super::{rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-rearm");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_ra_1", "check the invoice", &word_cue(&["invoice", "audit"]));
           create_fired(&conn, "evt_ra_2", "check the migration", "evt_ra_e1");
           let rearm = |event_id: &str, target: &str| {
               rearm_intention(
                   &conn,
                   &request_event(event_id, "intention.rearm", SourceTrust::Observed),
                   target,
               )
               .expect("rearm")
           };
           assert_eq!(
               rearm("evt_ra_r1", "evt_ra_1"),
               RequestReport::Refused(RequestRefusal::NotFired)
           );
           assert_eq!(
               read_outcome(&conn, "evt_ra_r1"),
               Some(("refused".to_string(), Some("not_fired".to_string()), None))
           );
           assert_eq!(fire_state(&conn, "evt_ra_1"), dormant());
           create_time(&conn, "evt_ra_3", "call the vendor back", "2026-11-20T09:00:00Z");
           create_words(
               &conn,
               "evt_ra_4",
               "pay the bill",
               &IntentionCue::Words {
                   words: &["bill", "payment"],
                   task_scope: None,
                   expires_at: Some("2026-11-20T09:00:00Z"),
               },
           );
           for (event_id, target) in [("evt_ra_r3", "evt_ra_3"), ("evt_ra_r4", "evt_ra_4")] {
               assert_eq!(rearm(event_id, target), RequestReport::Refused(RequestRefusal::NotFired));
               assert_eq!(fire_state(&conn, target), dormant());
           }
           assert_eq!(index_words(&conn, "evt_ra_2"), vec![]);
           assert_eq!(rearm("evt_ra_r2", "evt_ra_2"), RequestReport::Accepted);
           assert_eq!(fire_state(&conn, "evt_ra_2"), dormant());
           assert_eq!(index_words(&conn, "evt_ra_2"), indexed(&["deploy", "staging"]));
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
           // The rows it wrote belong to the reminder's own pair.
           for (principal_id, audience) in [("prn_other", "claude-code"), ("prn_abhishek", "light-harness")] {
               append_new(
                   &conn,
                   &NewSourceEvent {
                       principal_id,
                       audience,
                       ..cue_event(&format!("evt_ra_x_{principal_id}_{audience}"), "deploy to staging")
                   },
               );
           }
           assert_eq!(fire_state(&conn, "evt_ra_2"), dormant());
           append_new(&conn, &cue_event("evt_ra_e2", "deploy to staging again"));
           assert_eq!(fire_state(&conn, "evt_ra_2"), fired_by("evt_ra_e2"));
           assert_eq!(index_words(&conn, "evt_ra_2"), vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn rearmed_reminder_fires_only_on_events_after_the_rearm() {
           use super::{fire_word_cues, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-rearm-seq");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_rs_1", "check the migration", "evt_rs_e1");
           append_new(&conn, &cue_event("evt_rs_e2", "worker started"));
           let rearm = |event_id: &str, source_trust: SourceTrust| {
               rearm_intention(
                   &conn,
                   &request_event(event_id, "intention.rearm", source_trust),
                   "evt_rs_1",
               )
               .expect("rearm")
           };
           assert_eq!(rearm("evt_rs_r1", SourceTrust::Verified), RequestReport::Accepted);
           // Events stored before the re-arm, matched again as F-50's rebuild
           // would, fire nothing.
           fire_word_cues(&conn, &cue_event("evt_rs_e1", "deploy to staging")).expect("match e1");
           fire_word_cues(&conn, &cue_event("evt_rs_e2", "deploy to staging")).expect("match e2");
           assert_eq!(fire_state(&conn, "evt_rs_1"), dormant());
           // A refused re-arm does not move the point after which events count.
           append_new(&conn, &cue_event("evt_rs_e3", "worker stopped"));
           assert_eq!(
               rearm("evt_rs_r2", SourceTrust::Untrusted),
               RequestReport::Refused(RequestRefusal::Untrusted)
           );
           fire_word_cues(&conn, &cue_event("evt_rs_e3", "deploy to staging")).expect("match e3");
           assert_eq!(fire_state(&conn, "evt_rs_1"), fired_by("evt_rs_e3"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn requests_about_another_pairs_intention_look_like_a_missing_one() {
           use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-pairs");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_rp_1", "check the migration", "evt_rp_e1");
           let calls: [(RequestCall, &str); 3] = [
               (ack_intention, "intention.ack"),
               (cancel_intention, "intention.cancel"),
               (rearm_intention, "intention.rearm"),
           ];
           let mut n = 0;
           for (principal_id, audience, target) in [
               ("prn_other", "claude-code", "evt_rp_1"),
               ("prn_abhishek", "light-harness", "evt_rp_1"),
               ("prn_abhishek", "claude-code", "evt_rp_missing"),
           ] {
               for (call, kind) in calls {
                   n += 1;
                   let event_id = format!("evt_rp_q{n}");
                   let report = call(
                       &conn,
                       &NewSourceEvent {
                           principal_id,
                           audience,
                           ..request_event(&event_id, kind, SourceTrust::Verified)
                       },
                       target,
                   )
                   .expect("request");
                   assert_eq!(
                       report,
                       RequestReport::Refused(RequestRefusal::NotFound),
                       "{principal_id} {audience} {kind}"
                   );
                   assert_eq!(
                       read_outcome(&conn, &event_id),
                       Some(("refused".to_string(), Some("not_found".to_string()), None))
                   );
               }
           }
           assert_eq!(fire_state(&conn, "evt_rp_1"), fired_by("evt_rp_e1"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn malformed_requests_store_nothing() {
           use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-malformed");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_rm_1", "check the migration", "evt_rm_e1");
           let assert_absent = |event_id: &str| {
               assert_eq!(read_source_event(&conn, event_id).expect("read"), None, "{event_id}");
               assert_eq!(ref_target(&conn, event_id), None, "{event_id}");
               assert_eq!(read_outcome(&conn, event_id), None, "{event_id}");
           };
           let wrong_kind: [(RequestCall, &str, &'static str); 3] = [
               (ack_intention, "intention.cancel", "kind: must be intention.ack"),
               (cancel_intention, "intention.rearm", "kind: must be intention.cancel"),
               (rearm_intention, "intention.ack", "kind: must be intention.rearm"),
           ];
           for (call, kind, message) in wrong_kind {
               let result = call(&conn, &request_event("evt_rm_k", kind, SourceTrust::Verified), "evt_rm_1");
               assert!(matches!(result, Err(IntentionError::Invalid(m)) if m == message), "{message}");
               assert_absent("evt_rm_k");
           }
           let long = "x".repeat(4097);
           let result = cancel_intention(
               &conn,
               &NewSourceEvent {
                   body: &long,
                   ..request_event("evt_rm_b", "intention.cancel", SourceTrust::Verified)
               },
               "evt_rm_1",
           );
           assert!(matches!(result, Err(IntentionError::Invalid("body: must be at most 4096 bytes"))));
           assert_absent("evt_rm_b");
           // 4096 characters but 4097 bytes: the limit counts bytes.
           let wide = format!("{}\u{e9}", "x".repeat(4095));
           assert_eq!((wide.chars().count(), wide.len()), (4096, 4097));
           let result = cancel_intention(
               &conn,
               &NewSourceEvent {
                   body: &wide,
                   ..request_event("evt_rm_w", "intention.cancel", SourceTrust::Verified)
               },
               "evt_rm_1",
           );
           assert!(matches!(result, Err(IntentionError::Invalid("body: must be at most 4096 bytes"))));
           assert_absent("evt_rm_w");
           // Taken ids: the reminder's own create, a consumer event, this pair's
           // ack sent again as a cancel, and another pair's cancel.
           assert_eq!(
               ack_intention(&conn, &request_event("evt_rm_a", "intention.ack", SourceTrust::Untrusted), "evt_rm_1")
                   .expect("ack"),
               RequestReport::Refused(RequestRefusal::Untrusted)
           );
           cancel_intention(
               &conn,
               &NewSourceEvent {
                   principal_id: "prn_other",
                   ..request_event("evt_rm_o", "intention.cancel", SourceTrust::Verified)
               },
               "evt_rm_x",
           )
           .expect("other pair's cancel");
           for (event_id, kind, principal_id) in [
               ("evt_rm_1", "intention.cancel", "prn_abhishek"),
               ("evt_rm_e1", "intention.cancel", "prn_abhishek"),
               ("evt_rm_a", "intention.cancel", "prn_abhishek"),
               ("evt_rm_o", "intention.cancel", "prn_abhishek"),
           ] {
               let result = cancel_intention(
                   &conn,
                   &NewSourceEvent {
                       principal_id,
                       ..request_event(event_id, kind, SourceTrust::Verified)
                   },
                   "evt_rm_1",
               );
               assert!(
                   matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                   "{event_id}"
               );
           }
           assert_eq!(ref_target(&conn, "evt_rm_1"), None);
           assert_eq!(ref_target(&conn, "evt_rm_e1"), None);
           assert_eq!(ref_target(&conn, "evt_rm_o").as_deref(), Some("evt_rm_x"));
           assert_eq!(fire_state(&conn, "evt_rm_1"), fired_by("evt_rm_e1"));
           // A body of exactly 4096 bytes, or an empty one, is well formed.
           let full = "x".repeat(4096);
           assert_eq!(
               rearm_intention(
                   &conn,
                   &NewSourceEvent {
                       body: &full,
                       ..request_event("evt_rm_full", "intention.rearm", SourceTrust::Untrusted)
                   },
                   "evt_rm_1",
               )
               .expect("full body"),
               RequestReport::Refused(RequestRefusal::Untrusted)
           );
           assert_eq!(
               ack_intention(
                   &conn,
                   &NewSourceEvent {
                       body: "",
                       ..request_event("evt_rm_empty", "intention.ack", SourceTrust::Verified)
                   },
                   "evt_rm_1",
               )
               .expect("empty body"),
               RequestReport::Accepted
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn repeat_of_a_request_returns_its_first_answer() {
           use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-repeat");
           let conn = open(&path).expect("open");
           create_time(&conn, "evt_rr_1", "call the vendor back", "2026-11-11T09:00:00Z");
           create_time(&conn, "evt_rr_2", "renew the domain", "2026-11-11T09:00:00Z");
           let early = NewSourceEvent {
               occurred_at: "2026-11-11T08:00:00Z",
               ..request_event("evt_rr_a1", "intention.ack", SourceTrust::Observed)
           };
           let not_due = RequestReport::Refused(RequestRefusal::NotDue);
           assert_eq!(ack_intention(&conn, &early, "evt_rr_1").expect("ack"), not_due);
           // The same id again, now dated after the due time: the first answer.
           let events = event_count(&conn);
           let late = NewSourceEvent {
               occurred_at: "2026-11-11T10:00:00Z",
               ..request_event("evt_rr_a1", "intention.ack", SourceTrust::Observed)
           };
           assert_eq!(ack_intention(&conn, &late, "evt_rr_1").expect("repeat"), not_due);
           assert_eq!(event_count(&conn), events);
           assert_eq!(fire_state(&conn, "evt_rr_1"), dormant());
           let accepted = request_event("evt_rr_a2", "intention.ack", SourceTrust::Observed);
           assert_eq!(ack_intention(&conn, &accepted, "evt_rr_1").expect("ack"), RequestReport::Accepted);
           assert_eq!(
               ack_intention(&conn, &accepted, "evt_rr_1").expect("repeat"),
               RequestReport::AlreadyStored
           );
           // A repeat naming another target is still the first request: the
           // other reminder is not touched.
           assert_eq!(
               ack_intention(&conn, &accepted, "evt_rr_2").expect("repeat, other target"),
               RequestReport::AlreadyStored
           );
           assert_eq!(fire_state(&conn, "evt_rr_2"), dormant());
           assert_eq!(ref_target(&conn, "evt_rr_a2").as_deref(), Some("evt_rr_1"));
           let missing = request_event("evt_rr_n", "intention.cancel", SourceTrust::Verified);
           assert_eq!(
               cancel_intention(&conn, &missing, "evt_rr_missing").expect("cancel"),
               RequestReport::Refused(RequestRefusal::NotFound)
           );
           let untrusted = request_event("evt_rr_u", "intention.ack", SourceTrust::Untrusted);
           assert_eq!(
               ack_intention(&conn, &untrusted, "evt_rr_1").expect("ack"),
               RequestReport::Refused(RequestRefusal::Untrusted)
           );
           let events = event_count(&conn);
           // Another pair, the same pair with another kind, or the same request
           // with another trust cannot replay it: an untrusted replay of a
           // trusted request learns nothing about what it named.
           for (principal_id, audience) in [("prn_other", "claude-code"), ("prn_abhishek", "light-harness")] {
               let result = ack_intention(
                   &conn,
                   &NewSourceEvent {
                       principal_id,
                       audience,
                       ..request_event("evt_rr_a1", "intention.ack", SourceTrust::Observed)
                   },
                   "evt_rr_1",
               );
               assert!(matches!(result, Err(IntentionError::Invalid("event_id: already used"))));
           }
           let result = rearm_intention(
               &conn,
               &request_event("evt_rr_a1", "intention.rearm", SourceTrust::Observed),
               "evt_rr_1",
           );
           assert!(matches!(result, Err(IntentionError::Invalid("event_id: already used"))));
           for (event_id, source_trust) in [
               ("evt_rr_a2", SourceTrust::Untrusted),
               ("evt_rr_a2", SourceTrust::Verified),
               ("evt_rr_a1", SourceTrust::Untrusted),
           ] {
               let result = ack_intention(
                   &conn,
                   &request_event(event_id, "intention.ack", source_trust),
                   "evt_rr_1",
               );
               assert!(
                   matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                   "{event_id} {source_trust:?}"
               );
           }
           for source_trust in [SourceTrust::Untrusted, SourceTrust::Observed] {
               let result = cancel_intention(
                   &conn,
                   &request_event("evt_rr_n", "intention.cancel", source_trust),
                   "evt_rr_missing",
               );
               assert!(
                   matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                   "{source_trust:?}"
               );
           }
           for source_trust in [SourceTrust::Verified, SourceTrust::Observed] {
               let result = ack_intention(
                   &conn,
                   &request_event("evt_rr_u", "intention.ack", source_trust),
                   "evt_rr_1",
               );
               assert!(
                   matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                   "{source_trust:?}"
               );
           }
           assert_eq!(event_count(&conn), events);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn request_report_carries_no_action() {
           use super::{RequestRefusal, RequestReport};
           // No wildcard arm: a new variant, or one that carries data such as a
           // lease or a command, fails to compile here (FR-30, contract case 9).
           let reports = [
               RequestReport::Accepted,
               RequestReport::AlreadyStored,
               RequestReport::Refused(RequestRefusal::Untrusted),
               RequestReport::Refused(RequestRefusal::NotFound),
               RequestReport::Refused(RequestRefusal::Closed),
               RequestReport::Refused(RequestRefusal::NotDue),
               RequestReport::Refused(RequestRefusal::NotFired),
           ];
           let names: Vec<&str> = reports
               .into_iter()
               .map(|report| match report {
                   RequestReport::Accepted => "accepted",
                   RequestReport::AlreadyStored => "already_stored",
                   RequestReport::Refused(RequestRefusal::Untrusted) => "untrusted",
                   RequestReport::Refused(RequestRefusal::NotFound) => "not_found",
                   RequestReport::Refused(RequestRefusal::Closed) => "closed",
                   RequestReport::Refused(RequestRefusal::NotDue) => "not_due",
                   RequestReport::Refused(RequestRefusal::NotFired) => "not_fired",
               })
               .collect();
           assert_eq!(
               names,
               vec!["accepted", "already_stored", "untrusted", "not_found", "closed", "not_due", "not_fired"]
           );
       }

       #[test]
       fn commission_trigger_replayed_after_ack_fires_nothing() {
           use super::{ack_intention, fire_word_cues, RequestReport};
           let path = intention_path("com-ack");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_ca_1", "check the migration", "evt_ca_e1");
           let ack = request_event("evt_ca_a", "intention.ack", SourceTrust::Verified);
           assert_eq!(ack_intention(&conn, &ack, "evt_ca_1").expect("ack"), RequestReport::Accepted);
           let trigger = cue_event("evt_ca_e1", "deploy to staging");
           assert_eq!(
               append_source_event(&conn, &trigger).expect("replay"),
               AppendReport::AlreadyStored
           );
           fire_word_cues(&conn, &trigger).expect("match the trigger again");
           append_new(&conn, &cue_event("evt_ca_e2", "deploy to staging"));
           assert_eq!(
               fire_state(&conn, "evt_ca_1"),
               ("acked".to_string(), Some("evt_ca_e1".to_string()))
           );
           assert_eq!(due_page(&conn, "2026-11-12T09:00:00Z").items, vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn commission_trigger_replayed_after_cancel_fires_nothing() {
           use super::{cancel_intention, fire_word_cues, RequestReport};
           let path = intention_path("com-cancel");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_cc_1", "check the migration", "evt_cc_e1");
           let cancel = request_event("evt_cc_c", "intention.cancel", SourceTrust::Verified);
           assert_eq!(cancel_intention(&conn, &cancel, "evt_cc_1").expect("cancel"), RequestReport::Accepted);
           let trigger = cue_event("evt_cc_e1", "deploy to staging");
           assert_eq!(
               append_source_event(&conn, &trigger).expect("replay"),
               AppendReport::AlreadyStored
           );
           fire_word_cues(&conn, &trigger).expect("match the trigger again");
           append_new(&conn, &cue_event("evt_cc_e2", "deploy to staging"));
           assert_eq!(
               fire_state(&conn, "evt_cc_1"),
               ("cancelled".to_string(), Some("evt_cc_e1".to_string()))
           );
           assert_eq!(due_page(&conn, "2026-11-12T09:00:00Z").items, vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn commission_trigger_after_an_unfired_expiry_fires_nothing() {
           use super::{ack_intention, RequestReport};
           let path = intention_path("com-expiry");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_ce_1",
               "check the invoice",
               &IntentionCue::Words {
                   words: &["invoice", "audit"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T12:00:00Z"),
               },
           );
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-10T12:00:00Z",
                   ..cue_event("evt_ce_e1", "invoice audit")
               },
           );
           assert_eq!(fire_state(&conn, "evt_ce_1"), dormant());
           assert_eq!(
               due_order(&due_page(&conn, "2026-11-11T09:00:00Z")),
               vec![("evt_ce_1", DueReason::ExpiredUnfired)]
           );
           let ack = request_event("evt_ce_a", "intention.ack", SourceTrust::Verified);
           assert_eq!(ack_intention(&conn, &ack, "evt_ce_1").expect("ack"), RequestReport::Accepted);
           // Delivered late, dated before the expiry: the ack has closed it.
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-10T11:00:00Z",
                   ..cue_event("evt_ce_e2", "invoice audit")
               },
           );
           assert_eq!(fire_state(&conn, "evt_ce_1"), ("acked".to_string(), None));
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn late_dated_cue_fires_an_expired_reminder_until_it_is_acked() {
           use super::{ack_intention, RequestReport};
           // Memo D-057 Q3 and spec section 5: "late" is the event's own
           // occurred_at. An event dated before the expiry fires the reminder
           // even after the due list showed it as expired; the ack ends that.
           let path = intention_path("com-late-cue");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_cl_1",
               "check the invoice",
               &IntentionCue::Words {
                   words: &["invoice", "audit"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T12:00:00Z"),
               },
           );
           assert_eq!(
               due_order(&due_page(&conn, "2026-11-11T09:00:00Z")),
               vec![("evt_cl_1", DueReason::ExpiredUnfired)]
           );
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-10T11:00:00Z",
                   ..cue_event("evt_cl_e1", "invoice audit")
               },
           );
           assert_eq!(fire_state(&conn, "evt_cl_1"), fired_by("evt_cl_e1"));
           assert_eq!(
               due_order(&due_page(&conn, "2026-11-11T09:00:00Z")),
               vec![("evt_cl_1", DueReason::Fired)]
           );
           let ack = request_event("evt_cl_a", "intention.ack", SourceTrust::Verified);
           assert_eq!(ack_intention(&conn, &ack, "evt_cl_1").expect("ack"), RequestReport::Accepted);
           assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn commission_cancel_and_cue_in_either_order_give_one_outcome() {
           use super::{cancel_intention, RequestReport};
           let path = intention_path("com-order");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_co_1", "check the migration", &word_cue(&["deploy", "staging"]));
           create_words(&conn, "evt_co_2", "check the invoice", &word_cue(&["invoice", "audit"]));
           // Cancel first, then the cue: cancelled, never fired.
           let cancel = request_event("evt_co_c1", "intention.cancel", SourceTrust::Verified);
           assert_eq!(cancel_intention(&conn, &cancel, "evt_co_1").expect("cancel"), RequestReport::Accepted);
           append_new(&conn, &cue_event("evt_co_e1", "deploy to staging"));
           assert_eq!(fire_state(&conn, "evt_co_1"), ("cancelled".to_string(), None));
           // The cue first, then the cancel: fired once, then cancelled.
           append_new(&conn, &cue_event("evt_co_e2", "invoice audit"));
           assert_eq!(fire_state(&conn, "evt_co_2"), fired_by("evt_co_e2"));
           let cancel = request_event("evt_co_c2", "intention.cancel", SourceTrust::Verified);
           assert_eq!(cancel_intention(&conn, &cancel, "evt_co_2").expect("cancel"), RequestReport::Accepted);
           append_new(&conn, &cue_event("evt_co_e3", "invoice audit"));
           assert_eq!(
               fire_state(&conn, "evt_co_2"),
               ("cancelled".to_string(), Some("evt_co_e2".to_string()))
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn commission_same_create_after_completion_is_a_duplicate() {
           use super::{ack_intention, cancel_intention, RequestReport};
           use super::IntentionRefusal;
           let path = intention_path("com-window");
           let conn = open(&path).expect("open");
           // One reminder closed by an ack, one by a cancel, both at
           // 2026-11-01T10:00:00Z.
           for (event_id, body, due_at) in [
               ("evt_cw_1", "call the vendor back", "2026-11-01T09:00:00Z"),
               ("evt_cw_2", "renew the domain", "2026-11-02T09:00:00Z"),
           ] {
               let report = intend(
                   &conn,
                   &NewSourceEvent {
                       occurred_at: "2026-10-31T10:00:00Z",
                       ..create_event(event_id, body, SourceTrust::Observed)
                   },
                   &IntentionCue::DueAt { due_at },
               )
               .expect("intend");
               assert_eq!(report, IntendReport::Created);
           }
           let closed_at = "2026-11-01T10:00:00Z";
           let ack = NewSourceEvent {
               occurred_at: closed_at,
               ..request_event("evt_cw_a", "intention.ack", SourceTrust::Verified)
           };
           assert_eq!(ack_intention(&conn, &ack, "evt_cw_1").expect("ack"), RequestReport::Accepted);
           let cancel = NewSourceEvent {
               occurred_at: closed_at,
               ..request_event("evt_cw_c", "intention.cancel", SourceTrust::Verified)
           };
           assert_eq!(cancel_intention(&conn, &cancel, "evt_cw_2").expect("cancel"), RequestReport::Accepted);
           let again = |event_id: &str, body: &str, due_at: &str, occurred_at: &str| {
               intend(
                   &conn,
                   &NewSourceEvent {
                       occurred_at,
                       ..create_event(event_id, body, SourceTrust::Observed)
                   },
                   &IntentionCue::DueAt { due_at },
               )
               .expect("intend again")
           };
           for (n, existing, body, due_at) in [
               (1, "evt_cw_1", "call the vendor back", "2026-11-01T09:00:00Z"),
               (2, "evt_cw_2", "renew the domain", "2026-11-02T09:00:00Z"),
           ] {
               assert_eq!(
                   again(&format!("evt_cw_{n}_in"), body, due_at, "2026-11-08T09:59:59Z"),
                   IntendReport::Refused(IntentionRefusal::Duplicate { existing: existing.to_string() })
               );
               assert_eq!(
                   again(&format!("evt_cw_{n}_out"), body, due_at, "2026-11-08T10:00:00Z"),
                   IntendReport::Created
               );
           }
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn duplicate_window_needs_both_times_in_the_utc_form() {
           use super::{ack_intention, RequestReport};
           use super::IntentionRefusal;
           let path = intention_path("com-window-form");
           let conn = open(&path).expect("open");
           // Closed in the form, re-sent with a request time in another form.
           create_time(&conn, "evt_wf_1", "call the vendor back", "2026-11-10T09:00:00Z");
           let ack = request_event("evt_wf_a1", "intention.ack", SourceTrust::Verified);
           assert_eq!(ack_intention(&conn, &ack, "evt_wf_1").expect("ack"), RequestReport::Accepted);
           // Closed with a time in another form, re-sent in the form.
           create_fired(&conn, "evt_wf_2", "check the migration", "evt_wf_e1");
           let odd = NewSourceEvent {
               occurred_at: "2026-11-11T09:00:00+00:00",
               ..request_event("evt_wf_a2", "intention.ack", SourceTrust::Verified)
           };
           assert_eq!(ack_intention(&conn, &odd, "evt_wf_2").expect("ack"), RequestReport::Accepted);
           let time_cue = IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" };
           let words_cue = word_cue(&["deploy", "staging"]);
           for (event_id, body, cue, occurred_at, existing) in [
               ("evt_wf_3", "call the vendor back", &time_cue, "2026-12-30T09:00:00+00:00", "evt_wf_1"),
               ("evt_wf_4", "check the migration", &words_cue, "2026-12-30T09:00:00Z", "evt_wf_2"),
           ] {
               let report = intend(
                   &conn,
                   &NewSourceEvent { occurred_at, ..create_event(event_id, body, SourceTrust::Observed) },
                   cue,
               )
               .expect("intend");
               assert_eq!(
                   report,
                   IntendReport::Refused(IntentionRefusal::Duplicate { existing: existing.to_string() }),
                   "{event_id}"
               );
           }
           let report = intend(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-12-30T09:00:00Z",
                   ..create_event("evt_wf_5", "call the vendor back", SourceTrust::Observed)
               },
               &time_cue,
           )
           .expect("intend");
           assert_eq!(report, IntendReport::Created);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn duplicate_window_starts_at_the_ack_not_a_rearm() {
           use super::{ack_intention, rearm_intention, RequestRefusal, RequestReport};
           use super::IntentionRefusal;
           let path = intention_path("com-window-rearm");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_wr_1", "check the migration", "evt_wr_e1");
           let rearm = NewSourceEvent {
               occurred_at: "2026-11-01T10:00:00Z",
               ..request_event("evt_wr_r", "intention.rearm", SourceTrust::Verified)
           };
           assert_eq!(rearm_intention(&conn, &rearm, "evt_wr_1").expect("rearm"), RequestReport::Accepted);
           append_new(&conn, &cue_event("evt_wr_e2", "deploy to staging"));
           let ack = NewSourceEvent {
               occurred_at: "2026-11-12T10:00:00Z",
               ..request_event("evt_wr_a", "intention.ack", SourceTrust::Verified)
           };
           assert_eq!(ack_intention(&conn, &ack, "evt_wr_1").expect("ack"), RequestReport::Accepted);
           let report = intend(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-15T10:00:00Z",
                   ..create_event("evt_wr_2", "check the migration", SourceTrust::Observed)
               },
               &word_cue(&["deploy", "staging"]),
           )
           .expect("intend");
           assert_eq!(
               report,
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wr_1".to_string() })
           );
           // A refused ack, however old, does not close a reminder.
           create_words(&conn, "evt_wr_3", "check the rollback", &word_cue(&["rollback"]));
           append_new(&conn, &cue_event("evt_wr_e3", "rollback"));
           let refused = NewSourceEvent {
               occurred_at: "2026-11-01T10:00:00Z",
               ..request_event("evt_wr_a3", "intention.ack", SourceTrust::Untrusted)
           };
           assert_eq!(
               ack_intention(&conn, &refused, "evt_wr_3").expect("ack"),
               RequestReport::Refused(RequestRefusal::Untrusted)
           );
           let report = intend(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-15T10:00:00Z",
                   ..create_event("evt_wr_4", "check the rollback", SourceTrust::Observed)
               },
               &word_cue(&["rollback"]),
           )
           .expect("intend");
           assert_eq!(
               report,
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wr_3".to_string() })
           );
           // Closed now by a trusted ack: the old refused ack still does not
           // start its window.
           let close = NewSourceEvent {
               occurred_at: "2026-11-12T10:00:00Z",
               ..request_event("evt_wr_a4", "intention.ack", SourceTrust::Verified)
           };
           assert_eq!(ack_intention(&conn, &close, "evt_wr_3").expect("ack"), RequestReport::Accepted);
           let report = intend(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-15T10:00:00Z",
                   ..create_event("evt_wr_5", "check the rollback", SourceTrust::Observed)
               },
               &word_cue(&["rollback"]),
           )
           .expect("intend");
           assert_eq!(
               report,
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wr_3".to_string() })
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn second_rearm_moves_the_point_again() {
           use super::{fire_word_cues, rearm_intention, RequestReport};
           let path = intention_path("req-rearm-twice");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_r2_1", "check the migration", "evt_r2_e1");
           let rearm = |event_id: &str| {
               rearm_intention(
                   &conn,
                   &request_event(event_id, "intention.rearm", SourceTrust::Verified),
                   "evt_r2_1",
               )
               .expect("rearm")
           };
           assert_eq!(rearm("evt_r2_r1"), RequestReport::Accepted);
           append_new(&conn, &cue_event("evt_r2_e2", "deploy to staging"));
           assert_eq!(fire_state(&conn, "evt_r2_1"), fired_by("evt_r2_e2"));
           append_new(&conn, &cue_event("evt_r2_e3", "worker started"));
           assert_eq!(rearm("evt_r2_r2"), RequestReport::Accepted);
           // Stored after the first re-arm but before the second: still too old.
           fire_word_cues(&conn, &cue_event("evt_r2_e3", "deploy to staging")).expect("match e3");
           fire_word_cues(&conn, &cue_event("evt_r2_e2", "deploy to staging")).expect("match e2");
           assert_eq!(fire_state(&conn, "evt_r2_1"), dormant());
           append_new(&conn, &cue_event("evt_r2_e4", "deploy to staging"));
           assert_eq!(fire_state(&conn, "evt_r2_1"), fired_by("evt_r2_e4"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn another_reminders_rearm_does_not_move_this_ones_point() {
           use super::{fire_word_cues, rearm_intention, RequestReport};
           let path = intention_path("req-rearm-own");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_ro_1", "check the invoice", &word_cue(&["invoice", "audit"]));
           create_fired(&conn, "evt_ro_2", "check the migration", "evt_ro_e1");
           append_new(&conn, &cue_event("evt_ro_e2", "worker started"));
           let rearm = request_event("evt_ro_r", "intention.rearm", SourceTrust::Verified);
           assert_eq!(rearm_intention(&conn, &rearm, "evt_ro_2").expect("rearm"), RequestReport::Accepted);
           // evt_ro_e2 is after evt_ro_1's create; evt_ro_2's re-arm is not
           // evt_ro_1's.
           fire_word_cues(&conn, &cue_event("evt_ro_e2", "invoice audit")).expect("match e2");
           assert_eq!(fire_state(&conn, "evt_ro_1"), fired_by("evt_ro_e2"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn foreign_rearm_row_never_moves_the_matchers_point() {
           use super::{fire_word_cues, rearm_intention, RequestRefusal, RequestReport};
           let path = intention_path("req-rearm-foreign");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_fr_1", "check the migration", &word_cue(&["deploy", "staging"]));
           append_new(&conn, &cue_event("evt_fr_e1", "worker started"));
           for (event_id, principal_id, audience) in [
               ("evt_fr_r1", "prn_other", "claude-code"),
               ("evt_fr_r2", "prn_abhishek", "light-harness"),
           ] {
               let report = rearm_intention(
                   &conn,
                   &NewSourceEvent {
                       principal_id,
                       audience,
                       ..request_event(event_id, "intention.rearm", SourceTrust::Verified)
                   },
                   "evt_fr_missing",
               )
               .expect("foreign rearm");
               assert_eq!(report, RequestReport::Refused(RequestRefusal::NotFound));
               accept_as_ref(&conn, event_id, "evt_fr_1");
           }
           fire_word_cues(&conn, &cue_event("evt_fr_e1", "deploy to staging")).expect("match e1");
           assert_eq!(fire_state(&conn, "evt_fr_1"), fired_by("evt_fr_e1"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn foreign_ack_row_never_opens_the_duplicate_window() {
           use super::{ack_intention, RequestRefusal, RequestReport};
           use super::IntentionRefusal;
           let path = intention_path("req-window-foreign");
           let conn = open(&path).expect("open");
           create_time(&conn, "evt_fw_1", "call the vendor back", "2026-11-10T09:00:00Z");
           let ack = request_event("evt_fw_a", "intention.ack", SourceTrust::Verified);
           assert_eq!(ack_intention(&conn, &ack, "evt_fw_1").expect("ack"), RequestReport::Accepted);
           for (event_id, principal_id, audience) in [
               ("evt_fw_f1", "prn_other", "claude-code"),
               ("evt_fw_f2", "prn_abhishek", "light-harness"),
           ] {
               let report = ack_intention(
                   &conn,
                   &NewSourceEvent {
                       occurred_at: "2026-10-01T09:00:00Z",
                       principal_id,
                       audience,
                       ..request_event(event_id, "intention.ack", SourceTrust::Verified)
                   },
                   "evt_fw_missing",
               )
               .expect("foreign ack");
               assert_eq!(report, RequestReport::Refused(RequestRefusal::NotFound));
               accept_as_ref(&conn, event_id, "evt_fw_1");
           }
           let report = intend(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-12T09:00:00Z",
                   ..create_event("evt_fw_2", "call the vendor back", SourceTrust::Observed)
               },
               &IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" },
           )
           .expect("intend");
           assert_eq!(
               report,
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_fw_1".to_string() })
           );
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn replayed_trigger_fires_again_when_only_a_later_ack_follows_it() {
           use super::{ack_intention, fire_word_cues, RequestReport};
           // F-50's rebuild replays the log through `fire_word_cues` while the
           // reminder is dormant again, with its later ack already in the log.
           // Only a re-arm moves the point, so the trigger fires as it did live.
           let path = intention_path("req-replay-ack");
           let conn = open(&path).expect("open");
           create_fired(&conn, "evt_rp2_1", "check the migration", "evt_rp2_e1");
           let ack = request_event("evt_rp2_a", "intention.ack", SourceTrust::Verified);
           assert_eq!(ack_intention(&conn, &ack, "evt_rp2_1").expect("ack"), RequestReport::Accepted);
           conn.execute_batch(
               "UPDATE intention SET fired_by_event_id = NULL, state = 'dormant'
                WHERE intention_id = 'evt_rp2_1';
                INSERT INTO intention_word (principal_id, audience, word, intention_id) VALUES
                ('prn_abhishek', 'claude-code', 'deploy', 'evt_rp2_1'),
                ('prn_abhishek', 'claude-code', 'staging', 'evt_rp2_1');",
           )
           .expect("reset the projection as a rebuild would");
           fire_word_cues(&conn, &cue_event("evt_rp2_e1", "deploy to staging")).expect("replay");
           assert_eq!(fire_state(&conn, "evt_rp2_1"), fired_by("evt_rp2_e1"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn closed_expired_reminder_does_not_block_its_renewal() {
           use super::{ack_intention, cancel_intention, rearm_intention, RequestReport};
           // Owner, 2026-11-12 (F-49 ticket, the second review's question):
           // acknowledging or cancelling a reminder that expired with no
           // fired_by_event_id does not make it block its renewal again, as F-58
           // decided for an unacknowledged one. One that still has a
           // fired_by_event_id (it fired and was not re-armed) still blocks.
           use super::IntentionRefusal;
           let path = intention_path("req-renew-expired");
           let conn = open(&path).expect("open");
           let old = |words| IntentionCue::Words {
               words,
               task_scope: None,
               expires_at: Some("2026-11-10T12:00:00Z"),
           };
           create_words(&conn, "evt_rn_1", "check the invoice", &old(&["invoice", "audit"]));
           create_words(&conn, "evt_rn_2", "renew the domain", &old(&["domain", "renewal"]));
           create_words(&conn, "evt_rn_3", "check the migration", &old(&["deploy", "staging"]));
           create_words(&conn, "evt_rn_4", "pay the bill", &old(&["bill", "payment"]));
           append_new(&conn, &cue_event("evt_rn_e1", "deploy to staging"));
           assert_eq!(fire_state(&conn, "evt_rn_3"), fired_by("evt_rn_e1"));
           let calls: [(RequestCall, &str, &str, &str); 4] = [
               (ack_intention, "intention.ack", "evt_rn_a1", "evt_rn_1"),
               (cancel_intention, "intention.cancel", "evt_rn_c2", "evt_rn_2"),
               (ack_intention, "intention.ack", "evt_rn_a3", "evt_rn_3"),
               (cancel_intention, "intention.cancel", "evt_rn_c4", "evt_rn_4"),
           ];
           for (call, kind, event_id, target) in calls {
               let report = call(&conn, &request_event(event_id, kind, SourceTrust::Verified), target)
                   .expect("close");
               assert_eq!(report, RequestReport::Accepted, "{event_id}");
           }
           let renew = |event_id: &str, body: &str, words: &[&str], occurred_at: &str| {
               intend(
                   &conn,
                   &NewSourceEvent { occurred_at, ..create_event(event_id, body, SourceTrust::Observed) },
                   &IntentionCue::Words {
                       words,
                       task_scope: None,
                       expires_at: Some("2026-11-20T12:00:00Z"),
                   },
               )
               .expect("renew")
           };
           let at = "2026-11-11T10:00:00Z";
           assert_eq!(renew("evt_rn_1b", "check the invoice", &["invoice", "audit"], at), IntendReport::Created);
           assert_eq!(renew("evt_rn_2b", "renew the domain", &["domain", "renewal"], at), IntendReport::Created);
           assert_eq!(
               renew("evt_rn_3b", "check the migration", &["deploy", "staging"], at),
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rn_3".to_string() })
           );
           // A request time in another form skips nothing.
           assert_eq!(
               renew("evt_rn_4b", "pay the bill", &["bill", "payment"], "2026-11-11T10:00:00+00:00"),
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rn_4".to_string() })
           );
           // Expiry is judged at the new create's time, not at the cancel's:
           // cancelled before its expiry, renewed after it, within 7 days.
           create_words(&conn, "evt_rn_5", "send the weekly report", &old(&["weekly", "report"]));
           let early_cancel = NewSourceEvent {
               occurred_at: "2026-11-10T11:00:00Z",
               ..request_event("evt_rn_c5", "intention.cancel", SourceTrust::Verified)
           };
           assert_eq!(
               cancel_intention(&conn, &early_cancel, "evt_rn_5").expect("cancel"),
               RequestReport::Accepted
           );
           assert_eq!(renew("evt_rn_5b", "send the weekly report", &["weekly", "report"], at), IntendReport::Created);
           // Fired, re-armed, then expired and acknowledged: the re-arm cleared
           // fired_by_event_id, so it counts as expired without its cue.
           create_words(&conn, "evt_rn_6", "check the backup", &old(&["backup", "restore"]));
           append_new(&conn, &cue_event("evt_rn_e6", "backup restore"));
           assert_eq!(fire_state(&conn, "evt_rn_6"), fired_by("evt_rn_e6"));
           let rearm = request_event("evt_rn_r6", "intention.rearm", SourceTrust::Verified);
           assert_eq!(rearm_intention(&conn, &rearm, "evt_rn_6").expect("rearm"), RequestReport::Accepted);
           let ack = NewSourceEvent {
               occurred_at: "2026-11-11T09:30:00Z",
               ..request_event("evt_rn_a6", "intention.ack", SourceTrust::Verified)
           };
           assert_eq!(ack_intention(&conn, &ack, "evt_rn_6").expect("ack"), RequestReport::Accepted);
           assert_eq!(renew("evt_rn_6b", "check the backup", &["backup", "restore"], at), IntendReport::Created);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn fired_then_cancelled_reminder_past_its_expiry_still_blocks() {
           // Choice 14 skips only a closed reminder with no fired_by_event_id. One
           // that fired, and was cancelled after its expiry, still has one, so
           // its renewal within 7 days is a duplicate (fourth review, M7).
           use super::{cancel_intention, RequestReport};
           use super::IntentionRefusal;
           let path = intention_path("req-renew-fired-cancelled");
           let conn = open(&path).expect("open");
           create_words(
               &conn,
               "evt_fc_1",
               "check the migration",
               &IntentionCue::Words {
                   words: &["deploy", "staging"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T12:00:00Z"),
               },
           );
           append_new(&conn, &cue_event("evt_fc_e1", "deploy to staging"));
           assert_eq!(fire_state(&conn, "evt_fc_1"), fired_by("evt_fc_e1"));
           let cancel = request_event("evt_fc_c", "intention.cancel", SourceTrust::Verified);
           assert_eq!(cancel_intention(&conn, &cancel, "evt_fc_1").expect("cancel"), RequestReport::Accepted);
           let report = intend(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-11T10:00:00Z",
                   ..create_event("evt_fc_2", "check the migration", SourceTrust::Observed)
               },
               &IntentionCue::Words {
                   words: &["deploy", "staging"],
                   task_scope: None,
                   expires_at: Some("2026-11-20T12:00:00Z"),
               },
           )
           .expect("renew");
           assert_eq!(
               report,
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_fc_1".to_string() })
           );
           let _ = std::fs::remove_file(&path);
       }
   ```

3. **Docs**, after the tests pass. Write `<n>` as the PR number.
   - `prd/P01-intentions.md` front matter: `updated:` becomes the build date. §2, third bullet: after "never revived by a late cue" add " (one dated at or after its expiry, or any cue after the ack; spec §5; a cue dated before the expiry still fires it until a trusted ack, decision D-057 Q3)". §3 rule 1: after "a repeated create that policy refused returns that refusal again (F-55)." add " A repeated ack, cancel, or re-arm returns its first answer (`AlreadyStored`, or the same refusal) only when it is this pair's request of the same kind and the same `source_trust`; an `event_id` held by anything else makes it malformed *(F-49)*." §3 rule 6: at its end add " A refused request is stored with its reason (`untrusted`, `not_found`, `closed`, `not_due`, or `not_fired`); a repeat of a request with the same trust returns its first answer, and one with another trust is malformed *(F-49)*." §3 rule 7: replace "(F-55; the 7-day half is F-49)" with "(F-55 and F-49). The 7 days run from the `occurred_at` of the accepted ack or cancel of the same principal and audience; one closed at or before the new request's `occurred_at` minus 7 days no longer blocks, and when either time is not in the form `YYYY-MM-DDTHH:MM:SSZ` it still blocks. An acknowledged or cancelled reminder with no `fired_by_event_id` whose `expires_at` has passed does not block, as for a dormant one *(owner, 2026-11-12, option (i) (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks))*". §3 rule 10: "a later event never fires it" becomes "an event dated at or after its `expires_at` never fires it, and after an accepted ack no event does (decision D-057 Q3; F-49)". §5: the line "- `ack_intention`, `cancel_intention`, `rearm_intention(conn, event, intention_id) -> Accepted | AlreadyStored | Refused { reason }`." becomes "- `ack_intention`, `cancel_intention`, `rearm_intention(conn, event, intention_id) -> RequestReport`: `Accepted`, `AlreadyStored`, or `Refused(RequestRefusal)` with `Untrusted`, `NotFound`, `Closed`, `NotDue`, or `NotFired`; a wrong kind, a body over 4096 bytes, or a taken `event_id` (a repeat with another trust included) is `Invalid` with nothing stored. Neither carries a lease, approval, action, executor, or command *(F-49)*." §6, the commission-suite line: "the same after an unfired expiry;" becomes "a cue dated at or after the expiry of an unfired reminder, and any cue after its ack;", and "the same create sent again after completion, refused as a duplicate" becomes "the same create sent again after the completion of a reminder that still has a `fired_by_event_id` (it fired and was not re-armed), or of a time reminder that came due, refused as a duplicate (a word reminder with no `fired_by_event_id` that expired and was then acknowledged or cancelled is not a completion, F-49 choice 14)". §7, the "Explicit states" row: "Zero repeat fires" becomes "Zero fires in every case". §7: after the paragraph that starts "**Published (F-48", add: "**Published (F-49, PR #<n>).** Explicit states against the commission suite: replaying the trigger after an ack, the same after a cancel, a cue after an unfired expiry (also one dated before the expiry and delivered after the ack), a cancel and a cue in both orders, and the same create sent again within 7 days of the completion of a reminder that still has a `fired_by_event_id` (it fired and was not re-armed), or of a time reminder that came due, all gave zero fires; the duplicate was refused and named. The rebuild case is F-50. The tests are the five `commission_` tests in `engine/src/lib.rs`." §9: in the lead sentence "F-48, F-62, and F-60 are done" becomes "F-48, F-62, F-60, and F-49 are done"; the F-49 row's state becomes `done, PR #<n>, ticket in [`../steps.md`](../steps.md#f-49--ack-cancel-and-re-arm-under-the-trust-rule-the-commission-suite-and-the-7-day-duplicate-window)`. §10, row D4: in the answer cell, "To be built in F-49." becomes "Built in F-49, PR #<n>."
   - `intentions-v1.md`: in the status line (line 3), insert " F-49 (ack, cancel, and re-arm under the trust rule, the commission suite, and the 7-day duplicate window) is done." immediately before " Written 2026-11-07 from Abhishek's answers in that day's grill." (that sentence stays in place whichever steps merged first). §5, condition 4: "4. The event was appended after the intention's create request" becomes "4. The event was appended after the intention's create request, or after its latest accepted re-arm request of the same principal and audience *(F-49)*". §5, in the paragraph that starts "**Expiry (decided 2026-11-09, §12 D).**": the quote '"Late" in §12 D ("a late cue never revives it")' becomes '"Late" in §12 D ("a cue dated at or after its expiry never revives it")', and at the end of the paragraph add " An accepted ack ends this: an acknowledged reminder never fires *(F-49)*." §6: at the end of the paragraph that starts "Each intention operation is a source event", add " A second delivery of an ack, cancel, or re-arm returns its first answer (`AlreadyStored`, or the same refusal) only when it has the same kind, principal, audience, and `source_trust`; otherwise it is malformed *(F-49)*." In the next paragraph, "an `event_id` already used by anything but this pair's own create" becomes "an `event_id` already used by anything but this pair's own create, or, for an ack, cancel, or re-arm, by anything but this pair's own request of the same kind and trust; an ack, cancel, or re-arm body over 4096 bytes *(F-49)*". §8: after the bullet that starts "- A request naming an intention of another principal or audience", add: "- *(F-49)* The trust check comes first, so an `untrusted` request is refused as `untrusted` whatever it names, a missing id included. A refused request stores its reason: `untrusted`, `not_found` (no such intention for this pair, including another pair's), `closed` (already acknowledged or cancelled), `not_due`, or `not_fired`. A repeat of this pair's request of the same kind and the same `source_trust` returns its first answer; an `event_id` held by anything else, the same request sent with another trust included, is malformed, so an `untrusted` replay of a trusted request's id learns nothing about what it named. A body over 4096 bytes is malformed; the body may be empty. An ack of a dormant intention uses the request's `occurred_at` only when it is in the form `YYYY-MM-DDTHH:MM:SSZ`. A re-arm clears `fired_by_event_id` and puts the words back in the index; the matcher then counts only events after the latest accepted re-arm of that intention, by its own principal and audience." §10: "F-48, F-62, and F-60 are done" becomes "F-48, F-62, F-60, and F-49 are done". §12 refinement 3, the case "   - the same after an unfired expiry;" becomes "   - a cue dated at or after the expiry of an unfired reminder, and any cue after its ack *(F-49)*;". §12 B: replace "The 7-day half needs the acknowledged and cancelled states, so it is built in F-49." with "*(F-49:)* the 7 days run from the `occurred_at` of the accepted ack or cancel of the same principal and audience; a reminder closed at or before the new request's `occurred_at` minus 7 days no longer blocks. When either time is not in the form `YYYY-MM-DDTHH:MM:SSZ`, or no such ack or cancel is in the log, it still blocks. A re-arm, or a refused ack or cancel, never starts the window. *(Owner, 2026-11-12, option (i), F-49 choice 14 (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks):)* an acknowledged or cancelled intention with no `fired_by_event_id` whose `expires_at` has passed does not block its renewal, as a dormant one does not (D-056)." §12 D, in the bullet that starts "- **D. Expired without its cue" (the phrase also appears in §5's quote, edited above in its own place): "a late cue never revives it" becomes "a cue dated at or after its expiry never revives it, and after the ack no cue does (§5; decision D-057 Q3; F-49)".
   - `../.claude/CLAUDE.md`: after the F-60 bullet, add: "- F-49: `ack_intention`, `cancel_intention`, and `rearm_intention(conn, event, intention_id)` store an `intention.ack`, `.cancel`, or `.rearm` request with an `intention_ref` row (new table, indexed by `intention_id`) and an outcome, and return `RequestReport` (`Accepted`, `AlreadyStored`, or `Refused` with `Untrusted`, `NotFound`, `Closed`, `NotDue`, or `NotFired`). An `untrusted` request is refused before any lookup; another pair's id is `NotFound`; a repeat must carry the first request's trust. Ack works from `fired`, or from `dormant` once due at the request's `occurred_at`; cancel from `dormant` or `fired`; re-arm from `fired` only, back to `dormant` with the words re-indexed, and only events after the latest accepted re-arm fire it. Acknowledged and cancelled reminders block a duplicate for 7 days from their ack or cancel, unless they expired with no `fired_by_event_id`. Both joins to the request event check its principal and audience. No lease, approval, action, or command field."
   - `steps.md`: in the Status paragraph at the top, remove F-49 from the build-order sentence and put " F-49 (ack, cancel, and re-arm under the trust rule) is done." before that sentence (if F-49 was the last step in it, the sentence becomes "Build order now: F-50 (its ticket is filled after F-49 merges)."). Then set this ticket's **Status** to done, with what was learned.
**Acceptance:**
- WHEN an `untrusted` request acks, cancels, or re-arms THEN it SHALL be stored with its `intention_ref` row and a `refused` outcome with reason `untrusted` AND return `Refused(Untrusted)` AND leave the intention and the due list unchanged.
- WHEN a `verified` or `observed` request acks a `fired` reminder THEN it SHALL return `Accepted` AND the reminder SHALL be `acked` AND leave the due list; WHEN the same `event_id` is sent again THEN it SHALL return `AlreadyStored` and write nothing; WHEN any later ack, cancel, or re-arm names it THEN it SHALL return `Refused(Closed)`.
- WHEN an ack names a `dormant` reminder whose `due_at` or `expires_at` is after the request's `occurred_at`, or that has neither, or the request's `occurred_at` is not in the form `YYYY-MM-DDTHH:MM:SSZ` THEN it SHALL return `Refused(NotDue)`.
- WHEN a trusted cancel names a `dormant` or `fired` reminder THEN it SHALL be `cancelled`, its index rows SHALL be gone, AND `next_due_at` SHALL no longer return its time.
- WHEN a trusted re-arm names a `fired` reminder THEN it SHALL be `dormant` with no `fired_by_event_id` AND its words SHALL be back in the index under its own pair AND only an event stored after the latest accepted re-arm SHALL fire it; WHEN it names a `dormant` one THEN it SHALL return `Refused(NotFired)`.
- WHEN a read, ack, cancel, or re-arm names another pair's intention THEN the result SHALL be the same as for an id that does not exist (`Refused(NotFound)`, stored reason `not_found`).
- WHEN an `untrusted` request names a missing id or another pair's id THEN it SHALL return `Refused(Untrusted)`, as for an existing one.
- WHEN a trusted re-arm or ack names a `cancelled` reminder THEN it SHALL return `Refused(Closed)` AND the reminder SHALL stay `cancelled`; WHEN a re-arm names a `dormant` time reminder, or a `dormant` word reminder with or without `expires_at`, THEN it SHALL return `Refused(NotFired)`.
- WHEN a replay (F-50) matches a reminder's trigger again while the reminder is dormant, and only an accepted ack or cancel follows the trigger in the log, THEN the trigger SHALL fire it, as it did live.
- WHEN a request's kind is not the call's own, its body is over 4096 bytes (counted in bytes), or its `event_id` is held by anything but this pair's request of the same kind and the same `source_trust` THEN it SHALL return `Invalid` AND store nothing; WHEN this pair repeats a refused request with the same trust THEN it SHALL return the same `Refused`; WHEN a repeat names another reminder THEN it SHALL return the first answer AND leave that reminder unchanged.
- WHEN an ack or cancel closes a word reminder THEN the index rows of every other reminder SHALL stay, those sharing a word included.
- WHEN an accepted re-arm, ack, or cancel row in the log belongs to another principal or audience THEN the matcher's re-arm point and the 7-day window SHALL ignore it; WHEN a reminder is re-armed twice THEN only events after the second re-arm SHALL fire it.
- WHEN any case of the commission suite runs THEN FAUNA SHALL produce zero fires: the triggering event replayed after an ack; the same after a cancel; a cue after an unfired expiry, also one dated before the expiry and delivered after the ack; a cancel and a matching event in both orders, each giving the single outcome its log order implies; the same create sent again after the completion of a reminder that still has a `fired_by_event_id` (it fired and was not re-armed), or of a time reminder that came due, refused as a duplicate. (The rebuild case is F-50.)
- WHEN a create matches an `acked` or `cancelled` reminder with no `fired_by_event_id` whose `expires_at` is at or before the create's `occurred_at` (in the form `YYYY-MM-DDTHH:MM:SSZ`, judged at the create's time, not the ack's or cancel's) THEN it SHALL be created; WHEN the closed reminder, acknowledged or cancelled, has a `fired_by_event_id` THEN the 7-day window SHALL apply to it, also after its expiry.
- WHEN a create matches an `acked` or `cancelled` reminder whose accepted ack or cancel has an `occurred_at` later than the create's `occurred_at` minus 7 days THEN it SHALL be refused as a duplicate naming it; WHEN that time is at or before it THEN it SHALL be created; WHEN either time is not in the form `YYYY-MM-DDTHH:MM:SSZ` THEN it SHALL be refused.
- WHEN an event dated before a word reminder's `expires_at` is stored after the due list showed the reminder as `ExpiredUnfired`, and before an ack, THEN it SHALL fire it (decision D-057 Q3); WHEN the reminder was acknowledged first THEN it SHALL NOT.
**Verify:** `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, `python3 -m pytest contract/ -q`, and `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets`. Pass means:
- 155 Rust tests passed (130 old, 25 new), and `7 passed`;
- clippy prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`;
- `git diff origin/main -- engine/src/lib.rs` removes exactly 23 lines, all production lines named in Change 1 (none inside `mod tests`), and the added lines are those of Change 1 and one block at the end of `mod tests`.

The tests pass as soon as they are written, because they pin what the code does, so the breaks are the proof. After the commit, make these fifty-five breaks in production code, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Each must fail exactly the tests named (the count is `passed; failed`):
1. In `request_intention`, `let decision = if event.source_trust == SourceTrust::Untrusted {` becomes `let decision = if false {`, so untrusted requests are judged like trusted ones → `150 passed; 5 failed`: `duplicate_window_starts_at_the_ack_not_a_rearm`, `malformed_requests_store_nothing`, `rearmed_reminder_fires_only_on_events_after_the_rearm`, `repeat_of_a_request_returns_its_first_answer`, `untrusted_ack_cancel_and_rearm_are_stored_and_refused`.
2. In `request_intention`'s lookup, `AND principal_id = ?2` becomes `AND ?2 IS NOT NULL` → `154 passed; 1 failed`: `requests_about_another_pairs_intention_look_like_a_missing_one`.
3. In `request_intention`'s lookup, `AND audience = ?3` becomes `AND ?3 IS NOT NULL` → `154 passed; 1 failed`: `requests_about_another_pairs_intention_look_like_a_missing_one`.
4. In `next_state`, `(_, "acked" | "cancelled") => Err(RequestRefusal::Closed),` becomes `(_, "acked") => Err(RequestRefusal::Closed),`, so a cancelled reminder can be cancelled again → `154 passed; 1 failed`: `cancel_works_from_dormant_and_fired`.
5. In `next_state`, the same line becomes `(_, "cancelled") => Err(RequestRefusal::Closed),`, so an acknowledged reminder is not closed → `154 passed; 1 failed`: `trusted_ack_takes_effect_once`.
6. In `next_state`, `if due <= time` becomes `if due < time` → `153 passed; 2 failed`: `ack_of_a_dormant_reminder_waits_until_it_is_due`, `repeat_of_a_request_returns_its_first_answer`.
7. In `request_intention`, the line `let request_time = normal.filter(|time| time.as_str() == event.occurred_at);` becomes `let request_time = normal.map(|_| event.occurred_at.to_string());`, so a request time in another form is compared as text → `154 passed; 1 failed`: `ack_of_a_dormant_reminder_waits_until_it_is_due`.
8. In `next_state`, `(RequestKind::Rearm, "fired") => Ok("dormant"),` becomes `(RequestKind::Rearm, "fired" | "dormant") => Ok("dormant"),` → `154 passed; 1 failed`: `rearm_returns_only_a_fired_reminder_to_dormant`.
9. In `next_state`, `(RequestKind::Cancel, _) => Ok("cancelled"),` becomes `(RequestKind::Cancel, "fired") => Ok("cancelled"),` followed by a new line `(RequestKind::Cancel, _) => Err(RequestRefusal::NotFired),`, so a dormant reminder cannot be cancelled → `151 passed; 4 failed`: `cancel_works_from_dormant_and_fired`, `closed_expired_reminder_does_not_block_its_renewal`, `commission_cancel_and_cue_in_either_order_give_one_outcome`, `commission_same_create_after_completion_is_a_duplicate`.
10. In `request_intention`, the `for word in &words {` line above `"DELETE FROM intention_word` becomes `for word in words.iter().take(0) {`, so an ack or cancel leaves the index rows → `153 passed; 2 failed`: `ack_of_a_dormant_reminder_waits_until_it_is_due`, `cancel_works_from_dormant_and_fired`.
11. In `request_intention`, the `for word in &words {` line above `"INSERT INTO intention_word` becomes `for word in words.iter().take(0) {`, so a re-arm writes no index rows → `151 passed; 4 failed`: `duplicate_window_starts_at_the_ack_not_a_rearm`, `rearm_returns_only_a_fired_reminder_to_dormant`, `rearmed_reminder_fires_only_on_events_after_the_rearm`, `second_rearm_moves_the_point_again`.
12. In that `INSERT INTO intention_word`, `(event.principal_id, event.audience, word, intention_id)` becomes `("prn_other", event.audience, word, intention_id)`, so a re-arm indexes the words under another principal → `151 passed; 4 failed`: `duplicate_window_starts_at_the_ack_not_a_rearm`, `rearm_returns_only_a_fired_reminder_to_dormant`, `rearmed_reminder_fires_only_on_events_after_the_rearm`, `second_rearm_moves_the_point_again`.
13. In `request_intention`, `"UPDATE intention SET state = 'dormant', fired_by_event_id = NULL` becomes `"UPDATE intention SET state = 'dormant'`, so a re-arm keeps the old trigger → `151 passed; 4 failed`: `closed_expired_reminder_does_not_block_its_renewal`, `rearm_returns_only_a_fired_reminder_to_dormant`, `rearmed_reminder_fires_only_on_events_after_the_rearm`, `second_rearm_moves_the_point_again`.
14. In `fire_word_cues`, the whole `COALESCE((SELECT MAX(a.seq) ... ), s.seq)` expression (eight lines) becomes `s.seq`, so condition 4 compares with the create again → `153 passed; 2 failed`: `rearmed_reminder_fires_only_on_events_after_the_rearm`, `second_rearm_moves_the_point_again`.
15. In that `COALESCE`, the line `AND o.outcome = 'accepted'), s.seq)` becomes `), s.seq)`, so a refused re-arm moves the point after which events count → `154 passed; 1 failed`: `rearmed_reminder_fires_only_on_events_after_the_rearm`.
16. In `request_intention`'s repeat check, `meta.kind == kind_text` becomes `meta.kind.starts_with("intention.")` → `154 passed; 1 failed`: `repeat_of_a_request_returns_its_first_answer`.
17. In that check, the line `&& meta.principal_id == event.principal_id` is deleted → `153 passed; 2 failed`: `malformed_requests_store_nothing`, `repeat_of_a_request_returns_its_first_answer`.
18. In that check, the line `&& meta.audience == event.audience` is deleted → `154 passed; 1 failed`: `repeat_of_a_request_returns_its_first_answer`.
19. In `request_intention`, `Some(refusal) => RequestReport::Refused(refusal),` becomes `Some(_) => RequestReport::AlreadyStored,`, so a repeat of a refused request reports `AlreadyStored` → `154 passed; 1 failed`: `repeat_of_a_request_returns_its_first_answer`.
20. In `request_intention`, `if event.kind != kind_text {` becomes `if event.kind != kind_text && false {` → `154 passed; 1 failed`: `malformed_requests_store_nothing`.
21. In `request_intention`, `if event.body.len() > INTENTION_BODY_MAX_BYTES {` becomes `if event.body.len() >= INTENTION_BODY_MAX_BYTES {` → `154 passed; 1 failed`: `malformed_requests_store_nothing`.
22. In `request_intention`'s refused outcome insert, `(event.event_id, refusal.as_text()),` becomes `(event.event_id, "untrusted"),`, so every refusal is stored as `untrusted` → `150 passed; 5 failed`: `ack_of_a_dormant_reminder_waits_until_it_is_due`, `rearm_returns_only_a_fired_reminder_to_dormant`, `repeat_of_a_request_returns_its_first_answer`, `requests_about_another_pairs_intention_look_like_a_missing_one`, `trusted_ack_takes_effect_once`.
23. In `request_intention`, the `INSERT INTO intention_ref` statement (four lines, `tx.execute(` to `)?;`) is deleted → `148 passed; 7 failed`: `commission_same_create_after_completion_is_a_duplicate`, `duplicate_window_needs_both_times_in_the_utc_form`, `malformed_requests_store_nothing`, `rearmed_reminder_fires_only_on_events_after_the_rearm`, `repeat_of_a_request_returns_its_first_answer`, `second_rearm_moves_the_point_again`, `untrusted_ack_cancel_and_rearm_are_stored_and_refused`.
24. In `policy_refusal`'s query, the line `AND c.kind IN ('intention.ack', 'intention.cancel')` is deleted, so a re-arm can start the window → `154 passed; 1 failed`: `duplicate_window_starts_at_the_ack_not_a_rearm`.
25. In that query, the line `AND strftime('%Y-%m-%dT%H:%M:%SZ', c.occurred_at) = c.occurred_at` is deleted → `154 passed; 1 failed`: `duplicate_window_needs_both_times_in_the_utc_form`.
26. In that query, `AND c.occurred_at <= ?3))` becomes `AND c.occurred_at < ?3))` → `154 passed; 1 failed`: `commission_same_create_after_completion_is_a_duplicate`.
27. In `policy_refusal`, `'-7 days'` becomes `'-6 days'` → `154 passed; 1 failed`: `commission_same_create_after_completion_is_a_duplicate`.
28. In that query, `OR NOT EXISTS (SELECT 1 FROM intention_ref r` becomes `OR 1 OR NOT EXISTS (SELECT 1 FROM intention_ref r`, so a closed reminder blocks for ever → `153 passed; 2 failed`: `commission_same_create_after_completion_is_a_duplicate`, `duplicate_window_needs_both_times_in_the_utc_form`.
29. In that query, the same line becomes `OR 0 AND NOT EXISTS (SELECT 1 FROM intention_ref r`, so closed reminders never block (F-55's scan) → `149 passed; 6 failed`: `closed_expired_reminder_does_not_block_its_renewal`, `commission_same_create_after_completion_is_a_duplicate`, `duplicate_window_needs_both_times_in_the_utc_form`, `duplicate_window_starts_at_the_ack_not_a_rearm`, `fired_then_cancelled_reminder_past_its_expiry_still_blocks`, `foreign_ack_row_never_opens_the_duplicate_window`.
30. In `policy_refusal`, `match &request_time {` becomes `match &Some(event.occurred_at.to_string()) {`, so a request time in another form still opens the window → `154 passed; 1 failed`: `duplicate_window_needs_both_times_in_the_utc_form`.
31. In that query, the line `AND o.outcome = 'accepted'` (inside `NOT EXISTS`) is deleted, so a refused ack starts the window → `154 passed; 1 failed`: `duplicate_window_starts_at_the_ack_not_a_rearm`.
32. In `next_state`, the line `(RequestKind::Ack, "fired") => Ok("acked"),` is deleted, so a fired reminder cannot be acknowledged → `149 passed; 6 failed`: `commission_trigger_replayed_after_ack_fires_nothing`, `duplicate_window_needs_both_times_in_the_utc_form`, `duplicate_window_starts_at_the_ack_not_a_rearm`, `malformed_requests_store_nothing`, `replayed_trigger_fires_again_when_only_a_later_ack_follows_it`, `trusted_ack_takes_effect_once`.
33. In `RequestReport`, add the variant `Leased(u32),` before `Accepted,` → the build stops with `error[E0004]: non-exhaustive patterns: `RequestReport::Leased(_)` not covered` in `request_report_carries_no_action`, which is how a lease, approval, action, or command is kept out of the reply (FR-30, case 9).
34. In `fire_word_cues`, the line `AND a.principal_id = i.principal_id` is deleted → `154 passed; 1 failed`: `foreign_rearm_row_never_moves_the_matchers_point`.
35. In `fire_word_cues`, the line `AND a.audience = i.audience` is deleted → `154 passed; 1 failed`: `foreign_rearm_row_never_moves_the_matchers_point`.
36. In `policy_refusal`'s query, the line `AND c.principal_id = i.principal_id` is deleted → `154 passed; 1 failed`: `foreign_ack_row_never_opens_the_duplicate_window`.
37. In that query, the line `AND c.audience = i.audience` is deleted → `154 passed; 1 failed`: `foreign_ack_row_never_opens_the_duplicate_window`.
38. In `request_intention`, the trust check is made only when this pair holds the id: `let decision = if event.source_trust == SourceTrust::Untrusted {` becomes `let decision = if event.source_trust == SourceTrust::Untrusted && tx.query_row("SELECT EXISTS (SELECT 1 FROM intention WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3)", (intention_id, event.principal_id, event.audience), |row| row.get::<_, bool>(0))? {`, so an untrusted request at a missing id hears `NotFound` → `154 passed; 1 failed`: `untrusted_ack_cancel_and_rearm_are_stored_and_refused`.
39. The same, but the query is `SELECT EXISTS (SELECT 1 FROM intention WHERE intention_id = ?1)` with `(intention_id,)`, so an untrusted request learns whether any pair holds the id → `154 passed; 1 failed`: `untrusted_ack_cancel_and_rearm_are_stored_and_refused`.
40. In `request_intention`'s `DELETE FROM intention_word`, `AND intention_id = ?4` becomes `AND ?4 IS NOT NULL`, so closing one reminder deletes the pair's rows for its words whoever waits on them → `154 passed; 1 failed`: `cancel_works_from_dormant_and_fired`.
41. In `fire_word_cues`, `SELECT MAX(a.seq)` becomes `SELECT MIN(a.seq)`, so the first re-arm, not the latest, sets the point → `154 passed; 1 failed`: `second_rearm_moves_the_point_again`.
42. In `fire_word_cues`, the lines `WHERE r.intention_id = i.intention_id` and `AND a.kind = 'intention.rearm'` become the one line `WHERE a.kind = 'intention.rearm'`, so any re-arm of the pair moves every reminder's point → `154 passed; 1 failed`: `another_reminders_rearm_does_not_move_this_ones_point`.
43. In `request_intention`, `if event.body.len() > INTENTION_BODY_MAX_BYTES {` becomes `if event.body.chars().count() > INTENTION_BODY_MAX_BYTES {`, so the limit counts characters → `154 passed; 1 failed`: `malformed_requests_store_nothing`.
44. In `request_intention`'s repeat check, the line `&& meta.source_trust == event.source_trust.as_text()` is deleted, so a repeat with another trust hears the first answer → `154 passed; 1 failed`: `repeat_of_a_request_returns_its_first_answer`.
45. In `request_intention`, right after the `if !ours { ... }` block of the repeat path, add a check that the repeat names the same reminder: `let named: String = tx.query_row("SELECT intention_id FROM intention_ref WHERE event_id = ?1", (event.event_id,), |row| row.get(0))?; if named != intention_id { return Err(IntentionError::Invalid("event_id: already used")); }` (choice 4 says no such check exists) → `154 passed; 1 failed`: `repeat_of_a_request_returns_its_first_answer`.
46. In `fire_word_cues`, the line `AND a.kind = 'intention.rearm'` is deleted, so a later accepted ack or cancel moves the point in a replay → `154 passed; 1 failed`: `replayed_trigger_fires_again_when_only_a_later_ack_follows_it`.
47. In `next_state`, add the arm `(RequestKind::Rearm, "cancelled") => Ok("dormant"),` before `(_, "acked" | "cancelled") => Err(RequestRefusal::Closed),`, so a cancelled reminder can be re-armed (review H01) → `154 passed; 1 failed`: `cancel_works_from_dormant_and_fired`.
48. In `next_state`, add the arm `(RequestKind::Ack, "cancelled") => Ok("acked"),` at the same place, so a cancelled reminder can be acknowledged (review H02) → `154 passed; 1 failed`: `cancel_works_from_dormant_and_fired`.
49. In `request_intention`'s repeat check, `&& meta.source_trust == event.source_trust.as_text()` becomes `&& (meta.source_trust == "untrusted") == (event.source_trust == SourceTrust::Untrusted)`, so only trusted against untrusted is compared (review H04) → `154 passed; 1 failed`: `repeat_of_a_request_returns_its_first_answer`.
50. In `next_state`, add the arm `(RequestKind::Rearm, "dormant") if due.is_some() => Ok("dormant"),` before `(RequestKind::Rearm, "fired") => Ok("dormant"),`, so a dormant reminder with a `due_at` or `expires_at` can be re-armed (review H17) → `154 passed; 1 failed`: `rearm_returns_only_a_fired_reminder_to_dormant`.
51. In `policy_refusal`, the F-58 rule as it was: the query's `i.fired_by_event_id` becomes `i.state`, and the two lines `let fired_by_event_id: Option<String> = row.get(6)?;` and `let expired = fired_by_event_id.is_none()` become `let state: String = row.get(6)?;` and `let expired = state == "dormant"`, so a closed reminder with no `fired_by_event_id` whose expiry has passed blocks its renewal again (choice 14) → `154 passed; 1 failed`: `closed_expired_reminder_does_not_block_its_renewal`.
52. In `policy_refusal`, `let expired = fired_by_event_id.is_none()` becomes `let expired = (fired_by_event_id.is_some() || fired_by_event_id.is_none())`, so a reminder that fired before it expired stops blocking too → `152 passed; 3 failed`: `closed_expired_reminder_does_not_block_its_renewal`, `fired_reminder_past_its_expiry_still_blocks`, `fired_then_cancelled_reminder_past_its_expiry_still_blocks`.
53. In `policy_refusal`, expiry is judged at the closing request's time instead of the new create's: the query's `i.fired_by_event_id` line becomes `i.fired_by_event_id, (SELECT c.occurred_at FROM intention_ref r JOIN source_event c ON c.event_id = r.event_id WHERE r.intention_id = i.intention_id AND c.kind IN ('intention.ack', 'intention.cancel') LIMIT 1)`, and `(expires_at.as_deref(), request_time.as_deref()),` becomes `(expires_at.as_deref(), row.get::<_, Option<String>>(7)?.or_else(|| request_time.clone()).as_deref()),` (third review, A7) → `154 passed; 1 failed`: `closed_expired_reminder_does_not_block_its_renewal`.
54. In `policy_refusal`, a reminder that was ever re-armed counts as fired: the query's `i.fired_by_event_id` line becomes `i.fired_by_event_id, EXISTS (SELECT 1 FROM intention_ref r JOIN source_event a ON a.event_id = r.event_id WHERE r.intention_id = i.intention_id AND a.kind = 'intention.rearm')`, and `let expired = fired_by_event_id.is_none()` becomes `let expired = fired_by_event_id.is_none() && !row.get::<_, bool>(7)?` (third review, A9; this is option iii of choice 14) → `154 passed; 1 failed`: `closed_expired_reminder_does_not_block_its_renewal`.
55. In `policy_refusal`, a cancelled reminder is skipped even when it has a `fired_by_event_id`: the query's `i.fired_by_event_id` line becomes `i.fired_by_event_id, i.state`, and `let expired = fired_by_event_id.is_none()` becomes `let expired = (fired_by_event_id.is_none() || row.get::<_, String>(7)? == "cancelled")` (fourth review, M7) → `154 passed; 1 failed`: `fired_then_cancelled_reminder_past_its_expiry_still_blocks`.

Restore and rerun to 155 passed.

One mutant is equivalent and is not in the list: deleting `i.state IN ('dormant','fired')` and the `OR` after it from the window query changes no answer, because an active reminder has no accepted ack or cancel, so its `NOT EXISTS` is true anyway (second review, H07). The clause stays so a reader sees that active reminders always block.
**Must not:** edit, skip, or delete an existing test, or replace F-48's `set_state` calls; change any existing production line not named in Change 1 (its items h and i are the two comments outside the new code it updates); add a column to an existing table, or a dependency; read a clock (every time is the request's own `occurred_at`); let an `untrusted` request change any intention or `intention_word` row, or learn from any answer, first time or repeat, whether an id exists; answer a request about another pair's intention differently from one about a missing id; join a request event without its principal and audience check; let ack, cancel, or re-arm write any event but its own, fire a reminder, or return a lease, approval, action, executor, or command; change how `fire_word_cues` judges expiry (choice 1: D-057 Q3 stands); add a rebuild (F-50); decide P01 §10 D5 (issue #76); fix memo O-020, O-029, or O-031; edit `../mvp/` or `../contract/`. If a value differs from this ticket, stop and report it as a finding, and do not edit it to pass.
**Patch or fix:** Fix — adds spec §8's trust rule and §12's commission suite and 7-day window: a trusted consumer can now close or re-arm a reminder, an untrusted one cannot, and a closed reminder never fires again.

### F-60 — Fold the dotted capital I to i, at create and at fire (memo O-031, part A)

**Status:** done, PR #85. Built 2026-11-12 by Sonnet 5.5 in a worktree off `main` at `d9c0b1e` (F-62 merged, 125 tests), with the owner's choice of option (a) in **Change**, step 1 (2026-11-12, "a"): one PR whose first commit is the `test-change` and whose later commits are the three-test red state, the fix, and the docs. What was learned: the ticket was planned against `6f3fe8f` (121 tests); F-62's merge needed only a refresh of the test counts (121 to 125, 126 to 130, and every break count), of the "after `<test name>`" anchor in **Locked tests** (now F-62's last test, `waiting_scoped_reminders_are_never_listed`), and of the doc anchors F-62 changed (spec status line and §10, P01 §9, the CLAUDE.md bullet, the steps.md Status paragraph); no code block, test body, or expected value changed, and every line number in this ticket (408, 411, 949, 952, 1033, 1064) still holds on `d9c0b1e`. After the `test-change` commit alone the old build fails only `miss_set_rates_for_both_rules` (124 passed; 1 failed); with the three red-state tests added it prints `125 passed; 3 failed`, as step 2 says; after the fix, 130 Rust tests pass, clippy prints nothing with `--all-targets`, 7 contract tests pass, and the section 19 block check prints `locked-ok` against the `test-change` commit (and `LOCK-BROKEN` against `origin/main`, as it must). Each of the six breaks failed exactly the tests it names. Planning history: the whole step was first run on a scratch copy of `origin/main` (`6f3fe8f`) with the same results (126 passed, 121 old and 5 new), and revised 2026-11-12 after a fresh Opus 5.5 review of this ticket (approve with changes): the test-change is stated as a deviation the owner approved, a two-dot case and break 6 were added.
**PR:** one if the owner approves option (a) in **Change**, step 1 (the `test-change` commit and the fix in one PR, a deviation from the working standard); two under option (b).
**Depends on:** F-59 done (PR #68, `d1c93c8`; it pins the case this step flips) and F-48 done (PR #70, `6f3fe8f`). The owner's choice of option (a) or (b) in **Change**, step 1. No dependency and no research flag. Planned against `main` at `6f3fe8f` (121 tests); refreshed 2026-11-12 for `main` at `d9c0b1e`, after F-62 (PR #80) added 4 tests (125). F-62 and F-49, planned on `docs/plan-f49`, also add tests at the end of `mod tests` and also start from 121. Whichever of F-62, F-49, and F-60 merges first, the planner of each of the others refreshes, before building: the test counts (121, 124, 126, and every break count), the "after `<test name>`" anchors in **Locked tests**, and the doc anchor strings such as "F-59, and F-48 are done". This plan PR and F-49's plan PR also edit the same lines (`prd/index.md` line 82, the P01 §9 rows near F-49 and F-50, and the ends of `steps.md` and `prd/log.md`), so they merge one after the other, the second rebased on the first.
**Blocks:** F-61 (part B, NFC; it builds on `fold_word` and on this step's consistency test). F-50 (rebuild): its replay uses the fold of the build that runs it, see the spec §9 sentence in **Change**, step 6.
**Research:** none. Checked here with `rustc` 1.98.0 on 2026-11-11, whose Unicode tables are 17.0.0 (`char::UNICODE_VERSION`): of the 149,106 characters that are letters or digits (`char::is_alphanumeric`), `İ` (U+0130) is the only one whose lowercase is more than one character, and the only one whose lowercase holds a character that is not a letter or digit (`i` + U+0307). Lowercasing is idempotent on all of them. The tests in step 5 pin both facts, so a later toolchain whose tables differ fails a test instead of drifting silently.
**Model:** sonnet, high effort — the brief gives every line of code and every expected value.
**Senior review:** required — the `test-change` commit edits two expected values in F-59's miss set, which is the yardstick P01 §7's falsifier reads, and the write path now accepts cue words it refused before (words with `İ`). Opus 5.5 in a fresh session reads the PR before merge; it checks that the `test-change` commit holds exactly the two lines in step 1 and nothing else, that `git diff <tc>^ <tc>` (the `test-change` commit against its parent) shows only those two lines, and that `locked-ok` is printed against that commit. No second opinion from another company: the flip follows the code's new output for one existing case, and no new set is written.
**Confidence:** 0.90 — the scratch run above. Not higher because the way the `test-change` ships is a deviation the owner has not yet approved, and because the counts move if F-62 or F-49 merges first.
**Serves:** `intentions-v1.md` §5 (the word cue: "Each word is 1–64 letters or digits"; `İ` is a letter, yet `intend` refuses it today); `prd/P01-intentions.md` §7 (the "All focal words must appear" row: exact and miss sets) and §8; memo O-031 part (a).
**Files:** `../engine/src/lib.rs` (one new function before `event_words`, one line in `event_words`, two lines in `check_words` and its doc comment; in `mod tests`, two values in `miss_set_rates_for_both_rules` in the `test-change` commit, and five new tests at the end); `intentions-v1.md` (§5, §9, §10, status line); `prd/P01-intentions.md` (§7, §8, §9); `../.claude/CLAUDE.md` (one bullet); `steps.md` (the Status paragraph at the top, and this ticket's **Status**).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 125 tests and their helpers. The one exception is the `test-change` commit of step 1, which changes exactly two lines of `miss_set_rates_for_both_rules` and nothing else. After that commit the block is locked again: the five new tests go at the end of the block, after F-62's last test (`waiting_scoped_reminders_are_never_listed`, as of `d9c0b1e`; refresh it if F-49 merges first), and each new test that needs a private function imports it with `use super::...;` inside its own body, as F-59's tests do.
**Today:**
- After F-62 there are 125 Rust tests. `event_words` (`../engine/src/lib.rs` line 408) splits an event's text at every character that is not a letter or digit, then lowercases each piece with `str::to_lowercase`. `check_words` (line 949) lowercases each cue word (line 952) and then refuses it unless every character of the lowercased word is a letter or digit. The stored form goes into `intention_spec.words`, `intention.words`, and the `intention_word` index.
- `İ` (U+0130) lowercases to `i` followed by U+0307 COMBINING DOT ABOVE, which is not a letter or digit. So an event `DEPLOY İSTANBUL` gives the piece `i\u{307}stanbul`, which never equals a stored `istanbul`, and `intend` refuses the cue word `İSTANBUL` (and `İT`, `DİDN`, `İ`) with `Invalid("words: each word must be 1 to 64 letters or digits")`, though spec §5 calls a word "letters or digits" and `İ` is a letter. F-59 pins the event case as an expected miss ("dotted capital I (memo O-031)").
- Lowercasing before the split, as memo O-031 first suggested, does not fix it: the lowercased text holds U+0307, and the split cuts `i` from `stanbul` (F-59 planning, `rustc` 1.98.0).
- No word stored so far can hold U+0307, because `check_words` refused it. So dropping U+0307 after lowercasing changes no stored word: every stored row keeps its meaning, and nothing is migrated or rebuilt. Test `fold_leaves_every_word_stored_before_unchanged` (step 5) proves this over every letter and digit. FAUNA is pre-release: the production system and the Light Harness integration are not implemented (`steps.md` Status), so no real data exists. [P00](prd/P00-foundation.md) §4 calls only the files written before F-45 and F-53 development files that are not migrated; it does not cover later steps, and this step needs no such rule, because no stored word changes.
- Still a miss after this step, pinned on purpose: a small `i` typed with a separate combining dot (`i` + U+0307, which some tools write when they lowercase `İ` themselves). The split cuts it at the dot, and `intend` still refuses it as a cue word. F-61's NFC does not change this either, because no single character composes from `i` + U+0307.
- Memo O-031's other notes, none in scope here, each for the reason given: the per-word index lookup that runs even when the pair holds no word reminder (a cost, not a wrong answer; no measured need); the uncapped event body (the body is caller text, and its size limit is open under R-7, P01 §10 D2); `prepare_cached` and `last_insert_rowid` at "lib.rs:476" (the current code at line 454 uses `prepare`, so the note is stale and should be re-checked before anyone acts on it); the `strftime` UTC check repeated in three places (a refactor with no behaviour change); expired or non-dormant rows left in `intention_word` (F-49); the backdated `occurred_at` that fires an expired reminder (accepted, decision D-057 Q3); review note N1 (done: F-59's `failing_fire_rolls_back_the_append`); and the PR #67 re-review note that the rollback test's index-rows assert is vacuous (it is a change to a locked test, so it is its own `test-change` step, unrelated to Unicode). When this step and F-61 close O-031, those notes move to a new memo item so none is dropped.
**Change:**
1. **The `test-change` commit, first and alone.** In `miss_set_rates_for_both_rules`, change exactly these two lines and nothing else, and commit them on their own with the message `test-change: F-59 miss set, the dotted capital I case now fires (memo O-031)` and, in its body, the reason: "F-60 folds `İ` to `i` at create and at fire, so this case fires under both rules. F-59's ticket says: 'A later fix of memo O-031 will flip the two miss-set cases marked "(memo O-031)" and must change their expected values in its own step (working standard, section 19).'"

   ```diff
   -            SetCase { label: "dotted capital I (memo O-031)", words: &["istanbul"], body: "DEPLOY \u{130}STANBUL", all_fires: false, any_fires: false },
   +            SetCase { label: "dotted capital I (memo O-031)", words: &["istanbul"], body: "DEPLOY \u{130}STANBUL", all_fires: true, any_fires: true },
   -        assert_eq!(run_set("miss", &cases), (0, 2));
   +        assert_eq!(run_set("miss", &cases), (1, 3));
   ```

   **This is a deviation from the working standard, and the owner must approve it before the build.** The standard says, in rule 0.14: "A build or fix step may add tests; it may not edit, skip or delete one. Changing a test is its own step (section 19)." In section 19 (`reference/bugs-and-quality.md` line 92): "While a step builds or fixes code, existing tests are read-only. The builder may add tests; it may not edit, delete, skip or loosen one." and "Changing a test is its own step, titled `test-change`, with the reason." In rule 0.3: "Every step is its own micro-PR." F-59's ticket says: 'A later fix of memo O-031 will flip the two miss-set cases marked "(memo O-031)" and must change their expected values in its own step (working standard, section 19).' No earlier `test-change` step exists in this repo's history, so there is no precedent. The difficulty: neither half can merge green alone, because the flipped values fail on `main` until the fix lands, and the fix fails the old values. The two options:
   - **(a) One PR, with the `test-change` as its own first commit** *(the planner's recommendation; the owner's call)*. The commit holds only these two lines, is titled `test-change:`, carries the reason, and the senior reviewer reads it on its own. This bends rules 0.3 and 0.14. An earlier draft of this ticket called it a reading of rule 0.2 ("Two things share a step only when the first cannot be verified without the second"); the review rightly called it a deviation. The lock check against that commit (**Verify**) is self-referential, since the commit is inside the same PR: it is sound only together with the separate `git diff <tc>^ <tc>` check, which proves the commit holds nothing but the two lines.
   - **(b) A separate `test-change` PR** holding only step 1, which is red on its own, either merged first (leaving `main` red until the fix merges) or stacked under the fix PR and merged straight after it. It keeps rules 0.3 and 0.14 to the letter, at the cost of a red PR, which "merge only on green" (section 3, step 7) does not allow without the owner's word either.
   Under option (b), step 1 is its own PR titled `test-change`, and steps 2 to 6 are the fix PR built on it; nothing else in this ticket changes.
2. **The new failing tests, second commit.** Add tests 1 to 3 of step 5 at the end of `mod tests`. Run the suite: it must print `125 passed; 3 failed`, the three being `miss_set_rates_for_both_rules` (`miss / dotted capital I (memo O-031): all words`), `dotted_capital_i_common_words_are_refused`, and `dotted_capital_i_folds_to_i_at_create_and_at_fire`. Commit that red state.
3. **The fix, third commit.** In `../engine/src/lib.rs`:
   - Right before the doc comment of `event_words` (the line `/// The pieces of `body` that a word cue is matched against (spec section 5):`), add:

     ```rust
     /// Fold one word, or one piece of event text, for matching (spec section 5):
     /// lowercase it with `str::to_lowercase`, then drop every U+0307 COMBINING
     /// DOT ABOVE. `intend` folds each cue word with it and `event_words` folds
     /// each piece of an event's text with it, so the two sides cannot drift.
     ///
     /// Why the dot: `İ` (U+0130) lowercases to `i` followed by U+0307, which is
     /// not a letter or digit, so `İSTANBUL` would never equal `istanbul` (memo
     /// O-031). In the standard library's Unicode tables (17.0.0 in rustc 1.98.0)
     /// `İ` is the only letter or digit whose lowercase is not one letter or
     /// digit. A piece of event text never holds U+0307 of its own, because the
     /// split removes it first, so only the dot that lowercasing `İ` makes is
     /// dropped.
     fn fold_word(piece: &str) -> String {
         piece.to_lowercase().replace('\u{307}', "")
     }
     ```
   - In `event_words`, `.map(str::to_lowercase)` becomes `.map(fold_word)`, and its doc comment becomes, line for line:

     ```rust
     /// The pieces of `body` that a word cue is matched against (spec section 5):
     /// `body` is split at every character that is not a letter or digit
     /// (`char::is_alphanumeric`, the test `check_words` uses), empty pieces are
     /// dropped, each piece is folded (`fold_word`), and a repeated piece is kept
     /// once. An apostrophe, straight or curly, splits like any other symbol, so
     /// `it's` gives `it` and `s`.
     ```
   - In `check_words`, `let lower = word.to_lowercase();` becomes `let lower = fold_word(word);`, and `|| !lower.chars().all(char::is_alphanumeric)` becomes `|| !word.chars().all(char::is_alphanumeric)`. The second change matters: the word **as given** must be letters or digits only, the same test the split applies to event text. Checking the folded form instead would accept `i\u{307}stanbul` (the dot dropped) while event text splits it at the dot, so create and fire would drift (break 3 shows it). The length check stays on the folded form; for a word that is letters or digits only, the folded form has the same number of characters.
   - The first paragraph of the doc comment of `check_words` (its first three lines, from `/// Lowercase each word` to `/// `COMMON_WORDS` nor `CONTRACTION_PIECES`; 1 to 5 remain.`) becomes, line for line:

     ```rust
     /// Fold each word (`fold_word`), keep first-seen order, drop repeats, and join
     /// with single spaces. Every word, as given, is letters or digits only, folds
     /// to 1 to 64 characters, and is on neither `COMMON_WORDS` nor
     /// `CONTRACTION_PIECES`; 1 to 5 remain.
     ```
   - Add tests 4 and 5 of step 5 at the end of `mod tests`. Run the suite: `130 passed`.
4. **No other production line changes.** The duplicate rule's text comparison (`trim().to_lowercase()`, lines 1033 and 1064) compares reminder text, not cue words, and stays as it is. The common-word lists stay as they are: they are checked against the folded word, so `İT` is refused as `it` and `DİDN` as `didn` with no new entry.
5. **Tests.** Copy each exactly; the escapes (`\u{130}`, `\u{307}`) fix which code points are used, which a copy and paste could change.

   ```rust
       #[test]
       fn dotted_capital_i_folds_to_i_at_create_and_at_fire() {
           let path = intention_path("fold-dotted-i");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_fold_1", "book the flight", &word_cue(&["\u{130}STANBUL"]));
           create_words(&conn, "evt_fold_2", "check the hotel", &word_cue(&["istanbul"]));
           create_words(&conn, "evt_fold_3", "meet on the avenue", &word_cue(&["\u{130}ST\u{130}KLAL"]));
           let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_fold_1")
               .expect("get")
               .expect("record");
           assert_eq!(record.words.as_deref(), Some("istanbul"));
           let two_dots = get_intention(&conn, "prn_abhishek", "claude-code", "evt_fold_3")
               .expect("get")
               .expect("record");
           assert_eq!(two_dots.words.as_deref(), Some("istiklal"));
           append_new(&conn, &cue_event("evt_fold_e1", "DEPLOY \u{130}STANBUL"));
           assert_eq!(fire_state(&conn, "evt_fold_1"), fired_by("evt_fold_e1"));
           assert_eq!(fire_state(&conn, "evt_fold_2"), fired_by("evt_fold_e1"));
           assert_eq!(fire_state(&conn, "evt_fold_3"), dormant());
           append_new(&conn, &cue_event("evt_fold_e2", "walk down \u{130}ST\u{130}KLAL"));
           assert_eq!(fire_state(&conn, "evt_fold_3"), fired_by("evt_fold_e2"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn dotted_capital_i_common_words_are_refused() {
           use super::event_words;
           let path = intention_path("fold-common");
           let conn = open(&path).expect("open");
           for (n, (word, entry)) in [("\u{130}T", "it"), ("D\u{130}DN", "didn"), ("\u{130}", "i")]
               .into_iter()
               .enumerate()
           {
               let event_id = format!("evt_fold_c{n}");
               let result = intend(
                   &conn,
                   &create_event(&event_id, "remind me", SourceTrust::Observed),
                   &word_cue(&[word]),
               );
               assert!(
                   matches!(result, Err(IntentionError::CommonWord(found)) if found == entry),
                   "{word:?} must be refused as the common word {entry:?}, got {result:?}"
               );
               assert_nothing_stored(&conn, &event_id);
           }
           let pieces: Vec<String> = event_words("\u{130}T'S").into_iter().collect();
           assert_eq!(pieces, ["it", "s"]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn small_i_with_a_separate_dot_is_refused_and_splits() {
           use super::event_words;
           let path = intention_path("fold-separate-dot");
           let conn = open(&path).expect("open");
           let result = intend(
               &conn,
               &create_event("evt_fold_dot", "remind me", SourceTrust::Observed),
               &word_cue(&["i\u{307}stanbul"]),
           );
           assert!(matches!(
               result,
               Err(IntentionError::Invalid(
                   "words: each word must be 1 to 64 letters or digits"
               ))
           ));
           assert_nothing_stored(&conn, "evt_fold_dot");
           let pieces: Vec<String> = event_words("deploy i\u{307}stanbul").into_iter().collect();
           assert_eq!(pieces, ["deploy", "i", "stanbul"]);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn cue_words_and_event_words_fold_the_same_way() {
           use super::{check_words, event_words, fold_word};
           let mut checked = 0;
           for code in 0..=0x10FFFF_u32 {
               let Some(letter) = char::from_u32(code) else { continue };
               if !letter.is_alphanumeric() {
                   continue;
               }
               let word = format!("{letter}zz");
               let pieces: Vec<String> = event_words(&word).into_iter().collect();
               match check_words(&[word.as_str()]) {
                   Ok(stored) => {
                       assert!(stored.chars().all(char::is_alphanumeric), "U+{code:04X}: {stored:?}");
                       assert_eq!(fold_word(&stored), stored, "U+{code:04X}: fold twice");
                       assert_eq!(pieces, std::slice::from_ref(&stored), "U+{code:04X}: event side");
                   }
                   Err(IntentionError::Invalid(
                       "words: each word must be 1 to 64 letters or digits",
                   )) => {
                       assert!(pieces.len() > 1, "U+{code:04X}: refused, yet one piece {pieces:?}");
                   }
                   Err(error) => panic!("U+{code:04X}: {error:?}"),
               }
               checked += 1;
           }
           assert!(checked > 100_000, "only {checked} letters and digits checked");
       }

       #[test]
       fn fold_leaves_every_word_stored_before_unchanged() {
           use super::fold_word;
           let mut refused_before = Vec::new();
           for code in 0..=0x10FFFF_u32 {
               let Some(letter) = char::from_u32(code) else { continue };
               if !letter.is_alphanumeric() {
                   continue;
               }
               let lower = letter.to_lowercase().to_string();
               if lower.chars().all(char::is_alphanumeric) {
                   assert_eq!(fold_word(&lower), lower, "U+{code:04X}");
               } else {
                   refused_before.push(code);
               }
           }
           assert_eq!(refused_before, [0x130]);
       }
   ```

   What each pins:
   - `dotted_capital_i_folds_to_i_at_create_and_at_fire`: `İSTANBUL` is accepted as a cue word and stored as `istanbul`; an event `DEPLOY İSTANBUL` fires both that reminder and one created as `istanbul`; `İSTİKLAL`, with two dotted capitals, is stored as `istiklal` (every dot is dropped, not only the first) and is fired by an event holding it, not by the `İSTANBUL` event.
   - `dotted_capital_i_common_words_are_refused` (O-031 with F-52 and F-56): a common word or contraction piece typed with `İ` is refused as the list entry it folds to, with the exact `CommonWord` entry, and nothing is stored; the event text `İT'S` gives the pieces `it` and `s`.
   - `small_i_with_a_separate_dot_is_refused_and_splits`: the remaining miss, pinned so a change to it is seen.
   - `cue_words_and_event_words_fold_the_same_way`: the single-function rule, proved over every letter and digit. For each one, the word `<letter>zz` (the `zz` keeps it off the common-word lists) is either stored as some form, and then an event whose text is that word gives exactly that one piece, or it is refused as not letters or digits, and then the event side splits it into more than one piece, so it could never have matched. A fold applied on one side only fails here (breaks 1 and 2). The refused branch is not reached after this step; it is there so F-61 can add composition without editing this test.
   - `fold_leaves_every_word_stored_before_unchanged`: the data-shape proof. Every word `check_words` could store before this step is a lowercase string of letters and digits; folding leaves every such letter unchanged, and the only letter whose lowercase was refused before is `İ`. So no stored row changes meaning, and no migration or rebuild is needed.
6. **Docs, fourth commit, after the tests pass.** Write `<n>` as the PR number.
   - `intentions-v1.md` §5, in the **Word cue** paragraph: `Each word is 1–64 letters or digits, stored lowercase, with duplicates removed.` becomes `Each word, as given, is letters or digits only; it is stored folded (below), 1–64 characters after folding, with duplicates removed.` And `An event's text is split at every character that is not a letter or digit, and each piece is lowercased.` becomes: `An event's text is split at every character that is not a letter or digit, and each piece is folded. *(F-60, memo O-031)* To fold is to lowercase (Rust's `str::to_lowercase`) and then drop U+0307 COMBINING DOT ABOVE, so `İSTANBUL` folds to `istanbul`: in Rust's Unicode tables `İ` (U+0130) is the only letter or digit whose lowercase is not a single letter or digit. Cue words and event pieces are folded by one function. The common-word list is checked after folding, so `İT` is refused as `it`. Folding is lowercasing, not full Unicode case folding: `STRASSE` does not match `straße`. A small `i` typed with a separate combining dot (`i` then U+0307) is still split at the dot, and is refused as a cue word.`
   - `intentions-v1.md` §9, at the end of the paragraph that starts "`rebuild_intentions` empties the intention table": add ` *(F-60)* The replay matches events with the fold of the build that runs it. A file whose events were appended under an older fold is a development file ([P00](prd/P00-foundation.md) §4) and is not migrated; for such a file the replay can fire a reminder the live run did not.`
   - `intentions-v1.md` status line (line 3): after `F-62 (a pair guard on the due list's trigger join, and four test gaps from the F-48 review) is done.` add ` F-60 (the dotted capital `İ` folds to `i` at create and at fire; memo O-031) is done.` In §10, `F-59, F-48, and F-62 are done.` becomes `F-59, F-48, F-62, and F-60 are done.`
   - `prd/P01-intentions.md` §7: after the paragraph that starts `**Published (F-48, PR #70).**`, add: `**Updated (F-60, PR #<n>).** The miss set's dotted capital `İ` case (memo O-031) now fires under both rules: "all words" fires on 1 of the 9 (miss rate 8/9) and "any one word" on 3 (6/9). The exact and lure sets are unchanged. The case's expected values changed in the PR's own `test-change` commit. The one O-031 case left is the accent typed as a separate mark (F-61).`
   - `prd/P01-intentions.md` §8: `Unicode normalisation beyond lowercasing` becomes `Unicode normalisation beyond folding (lowercasing, then dropping the dot that lowercasing `İ` leaves; F-60)`.
   - `prd/P01-intentions.md` §9: in the lead sentence, `F-59, F-48, and F-62 are done` becomes `F-59, F-48, F-62, and F-60 are done`; in the F-60 row, the state cell becomes `done, PR #<n>, ticket in [`../steps.md`](../steps.md#f-60--fold-the-dotted-capital-i-to-i-at-create-and-at-fire-memo-o-031-part-a)`.
   - `../.claude/CLAUDE.md`: after the F-62 bullet, add `- F-60: `fold_word` lowercases a cue word or a piece of event text and drops U+0307, so `İSTANBUL` is stored and matched as `istanbul`, and `İT` is refused as the common word `it`. A cue word must be letters or digits as given. One function folds both sides, and a test checks every letter and digit. No stored word changes, so nothing is migrated. F-59's dotted capital I case was flipped in the PR's own `test-change` commit. No dependency was added.`
   - `steps.md`: in the Status paragraph at the top, add ` F-60 (the dotted capital İ folds to i; memo O-031 part A) is done.` after its F-62 sentence, and take F-60 out of the build order there (it then reads `F-49, then F-61`). Then set this ticket's **Status** to done, with what was learned.
**Acceptance:**
- WHEN a cue word holds `İ` THEN `intend` SHALL store it folded, every `İ` becoming `i` (`İSTANBUL` as `istanbul`, `İSTİKLAL` as `istiklal`), AND an event whose text holds that word with `İ` or `I` capitals or in plain lowercase SHALL fire it. (Dotless `ı`, and `i` followed by a separate U+0307, are other spellings and do not match.)
- WHEN a cue word folds to an entry of `COMMON_WORDS` or `CONTRACTION_PIECES` THEN `intend` SHALL refuse it with `CommonWord(<that entry>)` AND SHALL store nothing.
- WHEN a cue word, as given, holds a character that is not a letter or digit (including U+0307) THEN `intend` SHALL refuse it with `Invalid("words: each word must be 1 to 64 letters or digits")`.
- For every letter or digit `c`, the word `<c>zz` SHALL either be stored as some form `w` with `event_words("<c>zz")` equal to exactly `{w}`, or be refused as not letters or digits with `event_words("<c>zz")` giving more than one piece (property, checked exhaustively).
- Every word storable before this step SHALL fold to itself, so no stored row changes meaning (property, checked exhaustively).
- WHEN F-59's miss set runs THEN "all words" SHALL fire on exactly "dotted capital I (memo O-031)" AND "any one word" SHALL fire on exactly that case, "first word inflected", and "first word paraphrased"; the exact and lure sets SHALL give (5, 5) and (6, 9) as before.
**Verify:** `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, `python3 -m pytest contract/ -q`, and `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets`. Pass means:
- after commit 2, `125 passed; 3 failed` (the three named in step 2); after commit 3, 130 Rust tests passed (125 old, 5 new), and `7 passed`;
- clippy prints nothing;
- `git diff <test-change commit>^ <test-change commit>` shows exactly the two removed and two added lines of step 1, in `engine/src/lib.rs`, and nothing else;
- the section 19 block check, run with the `test-change` commit as `<base>`, prints `locked-ok`:
  ```
  f=engine/src/lib.rs; b=$(git log --format=%H -1 --grep='^test-change:' origin/main..HEAD); o=$(git show $b:$f | sed -n '/^mod tests {/,$p' | sed '$d')
  n=$(sed -n '/^mod tests {/,$p' $f); [[ "$n" == "$o"$'\n'* ]] && echo locked-ok || echo LOCK-BROKEN
  ```
  (Against `origin/main` it prints `LOCK-BROKEN`, because of the two flipped lines; that is expected and is why the base is the `test-change` commit. This check alone would accept any edit made inside that commit, so it counts only together with the `git diff <tc>^ <tc>` check above.)

To see the published lines, run `cargo test --manifest-path engine/Cargo.toml miss_set -- --nocapture --test-threads=1` and copy the miss lines into the PR body.

After commit 3, make six breaks in production code, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Each must fail exactly the tests named:
1. In `event_words`, `.map(fold_word)` becomes `.map(str::to_lowercase)` (fire side not folded) → `126 passed; 4 failed`: `cue_words_and_event_words_fold_the_same_way`, `dotted_capital_i_common_words_are_refused`, `dotted_capital_i_folds_to_i_at_create_and_at_fire`, `miss_set_rates_for_both_rules`.
2. In `check_words`, `let lower = fold_word(word);` becomes `let lower = word.to_lowercase();` (create side not folded) → `127 passed; 3 failed`: `cue_words_and_event_words_fold_the_same_way`, `dotted_capital_i_common_words_are_refused`, `dotted_capital_i_folds_to_i_at_create_and_at_fire`.
3. In `check_words`, `|| !word.chars().all(char::is_alphanumeric)` becomes `|| !lower.chars().all(char::is_alphanumeric)` (checks the folded form) → `129 passed; 1 failed`: `small_i_with_a_separate_dot_is_refused_and_splits`.
4. In `fold_word`, `piece.to_lowercase().replace('\u{307}', "")` becomes `piece.to_lowercase()` → `126 passed; 4 failed`: the same four as break 1.
5. In `fold_word`, `piece.to_lowercase().replace('\u{307}', "")` becomes `piece.to_lowercase().replace('\u{307}', "").replace('\u{df}', "ss")` (a fold that would change a stored word) → `129 passed; 1 failed`: `fold_leaves_every_word_stored_before_unchanged`.
6. In `fold_word`, `.replace('\u{307}', "")` becomes `.replacen('\u{307}', "", 1)` (only the first dot is dropped) → `129 passed; 1 failed`: `dotted_capital_i_folds_to_i_at_create_and_at_fire` (`İSTİKLAL` is stored as `isti\u{307}klal`). The fresh review found this mutant alive in the first draft, which had no word with two dotted capitals.

Restore and rerun to 130 passed. `cargo-mutants` (working standard, section 19) is not installed on this machine (`cargo mutants --version` printed "no such command" on 2026-11-12), so these six breaks stand in for mutation testing; the owner may want it installed (`cargo install cargo-mutants`) so the builder can run `cargo mutants --in-diff` on the changed lines instead.
**Must not:** add a dependency; compose or decompose text (that is F-61); change the split rule (which characters split), the common-word lists, the 64-character limit, or the duplicate rule's text comparison; edit, skip, or delete any test other than the two lines of step 1, and edit those only in the `test-change` commit; change the label of the flipped case; migrate or rewrite any stored row. If a count or a failing test differs from this ticket, stop and report it as a finding; do not edit a value to pass. Do not edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — `../engine/src/lib.rs` line 411 (`.map(str::to_lowercase)`) and line 952 left the dot that lowercasing `İ` makes, so the piece never equalled the stored word and the cue word was refused; `fold_word` drops it on both sides from one function, and the word as given is checked with the same letter-or-digit test the split uses.

### F-61 — Compose text to NFC before the split, at create and at fire (memo O-031, part B)

**Status:** done, PR #122 (2026-11-12), on the owner's go of that day: all four decisions answered with the recommended option (`unicode-normalization` 0.1.26 and `tinyvec` 1.13.3; NFC, not NFKC; the 19 nukta letters refused and pinned; stored reminders may stop matching, written into spec §9). Built on `main` at `f27b3c7` (F-60, F-62, F-49, and F-50 merged), where the counts are 159 old tests, so 158 passed and 3 failed after commit 2, and 161 passed after commit 3 (159 old, 2 new); clippy printed nothing with `--all-targets`, `pytest contract/` gave `7 passed`, and each of the four breaks failed exactly the tests it names. `cargo tree -e normal` added exactly `unicode-normalization v0.1.26` and `tinyvec v1.13.3`. Learned: F-50's `rebuild_intentions` replays consumer events through `fire_word_cues`, which calls `event_words`, so replay composes too and nothing in rebuild changed; its four tests pass unedited. The ticket's counts and the docs edits that named F-60-era sentences were refreshed against `main` as it stood (the spec's §10 lead sentence and P01 §8 and §9 had moved on). Registered and filled 2026-11-11 from memo O-031, part B; revised 2026-11-12 after the fresh Opus 5.5 review and again for the refreshed counts.
**PR:** one or two, by the same owner's choice as F-60 (**Change**, step 1 there, options (a) and (b)).
**Depends on:** F-60 done (this step calls its `fold_word`, and its `cue_words_and_event_words_fold_the_same_way` must stay green with composition added). The owner's go for the dependency. The owner's answers to decisions 1 to 4 below, and to F-60's option (a) or (b) for the `test-change`. The counts below are for `main` at `f27b3c7` (F-60, F-62, F-49, and F-50 merged), 159 tests.
**Blocks:** nothing. F-50's rebuild sentence (F-60) covers files written before this step.
**Research:** latest — answered by the planner on 2026-11-11, cited below. The builder re-checks the crate's version with `cargo info unicode-normalization` and puts in the PR the registry link, first-publish date, and download count (working standard, section 20, rule 5).

| Fact (as of 2026-11-11) | Value | Source, read 2026-11-11 |
|---|---|---|
| Latest version | 0.1.26, published 2026-10-16 (26 days ago, past a 7-day cooldown), by Manishearth | crates.io API `https://crates.io/api/v1/crates/unicode-normalization`, live |
| First published | 2015-04-15 | same |
| Downloads | 674,020,144 in all; 145,695,805 in the last 90 days; 15,400,293 in the seven full days 2026-11-04 to 2026-11-10 (UTC), so about 15.4 million a week | same, and `https://crates.io/api/v1/crates/unicode-normalization/downloads` (daily counts), read live 2026-11-11 |
| Licence | `(MIT OR Apache-2.0) AND Unicode-3.0` (the crate ships `LICENSE-UNICODE`, "UNICODE LICENSE V3"); 0.1.25 and earlier said `MIT OR Apache-2.0` | crate manifest, downloaded with `cargo` into a scratch project |
| Licence fit with Apache-2.0 (ADR-007) | MIT, Zlib, and "Unicode, Inc. License Agreement – Data Files and Software" are in the ASF's Category A | `https://www.apache.org/legal/resolved.html`, live. The ASF entry links unicode.org's Exhibit 1, which now holds the Unicode License v3; that the two are the same licence is the planner's reading (medium confidence), see **Confidence** |
| MSRV | `rust-version = "1.36"`; this repo builds with rustc 1.98.0 | crate manifest |
| Build script | none (`build = false`), in it and in `tinyvec` | crate manifests |
| `no_std` | yes: `#![cfg_attr(not(feature = "std"), no_std)]`, `std` is the only feature and is on by default; it needs `alloc` | crate `src/lib.rs` line 45 |
| Dependencies | one: `tinyvec` 1.13.3 (`Zlib OR Apache-2.0 OR MIT`, published 2026-09-13), with feature `alloc`. `cargo tree -e normal` on the scratch copy adds exactly these two crates; `Cargo.lock` grows by 16 lines | crates.io API; `cargo tree` in the scratch copy |
| Size | crate 130,122 bytes packed; `src/` 696 KB unpacked (mostly tables); the scratch release build of `fauna-engine` took 33 s | crates.io API; scratch build |
| Unicode version | 18.0.0 (`UNICODE_VERSION`), against 17.0.0 in the standard library of rustc 1.98.0 | crate `src/tables.rs` line 18; `char::UNICODE_VERSION` |
| Maintenance | repo `unicode-rs/unicode-normalization` not archived, last push 2026-10-29, 18 open issues | `gh api repos/unicode-rs/unicode-normalization`, live |
| Known advisories | none for `unicode-normalization` or `tinyvec` | OSV API `https://api.osv.dev/v1/query`, live |
| Alternative: `icu_normalizer` | 2.4.0 (2026-10-22), `Unicode-3.0`, MSRV 1.88, 536,741 bytes packed; `cargo tree -e normal` lists about 25 crates, including `syn` and other procedural macros | crates.io API, live; scratch `cargo tree` |

**Model:** sonnet, high effort — the brief gives every line of code and every expected value.
**Senior review:** required — three triggers: a new dependency; the meaning of stored data changes (the `intention_word` index key holds a different form for 1,090 letters, see **Today**); and the `test-change` commit edits F-59's miss set, the yardstick P01 §7 reads. Opus 5.5 in a fresh session reads the PR before merge, including the dependency facts the PR cites.
**Confidence:** 0.85 — the scratch run above, with the crate in place. Not higher because the owner has not chosen NFC over NFKC or accepted the 19 refused letters, and because the ASF entry names the Unicode licence under its older title; if the reviewer reads the licence fit differently, the step stops.
**Serves:** `intentions-v1.md` §5; `prd/P01-intentions.md` §7 and §8 (§8 today rules this out: "Unicode normalisation beyond lowercasing (the standard library has none, and no dependency is added; accented forms are part of the measured miss set)"); memo O-031 part (b).
**Decisions for the owner (answer before the build; the ticket is written for the recommended answers):**
1. **The dependency.** (a) Add `unicode-normalization` 0.1.26 *(recommended)*: two small, widely used, permissively licensed crates, no build script, no advisories; it fixes the case for every script, not just Latin. (b) A hand-written composition table for Latin only, standard library only: about 400 pairs for Latin-1, Latin Extended-A, and Latin Extended Additional, plus canonical ordering for letters with two marks (Vietnamese); easy to get subtly wrong, never complete, and its data comes from the Unicode Character Database, which carries the same Unicode licence, so it saves no licence work. (c) `icu_normalizer`: correct, but about 25 crates and procedural macros for one function. (d) Skip: keep the decomposed accent as a pinned miss, as P01 §8 says today. Cost of (a): two crates in `Cargo.lock`, one more licence notice (Unicode-3.0) to keep with any binary, and the crate's Unicode version can run ahead of the standard library's (18.0.0 against 17.0.0 today). Risk of (a): low; a letter new in Unicode 18 is not yet a letter to the standard library, so it splits on both sides alike. When it matters: decomposed text comes mostly from macOS file names in tool output, so before P10's adapters feed real tool output is soon enough.
2. **NFC or NFKC.** (a) NFC *(recommended, and what this ticket builds)*: it joins a letter and its separate accent and changes nothing else that a reader would see. (b) NFKC would also turn full-width `ＤＥＰＬＯＹ` into `deploy`, the ligature `ﬁ` into `fi`, and `x²` into `x2`. It is not a drop-in: with NFKC the scratch run failed `cue_words_and_event_words_fold_the_same_way` at U+037A (GREEK YPOGEGRAMMENI composes to a space and a combining mark, so the cue is refused while the event text keeps one piece). NFKC would need its own planning.
3. **The 19 nukta letters.** NFC decomposes 19 precomposed Indic letters (U+0958–095F, U+09DC, U+09DD, U+09DF, U+0A33, U+0A36, U+0A59–0A5B, U+0A5E, U+0B5C, U+0B5D) into a letter and a nukta, and the nukta is not a letter or digit. So after this step a cue word holding one is refused, and event text splits at the nukta. Today such a word is accepted only when both sides used the precomposed letter. (a) Accept it *(recommended for this step)*, pinned by a test, and decide the wider question below in its own step; (b) first change the split so a combining mark joins the word it follows. See **Found while planning**.
4. **Reminders already stored.** After this step, a dormant reminder created before it whose cue words hold any of the 1,090 changed letters silently never fires, because the index keeps the old form while event text arrives composed; a reminder holding one of the 19 nukta letters can never match, because event text now splits at the nukta. Nothing reports this. P00 §4 says "A schema version field is added when the first real migration is needed, not before." (a) Accept it *(recommended: FAUNA is pre-release, no real data exists, and the Light Harness integration is not implemented)*, and say so in spec §9; (b) require a migration step first (re-compose and re-fold `intention_spec.words`, `intention.words`, and `intention_word` when a file is opened, behind a schema version), which is its own ticket with a senior review.
**Files:** `../engine/Cargo.toml` (one line), `../engine/Cargo.lock` (the two new packages, written by `cargo`), `../engine/src/lib.rs` (one `use` line, one new function before `fold_word`, two lines in `event_words`, two lines in `check_words`; in `mod tests`, two values in `miss_set_rates_for_both_rules` in the `test-change` commit, and two new tests at the end); `intentions-v1.md` (§5, §9, status line, §10); `prd/P01-intentions.md` (§7, §8, §9); `../.claude/CLAUDE.md` (one bullet); `steps.md` (the Status paragraph, and this ticket's **Status**).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 159 tests on `main` at `f27b3c7` and their helpers, except the two lines of step 1, changed only in the `test-change` commit. The two new tests go at the end of the block, after F-50's last test (`rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`).
**Today (after F-60):**
- `event_words` splits an event's text at every character that is not a letter or digit and folds each piece; `check_words` checks the word as given and folds it. Nothing composes. In the NFD text `cafe\u{301}` (macOS file names are stored this way), the accent U+0301 is not a letter, so the text splits into `cafe`, and a cue stored as `café` (U+00E9) misses; the cue word `cafe\u{301}` is refused. F-59 pins the event case as an expected miss ("decomposed accent (memo O-031)").
- A capital `İ` written as `I` + U+0307 (its NFD form) also misses after F-60, because the split cuts it at the dot. NFC turns it back into `İ`, so this step fixes it too.
- **Stored data.** Composing at create changes the stored form of 1,090 single letters, checked over every letter and digit in the scratch run: CJK compatibility ideographs (U+F900–FAD9, U+2F800–2FA1D) become the unified ideographs, Greek letters with oxia become the tonos forms, Hebrew presentation forms decompose, and some Tibetan and Indic letters decompose. Of those, 19 become refused (decision 3). The column shapes do not change, but the content of `intention_spec.words`, `intention.words`, and the `intention_word` key does, which is why a senior review is required. No real data exists: FAUNA is pre-release, and the Light Harness integration is proposed, not implemented (`steps.md` Status). [P00](prd/P00-foundation.md) §4 calls only the files written before F-45 and F-53 development files that are not migrated (`prd/P00-foundation.md` line 66); no rule yet covers files written after them. This ticket does no migration and no rebuild, under decision 4 (a); spec §9's F-60 sentence already says that a replay of an older file can differ.
- The common-word lists are all ASCII, which NFC leaves alone, so they are unaffected; a full-width `ＴＨＥ` stays full-width under NFC and is not on the list (decision 2).
**Change:**
1. **The `test-change` commit, first and alone,** under the option the owner chose for F-60 step 1 (a deviation from rules 0.3 and 0.14 under option (a); quoted there). Message `test-change: F-59 miss set, the decomposed accent case now fires (memo O-031)`, with the reason in its body: "F-61 composes text to NFC at create and at fire, so this case fires under both rules. F-59's ticket says: 'A later fix of memo O-031 will flip the two miss-set cases marked "(memo O-031)" and must change their expected values in its own step (working standard, section 19).'"

   ```diff
   -            SetCase { label: "decomposed accent (memo O-031)", words: &["caf\u{e9}"], body: "meet at the cafe\u{301}", all_fires: false, any_fires: false },
   +            SetCase { label: "decomposed accent (memo O-031)", words: &["caf\u{e9}"], body: "meet at the cafe\u{301}", all_fires: true, any_fires: true },
   -        assert_eq!(run_set("miss", &cases), (1, 3));
   +        assert_eq!(run_set("miss", &cases), (2, 4));
   ```
2. **The new failing tests, second commit.** Add the two tests of step 4 at the end of `mod tests`. Run the suite: `158 passed; 3 failed`, the three being `miss_set_rates_for_both_rules` (`miss / decomposed accent (memo O-031): all words`), `decomposed_accent_composes_at_create_and_at_fire`, and `cue_words_are_stored_in_composed_form`. Commit that red state.
3. **The fix, third commit.**
   - `../engine/Cargo.toml`, under `[dependencies]`, after the `rusqlite` line: `unicode-normalization = "0.1.26"`. Run `cargo build` so `Cargo.lock` gains `unicode-normalization` 0.1.26 and `tinyvec` 1.13.3, and commit the lock file. If `cargo` resolves any other version or any third crate, stop and report it.
   - `../engine/src/lib.rs`, after `use std::collections::BTreeSet;`: `use unicode_normalization::UnicodeNormalization;`.
   - Right before the doc comment of `fold_word`, add:

     ```rust
     /// Compose `text` to Unicode NFC (canonical composition, Unicode Standard
     /// Annex #15) with the `unicode-normalization` crate, so an accent typed as a
     /// separate mark (`e` then U+0301, as macOS file names hold it) becomes one
     /// letter (`é`) before the split (memo O-031). `intend` composes each cue
     /// word and `event_words` composes each event's text with it. NFC, not NFKC:
     /// full-width letters, ligatures, and superscripts are left as they are.
     fn compose(text: &str) -> String {
         text.nfc().collect()
     }
     ```
   - `event_words` becomes:

     ```rust
     fn event_words(body: &str) -> BTreeSet<String> {
         let composed = compose(body);
         composed
             .split(|c: char| !c.is_alphanumeric())
             .filter(|piece| !piece.is_empty())
             .map(fold_word)
             .collect()
     }
     ```
     Its doc comment becomes, line for line:

     ```rust
     /// The pieces of `body` that a word cue is matched against (spec section 5):
     /// `body` is composed (`compose`), then split at every character that is not
     /// a letter or digit (`char::is_alphanumeric`, the test `check_words` uses),
     /// empty pieces are dropped, each piece is folded (`fold_word`), and a
     /// repeated piece is kept once. An apostrophe, straight or curly, splits like
     /// any other symbol, so `it's` gives `it` and `s`.
     ```
   - In `check_words`, `let lower = fold_word(word);` becomes the two lines `let composed = compose(word);` and `let lower = fold_word(&composed);`, and `|| !word.chars().all(char::is_alphanumeric)` becomes `|| !composed.chars().all(char::is_alphanumeric)`. The first paragraph of its doc comment becomes, line for line:

     ```rust
     /// Compose (`compose`) and fold (`fold_word`) each word, keep first-seen order,
     /// drop repeats, and join with single spaces. Every word, once composed, is
     /// letters or digits only, folds to 1 to 64 characters, and is on neither
     /// `COMMON_WORDS` nor `CONTRACTION_PIECES`; 1 to 5 remain.
     ```
   - Run the suite: 161 passed.
4. **Tests.** Copy each exactly.

   ```rust
       #[test]
       fn decomposed_accent_composes_at_create_and_at_fire() {
           let path = intention_path("compose-accent");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_nfc_1", "book a table", &word_cue(&["cafe\u{301}"]));
           create_words(&conn, "evt_nfc_2", "check the menu", &word_cue(&["caf\u{e9}"]));
           create_words(&conn, "evt_nfc_3", "book the flight", &word_cue(&["istanbul"]));
           let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_nfc_1")
               .expect("get")
               .expect("record");
           assert_eq!(record.words.as_deref(), Some("caf\u{e9}"));
           append_new(&conn, &cue_event("evt_nfc_e1", "meet at the CAFE\u{301}"));
           assert_eq!(fire_state(&conn, "evt_nfc_1"), fired_by("evt_nfc_e1"));
           assert_eq!(fire_state(&conn, "evt_nfc_2"), fired_by("evt_nfc_e1"));
           assert_eq!(fire_state(&conn, "evt_nfc_3"), dormant());
           append_new(&conn, &cue_event("evt_nfc_e2", "DEPLOY I\u{307}STANBUL"));
           assert_eq!(fire_state(&conn, "evt_nfc_3"), fired_by("evt_nfc_e2"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn cue_words_are_stored_in_composed_form() {
           use super::check_words;
           assert_eq!(check_words(&["\u{f900}"]).expect("compatibility ideograph"), "\u{8c48}");
           assert_eq!(check_words(&["\u{1f71}"]).expect("alpha with oxia"), "\u{3ac}");
           assert_eq!(
               check_words(&["\u{ff24}\u{ff25}\u{ff30}"]).expect("full-width letters"),
               "\u{ff44}\u{ff45}\u{ff50}"
           );
           let mut refused = Vec::new();
           for code in 0..=0x10FFFF_u32 {
               let Some(letter) = char::from_u32(code) else { continue };
               if !letter.is_alphanumeric() {
                   continue;
               }
               match check_words(&[format!("{letter}zz").as_str()]) {
                   Ok(_) => {}
                   Err(IntentionError::Invalid(
                       "words: each word must be 1 to 64 letters or digits",
                   )) => refused.push(code),
                   Err(error) => panic!("U+{code:04X}: {error:?}"),
               }
           }
           let mut expected: Vec<u32> = (0x958..=0x95F).collect();
           expected.extend([0x9DC, 0x9DD, 0x9DF, 0xA33, 0xA36, 0xA59, 0xA5A, 0xA5B, 0xA5E, 0xB5C, 0xB5D]);
           assert_eq!(refused, expected);
       }
   ```

   What each pins: the first, both O-031 decomposed forms (the accent, and `I` + U+0307), at create (`cafe\u{301}` is stored as `café`) and at fire, and that the accent event does not fire an unrelated reminder. The second, the stored form NFC gives (a compatibility ideograph, a Greek oxia letter), that full-width letters are left alone (NFC, not NFKC; decision 2), and the exact list of letters that become refused (decision 3). If a later crate version changes that list, this test fails and someone decides; that is on purpose. F-60's `cue_words_and_event_words_fold_the_same_way` now reaches its refused branch for those 19 letters and still passes unchanged; it is what proves that create and fire compose alike. F-60's `fold_leaves_every_word_stored_before_unchanged` still passes, because `fold_word` does not change; what composition changes is pinned here instead.
5. **Docs, fourth commit, after the tests pass.** Write `<n>` as the PR number.
   - `intentions-v1.md` §5, **Word cue**: `Each word, as given, is letters or digits only;` becomes `Each word, once composed (below), is letters or digits only;`. At the end of the F-60 sentences (after `and is refused as a cue word.`), add: ` *(F-61, memo O-031)* Before the split, an event's text is composed to Unicode NFC (Unicode Standard Annex #15, with the `unicode-normalization` crate), and so is each cue word before it is checked, so an accent typed as a separate mark (`e` then U+0301, as macOS file names hold it) matches the same letter typed as one character, and `I` then U+0307 matches `İ`. NFC, not NFKC: full-width letters, ligatures, and superscripts are left as they are. Nineteen precomposed Indic letters with a nukta (U+0958–095F, U+09DC, U+09DD, U+09DF, U+0A33, U+0A36, U+0A59–0A5B, U+0A5E, U+0B5C, U+0B5D) compose to a letter and a nukta, which is not a letter or digit, so a cue word holding one is refused and event text splits at the nukta.`
   - `intentions-v1.md` §9, after F-60's sentence: add ` *(F-61)* A reminder stored before F-61 whose cue words hold a letter that NFC changes keeps its old form, so no composed event matches it; for a nukta letter none ever can. This was accepted for files written before F-61 (the owner's decision 4 (a) in the F-61 ticket); no file is migrated.` (Under decision 4 (b), this sentence is replaced by the migration step's own.)
   - `intentions-v1.md` status line: after the F-60 sentence, add ` F-61 (text is composed to NFC before the split; memo O-031) is done.` In §10, `F-48, and F-60 are done.` becomes `F-48, F-60, and F-61 are done.`
   - `prd/P01-intentions.md` §7: after F-60's `**Updated (F-60, PR #...)**` paragraph, add: `**Updated (F-61, PR #122).** The miss set's decomposed accent case (memo O-031) now fires under both rules: "all words" fires on 2 of the 9 (miss rate 7/9) and "any one word" on 4 (5/9). The exact and lure sets are unchanged. Both O-031 cases are now fixed; the misses left are inflections and paraphrases, which literal matching does not cover by design.`
   - `prd/P01-intentions.md` §8: `Unicode normalisation beyond folding (lowercasing, then dropping the dot that lowercasing `İ` leaves; F-60)` becomes `Unicode normalisation beyond NFC and folding (F-60, F-61): no NFKC, so full-width letters stay as they are, and no full case folding, so `straße` does not match `STRASSE``, and the parenthetical `(the standard library has none, and no dependency is added; accented forms are part of the measured miss set)` is removed.
   - `prd/P01-intentions.md` §9: in the lead sentence, `F-48, and F-60 are done` becomes `F-48, F-60, and F-61 are done`; the F-61 row's state cell becomes `done, PR #122, ticket in [`../steps.md`](../steps.md#f-61--compose-text-to-nfc-before-the-split-at-create-and-at-fire-memo-o-031-part-b)`.
   - `../.claude/CLAUDE.md`: after the F-60 bullet, add `- F-61: `compose` turns an event's text and each cue word into Unicode NFC before the split, with the `unicode-normalization` crate (0.1.26, MIT or Apache-2.0 and Unicode-3.0; it brings `tinyvec`), the first dependency after rusqlite. `cafe` + U+0301 now matches `café`, and `I` + U+0307 matches `İ`. NFC, not NFKC. Nineteen precomposed Indic nukta letters are now refused as cue words. Development files are not migrated. F-59's decomposed accent case was flipped in the PR's own `test-change` commit.`
   - `steps.md`: in the Status paragraph at the top, add ` F-61 (text is composed to NFC before the split; memo O-031 part B) is done.` Then set this ticket's **Status** to done, with what was learned.
**Acceptance:**
- WHEN an event's text or a cue word holds a letter followed by a separate combining accent that NFC composes THEN it SHALL match the same letter written as one character (`cafe\u{301}` as `café`, `I\u{307}` as `İ`).
- WHEN a cue word is created THEN it SHALL be stored in NFC, folded (U+F900 as U+8C48, U+1F71 as U+03AC), and full-width letters SHALL be stored full-width (lowercased).
- WHEN a cue word holds one of the 19 listed nukta letters THEN `intend` SHALL refuse it with `Invalid("words: each word must be 1 to 64 letters or digits")`, and no other letter or digit (with `zz` after it) SHALL be refused.
- For every letter or digit, F-60's create-and-fire property SHALL still hold with composition on both sides.
- WHEN F-59's miss set runs THEN "all words" SHALL fire on exactly its two memo O-031 cases AND "any one word" SHALL fire on exactly those two, "first word inflected", and "first word paraphrased"; the exact and lure sets SHALL give (5, 5) and (6, 9) as before.
**Verify:** the same three commands as F-60. Pass means:
- after commit 2, `158 passed; 3 failed` (the three named in step 2); after commit 3, 161 Rust tests passed (159 old, 2 new), and `7 passed`;
- clippy prints nothing;
- `cargo tree --manifest-path engine/Cargo.toml -e normal` shows exactly `unicode-normalization v0.1.26` and, under it, `tinyvec v1.13.3`, added beside `rusqlite`'s tree;
- `git diff <test-change commit>^ <test-change commit>` shows exactly the two removed and two added lines of step 1, in `engine/src/lib.rs`, and nothing else, and the section 19 block check with that commit as `<base>` (the command in F-60's **Verify**, scoped to `origin/main..HEAD`) prints `locked-ok`;
- the PR body cites the crate's registry link (`https://crates.io/crates/unicode-normalization`), its first-publish date, its weekly downloads (gates section 20, rule 5; about 15.4 million a week as of 2026-11-11), and its licence, read on the build day.

After commit 3, make four breaks, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Each must fail exactly the tests named:
1. In `event_words`, `let composed = compose(body);` becomes `let composed = body.to_string();` (fire side not composed) → `158 passed; 3 failed`: `cue_words_and_event_words_fold_the_same_way`, `decomposed_accent_composes_at_create_and_at_fire`, `miss_set_rates_for_both_rules`.
2. In `check_words`, `let composed = compose(word);` becomes `let composed = word.to_string();` (create side not composed) → `158 passed; 3 failed`: `cue_words_and_event_words_fold_the_same_way`, `cue_words_are_stored_in_composed_form`, `decomposed_accent_composes_at_create_and_at_fire`.
3. In `compose`, `text.nfc().collect()` becomes `text.nfkc().collect()` → `159 passed; 2 failed`: `cue_words_and_event_words_fold_the_same_way` (at U+037A) and `cue_words_are_stored_in_composed_form`.
4. In `check_words`, `|| !composed.chars().all(char::is_alphanumeric)` becomes `|| !word.chars().all(char::is_alphanumeric)` (checks the word before composing) → `158 passed; 3 failed`: `cue_words_and_event_words_fold_the_same_way`, `cue_words_are_stored_in_composed_form`, `decomposed_accent_composes_at_create_and_at_fire`.

Restore and rerun to 161 passed. As in F-60, `cargo-mutants` is not installed, so these breaks stand in for mutation testing.
**Must not:** build anything before the owner's go for the dependency; add any dependency but `unicode-normalization` (and the `tinyvec` it brings); use NFKC or full case folding; change `fold_word`, the split rule, the common-word lists, the 64-character limit, or the duplicate rule's text comparison; edit, skip, or delete any test other than the two lines of step 1, and edit those only in the `test-change` commit; migrate or rewrite any stored row. If a count, a crate version, or a failing test differs from this ticket, stop and report it. Do not edit `../mvp/` or `../contract/`.
**Patch or fix:** Fix — `event_words` and `check_words` compared code points, not characters, so a letter written with a separate accent split at the accent (`../engine/src/lib.rs` `event_words`, the `split` on `!c.is_alphanumeric()`); composing to NFC on both sides before the split removes that cause.
**Found while planning (for a new memo item, not this step):** the split treats every combining mark that is not a letter as a word break. In Devanagari the virama (U+094D) and the nukta (U+093C) are such marks, and so are Thai tone marks (U+0E48). So `स्टेजिंग` ("staging") splits into `स` and `टेजिंग`, and `प्रोजेक्ट` ("project") into three pieces, and `intend` refuses any such word as a cue (checked with `rustc` 1.98.0, 2026-11-11). Most Hindi words with a conjunct cannot be cue words today. It is a missed fire or a refused create, never a fire for another pair. A fix would let a combining mark (Unicode General_Category M) join the word it follows; the standard library cannot tell a mark from other symbols, but this step's crate can (`unicode_normalization::char::is_combining_mark`). It changes the split rule, so it is the owner's call and its own step.

### F-50 — Rebuild equals live: replay the log into the intention projections

**Status:** done, PR #112 (built 2026-11-12 by a Sonnet 5.5 builder from `main` at `15f963b`; ticket filled the same day by an Opus 5.5 planner from `main` at `19ae05b`). Learned: `cargo test -- --test-threads=1` printed 159 passed (155 old, 4 new), clippy printed nothing, `python3 -m pytest contract/ -q` printed `7 passed`, and `scripts/check_prd.py` printed ok. The block check printed `locked-ok` and `engine/src/lib.rs` removed exactly the 2 lines of the old condition 1. Each of the 39 breaks, applied alone to the committed file, failed exactly the tests the ticket names (three are equivalent and fail nothing: 24, 30, and 36). No ticket value differed from the code. One ticket wording slip: the code blocks of the ticket carry 3 extra leading spaces, so breaks 8, 27, and 32 quote their lines with too much indent; the build and the breaks used the file's real indent. The fresh Opus 5.5 senior review of PR #112 approved with changes and found 0 blocking bugs.
**PR:** one.
**Depends on:** F-49 done (PR #96, `19ae05b`) and F-53 done (PR #64, `27523b9`); the counts below are for `main` at `19ae05b`, 155 tests. F-55 (every create since then has an `intention_outcome` row) and F-47 (`fire_word_cues`). **Build order (proposed 2026-11-12, the owner may reorder):** this step, then F-61 (which waits for the owner's go on a dependency). If F-61 or any other step merges first, whoever builds later refreshes this ticket's counts, its "after `<test name>`" anchor, and its doc anchor strings. F-61 changes `fold_word` and `event_words`; this step calls `fire_word_cues` and adds no line that depends on how words are folded (spec §9, F-60 note).
**Blocks:** P08 (erasure removes log rows and must leave a log this rebuild can replay or report; issue #109, and NFR-6 leaves legal-erased data out); P11 (the lifecycle "rebuild" suite of PRD §9 gate 4); the commission suite's rebuild case (spec §12 refinement 3, P01 §6), which this step closes for intentions. P10 decides whether an adapter may call `rebuild_intentions` (not decided here).
**Research:** none. The whole step was run in a worktree off `main` at `19ae05b` on 2026-11-12: 159 tests passed (155 old, 4 new) in a serial run, `python3 -m pytest contract/ -q` printed `7 passed`, clippy printed nothing with `--all-targets -- -D warnings`, and each of the 39 breaks below was applied alone to a saved copy of the built file and failed exactly the tests it names (three are equivalent and fail nothing, as stated). The code blocks below were taken out of that built file by script, and applying them to `main`'s file rebuilds it byte for byte.
**Model:** Sonnet 5.5, high effort — the brief gives every line and every expected value (P01 §9).
**Senior review:** required, done: fresh Opus 5.5 review of PR #112, approve with changes, 0 blocking (owner decision 1 = yes, 2026-11-12). P01 §9 said "not required: the test compares rows exactly"; the planner raised it because this call deletes every row of both projections and writes them back in one call, and it replays the trust rule's recorded outcomes: a wrong replay would revive an acknowledged reminder, or lose a cancel, on every file it runs on. No second opinion from another company was asked for.
**Confidence:** 0.85 — the worktree run above, and every trap of issue #108 is pinned by a break. Not higher because the proof that rebuilt rows equal live rows leans on F-49's re-arm point (choice 4: at every accepted re-arm the replay meets a dormant, untriggered, indexed reminder), which this ticket argues and tests on the cases below but does not prove for every log; and because formatting and mutation testing were run by no one (`rustfmt` and `cargo-mutants` are not installed).
**Serves:** `intentions-v1.md` §9 (provenance and rebuild) and §12 refinement 3 (the rebuild case of the commission suite); `prd/P00-foundation.md` §3 rules 8 (outcomes are replayed, not recomputed), 9 (one transaction), and 10 (rebuild equals live), and the last bullet of §6; `prd/P01-intentions.md` §3 rule 8, §4 (which tables are projections), §5 (`rebuild_intentions`), §6 (the rebuild line and the commission-suite line), §7 (the "Explicit states" row); PRD NFR-6; ADR-016; issue #108.
**Files:** `../engine/src/lib.rs` (the doc comment of `fire_word_cues`, condition 1; one new block between the end of `rearm_intention` and `#[cfg(test)]`; new tests at the end of `mod tests`); `prd/P01-intentions.md` (front matter, §5, §7, §9); `intentions-v1.md` (status line, §9, §10, §12 refinement 3); `../.claude/CLAUDE.md` (one bullet); `steps.md` (the Status paragraph at the top, and this ticket's **Status**).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 155 tests and their helpers. The new type, helpers, and tests go at the end of that block, after F-49's last test (`fired_then_cancelled_reminder_past_its_expiry_still_blocks`). Each new test imports the new names it uses with a `use` line inside its own function (section 19); the helpers name `rusqlite::types::Value` in full, so the block adds no `use` line of its own. The new type is `TableRows`; the new helpers are `table_rows`, `projection`, `log_record`, `state_lines`, and `spoil_projection`. The helpers `create_event`, `intention_path`, `word_cue`, `cue_event`, `append_new`, `create_words`, `fire_state`, `dormant`, `fired_by`, `create_time`, `due_page`, `request_event`, `index_words`, `indexed`, `create_fired`, and `accept_as_ref` already exist; use them and do not redefine any.
**Today:**
- On `main` at `19ae05b` (F-49 merged) there are 155 Rust tests. Nothing rebuilds a projection. P01 §5 lists `rebuild_intentions(conn)` with no return type; spec §9 says it "empties the intention table and replays the source log in `seq` order", replays recorded outcomes, and never re-applies the duplicate window, the cap, or the common-word list (ADR-016).
- P01 §4 names the tables: `intention_spec`, `intention_ref`, and `intention_outcome` are append-only and keyed by `event_id`; `intention` is a projection and `intention_word` a projection index. `source_event` is the log (P00 rule 1).
- `intend` (`../engine/src/lib.rs` line 1201) writes an `intention` row only when it stored the create's source event, and every column of that row comes from that event (`principal_id`, `audience`, `body` as `text`, `source_trust` as `created_trust`, `occurred_at` as `created_occurred_at`) or from the `intention_spec` row written in the same transaction (`words`, `due_at`, `expires_at`, `task_scope`, the same values); `state` is `dormant` and `fired_by_event_id` is empty. So an accepted create can be rebuilt from the log alone.
- Every create since F-55 and every ack, cancel, and re-arm since F-49 has an `intention_outcome` row, and every stored ack, cancel, and re-arm has an `intention_ref` row, refused ones too (`request_intention` writes it before it decides).
- `fire_word_cues` (line 472) does not check the event's kind. Its condition 1 is kept only because `append_source_event` refuses `intention.` kinds (issue #108, probe p7: an ack body `deploy to staging` passed to it directly fires a reminder).
- Condition 4 of `fire_word_cues` (line 505) compares the event's `seq` with the latest accepted re-arm of the reminder in the whole log, else its create; F-49 says F-50 must not bound that by the replayed event (F-49 **Blocks**). Only re-arm requests count, so a later ack or cancel already in the log does not stop a replayed trigger (`replayed_trigger_fires_again_when_only_a_later_ack_follows_it`).
- A time cue writes nothing when it comes due, and an expiry writes nothing when it passes; both are read at list time (spec §5, §7). A fire writes `fired` and `fired_by_event_id` and removes the reminder's `intention_word` rows.

**Planner choices** (open to the owner's objection; a reviewer or Abhishek may change any of them before the build):
1. **What is emptied and what is only read.** The rebuild empties `intention_word`, then `intention`, and refills both. It only reads `source_event`, `intention_spec`, `intention_ref`, and `intention_outcome`, which are the log and its append-only records (P01 §4). It writes no source event and no outcome row, so it cannot change history or the next `seq` (`log_record` in the tests compares those four tables and `sqlite_sequence` before and after). There is no foreign key, so the order of the two deletes changes nothing; the index goes first because it points at the table.
2. **How each event replays, in `seq` order** (P00 rule 2; never `occurred_at`, `recorded_at`, or `event_id`):

   | Stored event | Recorded outcome | What the rebuild does |
   |---|---|---|
   | `intention.create` | `accepted` | writes the `dormant` row from the source event and its `intention_spec` row, as `intend` did, and one `intention_word` row per word under its own pair |
   | `intention.create` | `refused` (`duplicate` or `over_cap`) | nothing |
   | `intention.ack` / `.cancel` | `accepted` | the reminder its `intention_ref` row names, which must be `dormant` or `fired` and of the request's own principal and audience, becomes `acked` / `cancelled`; `fired_by_event_id` stays; its `intention_word` rows go |
   | `intention.rearm` | `accepted` | that reminder, with the same checks, becomes `dormant` with no `fired_by_event_id`, and its words are written back with `INSERT OR IGNORE` |
   | `intention.ack` / `.cancel` / `.rearm` | `refused` (any reason, `untrusted` included) | nothing |
   | `intention.create`, `.ack`, `.cancel`, `.rearm` | no outcome row | stop: `Unreplayable` |
   | any other `intention.` kind | — | stop: `Unreplayable` (`kind: not an intention request kind`) |
   | any other kind | — | `fire_word_cues`, exactly as `append_source_event` ran it when the event was stored; the trigger's trust stays in the log |
   | a time cue coming due, an expiry passing | (no event) | nothing: both are read at list time |

3. **The recorded outcome is applied, never decided again** (ADR-016, P00 rule 8; issue #108 trap 2). The rebuild calls none of `policy_refusal` (duplicate, 7-day window, cap), `check_words` (common words, word limits), `check_time`, or `next_state`. Deciding again would break history: a re-arm whose reminder the replay left `dormant` (choice 4) would meet `NotFired`. `rebuild_follows_the_recorded_outcome_and_decides_nothing` changes three recorded outcomes by hand to ones the policy would not give (an accepted create recorded `refused`, a refused duplicate recorded `accepted`, a refused `not_due` ack recorded `accepted`) and checks the rebuild follows the record.
4. **The re-arm point stays as F-49 left it** (issue #108 traps 1 and 3). Condition 4 reads the latest accepted re-arm in the whole log, so in a replay no event stored before a reminder's latest accepted re-arm fires it: replaying [create, `E1` fires, `R1` re-arm] does not fire on `E1` again. That is why rebuilt rows still equal live ones: a re-arm resets the reminder to `dormant` with no `fired_by_event_id` and its words indexed, which is exactly the state the replay holds when it reaches the re-arm (an accepted ack or cancel cannot come before an accepted re-arm, because it closes the reminder for good, F-49 choice 7). So in a replay an accepted re-arm changes nothing. It is still applied (set `dormant`, clear `fired_by_event_id`, write the words back), so the rebuild does not lean on that: it stays right under either point rule (the reviewer bounded condition 4 by the replayed event's `seq`, which F-49 forbids for the live matcher, and the four rebuild tests still passed); the words are written with `INSERT OR IGNORE`, because a plain `INSERT` would meet the rows the create left (trap 3: `UNIQUE constraint failed`, break 16). Two breaks (24 and 30) are therefore equivalent and fail nothing; they are listed as such.
5. **An `intention.` event is never matched** (issue #108 trap 4). Only consumer kinds go to `fire_word_cues`, so a create's text or a request's body never cues a reminder in the replay, as live. The doc comment of `fire_word_cues` condition 1 now says that it does not check the kind itself and who keeps the promise. The scripted test has a create whose text, an ack's body, a refused cancel's body, and a refused re-arm's body hold the words of a dormant reminder, so a match from any request arm, accepted or refused, is caught (breaks 6, 7, 37, 38, and 39).
6. **`fired_by_event_id` on acknowledged and cancelled rows** (issue #108 trap 5; F-49 choice 14 reads it). The replayed trigger fires the reminder before its ack or cancel is reached (the point counts re-arms only, F-49 choice 7), and the ack or cancel keeps `fired_by_event_id`, as live. A reminder acknowledged or cancelled while dormant has none, as live. The scripted test has both (break 23).
7. **A recorded outcome must fit the rebuilt rows.** An accepted ack, cancel, or re-arm must name a `dormant` or `fired` reminder of its own principal and audience; the update carries all three conditions, and when it changes no row the rebuild stops. Live, no accepted request can name a missing, closed, or other pair's reminder (F-49 choice 2), so such a row means the log was edited, partly erased, or written by a bug. An accepted re-arm of a `dormant` reminder is not an error (choice 4). An accepted create with no `intention_spec` row stops it too.
8. **Failure: one transaction, report the first row, keep the old rows** (P00 rule 9). The deletes and the whole replay run in one `unchecked_transaction`, as `intend` does. On the first log row it cannot replay, the rebuild returns `RebuildError::Unreplayable { event_id, reason }` naming that row, and the transaction rolls back, so the `intention` and `intention_word` rows are the ones from before the call; a database error returns `Sql`, also rolled back. It never skips a row silently and never rebuilds part of a file. The six reasons, as `&'static str`: `create: no outcome row`, `create: no intention_spec row`, `request: no outcome row`, `request: no intention_ref row`, `request: no open intention of its pair has that id`, and `kind: not an intention request kind`. `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows` makes each of them, nine cases on fresh files, with the bad row after the rows that replay, so the rollback undoes a half-done replay.
9. **A create with no outcome row stops the rebuild, and only a hand-edited or partly erased log has one.** Every create since F-55 has an outcome row. F-55 (PR #58) merged before F-53 (PR #64), so a file whose creates have no outcome row has no `seq` column either (`open` creates tables only when they are absent): the rebuild's `ORDER BY seq` fails with `Sql` (no such column) before any create is replayed, and P00 §4 says files written before F-53 are development files that are not migrated. So `create: no outcome row` is reached only when a row was deleted by hand or by a partial erasure, and guessing an outcome there is what ADR-016 forbids. (Settled by the ticket review of 2026-11-12; the first version of this ticket asked the owner.)
10. **Nothing else is read or decided.** The rebuild reads no clock (P00 rule 6). It uses this build's `fold_word` and `event_words` through `fire_word_cues`, so a file written under an older fold can rebuild differently (spec §9, F-60 note; not migrated). Likewise, a file whose consumer events were stored after F-53 but before F-47, when an append fired nothing, holds events that never fired live; the rebuild fires them, with no `Unreplayable`. Such a file is a development file too (P00 §4). The same will hold for files written before F-61, once it lands. It parses the stored `source_trust` back to `SourceTrust` only because `NewSourceEvent` needs one; `fire_word_cues` does not read it, so break 36 is equivalent.
11. **The API and the schema.** `pub fn rebuild_intentions(conn: &Connection) -> Result<(), RebuildError>` and `pub enum RebuildError { Unreplayable { event_id: String, reason: &'static str }, Sql(rusqlite::Error) }`, with `From<rusqlite::Error>`, as `IntentionError` has. No table, column, index, or dependency is added, and no existing production line changes except the two doc-comment lines of choice 5. The rebuild streams the log with one prepared `SELECT`; it does not load it into memory.
12. **Open issues, folded in or left out** (checked 2026-11-12 with `gh issue list`):
    - Folded in: #108 (all five traps; choices 3 to 6, breaks 6, 7, 16, 23, and the recorded-outcome test). #99 (a later cancel must not move the re-arm point): the scripted test replays a trigger with its later cancel in the log, so the reviewer's mutant M06 fails it (break 33). The re-arm half of #100 (a trusted refused re-arm must not move the point): the scripted test has one after an ack, so mutant M23 fails it (break 34); the 7-day-window half of #100 is a create-path test and is left out. #101 (an untrusted cancel must not touch a dormant word reminder's index rows): the scripted test has one, and a mutant close to M07 (an untrusted request removes the live index rows) makes the live rows differ from the rebuilt ones (break 35; it also fails F-49's `rearmed_reminder_fires_only_on_events_after_the_rearm`, so the reviewer's narrower M07, which only an untrusted cancel triggers, was not run here); a direct test is still left to #101. #106 (the build-order sentence leaves out F-50): this ticket's planning edit puts F-50 in it. #84 item 1 (P01 §9's stale "proposed" order): the docs step below rewrites it.
    - Left out, and why: #81, #86 to #91, #97, #98, #107 (test or wording gaps in other steps' code; the rebuild writes no outcome row, so it cannot create #98's unknown reason); #82 (the owner check on `fire_word_cues`'s create join: the rebuild writes an `intention` row only from its own create event, so the join stays consistent; latent until P08 can reuse ids); #83, #109 (P08 and P10 decisions; after an erasure the rebuild reports or replays what is left, and NFR-6 excludes legal-erased data); #92 (a split-rule change; the rebuild would replay old files with the new rule, as choice 10 says); #93, #102 (read costs; see **Known costs**); #94 (field size caps); #103 (an owner decision on what a refused create names); #104, #105, #84 item 2 (wording in other sections); #110 (P10).

**Not decided here, and what still needs the owner's go:**
1. **The senior review** (see **Senior review**). P01 §9 says "not required". Options: (a) raise it to Opus 5.5 in a fresh session *(recommended: the call deletes and rewrites every intention row, and replays the trust rule's outcomes)*; (b) keep "not required", because the equality test compares every column. If (a), the docs step edits P01 §9's F-50 row to say so.
- No schema change, no new dependency, no spend.
- Who may call `rebuild_intentions` (a maintenance command, a hook after an erasure, or nothing in v1) is P10's and P08's, not this step's.

**Known costs** (planner; not fixed here):
- One rebuild runs `fire_word_cues` once for every consumer event in the file, inside one write transaction, so it holds SQLite's write lock for the whole replay; on a large file the caller waits that long. Each matched candidate runs F-49's re-arm-point subquery, which reads every `intention_ref` row naming that reminder, refused ones and other pairs' included (issues #93 and #102). No measured need yet; it is offline maintenance, not a hot path.
- `RebuildError::Unreplayable` names only the first bad row. A file with several needs several runs.

**Not in scope:** a command, hook, or adapter that calls the rebuild (P10, P08); a check-only mode that compares without writing; migrating files written before F-53 or F-47, or under an older fold (P00 §4, spec §9); erasure and what a rebuild after it shows (P08, issue #109); any change to how `fire_word_cues` matches, its re-arm point, or its create join (issue #82); a rebuild of any other projection (none exists yet); the issues left out in choice 12.

**Change:**
1. **Production code**, in `../engine/src/lib.rs`. Copy each block exactly; every quoted line is a whole line. No `use` line and no dependency is added.

   a. In the doc comment above `fire_word_cues`, replace condition 1:

   ```rust
   /// 1. the event is not an `intention.` kind: only `append_source_event` calls
   ///    this, and it refuses those kinds;
   ```

   with:

   ```rust
   /// 1. the event is not an `intention.` kind: this function does not check it.
   ///    `append_source_event` refuses those kinds, and `rebuild_intentions`
   ///    never passes one here;
   ```

   b. Between the end of `rearm_intention` and `#[cfg(test)]`, add this block:

   ```rust
   /// Why `rebuild_intentions` stopped. `Unreplayable` names the first event, in
   /// `seq` order, that the rebuild cannot replay, and why. `Sql` is a database
   /// error. Either way nothing was written: the `intention` and `intention_word`
   /// rows are the ones the file held before the call.
   #[derive(Debug)]
   pub enum RebuildError {
       Unreplayable {
           event_id: String,
           reason: &'static str,
       },
       Sql(rusqlite::Error),
   }

   impl From<rusqlite::Error> for RebuildError {
       fn from(error: rusqlite::Error) -> Self {
           Self::Sql(error)
       }
   }

   /// The `outcome` text recorded for `event_id` (`accepted` or `refused`), or
   /// `None` when no outcome row exists.
   fn recorded_outcome(conn: &Connection, event_id: &str) -> Result<Option<String>, rusqlite::Error> {
       conn.query_row(
           "SELECT outcome FROM intention_outcome WHERE event_id = ?1",
           (event_id,),
           |row| row.get(0),
       )
       .optional()
   }

   /// Write one `intention_word` row per word of intention `intention_id`, under
   /// the intention's own principal and audience. A row that is already there is
   /// kept (`OR IGNORE`): in a replay, a re-armed intention still holds its rows,
   /// because no event before its latest accepted re-arm fires it
   /// (`fire_word_cues`, condition 4).
   fn index_intention_words(conn: &Connection, intention_id: &str) -> Result<(), rusqlite::Error> {
       let (principal_id, audience, words): (String, String, Option<String>) = conn.query_row(
           "SELECT principal_id, audience, words FROM intention WHERE intention_id = ?1",
           (intention_id,),
           |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
       )?;
       for word in words.iter().flat_map(|words| words.split(' ')) {
           conn.execute(
               "INSERT OR IGNORE INTO intention_word (principal_id, audience, word, intention_id)
                VALUES (?1, ?2, ?3, ?4)",
               (&principal_id, &audience, word, intention_id),
           )?;
       }
       Ok(())
   }

   /// Replay one stored `intention.create`. Its recorded outcome decides: a
   /// `refused` create writes nothing; an `accepted` one writes its dormant
   /// intention from the source event and its `intention_spec` row, as `intend`
   /// did, and its `intention_word` rows. No policy check runs (ADR-016).
   fn replay_create(conn: &Connection, event_id: &str) -> Result<(), RebuildError> {
       match recorded_outcome(conn, event_id)?.as_deref() {
           Some("accepted") => {}
           Some(_) => return Ok(()),
           None => {
               return Err(RebuildError::Unreplayable {
                   event_id: event_id.to_string(),
                   reason: "create: no outcome row",
               })
           }
       }
       let changed = conn.execute(
           "INSERT INTO intention (
               intention_id, principal_id, audience, task_scope, text, words, due_at, expires_at,
               created_trust, created_occurred_at, state
            )
            SELECT e.event_id, e.principal_id, e.audience, s.task_scope, e.body, s.words, s.due_at,
                   s.expires_at, e.source_trust, e.occurred_at, 'dormant'
            FROM source_event e JOIN intention_spec s ON s.event_id = e.event_id
            WHERE e.event_id = ?1",
           (event_id,),
       )?;
       if changed == 0 {
           return Err(RebuildError::Unreplayable {
               event_id: event_id.to_string(),
               reason: "create: no intention_spec row",
           });
       }
       index_intention_words(conn, event_id)?;
       Ok(())
   }

   /// Replay one stored ack, cancel, or re-arm. Its recorded outcome decides,
   /// and `next_state` is not asked again (ADR-016): a `refused` request writes
   /// nothing; an `accepted` one moves the intention its `intention_ref` row
   /// names, which must be an open (`dormant` or `fired`) intention of the
   /// request's principal and audience. An ack or cancel sets `acked` or
   /// `cancelled`, keeps `fired_by_event_id`, and removes the intention's
   /// `intention_word` rows; a re-arm sets `dormant`, clears
   /// `fired_by_event_id`, and writes the rows back. In a replay a re-armed
   /// intention is already dormant, untriggered, and indexed, so the re-arm
   /// changes nothing there; it is applied anyway, so the rebuild does not lean
   /// on that.
   fn replay_request(
       conn: &Connection,
       event: &NewSourceEvent<'_>,
       kind: RequestKind,
   ) -> Result<(), RebuildError> {
       let unreplayable = |reason| RebuildError::Unreplayable {
           event_id: event.event_id.to_string(),
           reason,
       };
       match recorded_outcome(conn, event.event_id)?.as_deref() {
           Some("accepted") => {}
           Some(_) => return Ok(()),
           None => return Err(unreplayable("request: no outcome row")),
       }
       let target: Option<String> = conn
           .query_row(
               "SELECT intention_id FROM intention_ref WHERE event_id = ?1",
               (event.event_id,),
               |row| row.get(0),
           )
           .optional()?;
       let Some(target) = target else {
           return Err(unreplayable("request: no intention_ref row"));
       };
       let next = match kind {
           RequestKind::Ack => "acked",
           RequestKind::Cancel => "cancelled",
           RequestKind::Rearm => "dormant",
       };
       let changed = conn.execute(
           "UPDATE intention SET state = ?4,
                   fired_by_event_id = CASE WHEN ?4 = 'dormant' THEN NULL ELSE fired_by_event_id END
            WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3
              AND state IN ('dormant','fired')",
           (&target, event.principal_id, event.audience, next),
       )?;
       if changed == 0 {
           return Err(unreplayable("request: no open intention of its pair has that id"));
       }
       if kind == RequestKind::Rearm {
           index_intention_words(conn, &target)?;
       } else {
           conn.execute("DELETE FROM intention_word WHERE intention_id = ?1", (&target,))?;
       }
       Ok(())
   }

   /// Rebuild the two intention projections, `intention` and `intention_word`,
   /// from the log (spec section 9, P00 rules 8 and 10, NFR-6). One transaction
   /// empties both tables and replays every source event in `seq` order:
   ///
   /// - `intention.create`, `.ack`, `.cancel`, `.rearm`: the recorded outcome is
   ///   applied (`replay_create`, `replay_request`). The duplicate rule, the
   ///   7-day window, the cap, the common-word list, and `next_state` are not
   ///   run again, so a later change to any of them cannot rewrite history.
   /// - any other `intention.` kind: not a request kind, so the rebuild stops.
   /// - every other event: `fire_word_cues`, as `append_source_event` ran it
   ///   when the event was stored. An `intention.` event is never matched, so a
   ///   request's body never cues a reminder.
   ///
   /// A time cue has no event and an expiry writes nothing; both are read at
   /// list time, so there is nothing to replay. The log tables (`source_event`,
   /// `intention_spec`, `intention_ref`, `intention_outcome`) are only read: the
   /// rebuild writes no event and no outcome. On a log row it cannot replay it
   /// returns `Unreplayable` naming that row, and the transaction is rolled back,
   /// so the rows from before the call stay. It reads no clock. The transaction
   /// comes from `Connection::unchecked_transaction`, as in `intend`, so this
   /// fails with `Sql` when the caller already has a transaction open. The match
   /// uses this build's `fold_word` and `event_words` (spec section 9, F-60).
   pub fn rebuild_intentions(conn: &Connection) -> Result<(), RebuildError> {
       let tx = conn.unchecked_transaction()?;
       tx.execute_batch("DELETE FROM intention_word; DELETE FROM intention;")?;
       {
           let mut log = tx.prepare(
               "SELECT event_id, body, occurred_at, session_id, task_id, trace_ids,
                       contract_version, kind, principal_id, audience, source_trust
                FROM source_event ORDER BY seq",
           )?;
           let mut rows = log.query([])?;
           while let Some(row) = rows.next()? {
               let event_id: String = row.get(0)?;
               let body: String = row.get(1)?;
               let occurred_at: String = row.get(2)?;
               let session_id: String = row.get(3)?;
               let task_id: String = row.get(4)?;
               let trace_ids: String = row.get(5)?;
               let contract_version: String = row.get(6)?;
               let kind: String = row.get(7)?;
               let principal_id: String = row.get(8)?;
               let audience: String = row.get(9)?;
               let source_trust: String = row.get(10)?;
               let event = NewSourceEvent {
                   event_id: &event_id,
                   body: &body,
                   occurred_at: &occurred_at,
                   session_id: &session_id,
                   task_id: &task_id,
                   trace_ids: &trace_ids,
                   contract_version: &contract_version,
                   kind: &kind,
                   principal_id: &principal_id,
                   audience: &audience,
                   // The column's CHECK allows only these three texts.
                   source_trust: match source_trust.as_str() {
                       "verified" => SourceTrust::Verified,
                       "observed" => SourceTrust::Observed,
                       _ => SourceTrust::Untrusted,
                   },
               };
               match kind.as_str() {
                   "intention.create" => replay_create(&tx, &event_id)?,
                   "intention.ack" => replay_request(&tx, &event, RequestKind::Ack)?,
                   "intention.cancel" => replay_request(&tx, &event, RequestKind::Cancel)?,
                   "intention.rearm" => replay_request(&tx, &event, RequestKind::Rearm)?,
                   _ if kind.starts_with("intention.") => {
                       return Err(RebuildError::Unreplayable {
                           event_id,
                           reason: "kind: not an intention request kind",
                       });
                   }
                   _ => {
                       fire_word_cues(&tx, &event)?;
                   }
               }
           }
       }
       tx.commit()?;
       Ok(())
   }
   ```

   Why each part *(planner)*: choices 1 to 11 above. Nothing else in production code changes; in particular `fire_word_cues`, `append_source_event`, `intend`, `request_intention`, and `policy_refusal` keep every line, and `fire_word_cues` changes only in its doc comment (a).
2. **Tests.** At the end of `mod tests`, after `fired_then_cancelled_reminder_past_its_expiry_still_blocks`, add this block. It starts with a type and five helpers, then four tests; each test imports the new names it uses with a `use` line inside its own function. Copy each value exactly.

   ```rust
       /// Not a test. Every column of every row a query returns.
       type TableRows = Vec<Vec<rusqlite::types::Value>>;

       /// Not a test. Every row `sql` returns, each column as SQLite stored it.
       fn table_rows(conn: &rusqlite::Connection, sql: &str) -> TableRows {
           let mut statement = conn.prepare(sql).expect("prepare");
           let columns = statement.column_count();
           let rows = statement
               .query_map([], |row| {
                   (0..columns)
                       .map(|column| row.get::<_, rusqlite::types::Value>(column))
                       .collect::<Result<Vec<_>, _>>()
               })
               .expect("query");
           rows.map(|row| row.expect("row")).collect()
       }

       /// Not a test. The two projections, every column of every row:
       /// `intention` by `intention_id`, then `intention_word` by its key.
       fn projection(conn: &rusqlite::Connection) -> Vec<TableRows> {
           vec![
               table_rows(conn, "SELECT * FROM intention ORDER BY intention_id"),
               table_rows(
                   conn,
                   "SELECT * FROM intention_word ORDER BY principal_id, audience, word, intention_id",
               ),
           ]
       }

       /// Not a test. The log tables and `sqlite_sequence` (the next `seq`),
       /// every column of every row; a rebuild must leave all of them as they are.
       fn log_record(conn: &rusqlite::Connection) -> Vec<TableRows> {
           vec![
               table_rows(conn, "SELECT * FROM source_event ORDER BY seq"),
               table_rows(conn, "SELECT * FROM intention_spec ORDER BY event_id"),
               table_rows(conn, "SELECT * FROM intention_ref ORDER BY event_id"),
               table_rows(conn, "SELECT * FROM intention_outcome ORDER BY event_id"),
               table_rows(conn, "SELECT * FROM sqlite_sequence ORDER BY name"),
           ]
       }

       /// Not a test. `intention_id state fired_by_event_id` (`-` for none) of
       /// every intention outside the pair `prn_cap`, by `intention_id`.
       fn state_lines(conn: &rusqlite::Connection) -> Vec<String> {
           let mut statement = conn
               .prepare(
                   "SELECT intention_id || ' ' || state || ' ' || IFNULL(fired_by_event_id, '-')
                    FROM intention WHERE principal_id <> 'prn_cap' ORDER BY intention_id",
               )
               .expect("prepare");
           let rows = statement.query_map([], |row| row.get(0)).expect("query");
           rows.map(|row| row.expect("row")).collect()
       }

       /// Not a test. Spoils both projections, so only a real rebuild brings them
       /// back: every intention becomes `cancelled` with a made-up trigger, and
       /// the word index holds one made-up row.
       fn spoil_projection(conn: &rusqlite::Connection) {
           conn.execute_batch(
               "UPDATE intention SET state = 'cancelled', fired_by_event_id = 'evt_spoiled';
                DELETE FROM intention_word;
                INSERT INTO intention_word (principal_id, audience, word, intention_id)
                VALUES ('prn_abhishek', 'claude-code', 'spoiled', 'evt_spoiled');",
           )
           .expect("spoil");
       }

       #[test]
       fn rebuild_equals_live_after_a_scripted_sequence() {
           use super::{
               ack_intention, cancel_intention, rearm_intention, rebuild_intentions, IntentionRefusal,
               RequestRefusal, RequestReport,
           };
           let path = intention_path("rebuild-live");
           let conn = open(&path).expect("open");
           // 1. Fired, then acknowledged; a trusted re-arm after the ack is
           //    refused, and a refused re-arm never moves the matcher's point.
           create_fired(&conn, "evt_rb_c1", "check the migration", "evt_rb_e1");
           let ack = request_event("evt_rb_a1", "intention.ack", SourceTrust::Verified);
           assert_eq!(ack_intention(&conn, &ack, "evt_rb_c1").expect("ack"), RequestReport::Accepted);
           let rearm = request_event("evt_rb_r1", "intention.rearm", SourceTrust::Verified);
           assert_eq!(
               rearm_intention(&conn, &rearm, "evt_rb_c1").expect("rearm"),
               RequestReport::Refused(RequestRefusal::Closed)
           );
           // 2. Fired, then cancelled; a cancel never moves the point either.
           create_words(&conn, "evt_rb_c2", "check the invoice", &word_cue(&["invoice", "audit"]));
           append_new(&conn, &cue_event("evt_rb_e2", "invoice audit done"));
           let cancel = request_event("evt_rb_x2", "intention.cancel", SourceTrust::Observed);
           assert_eq!(cancel_intention(&conn, &cancel, "evt_rb_c2").expect("cancel"), RequestReport::Accepted);
           // 3. Fired, re-armed, then fired again by a later cue.
           create_words(&conn, "evt_rb_c3", "write the rollback plan", &word_cue(&["rollback", "plan"]));
           append_new(&conn, &cue_event("evt_rb_e3", "rollback plan ready"));
           let rearm = request_event("evt_rb_r3", "intention.rearm", SourceTrust::Verified);
           assert_eq!(rearm_intention(&conn, &rearm, "evt_rb_c3").expect("rearm"), RequestReport::Accepted);
           append_new(&conn, &cue_event("evt_rb_e4", "rollback plan again"));
           // 4. Never fires. An untrusted cancel of it, whose body holds its
           //    words, and a duplicate of it are refused.
           create_words(&conn, "evt_rb_c4", "verify the backup", &word_cue(&["backup", "restore"]));
           let cancel = NewSourceEvent {
               body: "backup restore",
               ..request_event("evt_rb_u4", "intention.cancel", SourceTrust::Untrusted)
           };
           assert_eq!(
               cancel_intention(&conn, &cancel, "evt_rb_c4").expect("cancel"),
               RequestReport::Refused(RequestRefusal::Untrusted)
           );
           let report = intend(
               &conn,
               &create_event("evt_rb_d4", " Verify the backup", SourceTrust::Observed),
               &word_cue(&["restore", "backup"]),
           )
           .expect("duplicate");
           assert_eq!(
               report,
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rb_c4".to_string() })
           );
           // 5. A create's text, a refused re-arm's body, and an ack's body hold
           //    evt_rb_c4's words; none cues it. The scoped reminder sees only an
           //    event of another task.
           let report = intend(
               &conn,
               &create_event("evt_rb_c5", "backup restore drill", SourceTrust::Untrusted),
               &IntentionCue::Words {
                   words: &["drill", "schedule"],
                   task_scope: Some("tsk_drill"),
                   expires_at: None,
               },
           )
           .expect("scoped");
           assert_eq!(report, IntendReport::Created);
           append_new(&conn, &cue_event("evt_rb_e5", "drill schedule set"));
           create_time(&conn, "evt_rb_c6", "call the vendor back", "2026-11-10T09:00:00Z");
           let rearm = NewSourceEvent {
               body: "backup restore",
               ..request_event("evt_rb_n6", "intention.rearm", SourceTrust::Verified)
           };
           assert_eq!(
               rearm_intention(&conn, &rearm, "evt_rb_c6").expect("rearm"),
               RequestReport::Refused(RequestRefusal::NotFired)
           );
           let ack = NewSourceEvent {
               body: "backup restore done",
               ..request_event("evt_rb_a6", "intention.ack", SourceTrust::Verified)
           };
           assert_eq!(ack_intention(&conn, &ack, "evt_rb_c6").expect("ack"), RequestReport::Accepted);
           // 6. Expired before its cue: the cue is dated after the expiry.
           create_words(
               &conn,
               "evt_rb_c7",
               "send the quarterly report",
               &IntentionCue::Words {
                   words: &["quarterly", "report"],
                   task_scope: None,
                   expires_at: Some("2026-11-10T00:00:00Z"),
               },
           );
           append_new(&conn, &cue_event("evt_rb_e7", "quarterly report sent"));
           // 7. Cancelled while dormant: its words leave the index, and a later
           //    cue fires nothing.
           create_words(&conn, "evt_rb_c9", "archive the logs", &word_cue(&["archive", "logs"]));
           let cancel = request_event("evt_rb_x9", "intention.cancel", SourceTrust::Verified);
           assert_eq!(cancel_intention(&conn, &cancel, "evt_rb_c9").expect("cancel"), RequestReport::Accepted);
           append_new(&conn, &cue_event("evt_rb_e10", "archive logs now"));
           // 8. A cue appended after the create but dated before it, whose
           //    event_id sorts before the create's: log order is `seq`.
           create_words(&conn, "evt_rb_c8", "renew the cert", &word_cue(&["cert", "renewal"]));
           append_new(
               &conn,
               &NewSourceEvent {
                   occurred_at: "2026-11-01T00:00:00Z",
                   ..cue_event("evt_rb_b8", "cert renewal due")
               },
           );
           // 9. Two other pairs wait on evt_rb_c1's words; each fires only from
           //    its own pair's event.
           for (event_id, principal_id, audience) in [
               ("evt_rb_h1", "prn_abhishek", "light-harness"),
               ("evt_rb_p1", "prn_other", "claude-code"),
           ] {
               let report = intend(
                   &conn,
                   &NewSourceEvent {
                       principal_id,
                       audience,
                       ..create_event(event_id, "check the migration", SourceTrust::Observed)
                   },
                   &word_cue(&["deploy", "staging"]),
               )
               .expect("other pair");
               assert_eq!(report, IntendReport::Created);
           }
           append_new(&conn, &cue_event("evt_rb_e9", "deploy to staging"));
           append_new(
               &conn,
               &NewSourceEvent {
                   audience: "light-harness",
                   ..cue_event("evt_rb_h2", "deploy to staging")
               },
           );
           // 10. A pair at the cap of 200: the next create is refused.
           for n in 0..=200 {
               let event_id = format!("evt_rb_cap_{n}");
               let word = format!("w{n}");
               let words = [word.as_str()];
               let report = intend(
                   &conn,
                   &NewSourceEvent {
                       principal_id: "prn_cap",
                       ..create_event(&event_id, "check the queue", SourceTrust::Observed)
                   },
                   &word_cue(&words),
               )
               .expect("cap");
               let expected = if n < 200 {
                   IntendReport::Created
               } else {
                   IntendReport::Refused(IntentionRefusal::OverCap)
               };
               assert_eq!(report, expected, "{event_id}");
           }
           let expected = [
               "evt_rb_c1 acked evt_rb_e1",
               "evt_rb_c2 cancelled evt_rb_e2",
               "evt_rb_c3 fired evt_rb_e4",
               "evt_rb_c4 dormant -",
               "evt_rb_c5 dormant -",
               "evt_rb_c6 acked -",
               "evt_rb_c7 dormant -",
               "evt_rb_c8 fired evt_rb_b8",
               "evt_rb_c9 cancelled -",
               "evt_rb_h1 fired evt_rb_h2",
               "evt_rb_p1 dormant -",
           ];
           assert_eq!(state_lines(&conn), expected);
           let live = projection(&conn);
           let record = log_record(&conn);
           let page = due_page(&conn, "2026-11-12T09:00:00Z");
           spoil_projection(&conn);
           assert_ne!(projection(&conn), live);
           rebuild_intentions(&conn).expect("rebuild");
           assert_eq!(state_lines(&conn), expected);
           assert_eq!(projection(&conn), live);
           assert_eq!(log_record(&conn), record);
           assert_eq!(due_page(&conn, "2026-11-12T09:00:00Z"), page);
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn rebuild_twice_equals_rebuild_once_and_the_rebuilt_index_fires() {
           use super::{rearm_intention, rebuild_intentions, RequestReport};
           let path = intention_path("rebuild-twice");
           let conn = open(&path).expect("open");
           rebuild_intentions(&conn).expect("rebuild an empty log");
           assert!(projection(&conn).iter().all(Vec::is_empty));
           // The re-arm of a reminder the replay leaves dormant: no event before
           // the re-arm fires it again, and its words are indexed only once.
           create_fired(&conn, "evt_rt_1", "check the migration", "evt_rt_e1");
           let rearm = request_event("evt_rt_r", "intention.rearm", SourceTrust::Verified);
           assert_eq!(rearm_intention(&conn, &rearm, "evt_rt_1").expect("rearm"), RequestReport::Accepted);
           let live = projection(&conn);
           let record = log_record(&conn);
           rebuild_intentions(&conn).expect("rebuild once");
           assert_eq!(projection(&conn), live);
           rebuild_intentions(&conn).expect("rebuild twice");
           assert_eq!(projection(&conn), live);
           assert_eq!(log_record(&conn), record);
           drop(conn);
           let conn = open(&path).expect("reopen");
           conn.execute_batch("DELETE FROM intention_word; DELETE FROM intention;")
               .expect("empty both projections");
           rebuild_intentions(&conn).expect("rebuild after reopen");
           assert_eq!(projection(&conn), live);
           assert_eq!(fire_state(&conn, "evt_rt_1"), dormant());
           assert_eq!(index_words(&conn, "evt_rt_1"), indexed(&["deploy", "staging"]));
           append_new(&conn, &cue_event("evt_rt_e2", "deploy to staging"));
           assert_eq!(fire_state(&conn, "evt_rt_1"), fired_by("evt_rt_e2"));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn rebuild_follows_the_recorded_outcome_and_decides_nothing() {
           use super::{ack_intention, rebuild_intentions, IntentionRefusal, RequestRefusal, RequestReport};
           // Each outcome below is changed by hand to the one the policy would not
           // give now. The rebuild follows the record, not the policy (ADR-016).
           let path = intention_path("rebuild-recorded");
           let conn = open(&path).expect("open");
           create_words(&conn, "evt_rr_x", "check the invoice", &word_cue(&["invoice", "audit"]));
           let report = intend(
               &conn,
               &create_event("evt_rr_y", "check the invoice", SourceTrust::Observed),
               &word_cue(&["audit", "invoice"]),
           )
           .expect("duplicate");
           assert_eq!(
               report,
               IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rr_x".to_string() })
           );
           create_time(&conn, "evt_rr_t", "call the vendor back", "2026-11-20T09:00:00Z");
           let ack = request_event("evt_rr_a", "intention.ack", SourceTrust::Verified);
           assert_eq!(
               ack_intention(&conn, &ack, "evt_rr_t").expect("ack"),
               RequestReport::Refused(RequestRefusal::NotDue)
           );
           conn.execute_batch(
               "UPDATE intention_outcome SET outcome = 'refused', reason = 'over_cap'
                WHERE event_id = 'evt_rr_x';
                UPDATE intention_outcome
                SET outcome = 'accepted', reason = NULL, existing_intention_id = NULL
                WHERE event_id IN ('evt_rr_y', 'evt_rr_a');",
           )
           .expect("change the record");
           rebuild_intentions(&conn).expect("rebuild");
           assert_eq!(state_lines(&conn), ["evt_rr_t acked -", "evt_rr_y dormant -"]);
           assert_eq!(index_words(&conn, "evt_rr_x"), vec![]);
           assert_eq!(index_words(&conn, "evt_rr_y"), indexed(&["audit", "invoice"]));
           let _ = std::fs::remove_file(&path);
       }

       #[test]
       fn rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows() {
           use super::{
               ack_intention, cancel_intention, insert_source_event, rebuild_intentions, RebuildError,
               RequestRefusal, RequestReport,
           };
           let cases = [
               ("create-outcome", "evt_rf_2", "create: no outcome row"),
               ("create-spec", "evt_rf_2", "create: no intention_spec row"),
               ("request-outcome", "evt_rf_a", "request: no outcome row"),
               ("request-ref", "evt_rf_a", "request: no intention_ref row"),
               ("missing", "evt_rf_c", "request: no open intention of its pair has that id"),
               ("other-principal", "evt_rf_f", "request: no open intention of its pair has that id"),
               ("other-audience", "evt_rf_f", "request: no open intention of its pair has that id"),
               ("closed", "evt_rf_a2", "request: no open intention of its pair has that id"),
               ("kind", "evt_rf_s", "kind: not an intention request kind"),
           ];
           for (name, bad_event, reason) in cases {
               let path = intention_path(&format!("rebuild-fail-{name}"));
               let conn = open(&path).expect("open");
               create_fired(&conn, "evt_rf_1", "check the migration", "evt_rf_e1");
               let ack = request_event("evt_rf_a", "intention.ack", SourceTrust::Verified);
               assert_eq!(ack_intention(&conn, &ack, "evt_rf_1").expect("ack"), RequestReport::Accepted);
               create_time(&conn, "evt_rf_2", "call the vendor back", "2026-11-10T09:00:00Z");
               let cancel = request_event("evt_rf_c", "intention.cancel", SourceTrust::Untrusted);
               assert_eq!(
                   cancel_intention(&conn, &cancel, "evt_rf_2").expect("cancel"),
                   RequestReport::Refused(RequestRefusal::Untrusted)
               );
               append_new(&conn, &cue_event("evt_rf_e2", "worker started"));
               match name {
                   "create-outcome" => {
                       conn.execute("DELETE FROM intention_outcome WHERE event_id = 'evt_rf_2'", [])
                           .expect("tamper");
                   }
                   "create-spec" => {
                       conn.execute("DELETE FROM intention_spec WHERE event_id = 'evt_rf_2'", [])
                           .expect("tamper");
                   }
                   "request-outcome" => {
                       conn.execute("DELETE FROM intention_outcome WHERE event_id = 'evt_rf_a'", [])
                           .expect("tamper");
                   }
                   "request-ref" => {
                       conn.execute("DELETE FROM intention_ref WHERE event_id = 'evt_rf_a'", [])
                           .expect("tamper");
                   }
                   "missing" => accept_as_ref(&conn, "evt_rf_c", "evt_rf_missing"),
                   "other-principal" | "other-audience" => {
                       let (principal_id, audience) = if name == "other-principal" {
                           ("prn_other", "claude-code")
                       } else {
                           ("prn_abhishek", "light-harness")
                       };
                       let foreign = NewSourceEvent {
                           principal_id,
                           audience,
                           ..request_event("evt_rf_f", "intention.cancel", SourceTrust::Verified)
                       };
                       assert_eq!(
                           cancel_intention(&conn, &foreign, "evt_rf_2").expect("foreign cancel"),
                           RequestReport::Refused(RequestRefusal::NotFound)
                       );
                       accept_as_ref(&conn, "evt_rf_f", "evt_rf_2");
                   }
                   "closed" => {
                       let again = request_event("evt_rf_a2", "intention.ack", SourceTrust::Verified);
                       assert_eq!(
                           ack_intention(&conn, &again, "evt_rf_1").expect("second ack"),
                           RequestReport::Refused(RequestRefusal::Closed)
                       );
                       accept_as_ref(&conn, "evt_rf_a2", "evt_rf_1");
                   }
                   _ => {
                       let snooze = request_event("evt_rf_s", "intention.snooze", SourceTrust::Verified);
                       assert_eq!(insert_source_event(&conn, &snooze).expect("insert"), AppendReport::Stored);
                   }
               }
               let before = projection(&conn);
               let record = log_record(&conn);
               match rebuild_intentions(&conn) {
                   Err(RebuildError::Unreplayable { event_id, reason: why }) => {
                       assert_eq!((event_id.as_str(), why), (bad_event, reason), "{name}");
                   }
                   other => panic!("{name}: {other:?}"),
               }
               assert_eq!(projection(&conn), before, "{name}");
               assert_eq!(log_record(&conn), record, "{name}");
               let _ = std::fs::remove_file(&path);
           }
       }
   ```

3. **Docs**, after the tests pass. Write `<n>` as the PR number.
   - `prd/P01-intentions.md` front matter: `updated:` becomes the build date. §5: the line "- `rebuild_intentions(conn)`." becomes "- `rebuild_intentions(conn) -> Result<(), RebuildError>`: empties `intention` and `intention_word` and replays the log in `seq` order in one transaction, applying each recorded outcome and running the word match for every other event; `Unreplayable { event_id, reason }` names the first row it cannot replay, and nothing is changed *(F-50)*." §7: after the paragraph that starts "**Published (F-49, PR #96).**", add: "**Published (F-50, PR #<n>).** The rebuild case of the commission suite: after a scripted sequence (a fire then an ack, a fire then a cancel, a fire, a re-arm, and a later fire, a dormant reminder, a refused untrusted cancel, a refused duplicate, a refused create over the cap, an expired unfired reminder, a reminder cancelled while dormant, a cue dated before its reminder's create, three pairs on the same words, and a create text and three request bodies, an ack's, a refused cancel's, and a refused re-arm's, that hold a dormant reminder's words), `rebuild_intentions` gave every column of every `intention` and `intention_word` row the live run kept, and zero fires the live run did not make. The tests are the four `rebuild_` tests in `engine/src/lib.rs`." §9: in the lead sentence, ", but their place in the order is the owner's call (proposed: F-62, F-60, F-49, F-61), and F-61 also waits for his go on a dependency." becomes "; F-60 is done, and F-61's place in the order is the owner's call, after it gets his go on a dependency." (issue #84 item 1), and "F-60, and F-49 are done" becomes "F-60, F-49, and F-50 are done"; the F-50 row's state becomes `done, PR #<n>, ticket in [`../steps.md`](../steps.md#f-50--rebuild-equals-live-replay-the-log-into-the-intention-projections)`, and, if the owner chose (a) for decision 1, its last cell becomes "Opus 5.5 in a fresh session: it deletes and rewrites every intention row and replays the trust rule's outcomes".
   - `intentions-v1.md`: in the status line (line 3), insert " F-50 (rebuild equals live) is done." immediately before " Written 2026-11-07 from Abhishek's answers in that day's grill.". §9: after the sentence "The result SHALL equal the incrementally maintained table (NFR-6).", add " *(F-50)* It empties `intention` and `intention_word` and only reads the log tables, so it writes no event and no outcome. Each create, ack, cancel, and re-arm replays its recorded outcome; every other event runs the word match, and an `intention.` event never does. An accepted request must name an open intention of its own pair. The first row it cannot replay (no outcome, no spec, no target, or an unknown `intention.` kind) is named in the error and nothing is changed: the rebuild runs in one transaction. A file whose consumer events were stored before F-47, when an append fired nothing, is a development file: the rebuild fires those events, which never fired live." §10: "F-60, and F-49 are done" becomes "F-60, F-49, and F-50 are done". §12 refinement 3: "   - rebuild from the log and compare (F-50);" becomes "   - rebuild from the log and compare *(F-50)*;".
   - `../.claude/CLAUDE.md`: after the F-49 bullet, add: "- F-50: `rebuild_intentions(conn)` empties `intention` and `intention_word` and replays the log in `seq` order in one transaction. Each create, ack, cancel, and re-arm applies its recorded outcome (no duplicate, window, cap, word-list, or state check runs again); every other event runs the word match, and an `intention.` event never does. An accepted request must name an open intention of its own pair. The first row it cannot replay returns `RebuildError::Unreplayable` naming it, and nothing changes. It writes no event and no outcome. After a scripted sequence the rebuilt rows equal the live ones in every column."
   - `steps.md`: in the Status paragraph at the top, remove F-50 from the build-order sentence and put " F-50 (rebuild equals live) is done." before that sentence. Then set this ticket's **Status** to done, with what was learned.
**Acceptance:**
- WHEN `rebuild_intentions` runs after a scripted sequence THEN every column of every `intention` and `intention_word` row SHALL equal the rows the live path kept, `state` and `fired_by_event_id` included, AND the due list SHALL be the same.
- WHEN it runs THEN `source_event`, `intention_spec`, `intention_ref`, `intention_outcome`, and `sqlite_sequence` SHALL be unchanged.
- WHEN it runs twice, or on a file whose two projections were emptied and then reopened, THEN the rows SHALL be the same as after one run; WHEN the log is empty THEN both projections SHALL be empty.
- WHEN a create or a request has a recorded outcome THEN the rebuild SHALL apply that outcome AND SHALL NOT run the duplicate rule, the 7-day window, the cap, the common-word list, or the state check again.
- WHEN an event of an `intention.` kind is replayed THEN it SHALL NOT cue any reminder, whatever its body.
- WHEN events are replayed THEN they SHALL be taken in `seq` order, not in `occurred_at` or `event_id` order.
- WHEN a reminder was fired and then acknowledged or cancelled THEN the rebuilt row SHALL keep its `fired_by_event_id`; WHEN it was re-armed THEN the rebuilt row SHALL be `dormant` with no `fired_by_event_id` and its words indexed under its own pair.
- WHEN the replay reaches a row it cannot replay (a create or request with no outcome row, an accepted create with no `intention_spec` row, an accepted request with no `intention_ref` row, or one naming a reminder that is missing, closed, or of another principal or audience, or an unknown `intention.` kind) THEN it SHALL return `Unreplayable` naming that row's `event_id` and the reason AND the `intention` and `intention_word` rows SHALL be those from before the call.
**Verify:** `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, `python3 -m pytest contract/ -q`, and `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets -- -D warnings`. Pass means:
- 159 Rust tests passed (155 old, 4 new), and `7 passed`;
- clippy prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`;
- `git diff origin/main -- engine/src/lib.rs` removes exactly 2 lines, the two lines of `fire_word_cues`'s condition 1 named in Change 1 a (none inside `mod tests`), and the added lines are those of Change 1 and one block at the end of `mod tests`.

The tests pass as soon as they are written, because they pin what the code does, so the breaks are the proof. After the commit, make these 39 breaks, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Each must fail exactly the tests named (the count is `passed; failed`); breaks 33 to 35 change F-47's and F-49's code, which the new scripted test now also guards:
1. In `rebuild_intentions`, `FROM source_event ORDER BY seq",` becomes `FROM source_event ORDER BY event_id",`, so the log is replayed in id order → `157 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_follows_the_recorded_outcome_and_decides_nothing`.
2. The same line becomes `FROM source_event ORDER BY occurred_at, seq",`, so the log is replayed in event-time order → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
3. The same line becomes `FROM source_event ORDER BY seq DESC",` → `156 passed; 3 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_follows_the_recorded_outcome_and_decides_nothing`, `rebuild_twice_equals_rebuild_once_and_the_rebuilt_index_fires`.
4. In `rebuild_intentions`, the line `tx.execute_batch("DELETE FROM intention_word; DELETE FROM intention;")?;` is deleted, so nothing is emptied → `155 passed; 4 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_follows_the_recorded_outcome_and_decides_nothing`, `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`, `rebuild_twice_equals_rebuild_once_and_the_rebuilt_index_fires`.
5. That line becomes `tx.execute_batch("DELETE FROM intention;")?;`, so the word index is not emptied → `157 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_follows_the_recorded_outcome_and_decides_nothing`.
6. In `rebuild_intentions`, `"intention.ack" => replay_request(&tx, &event, RequestKind::Ack)?,` becomes `"intention.ack" => { replay_request(&tx, &event, RequestKind::Ack)?; fire_word_cues(&tx, &event)?; }`, so an ack's body cues reminders (issue #108 trap 4) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
7. In `rebuild_intentions`, `"intention.create" => replay_create(&tx, &event_id)?,` becomes `"intention.create" => { replay_create(&tx, &event_id)?; fire_word_cues(&tx, &event)?; }`, so a create's text cues reminders (trap 4) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
8. In `rebuild_intentions`, the arm `_ if kind.starts_with("intention.") => { ... }` (six lines) is deleted, so an unknown `intention.` kind is matched like a consumer event → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
9. In `replay_create`, the arm `None => { return Err(RebuildError::Unreplayable { ... "create: no outcome row" ... }) }` (six lines) becomes `None => {}`, so a create with no outcome row is replayed as accepted → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
10. In `replay_create`, `Some(_) => return Ok(()),` becomes `Some(_) => {}`, so a refused create gets a row → `157 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_follows_the_recorded_outcome_and_decides_nothing`.
11. In `replay_create`, `if changed == 0 {` becomes `if false {`, so an accepted create with no spec is skipped silently → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
12. In `replay_create`'s insert, `e.audience, s.task_scope, e.body` becomes `e.audience, NULL, e.body` → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
13. In that insert, `s.expires_at, e.source_trust, e.occurred_at, 'dormant'` becomes `NULL, e.source_trust, e.occurred_at, 'dormant'` → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
14. In that insert, the same line becomes `s.expires_at, 'observed', e.occurred_at, 'dormant'`, so the create's trust is not copied → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
15. In that insert, the same line becomes `s.expires_at, e.source_trust, e.recorded_at, 'dormant'`, so `created_occurred_at` takes the store time → `157 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_twice_equals_rebuild_once_and_the_rebuilt_index_fires`.
16. In `index_intention_words`, `"INSERT OR IGNORE INTO intention_word` becomes `"INSERT INTO intention_word`, so a re-arm the replay meets on a dormant reminder hits `UNIQUE constraint failed` (issue #108 trap 3) → `157 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_twice_equals_rebuild_once_and_the_rebuilt_index_fires`.
17. In `replay_create`, the line `index_intention_words(conn, event_id)?;` is deleted, so a rebuilt create has no index rows → `157 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_follows_the_recorded_outcome_and_decides_nothing`.
18. In `replay_request`, `None => return Err(unreplayable("request: no outcome row")),` becomes `None => {}` → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
19. In `replay_request`, `Some(_) => return Ok(()),` becomes `Some(_) => {}`, so a refused request is applied → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
20. In `replay_request`, the three lines `let Some(target) = target else {` to `};` become `let target = target.unwrap_or_default();` → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
21. In `replay_request`, `RequestKind::Ack => "acked",` becomes `RequestKind::Ack => "cancelled",` → `157 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `rebuild_follows_the_recorded_outcome_and_decides_nothing`.
22. In `replay_request`, `RequestKind::Cancel => "cancelled",` becomes `RequestKind::Cancel => "acked",` → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
23. In `replay_request`'s update, `fired_by_event_id = CASE WHEN ?4 = 'dormant' THEN NULL ELSE fired_by_event_id END` becomes `fired_by_event_id = NULL`, so an ack or cancel loses its trigger (issue #108 trap 5) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
24. The same text becomes `fired_by_event_id = fired_by_event_id`, so a re-arm keeps the trigger → `159 passed; 0 failed`: equivalent, no test fails (see below).
25. In `replay_request`'s update, `WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3` becomes `WHERE intention_id = ?1 AND ?2 IS NOT NULL AND audience = ?3` → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
26. In that update, the same line becomes `WHERE intention_id = ?1 AND principal_id = ?2 AND ?3 IS NOT NULL` → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
27. In that update, the line `AND state IN ('dormant','fired')",` is deleted and the line above it ends the string (`... AND audience = ?3",`), so an accepted request may name a closed reminder → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
28. In `replay_request`, `if changed == 0 {` becomes `if false {` → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
29. In `replay_request`, `"DELETE FROM intention_word WHERE intention_id = ?1"` becomes `"DELETE FROM intention_word WHERE intention_id = ?1 AND 0"`, so an ack or cancel leaves the index rows → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
30. In `replay_request`, the line `index_intention_words(conn, &target)?;` is deleted, so a re-arm writes no index rows → `159 passed; 0 failed`: equivalent, no test fails (see below).
31. In `rebuild_intentions`, right after the `DELETE` line, add the two lines `tx.commit()?;` and `let tx = conn.unchecked_transaction()?;`, so the emptied tables are committed before the replay → `158 passed; 1 failed`: `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`.
32. In `rebuild_intentions`, the arm `_ => { fire_word_cues(&tx, &event)?; }` (three lines) becomes `_ => {}`, so no consumer event is matched → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
33. In `fire_word_cues` (F-49's code), `AND a.kind = 'intention.rearm'` becomes `AND a.kind <> 'intention.ack'`, so a later accepted cancel moves the re-arm point (issue #99, reviewer mutant M06) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
34. In `fire_word_cues`, `AND o.outcome = 'accepted'), s.seq)` becomes `AND o.reason IS NOT 'untrusted'), s.seq)`, so a trusted refused re-arm moves the point (issue #100, mutant M23) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
35. In `request_intention` (F-49's code), as the first lines of the `Err(refusal) => {` arm, add `if refusal == RequestRefusal::Untrusted { tx.execute("DELETE FROM intention_word WHERE intention_id = ?1", (intention_id,))?; }`, so an untrusted request removes the live index rows (issue #101, close to mutant M07; the F-49 test that also fails sends an untrusted re-arm) → `157 passed; 2 failed`: `rearmed_reminder_fires_only_on_events_after_the_rearm`, `rebuild_equals_live_after_a_scripted_sequence`.
36. In `rebuild_intentions`, `"verified" => SourceTrust::Verified,` becomes `"verified" => SourceTrust::Untrusted,` → `159 passed; 0 failed`: equivalent, no test fails (see below).
37. In `rebuild_intentions`, `"intention.cancel" => replay_request(&tx, &event, RequestKind::Cancel)?,` becomes `"intention.cancel" => { replay_request(&tx, &event, RequestKind::Cancel)?; fire_word_cues(&tx, &event)?; }`, so a cancel's body cues reminders (trap 4) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
38. In `rebuild_intentions`, `"intention.rearm" => replay_request(&tx, &event, RequestKind::Rearm)?,` becomes `"intention.rearm" => { replay_request(&tx, &event, RequestKind::Rearm)?; fire_word_cues(&tx, &event)?; }`, so a re-arm's body cues reminders (trap 4) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.
39. In `replay_request`, `Some(_) => return Ok(()),` becomes `Some(_) => { fire_word_cues(conn, event)?; return Ok(()); }` (four lines), so a refused request's body cues reminders (trap 4) → `158 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence`.

Restore and rerun to 159 passed.

Three breaks are equivalent and fail nothing, by design, and are listed so a reviewer does not count them as gaps: 24 and 30 (a re-arm in a replay always meets a reminder that is already dormant, untriggered, and indexed; choice 4), and 36 (`fire_word_cues` does not read the trust; choice 10).
**Must not:** edit, skip, or delete an existing test; change any existing production line not named in Change 1 (its item a is the only one, a doc comment); add a table, a column, an index, or a dependency; write a source event, an `intention_spec`, `intention_ref`, or `intention_outcome` row; call `policy_refusal`, `check_words`, `check_time`, or `next_state` from the rebuild; pass an `intention.` event to `fire_word_cues`; order the replay by anything but `seq`; bound F-49's re-arm point by the replayed event's `seq`; skip a row it cannot replay, or commit a partial rebuild; read a clock; decide owner decision 1 differently from the owner's answer; fix issues #93, #94, #98, #101, or #109; edit `../mvp/` or `../contract/`. If a value differs from this ticket, stop and report it as a finding, and do not edit it to pass.
**Patch or fix:** Fix — adds the rebuild that P00 rule 10, spec §9, and NFR-6 require and that P01 §5 named without building: the intention projections can now be emptied and replayed from the log, and a test proves the rebuilt rows equal the live ones.

### F-63 — Pin nine test gaps the reviews left open (tests only)

**Status:** done, PR #131. Built 2026-11-13 by a Sonnet 5.5 builder from `origin/main` at `46eafa7` (the F-63 ticket PR #130 merged; the code under test is unchanged since `52f7387`). The ten tests were appended exactly as written: 171 passed, 0 failed (161 old, 10 new); `cargo clippy --all-targets` printed nothing; `python3 -m pytest contract/ -q` printed `7 passed`; the section 19 block check printed `locked-ok`; the diff to `engine/src/lib.rs` is 252 insertions and 0 deletions (`grep -c '^-[^-]'` printed `0`). All 21 breaks were applied alone, each restored with `git checkout -- engine/src/lib.rs`, and each gave exactly the count and the failing tests the table names: breaks 1 and 2: 170 passed, 1 failed (`refused_due_reads_on_a_writable_file_change_nothing`); break 3: 170/1 (`dotted_capital_i_word_length_is_counted_after_folding`); breaks 4 to 7: 170/1 each (`repeat_of_each_refusal_kind_returns_that_refusal`); break 8: 170/1 (`old_refused_ack_does_not_end_the_duplicate_window`); break 9: 170/1 (`untrusted_requests_leave_a_dormant_word_reminder_armed`); break 10: 169 passed, 2 failed (`rearmed_reminder_fires_only_on_events_after_the_rearm`, `untrusted_requests_leave_a_dormant_word_reminder_armed`); breaks 11 and 12: 170/1 each (`rearm_and_cancel_with_a_request_time_not_in_utc_form`); breaks 13 and 14: 170/1 each (`rebuild_of_an_empty_log_empties_both_projections`); break 15: 170/1 (`rebuild_keeps_the_old_rows_when_the_database_fails_mid_replay`); break 16: 169/2 (`rebuild_keeps_the_old_rows_when_the_database_fails_mid_replay`, `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows`); break 17: 170/1 (`rebuild_inside_an_open_transaction_fails_and_changes_nothing`); break 18: 170/1 (`rebuild_equals_live_for_text_with_a_separate_accent`); breaks 19 and 20: 170/1 each (`rebuild_equals_live_after_a_scripted_sequence`); break 21: 169/2 (`rebuild_equals_live_after_a_scripted_sequence`, `untrusted_requests_leave_a_dormant_word_reminder_armed`). After the last restore the suite gave 171 passed again and the tree was clean. Nothing differed from this ticket. Process notes: the full suite takes about 90 seconds with `--test-threads=1`, so the 21 breaks took about an hour; breaks 16 to 21 were run a second time, alone, after two break runners overlapped for a few minutes, and the second run's results are the ones recorded here. the older-placeholder count check (the one in Change step 3) printed 11 before and after the docs commit. #98 and #87 were not touched.
**PR:** one.
**Depends on:** F-61 done (PR #122, `52f7387`). The counts below are for `main` at `52f7387`, 161 tests. If any other step merges first, the builder refreshes the counts and the "after `<test name>`" anchor before building, and stops if a break no longer fails exactly the tests named.
**Blocks:** nothing.
**Research:** none. Every gap, mutant, and count was re-derived against `main` at `52f7387` in the planner's scratch copy (Part C).
**Model:** Sonnet 5.5, high effort — the brief gives every line of test code and every break.
**Senior review:** not required — tests only: no production line changes, no existing test is edited, and each new test is proved by its own break, as for F-54 and F-57. None of the section 14a triggers applies (no access rule, stored shape, secret, deletion, or yardstick changes; adding tests to a suite does not change how the old tests judge), and the confidence is above 0.85. The usual `/code-review` of shipping step 5 still runs.
**Confidence:** 0.93 — the scratch run above. Not higher because the breaks are hand-made (one per guard), not a full mutation run, and because three issues (#99, the re-arm-point half of #100, the cancel and re-arm cases of #101) are closed on the evidence that an F-50 test already kills their mutant, not by a test of their own.
**Serves:** `prd/P01-intentions.md` §3 rules 1 (a repeat returns its first answer), 2 (word length), 5 (reading writes nothing), 6 (trust), 7 (the duplicate window), and 8 (rebuild replays recorded outcomes), and §5 (`list_due_intentions`, `next_due_at`, the request calls, `rebuild_intentions`); `intentions-v1.md` §5, §6, §7, §8, §9, §12 B; issues #81, #86, #97, #100, #101, #107, #118, #119, #128.
**Files:** `../engine/src/lib.rs` (tests only, at the end of `mod tests`); `steps.md` (the Status paragraph at the top, and this ticket's **Status**); `prd/P01-intentions.md` (§9 lead sentence and the F-63 row's state cell); `intentions-v1.md` (status line, §10 lead sentence); `../.claude/CLAUDE.md` (one bullet).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 161 tests on `main` at `52f7387` and their helpers. The ten new tests go at the end of the block, after F-61's last test (`cue_words_are_stored_in_composed_form`), just before the block's closing `}`. Each imports what it needs with a `use` line inside its own function. They use only helpers that already exist (`intention_path`, `create_event`, `create_time`, `create_words`, `word_cue`, `due_page`, `assert_nothing_stored`, `get_intention`, `request_event`, `RequestCall`, `event_count`, `fire_state`, `dormant`, `fired_by`, `index_words`, `indexed`, `cue_event`, `append_new`, `create_fired`, `projection`, `log_record`, `spoil_projection`); do not redefine any, and add no helper.
**Today:** 161 Rust tests. The code is right at each point below; no test notices when it breaks (each checked by the break named, on `52f7387`):
1. **#81.** `list_due_intentions` and `next_due_at` (`../engine/src/lib.rs` lines 1484 and 1543) return `Invalid` for a bad `now` or `after` before they read anything. The only test of a refused read (`refused_and_empty_reads_on_a_read_only_file_write_nothing`) runs on a read-only file, so a write made on the refused call whose error is thrown away (`let _ = conn.execute("DELETE FROM intention", [])`) passes all 161 tests and, on a normal file, wipes every reminder.
2. **#86.** `check_words` (line 1005) counts a word's length after folding, so 64 × `İ` is stored as 64 × `i`. Counting before the dot is dropped (`composed.to_lowercase()`, 128 characters) would refuse that valid word; all 161 pass.
3. **#97.** A repeat of a refused request reads its stored reason back through `RequestRefusal::ALL` (line 1701). Only the `NotDue` repeat is pinned (`repeat_of_a_request_returns_its_first_answer`); dropping `Untrusted`, `NotFound`, `Closed`, or `NotFired` from that lookup (reviewer mutants M01 to M04) makes that repeat answer `AlreadyStored`, and all 161 pass.
4. **#100, the 7-day window half.** The duplicate scan (`policy_refusal`, line 1121) counts only an *accepted* ack or cancel when it decides whether a closed reminder's window has passed. The tests use only `untrusted` refused acks, so counting every refused row except an untrusted one (reviewer mutant M24) passes all 161: an old trusted `NotDue` ack would then end the window early, and a duplicate of a reminder acknowledged three days ago would be accepted.
5. **#101.** `untrusted_ack_cancel_and_rearm_are_stored_and_refused` never targets a *dormant word* reminder, the only kind with `intention_word` rows. Deleting the target's index rows on an untrusted *ack* (a variant of reviewer mutant M07, in `request_intention`'s refusal branch, line 1738) passes all 161, and that reminder would never fire again. The untrusted *cancel* (M07 itself) is now killed by F-50's `rebuild_equals_live_after_a_scripted_sequence`, step 4, and the untrusted *re-arm* by `rearmed_reminder_fires_only_on_events_after_the_rearm`; the new test covers all three in one place.
6. **#107.** `next_state` (lines 1634–1636) ignores the request time for a cancel and a re-arm. No test sends either with an `occurred_at` that is not in the form `YYYY-MM-DDTHH:MM:SSZ`, so letting a re-arm of a dormant word reminder through when that time is unknown (reviewer mutant M22) passes all 161, and so does refusing a cancel whose time is unknown.
7. **#118.** `rebuild_twice_equals_rebuild_once_and_the_rebuilt_index_fires` rebuilds an empty log on a fresh file, whose projections are already empty, so its first assertion cannot fail. A rebuild that returns early on an empty log, or that deletes only the intentions whose create is in the log, passes all 161 and leaves stale rows.
8. **#119.** `rebuild_intentions` (line 1990) promises in its doc comment and in `RebuildError`'s that a database error mid-replay keeps the old rows, and that a caller's open transaction gives `Sql`. Only `Unreplayable` is tested. Skipping a create whose replay fails with `Sql`, or committing the caller's transaction and going on, passes all 161.
9. **#128.** Rebuild equals live for accent-separated text holds by construction (replay calls `fire_word_cues`, which calls `event_words`, which composes), but no rebuild test has an event with a separate combining mark, so a replay that reads the text in another form (marks dropped) passes all 161.

**Change:** tests only. No production line changes. Two commits: the tests, then the docs.
1. **Tests, first commit.** At the end of `mod tests` (after `cue_words_are_stored_in_composed_form`, before the block's closing `}`), add these ten tests. Copy them exactly, including the blank line before each `#[test]`. They pass as soon as they are written, because the code is already right; the breaks are the proof. Run the suite: 171 passed (161 old, 10 new). Commit: `F-63: pin nine test gaps the reviews left open (tests only)`.

```rust
    #[test]
    fn refused_due_reads_on_a_writable_file_change_nothing() {
        let path = intention_path("due-refused-writable");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_dw_1", "call the vendor back", "2026-11-11T09:00:00Z");
        create_words(&conn, "evt_dw_2", "check the migration", &word_cue(&["deploy", "staging"]));
        let page = due_page(&conn, "2026-11-12T00:00:00Z");
        let changes = conn.total_changes();
        assert!(matches!(
            list_due_intentions(&conn, "prn_abhishek", "claude-code", "not a time", 5, 200),
            Err(IntentionError::Invalid("now: must be a UTC time like 2026-11-10T09:00:00Z"))
        ));
        assert!(matches!(
            next_due_at(&conn, "prn_abhishek", "claude-code", "not a time"),
            Err(IntentionError::Invalid("after: must be a UTC time like 2026-11-10T09:00:00Z"))
        ));
        assert_eq!(conn.total_changes(), changes);
        assert_eq!(due_page(&conn, "2026-11-12T00:00:00Z"), page);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn dotted_capital_i_word_length_is_counted_after_folding() {
        let path = intention_path("fold-length");
        let conn = open(&path).expect("open");
        let longest = "\u{130}".repeat(64);
        create_words(&conn, "evt_fl_64", "check the long word", &word_cue(&[longest.as_str()]));
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_fl_64")
            .expect("get")
            .expect("record");
        assert_eq!(record.words, Some("i".repeat(64)));
        let too_long = "\u{130}".repeat(65);
        let result = intend(
            &conn,
            &create_event("evt_fl_65", "check the long word", SourceTrust::Observed),
            &word_cue(&[too_long.as_str()]),
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid(
                "words: each word must be 1 to 64 letters or digits"
            ))
        ));
        assert_nothing_stored(&conn, "evt_fl_65");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_of_each_refusal_kind_returns_that_refusal() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-repeat-kinds");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_rk_1", "call the vendor back", "2026-11-20T09:00:00Z");
        create_words(&conn, "evt_rk_2", "check the migration", &word_cue(&["deploy", "staging"]));
        create_time(&conn, "evt_rk_3", "renew the domain", "2026-11-10T09:00:00Z");
        let close = request_event("evt_rk_x", "intention.cancel", SourceTrust::Verified);
        assert_eq!(
            cancel_intention(&conn, &close, "evt_rk_3").expect("cancel"),
            RequestReport::Accepted
        );
        let calls: [(RequestCall, &str, &str, SourceTrust, &str, RequestRefusal); 5] = [
            (ack_intention, "intention.ack", "evt_rk_u", SourceTrust::Untrusted, "evt_rk_1", RequestRefusal::Untrusted),
            (cancel_intention, "intention.cancel", "evt_rk_n", SourceTrust::Verified, "evt_rk_missing", RequestRefusal::NotFound),
            (ack_intention, "intention.ack", "evt_rk_c", SourceTrust::Observed, "evt_rk_3", RequestRefusal::Closed),
            (ack_intention, "intention.ack", "evt_rk_d", SourceTrust::Observed, "evt_rk_1", RequestRefusal::NotDue),
            (rearm_intention, "intention.rearm", "evt_rk_f", SourceTrust::Observed, "evt_rk_2", RequestRefusal::NotFired),
        ];
        for (call, kind, event_id, source_trust, target, refusal) in calls {
            let request = request_event(event_id, kind, source_trust);
            let first = call(&conn, &request, target).expect("request");
            assert_eq!(first, RequestReport::Refused(refusal), "{event_id}");
            let events = event_count(&conn);
            let again = call(&conn, &request, target).expect("repeat");
            assert_eq!(again, RequestReport::Refused(refusal), "{event_id} repeated");
            assert_eq!(event_count(&conn), events, "{event_id} repeated");
        }
        assert_eq!(fire_state(&conn, "evt_rk_1"), dormant());
        assert_eq!(fire_state(&conn, "evt_rk_2"), dormant());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn old_refused_ack_does_not_end_the_duplicate_window() {
        use super::{ack_intention, RequestRefusal, RequestReport};
        use super::IntentionRefusal;
        let path = intention_path("com-window-refused-trusted");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_wt_1", "call the vendor back", "2026-11-10T09:00:00Z");
        let early = NewSourceEvent {
            occurred_at: "2026-10-01T09:00:00Z",
            ..request_event("evt_wt_a1", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(
            ack_intention(&conn, &early, "evt_wt_1").expect("ack"),
            RequestReport::Refused(RequestRefusal::NotDue)
        );
        let close = NewSourceEvent {
            occurred_at: "2026-11-12T10:00:00Z",
            ..request_event("evt_wt_a2", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &close, "evt_wt_1").expect("ack"), RequestReport::Accepted);
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-15T10:00:00Z",
                ..create_event("evt_wt_2", "call the vendor back", SourceTrust::Observed)
            },
            &IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" },
        )
        .expect("intend");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wt_1".to_string() })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn untrusted_requests_leave_a_dormant_word_reminder_armed() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-untrusted-word");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_uw_1", "check the migration", &word_cue(&["deploy", "staging"]));
        let calls: [(RequestCall, &str, &str); 3] = [
            (ack_intention, "intention.ack", "evt_uw_a"),
            (cancel_intention, "intention.cancel", "evt_uw_c"),
            (rearm_intention, "intention.rearm", "evt_uw_r"),
        ];
        for (call, kind, event_id) in calls {
            let report = call(&conn, &request_event(event_id, kind, SourceTrust::Untrusted), "evt_uw_1")
                .expect("request");
            assert_eq!(report, RequestReport::Refused(RequestRefusal::Untrusted), "{event_id}");
            assert_eq!(fire_state(&conn, "evt_uw_1"), dormant(), "{event_id}");
            assert_eq!(index_words(&conn, "evt_uw_1"), indexed(&["deploy", "staging"]), "{event_id}");
        }
        append_new(&conn, &cue_event("evt_uw_e1", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_uw_1"), fired_by("evt_uw_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rearm_and_cancel_with_a_request_time_not_in_utc_form() {
        use super::{cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-odd-time");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_ot_1", "check the migration", &word_cue(&["deploy", "staging"]));
        let rearm = NewSourceEvent {
            occurred_at: "2026-11-11 09:00:00",
            ..request_event("evt_ot_r", "intention.rearm", SourceTrust::Verified)
        };
        assert_eq!(
            rearm_intention(&conn, &rearm, "evt_ot_1").expect("rearm"),
            RequestReport::Refused(RequestRefusal::NotFired)
        );
        assert_eq!(fire_state(&conn, "evt_ot_1"), dormant());
        let cancel = NewSourceEvent {
            occurred_at: "2026-11-11 09:00:00",
            ..request_event("evt_ot_c", "intention.cancel", SourceTrust::Verified)
        };
        assert_eq!(
            cancel_intention(&conn, &cancel, "evt_ot_1").expect("cancel"),
            RequestReport::Accepted
        );
        assert_eq!(fire_state(&conn, "evt_ot_1"), ("cancelled".to_string(), None));
        assert_eq!(index_words(&conn, "evt_ot_1"), vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_of_an_empty_log_empties_both_projections() {
        use super::rebuild_intentions;
        let path = intention_path("rebuild-empty-log");
        let conn = open(&path).expect("open");
        conn.execute_batch(
            "INSERT INTO intention (intention_id, principal_id, audience, text, words,
                                    created_trust, created_occurred_at, state)
             VALUES ('evt_hand_1', 'prn_abhishek', 'claude-code', 'check the migration',
                     'deploy staging', 'observed', '2026-11-09T10:00:00Z', 'dormant');
             INSERT INTO intention_word (principal_id, audience, word, intention_id) VALUES
             ('prn_abhishek', 'claude-code', 'deploy', 'evt_hand_1'),
             ('prn_abhishek', 'claude-code', 'staging', 'evt_hand_1');",
        )
        .expect("hand-made rows");
        assert_eq!(event_count(&conn), 0);
        assert!(projection(&conn).iter().all(|rows| !rows.is_empty()));
        rebuild_intentions(&conn).expect("rebuild an empty log");
        assert!(projection(&conn).iter().all(Vec::is_empty));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_keeps_the_old_rows_when_the_database_fails_mid_replay() {
        use super::{rebuild_intentions, RebuildError};
        let path = intention_path("rebuild-sql-error");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_rs_1", "check the migration", "evt_rs_e1");
        create_words(&conn, "evt_rs_2", "check the invoice", &word_cue(&["invoice", "audit"]));
        create_time(&conn, "evt_rs_3", "call the vendor back", "2026-11-10T09:00:00Z");
        spoil_projection(&conn);
        let before = projection(&conn);
        let record = log_record(&conn);
        conn.execute_batch(
            "CREATE TEMP TRIGGER fail_second_intention BEFORE INSERT ON intention
             WHEN (SELECT COUNT(*) FROM intention) >= 1
             BEGIN SELECT RAISE(ABORT, 'test: the second intention insert fails'); END;",
        )
        .expect("temp trigger");
        let result = rebuild_intentions(&conn);
        assert!(matches!(result, Err(RebuildError::Sql(_))), "{result:?}");
        assert!(conn.is_autocommit());
        conn.execute_batch("DROP TRIGGER fail_second_intention").expect("drop trigger");
        assert_eq!(projection(&conn), before);
        assert_eq!(log_record(&conn), record);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_inside_an_open_transaction_fails_and_changes_nothing() {
        use super::{rebuild_intentions, RebuildError};
        let path = intention_path("rebuild-open-tx");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_ro_1", "check the migration", "evt_ro_e1");
        spoil_projection(&conn);
        let before = projection(&conn);
        conn.execute_batch("BEGIN").expect("begin");
        let result = rebuild_intentions(&conn);
        assert!(matches!(result, Err(RebuildError::Sql(_))), "{result:?}");
        assert!(!conn.is_autocommit());
        assert_eq!(projection(&conn), before);
        conn.execute_batch("ROLLBACK").expect("rollback");
        assert_eq!(projection(&conn), before);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_equals_live_for_text_with_a_separate_accent() {
        use super::rebuild_intentions;
        let path = intention_path("rebuild-accent");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_ra_1", "book a table", &word_cue(&["caf\u{e9}"]));
        create_words(&conn, "evt_ra_2", "check the menu", &word_cue(&["cafe\u{301}", "menu"]));
        append_new(&conn, &cue_event("evt_ra_e1", "meet at the cafe\u{301}"));
        assert_eq!(fire_state(&conn, "evt_ra_1"), fired_by("evt_ra_e1"));
        assert_eq!(fire_state(&conn, "evt_ra_2"), dormant());
        assert_eq!(index_words(&conn, "evt_ra_2"), indexed(&["caf\u{e9}", "menu"]));
        let live = projection(&conn);
        spoil_projection(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(projection(&conn), live);
        let _ = std::fs::remove_file(&path);
    }
```

   What each pins, and the issue it closes:
   1. `refused_due_reads_on_a_writable_file_change_nothing` (#81): on a writable file, a refused `list_due_intentions` and a refused `next_due_at` return their exact `Invalid` and change nothing: `Connection::total_changes` (rusqlite 0.41.1, the count of rows this connection has changed since it opened) is the same, and so is the due page.
   2. `dotted_capital_i_word_length_is_counted_after_folding` (#86): 64 × `İ` is stored as 64 × `i`; 65 × `İ` is refused with the usual `Invalid` and stores nothing. The length is the folded length.
   3. `repeat_of_each_refusal_kind_returns_that_refusal` (#97): each of the five refusal kinds, sent again with the same `event_id`, kind, and trust, returns the same `Refused` and stores nothing more. `NotDue` is in the list too, so the test covers every `RequestRefusal`.
   4. `old_refused_ack_does_not_end_the_duplicate_window` (#100, window half): a *trusted* ack refused as `NotDue` and dated six weeks earlier does not start the 7-day window; only the accepted ack three days before the new create does, so the create is still a duplicate.
   5. `untrusted_requests_leave_a_dormant_word_reminder_armed` (#101): an untrusted ack, cancel, and re-arm of a dormant word reminder are each refused, leave it `dormant` with both index rows, and it still fires on a later matching event.
   6. `rearm_and_cancel_with_a_request_time_not_in_utc_form` (#107): with `occurred_at` `2026-11-11 09:00:00` (a space, no `Z`), a re-arm of a dormant word reminder with no expiry is still `NotFired`, and a cancel is still `Accepted` (it leaves the index and keeps no trigger). Neither needs the request time (F-49 ticket, the table of §8: re-arm of `dormant` is `not_fired`; cancel works from `dormant` or `fired`).
   7. `rebuild_of_an_empty_log_empties_both_projections` (#118): a hand-made intention and two index rows on a file with no source event are gone after `rebuild_intentions`.
   8. `rebuild_keeps_the_old_rows_when_the_database_fails_mid_replay` (#119, first case): a TEMP trigger makes the second `intention` insert fail with `RAISE(ABORT)`; the rebuild returns `Sql`, no transaction is left open, and both projections (spoiled on purpose first, so a finished rebuild could not look the same) and the log are as they were.
   9. `rebuild_inside_an_open_transaction_fails_and_changes_nothing` (#119, second case): with the caller's `BEGIN` open, the rebuild returns `Sql`, leaves the caller's transaction open, and changes nothing.
   10. `rebuild_equals_live_for_text_with_a_separate_accent` (#128): `cafe` + U+0301 in a cue word and in an event's text fires live and fires the same way in the rebuild; a second reminder stays dormant with its index rows.
2. **Breaks, after the commit.** Run the breaks in **Verify**, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Commit first: the restore brings back the committed file.
3. **Docs, second commit, after the breaks.** The PR's number goes in exactly two places: this ticket's **Status** and the F-63 row of `prd/P01-intentions.md`, each written below as `PR #<F-63>`. Replace those two by hand. **Never do a global replace** of `PR #<n>` or of `PR #<F-63>`: older tickets in `steps.md` hold the first of those as literal text, and a global replace damaged ten of them once (issue #114). Checks: `grep -c 'PR #<n>' docs/steps.md` prints the same number before and after this commit (12 once the ticket PR has merged: 9 older ones and 3 in this ticket's own text); afterwards `grep -c 'PR #<F-63>' docs/prd/P01-intentions.md` prints `0`, and `grep -n 'PR #<F-63>' docs/steps.md` lists only lines of this step 3 (the instructions themselves), not the **Status** line.
   - `steps.md`: in the Status paragraph at the top, ` F-63 (tests only: nine test gaps the F-49, F-50, F-60, F-61, and F-62 reviews left open) is ready. Build order now: F-63.` becomes ` F-63 (tests only: nine test gaps the F-49, F-50, F-60, F-61, and F-62 reviews left open) is done. Build order now: nothing is queued; the owner picks the next step.` Then set this ticket's **Status** to `done, PR #<F-63>` with what was learned (the counts seen, each break's result, anything that differed from this ticket).
   - `prd/P01-intentions.md` §9: in the lead sentence, `F-50, and F-61 are done;` becomes `F-50, F-61, and F-63 are done;`. In the F-63 row, the state cell `ready, ticket in [...]` becomes `done, PR #<F-63>, ticket in [...]` (keep the link as it is).
   - `intentions-v1.md`: in the status line (line 3), after ` F-50 (rebuild equals live) is done.`, add ` F-63 (tests only: nine test gaps the reviews left open) is done.` In §10, `F-49, F-50, and F-61 are done.` becomes `F-49, F-50, F-61, and F-63 are done.`
   - `../.claude/CLAUDE.md`: after the F-50 bullet, add `- F-63: tests only. Ten tests pin nine gaps the F-49, F-50, F-60, F-61, and F-62 reviews left open: refused due reads on a writable file change nothing (#81); a 64-letter İ word is measured after folding (#86); every refusal kind repeats as itself (#97); an old refused trusted ack does not end the 7-day window (#100); untrusted requests leave a dormant word reminder indexed (#101); re-arm and cancel ignore a request time not in UTC form (#107); a rebuild of an empty log empties hand-made rows (#118), keeps the old rows on a database error, and fails inside a caller's transaction (#119); accent-separated text rebuilds as it fired live (#128). No production line changed.`

**Acceptance:**
- WHEN `list_due_intentions` or `next_due_at` refuses a time on a writable file THEN it SHALL return its exact `Invalid` AND the connection's `total_changes` and the due page SHALL be unchanged.
- WHEN a cue word is 64 × `İ` THEN `intend` SHALL store it as 64 × `i`; WHEN it is 65 × `İ` THEN `intend` SHALL refuse it with `Invalid("words: each word must be 1 to 64 letters or digits")` and store nothing.
- WHEN a request refused as `Untrusted`, `NotFound`, `Closed`, `NotDue`, or `NotFired` is sent again with the same `event_id`, kind, and trust THEN the call SHALL return that same `Refused` AND store no event.
- WHEN a closed reminder's only ack older than the 7-day window is a refused one (trusted, `NotDue`) THEN a create with the same text and cue SHALL still be refused as its duplicate.
- WHEN an untrusted ack, cancel, or re-arm names a dormant word reminder THEN each SHALL be refused as `Untrusted` AND the reminder SHALL stay `dormant` with its `intention_word` rows AND a later matching event SHALL fire it.
- WHEN a re-arm or cancel carries an `occurred_at` not in the form `YYYY-MM-DDTHH:MM:SSZ` THEN the re-arm of a dormant reminder SHALL be refused as `NotFired` AND the cancel SHALL be accepted.
- WHEN `rebuild_intentions` runs on a log with no source event THEN both projections SHALL be empty, whatever rows they held.
- WHEN a database error stops `rebuild_intentions` mid-replay THEN it SHALL return `Sql`, leave no transaction open, and leave both projections and the log as they were; WHEN the caller already holds an open transaction THEN it SHALL return `Sql` and change nothing.
- WHEN an event's text holds a letter and a separate combining accent THEN the rebuilt projections SHALL equal the live ones.

**Verify:** from the repo root:
- `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` → `171 passed; 0 failed` (161 old, 10 new);
- `python3 -m pytest contract/ -q` → `7 passed`;
- `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets` → prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`:
  ```
  f=engine/src/lib.rs; o=$(git show origin/main:$f | sed -n '/^mod tests {/,$p' | sed '$d')
  n=$(sed -n '/^mod tests {/,$p' $f); [[ "$n" == "$o"$'\n'* ]] && echo locked-ok || echo LOCK-BROKEN
  ```
- `git diff origin/main --stat -- engine/src/lib.rs` → `252 insertions(+)` and no deletion; `git diff origin/main -- engine/src/lib.rs | grep -c '^-[^-]'` → `0`.

**Breaks.** After the test commit, apply each break alone to production code (above `#[cfg(test)]`), run `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, check the result, and restore with `git checkout -- engine/src/lib.rs`. Line numbers are for `52f7387`. Each must give exactly the count and the failing tests named. Breaks 1 to 18 prove this step's tests (breaks 10 and 16 also fail one older test, as named). Breaks 19 to 21 are checks, not proof of a new test: they show that the gaps this ticket leaves out as already covered really are (**Out of this step**); each fails F-50's scripted test.

| # | Proves | Where (`engine/src/lib.rs` at `52f7387`) | Expected result |
|---|---|---|---|
| 1 | #81 | `list_due_intentions`, line 1484 | `170 passed; 1 failed`: `refused_due_reads_on_a_writable_file_change_nothing` |
| 2 | #81 | `next_due_at`, line 1543 | `170 passed; 1 failed`: `refused_due_reads_on_a_writable_file_change_nothing` |
| 3 | #86 | `check_words`, line 1005 | `170 passed; 1 failed`: `dotted_capital_i_word_length_is_counted_after_folding` |
| 4 | #97 (M01) | `request_intention`, line 1701 | `170 passed; 1 failed`: `repeat_of_each_refusal_kind_returns_that_refusal` |
| 5 | #97 (M02) | line 1701 | `170 passed; 1 failed`: `repeat_of_each_refusal_kind_returns_that_refusal` |
| 6 | #97 (M03) | line 1701 | `170 passed; 1 failed`: `repeat_of_each_refusal_kind_returns_that_refusal` |
| 7 | #97 (M04) | line 1701 | `170 passed; 1 failed`: `repeat_of_each_refusal_kind_returns_that_refusal` |
| 8 | #100 (M24) | `policy_refusal`, line 1121 | `170 passed; 1 failed`: `old_refused_ack_does_not_end_the_duplicate_window` |
| 9 | #101 (M07, ack) | `request_intention`, line 1738 | `170 passed; 1 failed`: `untrusted_requests_leave_a_dormant_word_reminder_armed` |
| 10 | #101 (M07, re-arm) | line 1738 | `169 passed; 2 failed`: `rearmed_reminder_fires_only_on_events_after_the_rearm`, `untrusted_requests_leave_a_dormant_word_reminder_armed` |
| 11 | #107 (M22) | `next_state`, line 1635 | `170 passed; 1 failed`: `rearm_and_cancel_with_a_request_time_not_in_utc_form` |
| 12 | #107 | `next_state`, line 1634 | `170 passed; 1 failed`: `rearm_and_cancel_with_a_request_time_not_in_utc_form` |
| 13 | #118 | `rebuild_intentions`, lines 1990–1991 | `170 passed; 1 failed`: `rebuild_of_an_empty_log_empties_both_projections` |
| 14 | #118 | `rebuild_intentions`, line 1992 | `170 passed; 1 failed`: `rebuild_of_an_empty_log_empties_both_projections` |
| 15 | #119 | `rebuild_intentions`, line 2031 | `170 passed; 1 failed`: `rebuild_keeps_the_old_rows_when_the_database_fails_mid_replay` |
| 16 | #119 | `rebuild_intentions`, lines 1990–1991 | `169 passed; 2 failed`: `rebuild_keeps_the_old_rows_when_the_database_fails_mid_replay`, `rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows` |
| 17 | #119 | `rebuild_intentions`, lines 1990–1991 | `170 passed; 1 failed`: `rebuild_inside_an_open_transaction_fails_and_changes_nothing` |
| 18 | #128 | `rebuild_intentions`, line 2002 | `170 passed; 1 failed`: `rebuild_equals_live_for_text_with_a_separate_accent` |
| 19 | check: #99 (M06) | `fire_word_cues`, line 525 | `170 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence` |
| 20 | check: #100 re-arm half (M23) | `fire_word_cues`, line 526 | `170 passed; 1 failed`: `rebuild_equals_live_after_a_scripted_sequence` |
| 21 | check: #101 cancel (M07) | `request_intention`, line 1738 | `169 passed; 2 failed`: `rebuild_equals_live_after_a_scripted_sequence`, `untrusted_requests_leave_a_dormant_word_reminder_armed` |

The exact edits. Each "old" text occurs exactly once in production code; replace it with the "new" text, keeping the file's own indent.

Break 1. In `list_due_intentions`, replace the line
`    check_time(conn, now, "now: must be a UTC time like 2026-11-10T09:00:00Z")?;`
with:

```rust
    if let Err(error) = check_time(conn, now, "now: must be a UTC time like 2026-11-10T09:00:00Z") {
        let _ = conn.execute("DELETE FROM intention", []);
        return Err(error);
    }
```

Break 2. In `next_due_at`, replace the line
`    check_time(conn, after, "after: must be a UTC time like 2026-11-10T09:00:00Z")?;`
with:

```rust
    if let Err(error) = check_time(conn, after, "after: must be a UTC time like 2026-11-10T09:00:00Z") {
        let _ = conn.execute("DELETE FROM intention", []);
        return Err(error);
    }
```

(F-62's read-only test still passes under breaks 1 and 2: on a read-only file the `DELETE` fails and its error is thrown away. That is the gap #81 names.)

Break 3. In `check_words`, `let length = lower.chars().count();` becomes `let length = composed.to_lowercase().chars().count();` (the length is counted before the dot `İ` leaves is dropped).

Breaks 4 to 7. In `request_intention`'s repeat branch, `.find(|refusal| refusal.as_text() == text)` becomes, in turn:
- break 4: `.find(|refusal| refusal.as_text() == text && *refusal != RequestRefusal::Untrusted)`
- break 5: `.find(|refusal| refusal.as_text() == text && *refusal != RequestRefusal::NotFound)`
- break 6: `.find(|refusal| refusal.as_text() == text && *refusal != RequestRefusal::Closed)`
- break 7: `.find(|refusal| refusal.as_text() == text && *refusal != RequestRefusal::NotFired)`

Break 8. In `policy_refusal`'s query, inside `OR NOT EXISTS (...)`, the line `AND o.outcome = 'accepted'` becomes `AND (o.reason IS NULL OR o.reason <> 'untrusted')` (every refused ack or cancel counts except an untrusted one). The only other `o.outcome = 'accepted'` in production code is in `fire_word_cues` and ends with `), s.seq)`; do not touch it here.

Breaks 9 and 10. In `request_intention`, right after `        Err(refusal) => {` (the refusal branch, before its `tx.execute(`), add:

```rust
            if refusal == RequestRefusal::Untrusted && kind == RequestKind::Ack {
                tx.execute("DELETE FROM intention_word WHERE intention_id = ?1", (intention_id,))?;
            }
```

That is break 9. Break 10 is the same with `RequestKind::Rearm`, and break 21 the same with `RequestKind::Cancel`.

Break 11. In `next_state`, after the line `        (RequestKind::Rearm, "fired") => Ok("dormant"),` add the line
`        (RequestKind::Rearm, "dormant") if due.is_none() && request_time.is_none() => Ok("dormant"),`
(reviewer mutant M22: a re-arm of a dormant word reminder with no expiry goes through when the request time is not in UTC form).

Break 12. In `next_state`, `        (RequestKind::Cancel, _) => Ok("cancelled"),` becomes `        (RequestKind::Cancel, _) => request_time.map(|_| "cancelled").ok_or(RequestRefusal::NotDue),` (a cancel needs a known request time).

Break 13. In `rebuild_intentions`, before `    let tx = conn.unchecked_transaction()?;`, add:

```rust
    let events: i64 = conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))?;
    if events == 0 {
        return Ok(());
    }
```

Break 14. In `rebuild_intentions`, `tx.execute_batch("DELETE FROM intention_word; DELETE FROM intention;")?;` becomes `tx.execute_batch("DELETE FROM intention_word; DELETE FROM intention WHERE intention_id IN (SELECT event_id FROM source_event);")?;` (only the intentions whose create is in the log are emptied).

Break 15. In `rebuild_intentions`, the match arm `                "intention.create" => replay_create(&tx, &event_id)?,` becomes:

```rust
                "intention.create" => match replay_create(&tx, &event_id) {
                    Err(RebuildError::Sql(_)) => {}
                    other => other?,
                },
```

(a create whose replay fails with a database error is skipped and the rebuild goes on; `RAISE(ABORT)` undoes only the failing statement, so the rebuild then commits and returns `Ok`).

Break 16. In `rebuild_intentions`, `    let tx = conn.unchecked_transaction()?;` becomes the two lines:

```rust
    let mut tx = conn.unchecked_transaction()?;
    tx.set_drop_behavior(rusqlite::DropBehavior::Commit);
```

(a transaction dropped on an error commits what it wrote instead of rolling it back).

Break 17. In `rebuild_intentions`, before `    let tx = conn.unchecked_transaction()?;`, add:

```rust
    if !conn.is_autocommit() {
        conn.execute_batch("COMMIT")?;
    }
```

(the caller's open transaction is committed for it, and the rebuild runs).

Break 18. In `rebuild_intentions`, the line `            let body: String = row.get(1)?;` becomes:

```rust
            let body: String = row
                .get::<_, String>(1)?
                .chars()
                .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
                .collect();
```

(the replay reads each event's text with its combining marks U+0300 to U+036F dropped, so it no longer matches as the live append did).

Break 19 (check, reviewer mutant M06). In `fire_word_cues`, `AND a.kind = 'intention.rearm'` becomes `AND a.kind <> 'intention.ack'` (an accepted cancel moves the re-arm point).

Break 20 (check, reviewer mutant M23). In `fire_word_cues`, `AND o.outcome = 'accepted'), s.seq)` becomes `AND (o.reason IS NULL OR o.reason <> 'untrusted')), s.seq)` (every refused re-arm except an untrusted one moves the point).

Break 21 (check, reviewer mutant M07): break 9's lines with `RequestKind::Cancel`.

Restore and rerun to 171 passed. `cargo-mutants` 27.1.0 is installed on the planner's machine (issue #129), but this diff changes no production line, so `--in-diff` has nothing to mutate; the hand breaks stand in for it.

**Must not:** change any production line; edit, skip, reorder, or delete an existing test or helper (the block check must print `locked-ok`); add a helper, a `use` line outside a test function, or a dependency; fix #98 (it changes production code), #87 (it edits a locked test), or anything else found on the way: file it as an issue; do a global replace of `PR #<n>` (issue #114); edit `../mvp/` or `../contract/`. If a count, a test result, or a break result differs from this ticket, stop and report it.
**Patch or fix:** Fix — closes issues #81, #86, #97, #100, #101, #107, #118, #119, and #128: each gap gets a test that fails when its guard is broken. #99 is closed as already covered (break 19). #98 and #87 stay open.
**Out of this step:**
- **#98** (an unknown stored refusal reason makes a repeat answer `AlreadyStored`): its fix changes production code (an unknown reason must fail, or `ALL` must come from an exhaustive match), so it is not tests only. It stays open for a later patch step, with its own failing test first (section 18).
- **#87** (`fold_leaves_every_word_stored_before_unchanged` has no count of the characters it visited): the only honest fix adds a counter to that locked test, which is a `test-change` and is its own step under section 19; and the gap is in the test's own loop, so no production break can prove it (the surviving combination needs the test's loop narrowed first). The section 19 block check already makes such a narrowing visible in review. A copy of the whole test with a counter, as a new test, was considered and not done: it kills no production mutant the old test does not, and adds a second loop over every character. It stays open for a one-line `test-change` step, or for the next step that changes `fold_word`.
- **#99** (a later cancel must not move the re-arm point): reviewer mutant M06 no longer survives. Since F-50 (PR #112), `rebuild_equals_live_after_a_scripted_sequence` step 2 ("Fired, then cancelled; a cancel never moves the point either") fails under it (break 19). Close #99 citing that run; no new test.
- **#100, the re-arm-point half:** reviewer mutant M23 no longer survives: F-50's scripted test, step 1 (a trusted re-arm refused as `Closed` after an ack), fails under it (break 20). The `NotFired` case the issue proposes cannot tell M23 from the code in any log the calls can write: a re-arm is `NotFired` only while the reminder is dormant, and an event that fired it before that re-arm must have been followed by an accepted re-arm, which already moves the point past that event. So no test is added for this half.
- **#101, the cancel and re-arm cases:** M07 itself (untrusted cancel) is killed by the same scripted test, step 4 (break 21), and the re-arm variant by `rearmed_reminder_fires_only_on_events_after_the_rearm` (break 10). Only the ack variant survived; the new test 5 pins all three in one place.

### F-51.1 — `open_shared`: open a SQLite file that more than one process uses

**Status:** ready (ticket filled 2026-11-13 by a Fable 5.2 planner, from `main` at `cfa1eb3`; not built). The code, the four tests, and the six breaks below were run on a scratch copy of `cfa1eb3` (**Verify**, **Breaks**). No owner decision is open for this step. Three findings the R-7 senior review did not have are under **What the planner measured**: the first switch to WAL does not wait for the busy timeout, `open`'s own statements run before the timeout is set, and ADR-016 asks for a check the day a second writer process is allowed.
**PR:** one.
**Depends on:** nothing. No step, no research flag, no owner decision. The counts below are for `main` at `cfa1eb3`, 171 tests. F-51.2 can be built at the same time; the two PRs touch the same places (the end of `mod tests`, one sentence of the Status paragraph at the top of this file, and neighbouring bullets in `../.claude/CLAUDE.md`), so the second to merge rebases, refreshes its counts (171 becomes the count on `main`) and its "after `<test name>`" anchor, and stops if a break no longer fails exactly the tests named.
**Blocks:** F-51.4 (the `fauna-coding due` command opens its file with this call). It does not block F-51.2 or F-51.3.
**Research:** none for the build; the lookups are done and dated here. Read live on 2026-11-13: sqlite.org/wal.html (same host only, no network filesystem, read-only rules, the WAL-reset bug fixed in 3.51.3) and sqlite.org/pragma.html (`journal_mode` is kept in the file; an in-memory database stays `memory`). Read in the installed crates: `rusqlite-0.41.1/src/inner_connection.rs:90` (`sqlite3_busy_timeout(db, 5000)` on every new connection), `rusqlite-0.41.1/src/busy.rs:24` (`busy_timeout` panics above `i32::MAX` milliseconds), `libsqlite3-sys-0.39.1/build.rs:171` (`-DSQLITE_DEFAULT_FOREIGN_KEYS=1`), bundled SQLite 3.54.1. Everything else was run (**What the planner measured**). Two flags stay open and are not this step's to close (**Research flags**).
**Model:** Sonnet 5.5, high effort — the ticket gives every line of code and test and every break. P10's row in `prd/index.md` gives Opus 5.5 only the F-51 steps that are a secrets or trust-label rule; this one is neither.
**Senior review:** required — it changes how stored data is opened: WAL mode is written into the file, so every later connection, a plain `open` included, reads and writes that file through a `-wal` and a `-shm` companion; and it is the first step that lets a second process write the log, which is the case ADR-016's **Revisit** line names (does `seq` order still match commit order). P10's rule in `prd/index.md` also asks for a senior review on every PR. Opus 5.5, in a session that did not build it. A Grok 4.7 second opinion is not booked for this step (no trust, secrets, or deletion rule); it would need the owner's go if billed.
**Confidence:** 0.88 — the code and tests were run here (175 passed), each of the six breaks fails exactly the tests named, and three processes writing one file lost nothing. Not higher because one test reads a clock (a 250 ms wait checked between 200 ms and 2500 ms; it passed 30 runs in a row, but a stalled machine could fail it), the checks ran on macOS and APFS only, and the two limits under **What the planner measured** are accepted here by the planner, not yet by a senior reviewer.
**Serves:** R-7 ("who holds the write lock; busy-timeout behaviour") and the owner's answers to it (memo D-060: one SQLite file per audience, a command run once per hook call); `prd/index.md` P10; P00 rules 2 and 10 and NFR-6 (the replay of a log two connections wrote equals the live rows); FR-1 (a caller may send an append again after a busy error, because a repeat is harmless); ADR-016 **Revisit**.
**Files:** `../engine/src/lib.rs` (one enum, one function, three test helpers, four tests); `steps.md` (one sentence of the Status paragraph at the top, and this ticket's **Status**); `prd/P00-foundation.md` (§5 one bullet, §8 one clause); `../DECISIONS.md` (one addendum under ADR-016); `intentions-v1.md` (§10, one sentence); `../.claude/CLAUDE.md` (one bullet).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 171 tests on `main` at `cfa1eb3` and their helpers. The new helpers and tests go at the end of the block, after the last test (`rebuild_equals_live_for_text_with_a_separate_accent`), just before the block's closing `}`. They use the helpers that exist (`cue_event`, `append_new`, `create_words`, `word_cue`, `event_count`, `projection`, `spoil_projection`); do not redefine any.
**Today:** read in `../engine/src/lib.rs` at `cfa1eb3` and run on a scratch copy.
1. `open` (lines 196 to 260) is `Connection::open(path)` and one batch of `CREATE TABLE IF NOT EXISTS` statements. It sets no `PRAGMA`. The only `PRAGMA` in the file is in a test (line 6361, `synchronous = OFF; journal_mode = MEMORY`, on that test's own file).
2. A file from `open` is in rollback-journal mode: `journal_mode` reads `delete`, `busy_timeout` reads 5000 (rusqlite's default, not FAUNA's choice), `foreign_keys` reads 1 (the bundled build's default; the schema declares no foreign key), `synchronous` reads 2.
3. Nothing depends on the rollback journal. No production line and no test reads a `-journal` file or a journal mode; all 171 tests open files in the temp directory through `open`, and none opens `:memory:`. The crate has no binary and no caller outside its own tests. So leaving `open` as it is costs nothing, and changing it is not needed (**Planner choices** 1).
4. Every writing call starts its transaction with a write: `append_source_event` (lines 399 to 400), `intend` (1270 to 1271), `request_intention` (1679 to 1680), `rebuild_intentions` (1991 to 1992). That is why two connections can share a file without a snapshot error, and why `seq` is always given while the write lock is held.
5. P00 §8 lists "more than one writer process (NFR-10)" as out of scope, and ADR-016 ends: "Revisit: if a second writer process is ever allowed (NFR-10), check that `seq` order still matches commit order." The owner's R-7 answers (memo D-060) choose a command run once per hook call, so several processes will write one file. This step is where that starts.

**What the planner measured** (scratch copy of `cfa1eb3`, SQLite 3.54.1 bundled by rusqlite 0.41.1, macOS 27.0 on APFS, 2026-11-13; `open_shared` as written below):

| Case | Result |
|---|---|
| `open(path)` on a new file | `journal_mode` `delete`, `busy_timeout` 5000, `foreign_keys` 1, `synchronous` 2 |
| `open_shared(path, 1234)` on that file | `wal`, 1234, 1, 2; a later plain `open` reads `wal` and 5000 |
| `open_shared(path, 0)`; `open_shared(path, 2147483647)`; `open_shared(path, 4294967295)` | timeout 0; timeout 2147483647; `Invalid`, no file made |
| Another connection is open on a rollback-mode file and idle | switched to `wal` in 1 ms; the other connection's next append is stored |
| Another connection holds the write lock (`BEGIN IMMEDIATE`) on a **rollback-mode** file; `open_shared(path, 300)` | `Sql`, `SQLITE_BUSY`, after 0 ms: the switch to WAL does not wait for the busy timeout |
| Another connection holds `BEGIN EXCLUSIVE` on a **rollback-mode** file; `open_shared(path, 300)` | `Sql`, `SQLITE_BUSY`, after 5241 ms: `open`'s own `CREATE TABLE IF NOT EXISTS` waits under rusqlite's 5000, before the 300 is set |
| Another connection is inside a read transaction on a **rollback-mode** file; `open_shared(path, 300)` | `Sql`, `SQLITE_BUSY`, after 342 ms |
| Another connection holds the write lock, or `BEGIN EXCLUSIVE`, or a read transaction, on a **WAL** file; `open_shared(path, 300)` | `wal` in 0 to 3 ms: on a WAL file the switch is a no-op and `open`'s statements only read |
| On a WAL file, an append while another connection holds the write lock, timeout 300 | `Sql`, `SQLITE_BUSY`, after 365 ms; a read at the same moment returns in 0 ms |
| `:memory:`; an empty path (SQLite's temporary database) | `NotWal("memory")`; `NotWal("delete")` |
| A rollback-mode file with mode 0444 | `Sql`, `SQLITE_READONLY` |
| A WAL file with mode 0444, in a writable or a read-only directory | opens as `wal`; reads work; an append is `Sql`, `SQLITE_READONLY` |
| A missing file in a read-only directory | `Sql`, `SQLITE_CANTOPEN` |
| 16 threads call `open_shared` on a file that does not exist yet, 400 rounds, two runs | 5 and 8 rounds had at least one `SQLITE_BUSY` from `open_shared`; every other call succeeded |
| The same, WAL set on a bare connection before `open` runs (the "WAL at creation" order) | 13 rounds failed, at the switch to WAL: the order does not help |
| The same, the caller calls `open_shared` again while it reports busy | 0 rounds failed |
| 2 threads, 200 appends each, file made first | `open_shared`: 400 rows, none lost, 114 ms in all; plain `open`: 400 rows, none lost, 483 ms |
| 3 processes, 500 appends each, one file, `open_shared(path, 5000)` | 1,500 rows, no call failed |
| A connection is dropped after its file was removed | the `-wal` and `-shm` files stay behind; dropped first, both are removed by SQLite |

What follows from it:
- **The busy timeout is the one passed, once `open_shared` has returned.** `PRAGMA busy_timeout` reads back the number, and a blocked append gives up after about that long.
- **Limit 1: the first switch to WAL does not wait.** Two processes that create the file at the same moment, or a switch while another connection writes a file that is not yet in WAL mode, can get `SQLITE_BUSY` at once. Calling again succeeds, and once the file is in WAL mode it cannot happen. `open_shared` returns that error; it does not retry, because a retry needs a sleep or a clock, and the engine reads no clock (P00 rule 6). The caller retries or fails open (F-51.4).
- **Limit 2: `open`'s statements run under rusqlite's 5000 ms**, because `open` creates the connection. They wait only on a file that is not yet in WAL mode and is locked exclusively. A file made by `open_shared` is never in that state after its first call returns.
- **Setting WAL on every open is right.** The senior review asked for WAL "set once, when the file is created, not on every open", with confidence 0.6 and "the step's test settles it". The test settles it the other way: on a WAL file the statement takes no lock and returns in 0 to 3 ms whatever the other connections hold, and it is what brings a file made by plain `open` into WAL mode. The review's worry is real only for the first switch, which is limit 1, and setting WAL before the tables exist does not remove it.
- **ADR-016's check holds.** One write transaction runs at a time, and every writing call takes the write lock with its first statement, so a row's `seq` is given under the lock and `seq` order is commit order. Test 3 below replays a log two connections wrote at once and gets the live rows.

**Planner choices** (open to the senior reviewer's objection):
1. `open` is not changed. Not needed: nothing depends on the rollback journal (**Today** 3), and limit 2 does not reach a file `open_shared` made. The other design, moving the `CREATE TABLE` batch into a private function so `open_shared` can set the timeout first, edits `open`'s body for a case that needs a rollback-mode file locked exclusively by another program.
2. `busy_ms` is a `u32` of milliseconds. `0` is allowed and means "do not wait". A value above 2147483647 is `Invalid` and opens nothing: rusqlite's `busy_timeout` panics there (`busy.rs:24`, `expect("too big")`), and a library call must not panic on an argument.
3. The error is its own enum, `OpenSharedError { Invalid, NotWal, Sql }`, in the style of `AppendError`. `NotWal` carries the mode SQLite kept, so a caller that passes `:memory:` sees why.
4. `synchronous` is left at SQLite's default (2, `FULL`). Lowering it trades durability for speed and is an owner decision nobody asked for.
5. No retry, no clock, no `chmod`, no directory creation, no path rule. Where the file lives and its mode are F-51.4's.
6. Threads, not processes, in the suite: two connections in two threads take the same SQLite locks as two processes, and a test that starts a second process needs a binary the crate does not have. The planner ran the three-process case once by hand (the table above); F-51.4 can repeat it when the command exists.

**Change:** two commits: the code and tests, then the docs.
1. **Code, first commit.** In `../engine/src/lib.rs`, directly above the line `/// Trust label stored on a source event.` (right after `open`'s closing `}` and its blank line), add this, exactly, with the blank line after it:

```rust
/// Why `open_shared` failed. `Invalid` names the argument and means no file
/// was opened. `NotWal` carries the journal mode SQLite kept instead of
/// `wal`: `memory` for an in-memory database, `delete` for a temporary one
/// (an empty path). No other process can open either. `Sql` is a database
/// error.
#[derive(Debug)]
pub enum OpenSharedError {
    Invalid(&'static str),
    NotWal(String),
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for OpenSharedError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// Open a SQLite file that more than one process uses (F-51.1). It calls
/// `open`, then sets this connection's busy timeout to `busy_ms`
/// milliseconds, then puts the file in write-ahead-log mode
/// (`PRAGMA journal_mode = WAL`), and returns `NotWal` unless SQLite answers
/// `wal`. `open` is unchanged and sets neither.
///
/// The busy timeout is how long a statement on this connection waits for
/// another connection's lock before it fails with `SQLITE_BUSY`; `0` means
/// it does not wait. rusqlite's own default, which `open` keeps, is 5000.
/// WAL mode is stored in the file, so a later plain `open` of that file is
/// in WAL mode too. In WAL mode a reader does not wait for a writer.
/// Foreign keys stay on and `synchronous` stays at SQLite's default.
///
/// Three limits, measured on SQLite 3.54.1 (F-51.1 ticket):
/// - The first switch of a file to WAL does not wait: when another
///   connection holds a write lock on a file that is not yet in WAL mode,
///   this returns `Sql` (`SQLITE_BUSY`) at once, and so can two processes
///   that create the file at the same moment. Calling again succeeds. On a
///   file already in WAL mode the switch is a no-op and takes no lock.
/// - `open`'s own statements run before the timeout is set, under
///   rusqlite's 5000 ms. They wait only on a file that is not yet in WAL
///   mode and is locked exclusively.
/// - All processes must be on one machine and the file on a local disk.
///   SQLite's WAL does not work over a network filesystem, and this
///   function cannot tell.
///
/// A file that cannot be written opens when it is already in WAL mode
/// (reads work; a write fails with `Sql`), and fails with `Sql` otherwise.
pub fn open_shared(path: &Path, busy_ms: u32) -> Result<Connection, OpenSharedError> {
    if busy_ms > i32::MAX as u32 {
        return Err(OpenSharedError::Invalid("busy_ms: must be at most 2147483647"));
    }
    let conn = open(path)?;
    conn.busy_timeout(std::time::Duration::from_millis(u64::from(busy_ms)))?;
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if mode != "wal" {
        return Err(OpenSharedError::NotWal(mode));
    }
    Ok(conn)
}
```

2. **Tests, same commit.** At the end of `mod tests` (after `rebuild_equals_live_for_text_with_a_separate_accent`, before the block's closing `}`), add these three helpers and four tests. Copy them exactly, including the blank line before each item. Run the suite: 175 passed (171 old, 4 new). Commit: `F-51.1: open_shared, a SQLite file shared by more than one process`.

```rust
    /// Not a test. A fresh file path for a shared (WAL) database, with any
    /// old file and its `-wal` and `-shm` companions removed.
    fn shared_path(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-shared-{name}-{}.sqlite",
            std::process::id()
        ));
        remove_shared(&path);
        path
    }

    /// Not a test. Removes a shared database file and its `-wal` and `-shm`
    /// companions. Drop every connection first.
    fn remove_shared(path: &std::path::Path) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    /// Not a test. The value `PRAGMA <name>` returns on this connection.
    fn pragma<T: rusqlite::types::FromSql>(conn: &rusqlite::Connection, name: &str) -> T {
        conn.pragma_query_value(None, name, |row| row.get(0))
            .expect("pragma")
    }

    #[test]
    fn open_shared_puts_the_file_in_wal_mode_and_keeps_foreign_keys() {
        use super::open_shared;
        let path = shared_path("wal");
        {
            let conn = open(&path).expect("open");
            assert_eq!(pragma::<String>(&conn, "journal_mode"), "delete");
        }
        let conn = open_shared(&path, 250).expect("open_shared");
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(pragma::<i64>(&conn, "foreign_keys"), 1);
        assert_eq!(pragma::<i64>(&conn, "synchronous"), 2);
        append_new(&conn, &cue_event("evt_sh_1", "deploy to staging"));
        drop(conn);
        // WAL mode is stored in the file: a plain open sees it, and the row.
        let conn = open(&path).expect("reopen");
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(
            read_source_event(&conn, "evt_sh_1").expect("read").as_deref(),
            Some("deploy to staging")
        );
        // The WAL-reset bug is fixed from SQLite 3.51.3 (sqlite.org/wal.html, section 11).
        assert!(rusqlite::version_number() >= 3_051_003, "{}", rusqlite::version());
        drop(conn);
        remove_shared(&path);
    }

    #[test]
    fn open_shared_sets_the_busy_timeout_it_is_given() {
        use super::{open_shared, AppendError};
        use std::time::{Duration, Instant};
        let path = shared_path("busy");
        let holder = open_shared(&path, 250).expect("holder");
        let waiter = open_shared(&path, 250).expect("waiter");
        assert_eq!(pragma::<i64>(&waiter, "busy_timeout"), 250);
        assert_eq!(pragma::<i64>(&open_shared(&path, 0).expect("no wait"), "busy_timeout"), 0);
        assert_eq!(
            pragma::<i64>(&open_shared(&path, 2_147_483_647).expect("longest wait"), "busy_timeout"),
            2_147_483_647
        );
        assert_eq!(pragma::<i64>(&open(&path).expect("open"), "busy_timeout"), 5000);
        holder.execute_batch("BEGIN IMMEDIATE").expect("take the write lock");
        // On a WAL file, opening does not wait for the writer.
        drop(open_shared(&path, 250).expect("open while another connection writes"));
        let started = Instant::now();
        let result = append_source_event(&waiter, &cue_event("evt_bz_1", "deploy to staging"));
        let waited = started.elapsed();
        assert!(
            matches!(
                &result,
                Err(AppendError::Sql(rusqlite::Error::SqliteFailure(error, _)))
                    if error.code == rusqlite::ErrorCode::DatabaseBusy
            ),
            "{result:?}"
        );
        // About 250 ms: clearly a wait, and clearly not rusqlite's 5000.
        assert!(waited >= Duration::from_millis(200), "{waited:?}");
        assert!(waited < Duration::from_millis(2500), "{waited:?}");
        holder.execute_batch("ROLLBACK").expect("release the write lock");
        append_new(&waiter, &cue_event("evt_bz_1", "deploy to staging"));
        drop((holder, waiter));
        remove_shared(&path);
    }

    #[test]
    fn two_shared_connections_in_two_threads_lose_no_write() {
        use super::{open_shared, rebuild_intentions};
        let path = shared_path("threads");
        drop(open_shared(&path, 5000).expect("create"));
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        // Writer 0 creates 150 word reminders; writer 1 appends the 150 events
        // that cue them. Each is one transaction on its own connection.
        let writers: Vec<_> = (0..2)
            .map(|writer| {
                let path = path.clone();
                let barrier = std::sync::Arc::clone(&barrier);
                std::thread::spawn(move || {
                    let conn = open_shared(&path, 5000).expect("open_shared");
                    let mut failed = 0;
                    for n in 0..150 {
                        // Both writers start each round together, so their
                        // transactions really interleave. One barrier at the
                        // start only lets one writer win the lock round after
                        // round (a waiting writer sleeps and loses it again).
                        barrier.wait();
                        let event_id = format!("evt_th_{writer}_{n}");
                        let word = format!("w{n}");
                        // A panic inside a round is counted, not propagated, so
                        // the other writer is never left waiting at the barrier.
                        let round = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            if writer == 0 {
                                let body = format!("check item {n}");
                                create_words(&conn, &event_id, &body, &word_cue(&["deploy", &word]));
                            } else {
                                let body = format!("deploy {word}");
                                append_new(&conn, &cue_event(&event_id, &body));
                            }
                        }));
                        failed += usize::from(round.is_err());
                    }
                    failed
                })
            })
            .collect();
        let failed: Vec<usize> = writers.into_iter().map(|w| w.join().expect("writer")).collect();
        assert_eq!(failed, [0, 0], "failed calls per writer");
        let conn = open_shared(&path, 5000).expect("reader");
        // No write was lost, and each writer's rows keep their order in `seq`.
        assert_eq!(event_count(&conn), 300);
        for writer in 0..2 {
            let mut by_seq = conn
                .prepare("SELECT event_id FROM source_event WHERE event_id GLOB ?1 ORDER BY seq")
                .expect("prepare");
            let stored: Vec<String> = by_seq
                .query_map((format!("evt_th_{writer}_*"),), |row| row.get(0))
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("rows");
            let sent: Vec<String> = (0..150).map(|n| format!("evt_th_{writer}_{n}")).collect();
            assert_eq!(stored, sent, "writer {writer}");
        }
        // `seq` order is commit order: a replay of the log in `seq` order gives
        // the rows the two writers left (ADR-016's revisit check).
        let live = projection(&conn);
        spoil_projection(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(projection(&conn), live);
        drop(conn);
        remove_shared(&path);
    }

    #[test]
    fn open_shared_refuses_what_no_other_process_can_open() {
        use super::{open_shared, OpenSharedError};
        let result = open_shared(std::path::Path::new(":memory:"), 250);
        assert!(
            matches!(&result, Err(OpenSharedError::NotWal(mode)) if mode == "memory"),
            "{result:?}"
        );
        let result = open_shared(std::path::Path::new(""), 250);
        assert!(
            matches!(&result, Err(OpenSharedError::NotWal(mode)) if mode == "delete"),
            "{result:?}"
        );
        let path = shared_path("too-long");
        let result = open_shared(&path, u32::MAX);
        assert!(
            matches!(
                result,
                Err(OpenSharedError::Invalid("busy_ms: must be at most 2147483647"))
            ),
            "{result:?}"
        );
        assert!(!path.exists());
    }
```

   What each pins:
   1. `open_shared_puts_the_file_in_wal_mode_and_keeps_foreign_keys`: a file made by plain `open` reads `delete`; after `open_shared` it reads `wal`, with `foreign_keys` 1 and `synchronous` 2; an append works; after every connection is dropped, a plain `open` still reads `wal` and finds the row; the bundled SQLite is 3.51.3 or later.
   2. `open_shared_sets_the_busy_timeout_it_is_given`: `PRAGMA busy_timeout` reads 250 after `open_shared(path, 250)`, 0 after `open_shared(path, 0)`, and 5000 after a plain `open`; while another connection holds the write lock, a third `open_shared` still opens, and an append on the waiting connection fails with `SQLITE_BUSY` after at least 200 ms and less than 2500 ms; once the lock is released the same append is stored.
   3. `two_shared_connections_in_two_threads_lose_no_write`: one thread creates 150 word reminders while another appends the 150 events that cue them, each on its own `open_shared` connection, both starting every round together at a barrier (one barrier at the start let one writer finish before the other began in 6 of 10 runs, so the replay check checked nothing; the senior review of PR #139 measured about 190 writer changes in `seq` order and about 50 of 150 reminders fired per run with the per-round barrier). A panic in a round is counted, so a failing writer cannot hang the test. All 300 events are stored, each writer's rows are in the order it sent them by `seq`, and `rebuild_intentions` gives back exactly the rows the two writers left.
   4. `open_shared_refuses_what_no_other_process_can_open`: `:memory:` is `NotWal("memory")`, an empty path is `NotWal("delete")`, and a `busy_ms` of 4294967295 is `Invalid` and makes no file.
3. **Breaks, after the commit.** Run the breaks in **Breaks**, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Commit first: the restore brings back the committed file.
4. **Docs, second commit, after the breaks.** The PR's number goes in one place, this ticket's **Status**, written below as `PR #<F-51.1>`. Replace it by hand; never do a global replace (issue #114).
   - `steps.md`: in the Status paragraph at the top, `F-51.1 (`open_shared`: a SQLite file that more than one process uses) is ready` becomes `F-51.1 (`open_shared`: a SQLite file that more than one process uses) is done`. Set this ticket's **Status** to `done, PR #<F-51.1>` with what was learned (the counts seen, each break's result, anything that differed).
   - `prd/P00-foundation.md` §5: after the bullet that starts `` - `open(path)` creates the tables. ``, add the bullet `` - `open_shared(path, busy_ms)` (F-51.1) calls `open`, sets that connection's busy timeout, and puts the file in WAL mode, for a file that more than one process uses. `open` sets neither. `` In §8, `more than one writer process (NFR-10)` becomes `more than one writer process beyond `open_shared` (F-51.1: several processes on one machine and a local disk, one write at a time; NFR-10)`.
   - `../DECISIONS.md`: directly after ADR-016's `**Revisit:**` line, add a blank line and: `**Addendum 2026-11-13 (F-51.1):** `open_shared` lets more than one process write a file. `seq` order still matches commit order: SQLite runs one write transaction at a time, and every writing call (`append_source_event`, `intend`, the three request calls, `rebuild_intentions`) starts its transaction with a write, so a row's `seq` is given while the write lock is held. The test `two_shared_connections_in_two_threads_lose_no_write` replays a log that two connections wrote in turn, with every round started together, and gets the live rows. A later call that reads before it writes inside one transaction would get `SQLITE_BUSY` at once, without waiting for the busy timeout, when another connection wrote in between (SQLite's `SQLITE_BUSY_SNAPSHOT` in WAL mode); it must take the write lock first.`
   - Registers that say "proposed" or "ticketed": in `prd/P00-foundation.md` §9, the paragraph that starts `Proposed, not built (2026-11-13):`, change the F-51.1 sentence to say it is built (PR #<F-51.1>); in `prd/P01-intentions.md` §9, the note that F-51.1 "has a ticket" gets "(done, PR #<F-51.1>)"; in `prd/index.md`, the P10 row's "F-51.1 and F-51.2 are ticketed" becomes "F-51.1 is done, F-51.2 is ticketed" (or "F-51.1 and F-51.2 are done" if F-51.2 merged first). Replace by hand; never a global replace (issue #114).
   - `intentions-v1.md` §10: `F-51.1 (`open_shared`) is ready` becomes `F-51.1 (`open_shared`) is done`.
   - `../.claude/CLAUDE.md`: after the F-63 bullet (or after the F-51.2 bullet if it is there), add `- F-51.1: `open_shared(path, busy_ms)` calls `open`, sets that connection's busy timeout to `busy_ms` milliseconds, and puts the file in WAL mode, for a file that more than one process uses; it returns `NotWal` for an in-memory or temporary database and `Invalid` for a `busy_ms` above 2147483647. `open` is unchanged. Two connections in two threads lose no write, and a replay of their log equals the live rows (ADR-016's revisit check). Known limits: the first switch of a file to WAL fails at once with `SQLITE_BUSY` when another connection is writing it, so the caller calls again; all processes must be on one machine and a local disk. No command, hook, or file location yet (F-51.4).`

**Acceptance:**
- WHEN `open_shared(path, busy_ms)` returns a connection THEN `PRAGMA journal_mode` SHALL read `wal` AND `PRAGMA busy_timeout` SHALL read `busy_ms` AND `PRAGMA foreign_keys` SHALL read 1 AND `PRAGMA synchronous` SHALL read 2.
- WHEN every connection to a file opened with `open_shared` is closed AND the file is opened again with `open` THEN `PRAGMA journal_mode` SHALL read `wal` AND the rows stored before SHALL be read back.
- WHEN one connection holds the write lock on a file in WAL mode AND another connection from `open_shared(path, 250)` appends an event THEN the append SHALL fail with `Sql` carrying `SQLITE_BUSY` after at least 200 ms and less than 2500 ms AND `open_shared` on that file SHALL still return a connection AND the same append SHALL be stored once the lock is released.
- WHEN two threads, each on its own `open_shared` connection to one file, make 150 writing calls each, starting every call together at a barrier, THEN all 300 source events SHALL be stored AND each thread's events SHALL be in the order it sent them by `seq` AND `rebuild_intentions` SHALL leave `intention` and `intention_word` exactly as the two threads left them.
- WHEN `path` is `:memory:` or empty THEN `open_shared` SHALL return `NotWal` naming the mode SQLite kept (`memory`, `delete`).
- WHEN `busy_ms` is above 2147483647 THEN `open_shared` SHALL return `Invalid("busy_ms: must be at most 2147483647")` AND SHALL create no file.
- WHEN `open(path)` is called THEN it SHALL behave as before this step: all 171 earlier tests pass unedited.

**Verify:** from the repo root. Run on `main` at `cfa1eb3` on 2026-11-13 before this ticket was written: `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` gave `171 passed; 0 failed`; `python3 -m pytest contract/ -q` gave `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets` printed nothing. After the first commit:
- `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` → `175 passed; 0 failed` (171 old, 4 new);
- `python3 -m pytest contract/ -q` → `7 passed`;
- `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets` → prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`:
  ```
  f=engine/src/lib.rs; o=$(git show origin/main:$f | sed -n '/^mod tests {/,$p' | sed '$d')
  n=$(sed -n '/^mod tests {/,$p' $f); [[ "$n" == "$o"$'\n'* ]] && echo locked-ok || echo LOCK-BROKEN
  ```
- `git diff origin/main --stat -- engine/src/lib.rs` → `240 insertions(+)` and no deletion (227 in the first planner run, 9 more for the per-round barrier and 4 for the `2_147_483_647` assertion; if the real number differs, the builder says so and why); `git diff origin/main -- engine/src/lib.rs | grep -c '^-[^-]'` → `0`.

**Breaks.** After the first commit, apply each break alone to production code (above `#[cfg(test)]`), run `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, check the result, and restore with `git checkout -- engine/src/lib.rs`. Run them one at a time, with nothing else heavy running: test 2 reads a clock. Each must give exactly the count and the failing tests named. Breaks 1 to 4 remove one guard each. Breaks 5 and 6 are checks that the other tests have teeth.

| # | Break, in `open_shared` | Expected result |
|---|---|---|
| 1 | Delete the line `conn.busy_timeout(std::time::Duration::from_millis(u64::from(busy_ms)))?;` (the timeout stays rusqlite's 5000) | `174 passed; 1 failed`: `open_shared_sets_the_busy_timeout_it_is_given` |
| 2 | Delete the three lines `if mode != "wal" {`, `return Err(OpenSharedError::NotWal(mode));`, `}` and rename `let mode` to `let _mode` (the mode SQLite kept is not checked) | `174 passed; 1 failed`: `open_shared_refuses_what_no_other_process_can_open` |
| 3 | Delete the five lines from `let mode: String =` to the `}` that closes `if mode != "wal"` (no switch to WAL and no check) | `173 passed; 2 failed`: `open_shared_puts_the_file_in_wal_mode_and_keeps_foreign_keys`, `open_shared_refuses_what_no_other_process_can_open` |
| 4 | Delete the three lines `if busy_ms > i32::MAX as u32 {`, `return Err(OpenSharedError::Invalid("busy_ms: must be at most 2147483647"));`, `}` (rusqlite then panics) | `174 passed; 1 failed`: `open_shared_refuses_what_no_other_process_can_open` |
| 5 | check: `u64::from(busy_ms)` becomes `0` (never wait) | `173 passed; 2 failed`: `open_shared_sets_the_busy_timeout_it_is_given`, `two_shared_connections_in_two_threads_lose_no_write` |
| 6 | check: `conn.pragma_update_and_check(None, "journal_mode", "WAL", \|row\| row.get(0))?;` becomes `conn.pragma_query_value(None, "journal_mode", \|row\| row.get(0))?;` (the mode is read, never set) | `172 passed; 3 failed`: `open_shared_puts_the_file_in_wal_mode_and_keeps_foreign_keys`, `open_shared_sets_the_busy_timeout_it_is_given`, `two_shared_connections_in_two_threads_lose_no_write` |

Restore and rerun to 175 passed. `cargo-mutants` 27.1.0 is on the planner's machine (issue #129); the builder runs `cargo mutants --in-diff` on the diff and reports any mutant that survives instead of fixing it here. The senior review of PR #139 ran it: F-51.1 had 6 mutants, 3 caught, 2 unviable, and 1 missed (`>` to `>=` at the `i32::MAX` check), which the `2_147_483_647` assertion in test 2 now kills; F-51.2 had 4 mutants, 3 caught, 1 unviable, 0 missed.

**Must not:** change `open` or any existing production line; edit, skip, reorder, or delete an existing test or helper (the block check must print `locked-ok`); add a dependency or a feature flag to `Cargo.toml`; set `synchronous`, `locking_mode`, `wal_autocheckpoint`, `foreign_keys`, or any other pragma; add a retry, a sleep, or a clock read to production code; create a directory, change a file mode, or choose a path; add a binary, a command, a hook, or anything under `~/.claude`; lower the bundled SQLite below 3.51.3; loosen or remove the two time bounds in test 2 to make it pass (a failure there is a finding: stop and report it); write a source event, or touch `append_source_event`, `intend`, the request calls, or `rebuild_intentions`; build F-51.2 or anything else of F-51 in this PR; do a global replace of a PR-number placeholder (issue #114); edit `../mvp/` or `../contract/`. If a count, a test result, or a break result differs from this ticket, stop and report it.
**Patch or fix:** Fix — adds the call R-7 needs before more than one process may use a file: an explicit busy timeout and WAL mode, with tests that the timeout is the one passed, that two connections lose no write, and that the log they wrote replays to the live rows.
**Research flags** (not this step's to close; each is written here so it is not lost):
- **Network and synced folders (lookup, done; a limit, not a guess).** sqlite.org/wal.html, read live 2026-11-13: "All processes using a database must be on the same host computer; WAL does not work over a network filesystem." `open_shared` cannot detect such a folder and was not tested on one. Whether an iCloud-synced folder is safe is not known (confidence 0.5); F-51.4 keeps the file out of one and says so.
- **The first open (for F-51.4).** A command that calls `open_shared` gets `SQLITE_BUSY` at once in about 1 round in 50 when 16 callers create the file together (limit 1). F-51.4 decides: call again, or create the file once at install time, or fail open. The planner's lean is to call again while the hook's time budget allows.
- **Other systems.** Every number here is from macOS 27.0 on APFS. Linux and Windows were not run, and the repository has no CI workflow that would run them.
- **A read-only file.** The three read-only rows of the table were run by hand as a normal user. They are not in the suite, because a test that removes write permission passes for `root`.
**Out of this step:** the file's location, its mode, and its directory (F-51.4); a backup (P08); a command, a hook, or an MCP server (F-51.4 to F-51.9); the R-7 write-up, which closes R-7 and rewrites spec §11 (F-51.0, needs the owner's go); a second writer on the Light Harness file (R-4).

### F-51.2 — A consumer event's body over 8192 bytes is refused, not cut

**Status:** ready. The owner chose scope (a), every consumer's events, on 2026-11-13 ("do it", after the planner recommended it; **Owner decision** 1). Ticket filled 2026-11-13 by a Fable 5.2 planner, from `main` at `cfa1eb3`; not built. The owner gave the number (8192 bytes; memo D-060 item 6). The code, the two tests, and the seven breaks below were run on a scratch copy of `cfa1eb3` (**Verify**, **Breaks**).
**PR:** one.
**Depends on:** no step and no research flag; the owner's scope decision (**Owner decision** 1) is made. The counts below are for `main` at `cfa1eb3`, 171 tests. F-51.1 can be built at the same time; the two PRs touch the same places (the end of `mod tests`, one sentence of the Status paragraph at the top of this file, and neighbouring bullets in `../.claude/CLAUDE.md`), so the second to merge rebases, refreshes its counts (171 becomes the count on `main`) and its "after `<test name>`" anchor, and stops if a break no longer fails exactly the tests named.
**Blocks:** F-51.8 (the coding-agent recorder relies on the engine refusing an event its own trimming let through). F-51.3 (the redactor) reads the constant when it trims, but can be built first with the number written out.
**Research:** none. Every caller, every existing body, and the rebuild were read in the code and run (**Today**).
**Model:** Sonnet 5.5, high effort — the ticket gives every line of code and test and every break. It is a size rule, not a secrets or trust-label rule, so P10's row in `prd/index.md` leaves it with the builder.
**Senior review:** required — it changes the shape of stored data: what `append_source_event` accepts into the log, for every consumer, where the log is append-only and a wrong limit cannot be taken back from rows already written. P10's rule in `prd/index.md` also asks for a senior review on every PR. Opus 5.5, in a session that did not build it. A Grok 4.7 second opinion is not booked for this step; it would need the owner's go if billed.
**Confidence:** 0.90, for the recommended scope — the code and tests were run here (173 passed), each of the seven breaks fails exactly the one test named, and no test, fixture, or contract case stores a body over the limit. Not higher because nothing has ever sent a real coding-agent or Light Harness event, so 8192 is a judged number, not a measured one.
**Serves:** R-7 ("the size limit per event") and the owner's answer (memo D-060 item 6); P01 §10 D2 and spec §12 E ("a size limit per event"); P00 rule 7 (malformed is not stored, and the error names the field); `../PRD.md` §0 (no session-transcript store: one event cannot carry a whole transcript); P00 rule 10 and NFR-6 (the rebuild still replays every stored body).
**Files:** `../engine/src/lib.rs` (one constant, six doc-comment lines, one three-line check, two tests); `steps.md` (one sentence of the Status paragraph at the top, and this ticket's **Status**); `prd/P00-foundation.md` (§4 one table cell, §5 one sentence); `prd/P01-intentions.md` (§10 D2, one sentence); `intentions-v1.md` (§10 one sentence, §12 E one sentence); `../.claude/CLAUDE.md` (one bullet).
**Locked tests:** `../engine/src/lib.rs` from `mod tests {`: all 171 tests on `main` at `cfa1eb3` and their helpers. The two new tests go at the end of the block, after the last test (`rebuild_equals_live_for_text_with_a_separate_accent`), just before the block's closing `}`. Each imports what it needs with a `use` line inside its own function. They use only helpers that exist (`intention_path`, `create_words`, `word_cue`, `cue_event`, `append_new`, `event_count`, `fire_state`, `dormant`, `fired_by`); do not redefine any, and add no helper.
**Today:** read in `../engine/src/lib.rs` at `cfa1eb3` and run on a scratch copy.
1. **Where events are appended.** One private function writes every `source_event` row: `insert_source_event` (lines 569 to 598). It has three callers. `append_source_event` (lines 390 to 406; the insert is line 400) is the public call for every consumer kind; it refuses a `kind` that starts with `intention.` (lines 394 to 398) and has no rule about the body, so a body of any length is stored, an empty one included. `intend` (the insert is line 1271) and `request_intention` (line 1680, behind `ack_intention`, `cancel_intention`, and `rearm_intention`) write the `intention.` kinds and call the insert directly.
2. **The limits already there.** `INTENTION_BODY_MAX_BYTES` is 4096 (line 909). `intend` refuses a body that is empty or over it with `Invalid("body: must be 1 to 4096 bytes")` (lines 1224 to 1225); a request refuses a body over it with `Invalid("body: must be at most 4096 bytes")` (lines 1676 to 1677). Both count bytes. Neither goes through `append_source_event`. No other field has a limit (memo O-038 and O-041, open).
3. **Which kinds a limit in `append_source_event` hits.** Every kind that does not start with `intention.`: today that is `test.event`, `lh.observation`, and `other.kind` in the tests, and later whatever the Light Harness and coding-agent adapters send. The four `intention.` kinds never reach it, and their 4096 is already below 8192, so they are unchanged.
4. **Nothing stored today is over the limit.** With the check in place all 171 tests still pass, so no test appends a consumer body over 8192 bytes. The seven files in `../fixtures/` hold no string over 63 bytes, and the files in `../contract/` are Python sources of at most 1,167 bytes; `python3 -m pytest contract/ -q` gives `7 passed` and does not call the engine. The crate has no caller outside its own tests.
5. **The rebuild.** `rebuild_intentions` reads each stored body from the log (line 2002) and hands it to `fire_word_cues` (line 2042). It never calls `append_source_event`, so it checks no limit, and it must not start to: spec §9 and P00 rule 8 say a replay never decides again, and a row that is already in the log is the truth (P00 rule 1). A body over 8192 bytes can be in a log only if the file was written before this step or by something other than `append_source_event`.
6. **Redaction does not exist yet** (F-51.3). The owner's number is "8192 bytes after redaction". The engine cannot know whether a body was redacted; it counts the bytes it is given. "After redaction" becomes true by the order of calls in the adapter (F-51.8): redact, cut to `EVENT_BODY_MAX_BYTES`, then append. Until then nothing sends the engine a coding-agent event.

**Owner decision** (answered 2026-11-13: (a)):
1. **Does the 8192-byte limit apply to every consumer's events, or only to coding-agent events?** The owner said the number (memo D-060 item 6, in answer to the R-7 review's question about the coding agent), not the scope. The R-7 senior review asked for it in `append_source_event` for every consumer and called it "a P00-wide rule".
   - **(a) Every event that goes through `append_source_event`**, whatever its kind and whichever consumer sends it. Recommended, and what this ticket builds.
   - **(b) Only kinds with a coding-agent prefix.** Needs a kind name that does not exist yet (F-51.0 has not been written), a new row in P00 rule 5's table of reserved prefixes, and a second ticket.
   - Why (a): (1) a check that reads the kind is skipped by the first adapter that uses another kind, and P00 rule 5 leaves consumer kinds as free text; (2) the log is append-only, so a limit can be raised later without touching a stored row, but it cannot be lowered below rows already written, which makes "start tight for everyone" the choice that can be undone; (3) `../PRD.md` §0 rules out a session-transcript store for every consumer, not only the coding agent; (4) nothing stored or tested today is over the limit, so (a) breaks nothing; (5) it is one constant and three lines, and (b) is a prefix rule, a naming decision, and a second place to forget.
   - What (a) costs: Light Harness is not built, and its contract (`light-harness-integration.md`) names no size for an observation's text. If a Light Harness event ever needs more than 8192 bytes, `append_source_event` will refuse it until the owner raises the constant or asks for a limit per kind. That would be a new step with its own senior review.

**Planner choices** (open to the senior reviewer's objection):
1. The check sits in `append_source_event`, after the kind check and before the transaction, not in `insert_source_event`: the insert returns a database error and has no `Invalid`, and `intend` and the request calls already refuse a longer body with their own messages before they reach it.
2. The kind is checked first, so a reserved kind with a long body still gets the kind's message. One of the two has to be first; the kind check was there first.
3. The limit is checked before the insert, so a repeat of a stored `event_id` with a body over the limit returns `Invalid`, not `AlreadyStored`. That is P00 rule 7 (malformed is not stored and names the field), and it is how the kind check already behaves.
4. `EVENT_BODY_MAX_BYTES` is `pub`, like `DUE_DEFAULT_MAX_ITEMS`: the adapter that cuts text before it appends must cut to the same number the engine refuses at.
5. The message holds the number as text (`body: must be at most 8192 bytes`), as the two 4096 messages do, because `Invalid` carries a `&'static str`. The test pins both the constant and the message, so they cannot drift apart unseen (break 6).
6. An empty body is still stored by `append_source_event`, as today. This step adds an upper limit only.
7. No limit is added to `session_id`, `task_id`, `trace_ids`, `contract_version`, `kind`, `principal_id`, `audience`, or `event_id` (memo O-038 and O-041 stay open), so this step bounds the body, not the size of a row.

**Change:** two commits: the code and tests, then the docs.
1. **Code, first commit.** Three edits in `../engine/src/lib.rs`, all above `#[cfg(test)]`.
   - Directly above the line ``/// Why `append_source_event` failed. `Invalid` names the field and means`` add, with the blank line after it:

```rust
/// The most bytes of `body` one event may carry through
/// `append_source_event` (F-51.2; the owner's number, memo D-060 item 6).
/// Bytes, not characters. An adapter that shortens text before it appends
/// reads the limit from here.
pub const EVENT_BODY_MAX_BYTES: usize = 8192;

```

   - In the doc comment of `append_source_event`, directly after the line `/// match is case-sensitive.`, add these six lines:

```rust
///
/// A `body` longer than `EVENT_BODY_MAX_BYTES` (8192 bytes, not characters)
/// is refused with `Invalid` and nothing is written, a repeat of a stored
/// `event_id` included. The body is never cut. The kind is checked first.
/// `intend` and the request calls keep their own limit of 4096 bytes, and
/// `rebuild_intentions` replays a stored body of any length.
```

   - In `append_source_event`, directly above its line `    let tx = conn.unchecked_transaction()?;` (the one followed by `    let report = insert_source_event(&tx, event)?;`), add:

```rust
    if event.body.len() > EVENT_BODY_MAX_BYTES {
        return Err(AppendError::Invalid("body: must be at most 8192 bytes"));
    }
```

2. **Tests, same commit.** At the end of `mod tests` (after `rebuild_equals_live_for_text_with_a_separate_accent`, before the block's closing `}`), add these two tests. Copy them exactly, including the blank line before each `#[test]`. Run the suite: 173 passed (171 old, 2 new). Commit: `F-51.2: a consumer event's body over 8192 bytes is refused, not cut`.

```rust
    #[test]
    fn append_refuses_a_body_over_8192_bytes_and_stores_nothing() {
        use super::{AppendError, EVENT_BODY_MAX_BYTES};
        let path = intention_path("body-cap");
        let conn = open(&path).expect("open");
        assert_eq!(EVENT_BODY_MAX_BYTES, 8192);
        create_words(&conn, "evt_bc_1", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_bc_small", "nothing to see"));
        let events = event_count(&conn);
        let over = format!("deploy staging {}", "x".repeat(8178));
        assert_eq!(over.len(), 8193);
        // 4097 characters but 8194 bytes: the limit counts bytes.
        let wide = "\u{e9}".repeat(4097);
        assert_eq!((wide.chars().count(), wide.len()), (4097, 8194));
        // A new id, a wide body, and a repeat of a stored id are all refused.
        for (event_id, body) in [
            ("evt_bc_over", over.as_str()),
            ("evt_bc_wide", wide.as_str()),
            ("evt_bc_small", over.as_str()),
        ] {
            let result = append_source_event(&conn, &cue_event(event_id, body));
            assert!(
                matches!(result, Err(AppendError::Invalid("body: must be at most 8192 bytes"))),
                "{event_id}: {result:?}"
            );
        }
        assert_eq!(event_count(&conn), events);
        assert_eq!(read_source_event(&conn, "evt_bc_over").expect("read"), None);
        assert_eq!(
            read_source_event(&conn, "evt_bc_small").expect("read").as_deref(),
            Some("nothing to see")
        );
        assert_eq!(fire_state(&conn, "evt_bc_1"), dormant());
        // The kind is checked first.
        let reserved = NewSourceEvent {
            kind: "intention.create",
            ..cue_event("evt_bc_kind", &over)
        };
        assert!(matches!(
            append_source_event(&conn, &reserved),
            Err(AppendError::Invalid(
                "kind: the intention. prefix is reserved for intention calls"
            ))
        ));
        // Exactly 8192 bytes is stored whole, not cut, and cues as usual.
        let full = format!("deploy staging {}", "x".repeat(8177));
        assert_eq!(full.len(), 8192);
        append_new(&conn, &cue_event("evt_bc_full", &full));
        assert_eq!(
            read_source_event(&conn, "evt_bc_full").expect("read").as_deref(),
            Some(full.as_str())
        );
        assert_eq!(fire_state(&conn, "evt_bc_1"), fired_by("evt_bc_full"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_replays_a_stored_body_over_8192_bytes() {
        use super::{insert_source_event, rebuild_intentions};
        let path = intention_path("body-cap-rebuild");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_bcr_1", "check the migration", &word_cue(&["deploy", "staging"]));
        // A row as a file written before the limit could hold it: the insert
        // behind the append, which has no limit and fires nothing.
        let over = format!("deploy staging {}", "x".repeat(8178));
        assert_eq!(
            insert_source_event(&conn, &cue_event("evt_bcr_e1", &over)).expect("insert"),
            AppendReport::Stored
        );
        assert_eq!(fire_state(&conn, "evt_bcr_1"), dormant());
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(fire_state(&conn, "evt_bcr_1"), fired_by("evt_bcr_e1"));
        assert_eq!(
            read_source_event(&conn, "evt_bcr_e1").expect("read").map(|body| body.len()),
            Some(8193)
        );
        let _ = std::fs::remove_file(&path);
    }
```

   What each pins:
   1. `append_refuses_a_body_over_8192_bytes_and_stores_nothing`: the constant is 8192; a body of 8193 bytes, a body of 4097 characters that is 8194 bytes, and a repeat of a stored `event_id` with a body of 8193 bytes are each refused with `Invalid("body: must be at most 8192 bytes")`; no row is added, the stored event keeps its first body, and a reminder whose words are in the refused text stays `dormant`; a reserved kind with a long body gets the kind's message; a body of exactly 8192 bytes is stored whole and fires the reminder.
   2. `rebuild_replays_a_stored_body_over_8192_bytes`: a row of 8193 bytes written by the insert behind the append, as a file from before this step could hold it, is replayed by `rebuild_intentions`: the rebuild succeeds, the reminder its words cue is fired by it, and the stored body is still 8193 bytes.
3. **Breaks, after the commit.** Run the breaks in **Breaks**, one at a time, restoring with `git checkout -- engine/src/lib.rs` after each. Commit first: the restore brings back the committed file.
4. **Docs, second commit, after the breaks.** The PR's number goes in one place, this ticket's **Status**, written below as `PR #<F-51.2>`. Replace it by hand; never do a global replace (issue #114).
   - `steps.md`: in the Status paragraph at the top, `F-51.2 (a consumer event's body over 8192 bytes is refused, not cut) is ready` becomes `F-51.2 (a consumer event's body over 8192 bytes is refused, not cut) is done`. Set this ticket's **Status** to `done, PR #<F-51.2>` with what was learned (the counts seen, each break's result, anything that differed, and the owner's answer to decision 1 with its date).
   - `prd/P00-foundation.md` §4: the table cell `` `body` `` becomes `` `body` (at most 8192 bytes through `append_source_event`, F-51.2) ``. In §5, at the end of the bullet that starts `` - `append_source_event(conn, &NewSourceEvent) ``, add the sentence `` Since F-51.2 it also refuses a `body` over `EVENT_BODY_MAX_BYTES` (8192 bytes) with `AppendError::Invalid`, storing nothing; the rebuild does not check stored bodies. ``
   - `prd/P01-intentions.md` §10, row D2: at the end of the answer cell, after `Detail and the flag on the word-set rule: spec §11.`, add `` *(F-51.2)* The size limit is 8192 bytes of `body` per event; the engine refuses a longer one and never cuts it (memo D-060 item 6). ``
   - Registers that say "proposed" or "ticketed": in `prd/P00-foundation.md` §9, the F-51.2 sentence of the paragraph that starts `Proposed, not built (2026-11-13):` says it is built (PR #<F-51.2>); in `prd/P01-intentions.md` §9, the F-51.2 note gets "(done, PR #<F-51.2>)"; in `prd/index.md`, the P10 row is updated as in F-51.1's docs step. Whichever of F-51.1 and F-51.2 merges second finishes the row. Replace by hand; never a global replace (issue #114).
   - `intentions-v1.md`: in §10, `F-51.2 (the 8192-byte body limit) is ready` becomes `F-51.2 (the 8192-byte body limit) is done`. In §12 E, after `the owner makes it from a terminal (§11).`, add `` *(F-51.2)* The limit is 8192 bytes of `body` per event; the engine refuses a longer one and never cuts it. ``
   - `../.claude/CLAUDE.md`: after the F-63 bullet (or after the F-51.1 bullet if it is there), add `- F-51.2: `append_source_event` refuses a `body` over `EVENT_BODY_MAX_BYTES` (8192 bytes, not characters) with `Invalid("body: must be at most 8192 bytes")` and stores nothing, a repeat of a stored `event_id` included; it never cuts a body. The limit applies to every consumer kind (owner decision, memo D-060 item 6 and the scope answer). `intend` and the request calls keep 4096, and `rebuild_intentions` replays a stored body of any length. The body is counted as given: no redaction exists yet (F-51.3). No other field has a limit.`

**Acceptance:**
- WHEN `append_source_event` is given a `body` of more than 8192 bytes THEN it SHALL return `AppendError::Invalid("body: must be at most 8192 bytes")` AND SHALL store no row AND SHALL fire no reminder.
- WHEN the `body` is 8192 bytes or fewer THEN `append_source_event` SHALL store it whole, byte for byte, AND SHALL fire the reminders it cues, as before.
- WHEN the `body` holds 4097 two-byte characters (8194 bytes) THEN it SHALL be refused: the limit counts bytes, not characters.
- WHEN the `event_id` is already stored AND the new `body` is over 8192 bytes THEN the call SHALL return that same `Invalid` AND the stored body SHALL stay as it was.
- WHEN the `kind` starts with `intention.` AND the `body` is over 8192 bytes THEN the call SHALL return the kind's `Invalid`.
- WHEN the log already holds a consumer event whose body is over 8192 bytes THEN `rebuild_intentions` SHALL replay it as any other event AND SHALL NOT fail.
- WHEN `intend`, `ack_intention`, `cancel_intention`, or `rearm_intention` is called THEN its body limit SHALL stay 4096 bytes with its own message: all 171 earlier tests pass unedited.

**Verify:** from the repo root. Run on `main` at `cfa1eb3` on 2026-11-13 before this ticket was written: `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` gave `171 passed; 0 failed`; `python3 -m pytest contract/ -q` gave `7 passed`; `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets` printed nothing. After the first commit:
- `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1` → `173 passed; 0 failed` (171 old, 2 new);
- `python3 -m pytest contract/ -q` → `7 passed`;
- `cargo clippy --manifest-path engine/Cargo.toml --quiet --all-targets` → prints nothing;
- the section 19 block check against `origin/main` prints `locked-ok`:
  ```
  f=engine/src/lib.rs; o=$(git show origin/main:$f | sed -n '/^mod tests {/,$p' | sed '$d')
  n=$(sed -n '/^mod tests {/,$p' $f); [[ "$n" == "$o"$'\n'* ]] && echo locked-ok || echo LOCK-BROKEN
  ```
- `git diff origin/main --stat -- engine/src/lib.rs` → `94 insertions(+)` and no deletion; `git diff origin/main -- engine/src/lib.rs | grep -c '^-[^-]'` → `0`.

**Breaks.** After the first commit, apply each break alone to production code (above `#[cfg(test)]`), run `cargo test --manifest-path engine/Cargo.toml -- --test-threads=1`, check the result, and restore with `git checkout -- engine/src/lib.rs`. Each must give exactly the count and the one failing test named. Break 1 removes the guard. Breaks 2 to 7 are the ways the guard could be wrong and still look right.

| # | Break | Expected result |
|---|---|---|
| 1 | In `append_source_event`, delete the three lines of the body check | `172 passed; 1 failed`: `append_refuses_a_body_over_8192_bytes_and_stores_nothing` |
| 2 | `event.body.len() > EVENT_BODY_MAX_BYTES` becomes `event.body.len() >= EVENT_BODY_MAX_BYTES` (8192 bytes is refused) | `172 passed; 1 failed`: `append_refuses_a_body_over_8192_bytes_and_stores_nothing` |
| 3 | `event.body.len()` becomes `event.body.chars().count()` (characters, not bytes) | `172 passed; 1 failed`: `append_refuses_a_body_over_8192_bytes_and_stores_nothing` |
| 4 | Move the three lines of the body check above the `if event.kind.starts_with("intention.") {` block (the body is checked before the kind) | `172 passed; 1 failed`: `append_refuses_a_body_over_8192_bytes_and_stores_nothing` |
| 5 | In `rebuild_intentions`, after `let body: String = row.get(1)?;`, add the lines below (the rebuild applies the limit) | `172 passed; 1 failed`: `rebuild_replays_a_stored_body_over_8192_bytes` |
| 6 | `pub const EVENT_BODY_MAX_BYTES: usize = 8192;` becomes `pub const EVENT_BODY_MAX_BYTES: usize = 4096;` (the message still says 8192) | `172 passed; 1 failed`: `append_refuses_a_body_over_8192_bytes_and_stores_nothing` |
| 7 | Replace the three lines of the body check with the lines below (a long body is cut at a character boundary and stored) | `172 passed; 1 failed`: `append_refuses_a_body_over_8192_bytes_and_stores_nothing` |

Break 5 adds, with the file's own indent:

```rust
            if body.len() > EVENT_BODY_MAX_BYTES {
                return Err(RebuildError::Unreplayable {
                    event_id,
                    reason: "body: must be at most 8192 bytes",
                });
            }
```

Break 7 puts in place of the check:

```rust
    let cut;
    let event = if event.body.len() > EVENT_BODY_MAX_BYTES {
        let mut end = EVENT_BODY_MAX_BYTES;
        while !event.body.is_char_boundary(end) {
            end -= 1;
        }
        cut = NewSourceEvent { body: &event.body[..end], ..*event };
        &cut
    } else {
        event
    };
```

Restore and rerun to 173 passed. `cargo-mutants` 27.1.0 is on the planner's machine (issue #129); the builder runs `cargo mutants --in-diff` on the diff and reports any mutant that survives instead of fixing it here. The senior review of PR #139 ran it: F-51.1 had 6 mutants, 3 caught, 2 unviable, and 1 missed (`>` to `>=` at the `i32::MAX` check), which the `2_147_483_647` assertion in test 2 now kills; F-51.2 had 4 mutants, 3 caught, 1 unviable, 0 missed.

**Must not:** start before the owner has answered decision 1, or build scope (b) from this ticket; cut, shorten, hash, or rewrite a body; add the check to `insert_source_event`, `intend`, `request_intention`, `rebuild_intentions`, `replay_create`, `replay_request`, or `fire_word_cues`; change `INTENTION_BODY_MAX_BYTES`, either 4096 message, or the kind check; refuse an empty body; add a limit to any other field (memo O-038, O-041); add a table, a column, an index, a setting, or a dependency; add a redactor, a `<private>` rule, or any coding-agent kind name (F-51.3, F-51.8); edit, skip, reorder, or delete an existing test or helper (the block check must print `locked-ok`); add a helper or a `use` line outside a test function; build F-51.1 or anything else of F-51 in this PR; do a global replace of a PR-number placeholder (issue #114); edit `../mvp/` or `../contract/`. If a count, a test result, or a break result differs from this ticket, stop and report it.
**Patch or fix:** Fix — adds the per-event size limit R-7 asked for and the owner set: `append_source_event` refuses a body over 8192 bytes and names the field, so an adapter that forgets to cut its text fails loudly instead of storing more, and the rebuild is pinned to replay whatever is already stored.
**Research flags** (not this step's to close; each is written here so it is not lost):
- **Is 8192 the right number?** Not measured: no real coding-agent or Light Harness event has been sent. The R-7 reviewer's own confidence in the number was 0.6, and the owner chose it. The first week of real events (F-51.8) should report how many were cut by the adapter and how many the engine refused; refused should be zero.
- **The stored form of tool output (for F-51.8).** The owner's answer (memo D-060 item 7) stores tool output as a sorted set of its words. A long output's word set can itself pass 8192 bytes, so F-51.8 must cut or withhold it before it appends; the engine will refuse it otherwise.
- **Row size is still unbounded.** Only `body` gets a limit here; the envelope fields have none (memo O-038, O-041).
**Out of this step:** redaction and the `<private>` rule (F-51.3); cutting text to the limit with a head, a marker, and a tail (the adapter's job, F-51.3 and F-51.8); a limit per kind or per consumer; a setting for the number; the R-7 write-up (F-51.0).
