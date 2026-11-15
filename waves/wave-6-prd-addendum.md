# Wave 6 — PRD Addendum: New Findings → Requirement Deltas

*Input: `wave-1b-mammalian-memory-types.md` + `wave-2b-human-context-memory.md`. Output: concrete changes FAUNA's PRD should absorb. Each delta cites its biological/human evidence. Triage alignment noted where relevant (wedge = provable forgetting / lifecycle engine).*

---

## D1 — NEW SUBSYSTEM: Prospective Memory store (highest priority)

**Evidence:** 50–70% of everyday human memory failures are failures to DO things, not failures of recall ([Gilbert 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9971128/)); multiprocess theory — event-based intentions with FOCAL cues retrieve spontaneously and free, nonfocal/time-based need polling; offloading collapses forgetting ~45%→~5%.

- **Correction 2026-11-15 (science audit):** "50–70% of everyday human memory failures are failures to DO things" is stated more strongly than the source. Gilbert et al. 2022 write that "diary studies suggest" it, citing two 1980s diary studies (Crovitz & Daniel 1984; Terry 1988) that count only failures people noticed ([PMC9971128](https://pmc.ncbi.nlm.nih.gov/articles/PMC9971128/), read live). Read it as "old diary studies suggest". The ~45%→~5% figure is quoted correctly from the same review; in the primary paper (Gilbert et al. 2020, Exp. 2) accuracy was 54.6–57.5% unaided and 92.4–94.0% with reminders (accepted manuscript read live). Evidence: [`../docs/mechanisms/prospective-memory.md`](../docs/mechanisms/prospective-memory.md) §4; [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

**Delta:** Add ninth typed store **IN (Intentions)** to PRD §8 taxonomy:
- Record shape: `{intention, trigger_conditions[], deadline|null, status: dormant|fired|expired|cancelled}`.
- Read pattern differs fundamentally from recall: every incoming event/tool-result is matched against dormant triggers (event-based, cheap); time-based intentions run scheduled polling.
- Focal-cue rule: prefer triggers on objects/fields already processed by the ongoing task (spontaneous firing) over side-channel conditions (monitoring cost).
- Offload API: agent/user writes external reminders when confidence low — measured ~9× reliability gain.
  - **Correction 2026-11-09 (R-8):** "~9× reliability gain" is wrong. In Gilbert et al. 2020 (Exp. 2) forgetting fell from about 43–45% to 6–8% (roughly 6–9× less forgetting) while success rose about 1.7×, in an online lab task with delays of seconds. Evidence: [`../docs/mechanisms/prospective-memory.md`](../docs/mechanisms/prospective-memory.md) §4.
- New acceptance test: **Prospective Test** — ≥95% event-based intentions fire at correct cue within N sessions incl. interruption noise; time-based ≥99% via scheduler.
- Proposed requirements: FR-27..30. This is a user-facing failure-class fix — supports both functional goal and lifecycle-engine wedge.

## D2 — Write-policy upgrades (write path IS the product)

**Evidence:** Conditioned taste aversion — one-trial permanent, hours-lag tolerated, novelty-gated (latent inhibition), narrow generalization ([NIH review](https://pmc.ncbi.nlm.nih.gov/articles/PMC4134772/)); contextual fear — lifelong place memory from one pairing, requires map-before-mark ("immediate shock deficit"); appetitive/aversive asymmetry — losses rewrite policy one-shot, gains need repetition.

- **Correction 2026-11-15 (science audit):** "one-trial permanent" is wrong. The cited review reports taste aversions being extinguished (write-gate dossier §3, read live 2026-11-09), and in chemotherapy patients the aversions were "of short duration" (Mattes et al. 1987, PMID 3478121, abstract read live). "Novelty-gated" holds in rats but is not clear in humans: in a 1990 field study of 63 chemotherapy patients, familiar foods were not less likely to become aversion targets (Andrykowski & Otis, PMID 2337341, abstract read live). The asymmetry claim was already corrected in wave 1b (one study of 36 people). FR-31's "permanent" AR tier is an engineering choice, not biology. Evidence: [`../docs/mechanisms/write-gate-and-revision.md`](../docs/mechanisms/write-gate-and-revision.md) §3; [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

**Deltas to PRD §9 Capture:**
- **FR-31 One-shot aversive class:** high-stakes negative outcomes (security incidents, destructive commands, data loss) bypass repetition thresholds and write permanent AR-tier records keyed to FULL context (place+time+cues).
- **FR-32 Novelty gate (latent inhibition):** one-shot promotion applies ONLY to novel items; familiar/repeated items require accumulated evidence — prevents flukes overwriting validated models.
- **FR-33 Map-before-mark:** context tags bind only to already-represented contexts; unknown environment → explore/index first, then attach valence.
- **FR-34 Long-delay credit assignment:** keep decaying trace buffer binding action→outcome across long gaps (hours-equivalent), not just temporal adjacency.
- **FR-35 Asymmetric salience weighting:** negative prediction errors outrank positive at equal magnitude.
- New acceptance tests: **Aversion Test** (one-shot negative persists ≥90 days, zero fluke-writes on familiar stimuli).

## D3 — Dual-route retrieval

**Evidence:** LeDoux two routes — ~12 ms crude valence response, cortical confirmation ~2× later; false positives tolerated then vetoed.

**Delta to PRD §9 Retrieval (extends FR-15):**
- **FR-36 Fast lane:** cheap pre-filter lookup on valence/risk tags returns defensive signal (block/quarantine/warn) before full hybrid retrieval completes; slow lane confirms or vetoes. Latency budget split documented in NFR-1.

## D4 — Safety records ≠ deletion (extinction model)

**Evidence:** Extinction writes competing context-GATED safety memory; renewal/reinstatement expected on context shift; originals never erased (Bouton).

**Delta to PRD §9 (extends FR-7 invalidation):**
- **FR-37 Inhibitory records:** "resolved"/"safe-now" conclusions stored as separate records scoped to their context of validity; original risk records preserved underneath; context change re-exposes original unless re-verified. Prevents the classic bug where one fix silences a warning everywhere forever.
- Acceptance test extension: **Renewal Test** — resolved incident resurfaces correctly when context reverts.

## D5 — Social transmission layer (SH store upgrades)

**Evidence:** Safe-food transmits socially but poison avoidance CANNOT between rats ([Liang 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC5031671/)); vicarious fear acquired in one session; vervet alarm semantics with predator-specific responses and caller-reliability tracking ([Deshpande 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9399712/)).

**Deltas to SH layer (extends FR-19):**
- **FR-38 Typed alert propagation:** structured alarm classes (like leopard/eagle/snake) carrying recommended response routine; receivers execute routine + relabel object on direct sight later.
- **FR-39 Per-source reliability ledger:** alarms from sources with bad track records down-weighted automatically (vervet unreliable-caller tracking).
- **FR-40 Transmission asymmetry rule:** positive/safe knowledge propagates socially at full weight; NEGATIVE/dangerous knowledge received socially is quarantined as "unverified prior" until direct verification — mirrors biology exactly and doubles as prompt-injection defense (supports triage wedge).
- **FR-41 Gossip-priority compression:** socially-charged third-party reputational facts transmit/compress with highest fidelity (Mesoudi 2006) — prioritize them in SH propagation budgets.
- **FR-42 Group merge curation:** merging member memories must avoid collaborative inhibition + socially-shared retrieval-induced forgetting — structured cross-cuing protocol + explicit unmentioned-item sweeps, never raw conversational pooling.

## D6 — Temporal linking & segmentation engine (new consolidation subcomponent)

**Evidence:** Engram-overlap window (~hours hyperexcitability; only close-in-time memories link; excess overlap = interference) ([Cai 2016](https://mzhoulab.com/wp-content/uploads/2019/04/2016Nature.pdf)); Event segmentation theory — prediction-error boundaries reset models, boundary moments encode best, associations weaken across boundaries; doorway effect wipes working state at boundaries; Temporal Context Model contiguity bias; encoding specificity — cues only work if co-encoded.

- **Correction 2026-11-15 (science audit):** Cai et al. 2016 is a mouse study (*Nature* 534:115) whose abstract compares contexts learned "within a day" with contexts a week apart. The FR-43 default "~4 h" below is not a number from that paper; it is a starting value FAUNA must fit itself ([doi:10.1038/nature17955](https://doi.org/10.1038/nature17955), Europe PMC abstract read live). Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

**Deltas:**
- **FR-43 Excitability-window linking:** episodes created within a configurable window (default ~4 h wall-clock equivalent of session activity) auto-linked with edge strength by recency; hard cap on overlap degree per node to prevent gist-collapse interference.
- **FR-44 Boundary detection:** multi-threshold prediction-error spike detection (fine/coarse hierarchy) emits EVENT BOUNDARY markers; boundary moments encoded preferentially; working-set flushed at boundaries (doorway rule); stale-context contamination across tasks becomes a regression test (**Doorway Test**).
- **FR-45 Situation-model state:** live five-dimension index (who/where/when/causality/intention) maintained during sessions; dimension shifts = checkpoint/summarize triggers.
- **FR-46 Running context vector:** decaying embedding bound to every entry; used as retrieval key (contiguity-biased spread) and chronological ordering (time-cell analog).

## D7 — Autobiographical tiering for user history

**Evidence:** Conway SMS three tiers (lifetime periods → general events → event-specific); retrieval descends hierarchy; stall at general level = pathology marker; involuntary recall >2:1 dominant mode, distinctive-concrete-cue driven, cue-overload kills activation.

**Deltas:**
- **FR-47 Three-tier user history:** period summaries → routine scripts → raw episode traces under ID/E stores; retrieval descends tiers; flat-similarity-only answers flagged as overgeneral.
- **FR-48 Proactive channel:** unprompted reminders pushed when live context UNIQUELY matches stored trace (distinctiveness required; common keys excluded — cue-overload guard). This is how humans deliver most usable memory; agents currently do it never.
- **FR-49 Reminiscence core:** identity-defining early interactions get boosted retention priority (persona consistency anchor).

## D8 — Skilled-memory & case-based reasoning upgrades

**Evidence:** Ericsson-Kintsch LTWM — domain-shaped retrieval structures make WM unbounded in-domain (chess 91% vs 41%); Schank — memories indexed by goal+expectation-failure, surprises filed where they'll be found next recurrence; Memory-for-Goals — suspended goals decay, resume needs attached cues.

**Deltas:**
- **FR-50 Domain retrieval structures:** per-project/per-domain persistent index slots that hot-path results bind into for O(1) recovery (coding-agent wedge use case).
- **FR-51 Case indexing by expectation-failure:** surprising outcomes get privileged encoding placed under the producing script/procedure so next anomaly retrieves the fix (upgrades procedural store beyond Voyager-style similarity).
- **FR-52 Interruption protocol:** parked goals persist with mandatory associative cues attached AT interruption time; resumption = cue-driven retrieval, not reconstruction.

## D9 — Confidence ≠ accuracy (governance wedge support)

**Evidence:** Flashbulb studies — confidence stays ceiling while consistency falls to 0.63 and NEVER recovers; inconsistent versions repeated not corrected (Hirst 2015); misinformation effect — social post-event input written into traces; LLM interrogators amplify false memories ~3× ([arXiv 2408.04681](https://arxiv.org/html/2408.04681v1)).

- **Correction 2026-11-15 (science audit):** the flashbulb numbers are confirmed (consistency 0.63 at about one year, then flat; confidence stayed high, about 4.2–4.6 of 5, so "ceiling" is a little strong), but the 10-year result rests on the 202 people who took all four surveys (Hirst et al. 2015, author PDF read live). The "~3×" is against a no-interview control, not against human interviewers; against a survey with the same misleading questions it is 1.7× (Chan et al. 2024, N = 200, [arXiv:2408.04681](https://arxiv.org/abs/2408.04681), read live). FR-53 to FR-55 do not depend on either number. Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

**Deltas (strengthens triage wedge — trust features):**
- **FR-53 Confidence/content separation:** retrieval salience (vividness/recency/rehearsal counts) stored independently from reliability score; UI/API expose both; neither substitutes for the other.
- **FR-54 First-report immutability:** initial version of any contested fact retained immutable (Neisser day-after baseline); corrections forward-propagate with lineage; repeated-but-wrong versions detectable.
- **FR-55 Institutional records:** canonical external sources (docs, issue trackers) outrank vivid internal recall for disputed facts; deference order configurable.

## D10 — Developmental gating refinements

**Evidence:** Rat-pup sensitive period gated by "source-of-life" salience not reward valence; staged multimodal binding coarse-fast→slow-fine (sheep odor-hours→voice-day→face-weeks); play = self-generated adversarial training at zero real-world cost; molecular brakes close windows (Lynx1/PNN analogs); infantile amnesia keeps regularities, prunes instances.

**Deltas:**
- **FR-56 Onboarding windows (revises FR-3):** durable-write eligibility keyed to source-of-truth salience (user/system core loop), not reward signals; explicit brake-release required to reopen closed windows.
- **FR-57 Staged entity binding:** identity binds hash-coarse immediately, refines via slow channels over sessions (sheep schedule); never demand full fidelity at t=0.
- **FR-58 Play mode:** designated juvenile phase runs synthetic perturbation scenarios (self-generated training data) before production traffic; play-derived contingencies stored like real ones, tagged.
- **FR-59 Scheduled instance-pruning:** episodic detail degrades on a developmental schedule while extracted regularities persist (infantile-amnesia analog); pruned traces latent-retrievable-by-trigger, never hard-deleted (aligns P12 + GDPR posture).

## ID-store durability benchmarks (from nature, for NFR targets)

- Identity recognition surviving **20-year gaps** (dolphins); **50 faces ≥2 years** (sheep); mother–pup voice at **4 years** separation among millions (fur seals/bats).
- Proposal: NFR-13 — ID-store entities retrievable after 24-month no-contact gaps with stable keys despite feature drift (dolphin-whistle rule: stable identity keys separate from mutable features).

## Summary of PRD impact

- Taxonomy: 8 → 9 stores (+IN Intentions, D1).
- Requirements: +33 numbered deltas (FR-27..59), several revising existing FR-3/FR-7/FR-15/FR-19.
- Acceptance tests: +6 bio-faithful suites (Prospective, Aversion, Renewal, Doorway, plus Transitive-inference check inside graph evals, Flashbulb confidence check).
- Triage alignment: D2/D4/D5/D9 all deepen the **lifecycle-engine / provable-forgetting** wedge; D1 fixes the top user-facing failure class. Bio-framing remains internal rationale, not pitch (TRIAGE verdict unchanged).
