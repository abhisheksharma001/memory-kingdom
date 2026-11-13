# FAUNA research flags

Status: active v3 research log. These are unknowns, not implied facts or permission to build the blocked work.

This is the legacy single-writer research log. R-1 through R-6 were allocated together during the v3 reconciliation before lane activation. Do not issue competing IDs from parallel sessions. After Git and collision-safe lane tooling exist, new lane record IDs must come from that tool; this log remains history unless deliberately migrated.

## R-1 — Does standalone governed agent memory have sufficient buyer demand?

**Where:** `PRD.md` §0 Money ceiling, §2 Problem and product wedge, §10 D6 · standalone business continuation.
**Find out:** Interview ten agent-platform engineers at regulated organizations using the TRIAGE panel and kill criteria. Establish whether platform-native memory plus in-house infrastructure covers their next twelve months, whether forgotten follow-ups rank among their top three pains, and whether erasure receipts/residency change procurement. Different answers decide between standalone product, open-source library, internal-only FAUNA, or stopping the business track.
**Depends on:** owner-approved interview panel and recruitment.
**Blocks:** D6 standalone server investment, go-to-market spend, standalone GO claim.
**Research:** deep · primary interviews plus current official platform documentation.
**Model:** strongest available model for synthesis only; human interviews supply the missing evidence.
**Confidence:** 0.35 (low) — no buyer interviews have been completed; historical platform documentation cannot answer demand.
**Review:** higher model after evidence collection; model review cannot substitute for interviews.
**Serves:** frozen-goal business viability and money ceiling.
**Status:** open.
**Answer:** unknown. TRIAGE remains CONDITIONAL GO for the standalone business; internal Light Harness reuse is a separate value hypothesis.

## R-2 — What pricing and packaging would buyers accept?

**Where:** `PRD.md` §3 Users and jobs and §10 D6 · standalone offer.
**Find out:** Determine whether interviewed buyers value local software, self-hosted server, managed service, support, or compliance operations; obtain acceptable pricing units and ranges rather than anchoring on vendor list prices. The answer changes packaging and whether a managed control plane is justified.
**Depends on:** R-1 interview panel.
**Blocks:** pricing page, managed-cloud business case, revenue forecasts.
**Research:** deep · buyer evidence and current primary-source competitor pricing at decision time.
**Model:** strongest available model for trade-off synthesis after evidence exists.
**Confidence:** 0.20 (low) — no FAUNA-specific willingness-to-pay evidence exists.
**Review:** higher model and Abhishek business decision.
**Serves:** standalone product viability; not required for F-01 or local internal evaluation.
**Status:** open.
**Answer:** unknown; no price is adopted in PRD v3.

## R-3 — Do FAUNA lifecycle and recovery policies improve results against simpler baselines?

