# Prior art: egg and egglog — do FAUNA's hard problems need them?

Status: reference notes, written 2026-11-14. Not a design and not a dependency. The open question is [R-11](../research.md#r-11--does-a-datalog-rule-layer-such-as-egglog-beat-plain-sqlite-for-faunas-recursive-problems).

## Source

- [egraphs-good/egg](https://github.com/egraphs-good/egg): Rust, MIT. As of 2026-11-14, `gh api repos/egraphs-good/egg` (live) reported about 1,865 stars, last pushed 2026-09-28. Latest crate 0.11.0 (crates.io API, live, published 2025-12-04).
- [egraphs-good/egglog](https://github.com/egraphs-good/egglog): Rust, MIT. As of 2026-11-14, about 882 stars, last pushed 2026-11-12. Latest crate 3.0.0 (crates.io API, live, published 2026-08-19). Shallow clone at commit `d89bc58` (2026-11-11), read 2026-11-14. Nothing was built or run.
- Licence: MIT is permissive. FAUNA takes ideas only; if code were ever reused, its notice would travel with it.

## What they are, in plain words

- An **e-graph** stores many expressions that are known to be equal as one group, so a program can try every rewrite at once and then pick the cheapest form. **egg** is a library for that. Its users build compilers, optimisers, and verifiers (its README).
- **Datalog** is a rule language: "if these facts hold, add that fact". The engine applies the rules until nothing new appears. **egglog** joins the two: Datalog rules over a database whose rows can also be merged when they are proved equal.
- In n8n terms: a loop node that keeps running "if A and B then C" until no new item comes out, plus a step that merges duplicate items into one.

## What was checked in the egglog source (`d89bc58`)

| Feature | Found | Evidence |
|---|---|---|
| Rules, rule sets, and run limits | yes | `(rule` in 107 test files; `(run-schedule` in 35; `(saturate` in 32 |
| Merge functions (what to do when two values meet) | yes | `:merge` in 48 test files |
| Removing facts | yes | `(delete` in 8 test files; `(subsume` in 12 |
| Undo to a checkpoint | yes | `(push` / `(pop` in about 20 test files each |
| Proofs (why a fact holds) | partial | a read-only proof API in egglog's own src/lib.rs (`pub mod proof`); issue [#645 "Proofs"](https://github.com/egraphs-good/egglog/issues/645) open since 2025-08-11 |
| Load facts from files | yes | CLI flag `-f fact-directory` (README) |
| Save and restore a whole database | no | issue [#833 "Serialize & Deserialize"](https://github.com/egraphs-good/egglog/issues/833) open since 2026-03-22; `egraph-serialize` exports for visualisation |
| Stability | breaking majors about every six months | CHANGELOG: 1.0.0 2025-10-18, 2.0.0 2026-02-11, 3.0.0 2026-08-18, each with breaking changes |
| Size | 24 direct non-optional dependencies | crates.io dependency list for 3.0.0, live |

## FAUNA's hard problems, one by one

The question asked: will FAUNA need egg or egglog for its complex problems? Each row names the plain baseline that a rule engine would have to beat. The engine today has no recursive query at all (a search for `WITH RECURSIVE` under `../../engine/src` found nothing, 2026-11-14).

| FAUNA problem | What a rule engine would do | Plain baseline | Verdict |
|---|---|---|---|
| P09: chain verified place-to-place edges into a route | transitive closure, the textbook Datalog job | SQLite `WITH RECURSIVE` over the edge table | **Candidate.** Worth measuring only if route rules multiply beyond "follow verified edges". |
| P12: decide that two names are one person | union-find with congruence: merging two ids also merges everything keyed on them | an explicit, confirmed merge table | **Rejected for automatic merging.** FR-3 and FR-56 require a confirmed write for identity, and NFR-13 forbids merging different entities. A merge that spreads on its own is the risk, not the cure. |
| P08: find every derived record that came from an erased source | recursive lineage | SQLite `WITH RECURSIVE` over lineage rows | **Not needed.** An in-memory egglog copy would also be one more copy that erasure must reach (FR-25). |
| P04: which fact version applies in which context | a few context rules | SQL filters on scope and validity | **Not needed** at v1 size. |
| P02: when are two events "the same" for the habituation counter | rewrite both to a canonical form | a normaliser function plus an exact key | **Not needed.** e-graph rewriting is built for program terms, not short event text. |
| FR-21, R-7: who may close or adopt a reminder | policy rules | a handful of Rust checks with break tests | **Not needed.** |
| Checking the engine's own rules | write FAUNA's rules a second time in Datalog and compare outputs on random fixtures | the existing unit and property tests | **Most promising use, unproven.** A dev-only test oracle, never shipped. It would catch a Rust rule that drifts from its written spec. |

egg, on its own, fits none of the rows: FAUNA has no term-rewriting or optimisation job.

## Disposition

- **Not needed now.** No written PRD stage requires a rule engine, and every row above has a SQLite baseline that already works.
- **Kept as a research item:** R-11 measures egglog against SQLite on P09 routes, P08 lineage, and as a test oracle, after the P11 evaluation harness exists.
- **Risks if it is ever adopted:** no save and restore of its database (issue #833), so it can only be a rebuildable side copy of the SQLite log; breaking major versions about twice a year; a rule set can run long without a schedule limit; and any new dependency needs the owner's go.