**Where:** `PRD.md` FR-50..53, FR-60, §9 Evaluation gates, §10 D4 · retrieval and recovery design.
**Find out:** On labelled fixtures, compare no memory, raw transcript retrieval, the frozen MVP where applicable, and the core FAUNA contract. Measure correct/wrong recovery retrieval, task completion, tokens, latency, duplicate projections, and confidence-rank invariance. Determine which policy causes any improvement or regression.
**Depends on:** F-01 for any MVP-ranking reuse; D1/D2 for production-contract evaluation.
**Blocks:** FR-60 implementation, standalone technical-premise claim, D4 exit.
**Research:** deep · local reproducible experiment first; external benchmark only with a disclosed rig and approved spend.
**Model:** strongest available model for evaluation design and anomaly review; Sonnet may implement a fully specified fixture.
**Confidence:** 0.40 (low) — design analogies and prototype behavior do not establish comparative software benefit.
**Review:** higher model on fixture design and unexpected results.
**Serves:** Success 4–5 and the lifecycle/write-path wedge.
**Status:** open.
**Answer:** unknown; no comparative evaluation has been run for the v3 contract.
**Method addition (2026-11-09, not a change of conclusion):** run each case twice with the same model, without and with FAUNA; score both with a deterministic checker, not an LLM judge; list per case what FAUNA fixed and what it broke; report input tokens per turn beside correctness. Source: [`prior-art/auto-ontology.md`](prior-art/auto-ontology.md) row 4.
**Evidence addition (2026-11-14, not a change of conclusion):** published agent-memory results do not pick one winner between keyword (BM25) and vector retrieval. *Checked:* MemoryAgentBench ([arXiv 2507.05257](https://arxiv.org/html/2507.05257) v4) reports overall scores of BM25 41.5 against 38.2 for the best embedding model tested, but 45.3 against 50.3 on its LongMemEval-derived subset; LongMemEval ([arXiv 2410.10813](https://arxiv.org/html/2410.10813) Table 3, session values) reports Recall@5 of 0.634 for BM25 against 0.723 (Contriever) and 0.706 (Stella V5), and its time-aware query method uses an LLM. The report's other LongMemEval figures (0.683, 0.762, 0.732) were not found in that read. So R-3 keeps engine-native keyword search as FAUNA's baseline and adds one local embedding baseline beside it, scoring evidence recall apart from answer accuracy, under the same token budget. Source: a deep-research report the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).

## R-4 — Can the local Rust sidecar be packaged and contained safely on a clean target Mac?

**Where:** `PRD.md` NFR-14..15 and §10 D3 · first Light Harness transport · ADR-013.
**Find out:** Verify Rust binary packaging, startup and shutdown, Unix-socket directory and file permissions, ownership checks, request/size/time limits, bounded restart, crash recovery, duplicate outbox delivery, no TCP fallback, and behavior under FAUNA outage. The answer determines whether the sidecar is viable or the transport/packaging design must change. Python packaging is not the production question.
**Depends on:** D1 contract approval and a separately specified Rust sidecar implementation ticket.
**Blocks:** D3 exit and any clean-machine distribution claim.
**Research:** lookup plus local spike · primary dependency documentation and hands-on clean-Mac test.
**Model:** strongest available model for socket/authority threat review; Sonnet for a fully specified implementation step.
**Confidence:** 0.65 (low) — transport is documented but not implemented or tested on a clean machine.
**Review:** higher model required for the containment boundary and test results.
**Serves:** Success 5 and NFR-14..15 without changing Light Harness Rust authority.
**Status:** open.
**Answer:** unknown; current sidecar is a proposed Rust transport only (ADR-013).

## R-5 — Does SP place/route memory improve navigation without wrong-place actions?

**Where:** `PRD.md` Success 6, §4.4, FR-33, FR-61, §9 SP gate, §10 D5 · computer place/route memory.
**Find out:** On local browser and desktop fixtures with changed layouts and separate fixture accounts, compare identical no-memory and SP-memory runs. Measure recovery actions, wrong-place actions, completion, latency, scope leaks, stale-ref rejection, and sensitive-URL redaction. Determine whether semantic landmarks and verified route edges help or merely add stale state.
**Depends on:** D1–D3 core path, local fixtures, no-memory baseline, approved SP design.
**Blocks:** SP production enablement, FR-61 implementation, any navigation-memory advantage claim.
**Research:** deep · bounded local experiment; no external writes or credentials.
**Model:** strongest available model for experiment design and negative-result review.
**Confidence:** 0.35 (low) — biological analogies and adapter documentation do not prove software value.
**Review:** higher model before enabling SP beyond fixtures.
**Serves:** Success 6 and bounded SP consumer scope.
**Status:** open.
**Answer:** unknown; no no-memory versus SP-memory comparison has run.

## R-6 — What retention, residency, export, and erasure policy applies to each deployment?

**Where:** `PRD.md` FR-23..26, NFR-11..12, §10 D6 · data governance.
**Find out:** For each intended deployment, name data classes, operators, principals, storage locations, retention windows, backup rotation, export paths, external processors, residency/jurisdiction, and legal-erasure scope. Obtain qualified legal/security review where required. Different answers change schema, artifact retention, server deployment, and receipts.
**Depends on:** owner selection of deployment and data controller/processor roles.
**Blocks:** production retention defaults, residency claims, external-audit claims, D6 production rollout.
**Research:** latest for changing official regulatory/platform sources; deep for deployment-specific legal interpretation.
**Model:** strongest available model for evidence organization; qualified human review for legal conclusions.
**Confidence:** 0.30 (low) — no concrete production deployment policy or jurisdiction set has been approved.
**Review:** higher model plus qualified human review where legal interpretation matters.
**Serves:** honest erasure, data minimization, and the governance wedge.
**Status:** open.
**Answer:** unknown; local evaluation must use synthetic or explicitly approved data only.

## R-7 — How should a coding agent connect to FAUNA, and how are its calls labelled for trust?

**Where:** `../PRD.md` v3.1 §0 For whom and §4.2, [`intentions-v1.md`](intentions-v1.md) §8 and §11, ADR-015 · coding-agent consumer.
**Find out:** For Abhishek's coding agent (Claude Code first), confirm in the current official documentation how a session-start hook can print text into a session and how a local tool is exposed: a command-line tool the agent runs, or a local MCP server started by the client. Decide where the FAUNA SQLite file lives when Light Harness and the coding agent both use it (one file or one per audience; who holds the write lock; busy-timeout behaviour). Decide which `source_trust` label the adapter gives to calls the model makes, given that the adapter cannot tell a genuine request from one prompted by injected text. Different answers change the adapter's process model, the file layout, and whether model-initiated cancel or acknowledge is allowed at all. Added 2026-11-09 after the owner chose typed prompts and tool output as coding-agent events: how the adapter keeps secrets in tool output (keys, `.env` contents, tokens) out of the log, since PRD §0 rules out credential storage; the size limit per event; and the trust label for a typed prompt (tool output is `untrusted`).
**Depends on:** F-46 (an intention API to wrap).
**Blocks:** F-51 coding-agent adapter only. The engine slices F-44..F-50 do not wait on it.
**Research:** latest · Claude Code hook and MCP behaviour changes over time; read the vendor's current pages, dated, before the brief is final.
**Model:** strongest available for the trust and containment design; Sonnet may implement a fully specified adapter afterwards.
**Confidence:** 0.50 (low) — the hook and tool mechanics are known in outline only, and no design for trust labelling of model-initiated calls exists.
**Review:** higher model on the trust-labelling decision.
**Serves:** Success 1 for the coding-agent consumer without letting injected text cancel or acknowledge real reminders.
**Status:** open.
**Answer:** unknown.

## R-8 — How does the brain remember to do things later, and does FAUNA's reminder design match?

**Where:** [`intentions-v1.md`](intentions-v1.md) §5, §7, and §8; `../PRD.md` FR-27..30; ADR-015 · intention store.
**Find out:** At the level of what the mechanism computes, not neuron simulation (PRD §0 excludes literal neural emulation): how humans and animals hold an intention, detect its cue, retire it once done, and avoid acting on a finished or cancelled one. Cover the multiprocess framework (spontaneous retrieval vs monitoring; focal vs nonfocal cues), cue specificity and false alarms, time-based monitoring, deactivation and commission errors, interruption, and offloading to external reminders. Cover the evidence for future-directed memory in scrub jays, great apes, and rats, including where it is disputed. Check each v1 decision against the evidence and propose acceptance tests. Verify the repository's existing claims: the Gilbert 2022 "50–70%" figure, the offloading "~45%→~5%" figure, and the arXiv:2608.04746 citation labelled "Nat Rev Neurosci" in `../waves/wave-1-animal-memory.md`.
**Depends on:** nothing.
**Blocks:** nothing already registered. F-44..F-46 do not wait on it. If the evidence contradicts a v1 decision, F-47..F-49 are re-filled before they are built.
**Research:** deep · primary papers and reviews, read live and cited with dates.
**Model:** strongest available for synthesis; a higher model reviews any proposed change to ADR-015.
**Confidence:** 0.60 (low) — the existing waves cover prospective memory in four bullets with no neural or deactivation evidence, and one citation label looks wrong.
**Review:** higher model before any spec change.
**Serves:** Success 1 and the PRD rule that biology supplies hypotheses that tests then check.
**Status:** answered 2026-11-09 for v1. The three owner decisions it raised were made the same day (ADR-015 addendum).
**Answer:** [`mechanisms/prospective-memory.md`](mechanisms/prospective-memory.md). The v1 approach matches the brain's cheap mode: a cue in the input triggers the reminder through a lookup, so cost grows with firings, not with how many reminders are held. Keeping active reminders in the model's prompt every turn would be the expensive mode ("monitoring"). Literal word matching misses paraphrases and inflections; that is a published v1 limit. People keep acting on finished intentions ("commission errors", 18% vs 2–3% in Scullin et al. 2012, re-read live), so the spec adds a zero-fire commission test suite. Accepted refinements and the three open owner decisions are in [`intentions-v1.md`](intentions-v1.md) §12. Five wave citations were corrected or qualified with dated notes. Confidence after: 0.80 — primary sources read, with conflicts reported; no human study tests FAUNA's all-words-must-appear cue.

## R-9 — Before each species-inspired feature is built, what does its mechanism actually compute?

**Where:** `../waves/wave-4-cross-species-synthesis.md` §3 (species-to-subsystem map, which cites no sources itself) · every later FAUNA store or policy that borrows from a species: AR one-shot aversive records, SP places and routes, per-type decay, consolidation and replay, shared marks, checkpoint and restore.
**Find out:** For each borrowed feature, one mechanism dossier in the same shape as R-8: what the animal or brain system computes, the strength of evidence, where scientists disagree, the design check against FAUNA's planned rule, and the acceptance test that would show the software benefit. The answer decides whether the analogy survives, changes the rule, or is dropped.
**Depends on:** that feature reaching its D-stage.
**Blocks:** the first build ticket of each such feature, one dossier at a time. It does not block the intention store, which R-8 covers.
**Research:** deep · one dossier per feature, never all at once.
**Model:** strongest available for synthesis.
**Confidence:** 0.40 (low) — the waves describe behaviour with citations, but the mapping to FAUNA rules is unsourced.
**Review:** higher model per dossier.
**Serves:** the PRD rule that biological analogy never counts as proof of software benefit.
**Status:** survey answered 2026-11-09 for six stages; each stage's owner decisions are made in its PRD.
**Answer:** [`mechanisms/README.md`](mechanisms/README.md) maps each stage to a primary mechanism, a FAUNA rule, a proof test, and a falsifier, with dossiers [`mechanisms/write-gate-and-revision.md`](mechanisms/write-gate-and-revision.md), [`mechanisms/retention-and-forgetting.md`](mechanisms/retention-and-forgetting.md), and [`mechanisms/retrieval-and-places.md`](mechanisms/retrieval-and-places.md). Confidence after: 0.70 — primary sources mostly read from cached copies, one high-impact claim per dossier re-checked; no rule is yet shown to help agent memory.

## R-10 — How do animals keep identities and relationships for years, and what should FAUNA's identity store copy?

**Where:** [`prd/index.md`](prd/index.md) row P12 · `../PRD.md` §4.2 (simple confirmed ID records), FR-3, FR-5, FR-56, FR-57, FR-62, NFR-13 · [`mechanisms/species-roster.md`](mechanisms/species-roster.md) "Planned".
**Find out:** In the same shape as the R-8 and R-9 dossiers: what elephant, dolphin, sheep, chimpanzee, elephant-seal, paper-wasp, bat, cat, and imprinting studies (salmon, rat pups, chicks) show about keeping a stable identity while recognition features change, binding a new identity in stages, and gating when a first impression becomes durable. Check each wave claim against a primary source, mark disputed or single-study results, and propose a FAUNA rule, a proof test against a simpler baseline (for example one key per observed name), and a falsifier. Confirmed preferences and identity writes still need the explicit confirmed write path (FR-3, FR-56); no biology may loosen that.
**Depends on:** nothing.
**Blocks:** writing P12 only.
**Research:** deep · one dossier.
**Model:** strongest available for synthesis.
**Confidence:** 0.40 (low) — only the elephant-seal and paper-wasp claims were checked (wave 7); the rest are wave claims.
**Review:** higher model on the proposed rules.
**Serves:** a confirmed identity and preference store that keeps one stable key per entity without merging different entities (NFR-13).
**Status:** open, raised 2026-11-09.
**Answer:** unknown.

## R-11 — Does a Datalog rule layer, such as egglog, beat plain SQLite for FAUNA's recursive problems?

**Where:** [`prior-art/egglog.md`](prior-art/egglog.md) · [`prd/index.md`](prd/index.md) rows P08, P09, P11 · `../PRD.md` FR-25, FR-33, NFR-13.
**Find out:** On fixtures from the P11 harness, compare egglog 3.x (or its successor) with SQLite `WITH RECURSIVE` on three jobs: chaining verified place edges into routes (P09), finding every derived record of an erased source (P08), and serving as a dev-only test oracle that restates FAUNA's written rules and must agree with the Rust engine on random inputs. Report correctness, run time, memory, lines of rule code, and how each handles erasure and rebuild. Re-check live, at that time: whether egglog can save and restore a whole database (issue #833), the state of its proofs (issue #645), its release cadence, and its dependency count. Automatic identity merging (P12) is out of scope: FR-3, FR-56, and NFR-13 already rule it out.
**Depends on:** P11 evaluation harness; P09 or P08 reaching its PRD.
**Blocks:** nothing. No PRD needs a rule engine today.
**Research:** deep · one comparison, run on fixtures.
**Model:** strongest available for the design of the comparison; Sonnet may run it.
**Confidence:** 0.35 (low) — no FAUNA problem has been run through egglog; the fit table in the prior-art note is reasoning from its features, not a measurement.
**Review:** higher model on the comparison method before it runs.
**Serves:** the rule that an extra engine enters only after a measured need (`../.claude/CLAUDE.md` invariants; TECH-PRD "no graph DB before benchmarks").
**Status:** open, raised 2026-11-14. Evidence added the same day; the question stays open.
**Answer:** unknown.
**Evidence (2026-11-14):** from a deep-research report the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked:* egglog's JSON export (`--to-json`) silently keeps only 40 functions and 40 rows of each; the fix, [PR #1050](https://github.com/egraphs-good/egglog/pull/1050), was still open. Its JSON export is not a backup. A whole-database save and restore is still unestablished.
- *Checked:* egg 0.x documents saving and loading an e-graph with its `serde-1` feature, followed by a required `rebuild` ([docs.rs](https://docs.rs/egg/latest/egg/struct.EGraph.html)). egg still fits no FAUNA job.
- *Checked:* other Rust Datalog engines, for the test-oracle use: Ascent 0.8.1 (2026-08-29), Crepe 0.2.0 (2025-12-14), Datafrog 2.0.1 (2026-10-12), and differential-dataflow 0.26.0 (2026-11-05), on crates.io. DDlog's repository is archived (`vmware-archive/differential-datalog`, last pushed 2023-07-07). CozoDB, which markets itself as AI memory, was last pushed 2024-12-04, and its crate 0.7.6 dates from 2023-12-11, so it looks unmaintained.
- *Reported, not checked:* the only published Datalog-versus-SQLite closure numbers (the Soufflé paper) used a SQLite semi-naive solver, not `WITH RECURSIVE`, so no benchmark answers this question yet. Deopt (OOPSLA 2024) found 30 bugs, 13 of them logic bugs, by comparing Datalog engines with a reference evaluation: the closest precedent for a test oracle, though not one for checking a hand-written engine.
- **Effect:** the comparison widens from egglog alone to the lightest maintained engine for each job (Ascent, Crepe, or Datafrog as a dev-only oracle; egglog only if merging by equality is ever needed). Confidence unchanged at 0.35.

## R-12 — Should FAUNA's records carry content fingerprints and checksums, like DNA storage error correction?

**Where:** [`prior-art/dna-storage.md`](prior-art/dna-storage.md) rows 3 and 4 · [`prd/P00-foundation.md`](prd/P00-foundation.md) · [`prd/index.md`](prd/index.md) row P08 · `../PRD.md` FR-25 · memo D-058 (principals and audiences kept apart).
**Find out:** Whether FAUNA should store a fingerprint (a hash of the content) and a checksum per source event and per derived record. Settle: what corruption SQLite already detects and what it does not (for example its optional checksum VFS), which hash and how it is versioned, whether a fingerprint of a short erased text can be guessed back and so counts as erasure residue that FR-25 must reach, and whether content addressing would merge records across principals or audiences, which D-058 forbids. Propose a rule, a proof test (a flipped byte is detected; an erased text leaves no guessable fingerprint), and a falsifier.
**Depends on:** nothing.
**Blocks:** nothing yet; it would add a P00 slice and a P08 rule if answered yes.
**Research:** lookup for SQLite's integrity features; deep for the erasure question.
**Model:** strongest available for the erasure and scope reasoning.
**Confidence:** 0.40 (low) — the DNA idea is sound for archives, but no FAUNA failure has yet been traced to undetected corruption. Raised to 0.55 by the 2026-11-14 evidence below.
**Review:** higher model on the erasure reasoning.
**Serves:** integrity of the source-of-truth log and honest erasure receipts.
**Status:** open, raised 2026-11-14. Partly answered the same day; a design and the owner's decisions remain.
**Answer:** unknown.
**Evidence (2026-11-14):** from a deep-research report the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked:* SQLite's optional checksum extension, [cksumvfs](https://sqlite.org/cksumvfs.html), adds an 8-byte checksum to every page, checks it on each read, and returns `SQLITE_IOERR_DATA` on a mismatch. It is meant for random bit flips in storage. It is not in the amalgamation, and a database must be set to exactly 8 reserved bytes per page (the default is 0). Whether the engine's rusqlite build can link it is a build question for the slice. It does not stop deliberate tampering.
- *Checked:* the EDPB's adopted [Guidelines 02/2025](https://www.edpb.europa.eu/documents/guideline/guidelines-022025-on-processing-of-personal-data-through-blockchain_en) (page dated 2026-07-07) say "the hash will also be considered personal data" and "technical impossibility cannot be invoked to justify non-compliance with GDPR requirements". A fingerprint of erased text is therefore personal data that erasure must reach, which is the trap this item named. FAUNA already treats legal erasure as the one allowed deletion from the log (`../.claude/CLAUDE.md` invariants), which matches.
- *Reported, not checked:* cross-user deduplication leaks whether content exists (Harnik, Pinkas and Shulman-Peleg 2010; Pulls 2011), and the advice is to keep deduplication inside each user's domain. This supports the D-058 trap: no fingerprint lookup across principals or audiences.
- **Effect:** the likely shape is page checksums from cksumvfs for accidental corruption, plus, if fingerprints are wanted, keyed fingerprints scoped to one principal and audience and deleted by erasure. Confidence 0.55 (medium-low), up from 0.40.
