# Retention and forgetting — mechanism dossier (R-9, stages C and D)

Status: R-9 dossier for consolidation and decay, 2026-11-09. Written by a research pass; several sources read live, the rest from cached index copies. Reviewed by the planner the same day; its central correction about ScrubJay-MEM was checked live against the preprint's abstract ([arXiv:2608.04746](https://arxiv.org/abs/2608.04746)): the 5.7× figure is the paper's own decay ablation, and perishability is an auto-classified coefficient revised with LLM calls. Thresholds and decay rates below are starting points to be fitted on fixtures, not biological constants.

**Date:** 2026-11-09 16:30 IST (UTC+05:30). **Scope:** R-9 dossiers for consolidation and decay. Research only; no repository file was changed.
**Sources:** every web source was read on 2026-11-09. "Live" means fetched from the source today. "Cached" means the Keenable index copy, with its acquired date in the reference list. Keys like [C-a] point to that list.

## Bottom line

- **Stage C:** regulated complementary learning systems. Keep every episode. Promote a rule to the semantic store only offline, and only when it predicts held-out episodes. Schema fast path is secondary and test-gated.
- **Stage D:** need-probability forgetting. Accessibility falls as a power function of time since the last verified use, at a per-class rate. It controls the default index and never deletes. Jay perishability becomes a separate freshness flag. Under budget pressure, prune rebuildable index entries, never pinned or multiply-linked records.
- **Key correction:** the scrub-jay evidence is about how fast *food goes bad*, not how fast *memory fades*. Jays still remember the rotten-worm caches; they choose not to search there. Model perishability as content staleness, not record decay.

---

## Stage C — Retention and consolidation

### Candidates

| # | Mechanism | Organism / system | What it computes | Evidence strength | Sources |
|---|---|---|---|---|---|
| C1 | Two stores plus offline replay (complementary learning systems, CLS) | Human and rodent hippocampus and neocortex | A fast store keeps episodes separate. A slow store learns shared structure from interleaved offline replay, so new items do not overwrite old knowledge. | **Meta-analysis:** sleep benefit g = 0.44 (271 samples); cued replay in sleep g = 0.29 (91 experiments). **Replicated:** suppressing ripples impairs memory. | [C-a] [C-b] [C-c] [C-d] |
| C2 | Schema-accelerated consolidation | Rat (Tse 2007); network model (McClelland 2013) | Items that fit an existing schema become hippocampus-independent in ~48 h. Conflicting items learn slowly and interfere. | **Single study, disputed:** called unreplicated in 2026; a 2021 paper flags a difficulty confound. | [C-e] [C-f] [C-g] [C-h] [C-i] |
| C3 | Regulated (predictability-gated) consolidation | Theory (Go-CLS) plus a mouse study | Consolidate only what predicts new cases; unregulated consolidation overfits noise. Mice match a many-episode distribution better at 30 days than at 1 day. | **Single study** plus theory | [C-j] [C-k] |
| C4 | Prioritized replay (gain × need) | Rat place-cell replay, modelled | Replay the memories whose update most improves future choices, weighted by need. | **Single study** (model, qualitative fits) | [C-l] |

- **Correction 2026-11-15 (science audit), C3:** "Theory (Go-CLS) plus a mouse study" overstates the support for the *gate*. [C-j] is pure theory: "We did not collect any experimental data for this theoretical study" (full text read live). The mouse result is a separate paper, [C-k] (Richards et al. 2014): mice matched a platform distribution better at 30 days than at 1 day (abstract read live via Europe PMC). That shows patterns being extracted over time; it does not test that consolidation happens only when a memory predicts new cases. The predictability gate is theory only, so the proof test alone must carry it. Evidence: [`../audits/2026-11-15-science-audit.md`](../audits/2026-11-15-science-audit.md).
- **Correction 2026-11-15 (science audit), C1:** [C-b] reports g = 0.44 from 271 samples, but the same abstract says that after correcting for selective reporting the effect is "reduced but still significant (g = 0.28)" (Keenable index copy, acquired 2026-09-22). [C-c] is confirmed live: TMR g = 0.29, 91 experiments. [C-d] (ripple suppression impairs spatial memory in rats) is confirmed live.
- **Note 2026-11-15 (science audit), C2:** "unreplicated in 2026" is confirmed as of 2026-11-15. [C-h] (Porter, Young & Jadhav 2026, read live) calls the Tse paradigm "unreplicated". [C-i] (HexMaze, read live) shows faster learning from prior map knowledge in mice, but its authors say there is "not enough evidence" that this is a schema effect, and they name the difficulty confound in the Tse task.

Supporting fact: gist outlives detail. Over 7 days, peripheral details faded faster than the core, and reminders brought details back [C-m]. This supports FR-59.

### Comparison

- **C1** is the frame: two stores, learn offline. FAUNA already has that shape (source log plus projections, FR-10). It does not say *when* to promote.
- **C3** supplies that decision: promote only what predicts. It becomes a clean deterministic check, but its evidence is thin, so the test must carry it.
- **C2** matches FR-11 but rests on one lab. Use it as a lower threshold, not a separate path.
- **C4** orders replay to save compute. FAUNA's batch is small. Defer it under FR-18.

### Recommendation: C3 on top of C1 (primary); C2 as a test-gated parameter (secondary)

**FAUNA rule (proposed; no model call):**

1. **Scope.** v1 consolidates only structured episodes: a slot key (scope, subject, attribute) with a value, or a recovery key (scope, application, failure signature) with an outcome. Free text is excluded; no deterministic method extracts gist from prose.
2. **Offline job.** Outside the hot path, idempotent over a source-event watermark (FR-10). Same log and policy version, same projection hash.
3. **Support.** Count supporting episodes from distinct sessions with `verified` or `observed` trust. Untrusted episodes never count (FR-24).
4. **Predictability gate.** Form the candidate value without the newest *k* episodes. Promote only if it matches at least share *p* of those *k* and support ≥ *N*. Mixed slots stay episodic. Start at N = 3, k = 2, p = 1.0; fit on fixtures.
5. **Schema parameter.** If the slot type is in an operator-declared schema and the subject already has ≥ *M* consolidated slots there, N drops to 2. A value contradicting a current fact never takes this path; it goes to FR-7 and FR-14 with lineage.
6. **Output.** A semantic record, or a procedure candidate (FR-13), linking every supporting episode (FR-12). Trust = lowest supporting trust, so promotion never raises trust (FR-11).
7. **Afterward.** Episodes stay, in a faster-fading accessibility class. Their detail leaves the default index; the promoted record carries lineage (FR-59).

**Acceptance test.** 200 synthetic sessions over 20 slots: 10 stable (≥ 80% same value), 5 noisy, 5 that change once. Arms: (A) episodes only; (B) inline "latest wins"; (C) majority vote, no gate; (D) the FAUNA rule. Measure current-state accuracy, false generalization (a rule for a noisy slot), lag after a real change, tokens per answer (NFR-9), and replay determinism. Benefit is shown if D matches A's accuracy at ≤ 50% of A's tokens, beats B and C on false generalization, and two runs hash identically.

**Falsified if:** D is no better than C on false generalization (drop the gate); D is no cheaper than A at equal accuracy (consolidation not worth it in v1); the schema arm adds wrong promotions (drop the fast path).

---

## Stage D — Forgetting and decay

### Candidates: what fades

| # | Mechanism | Organism / system | What it computes | Evidence strength | Sources |
|---|---|---|---|---|---|
| D1 | Need-probability (rational) forgetting | Human memory vs. environment statistics | Availability tracks the odds an item will be needed, which follow recency, frequency and spacing of past use. Forgetting is a power function of time. | **Replicated:** environment analyses; a direct test where changing need changed the forgetting slope; Ebbinghaus replicated 2015. Power vs. exponential shape **disputed**. | [D-a] [D-b] [D-c] [D-d] [D-e] |
| D2 | Per-item perishability | Western scrub-jay | Learns how fast each food spoils, generalizes to unseen intermediate delays, updates from new information during the delay. Cache memory itself showed no loss up to 7 days. | **Replicated** within one lab group (1998–2003; 2025 replication by the same group). "Episodic" reading debated. | [D-f] [D-g] [D-h] |
| D3 | Active, class-specific forgetting | Fruit fly (Rac1, Cdc42, dopamine); mouse neurogenesis | Forgetting is regulated, not passive. Labile and consolidated memories use different pathways. Blocking Rac1 stretches early memory from hours to over a day. | **Replicated** across two fly labs. Mouse neurogenesis: **single study**. | [D-i] [D-j] [D-k] [D-l] [D-m] |
| D4 | Retrieval-induced forgetting | Human | Retrieving one item lowers access to related competitors. | **Meta-analysis** supports the effect; mechanism **disputed**. | [D-n] |

- **Correction 2026-11-15 (science audit), D2:** "2025 replication by the same group" is overstated as a replication. [D-f] (Cheke, Wilson & Clayton 2025, read live) used 4 h and 76 h delays and pine nuts, found the pattern "numerically" in searches and significantly only in pokes, and presents itself as a proof of concept for better measures. It supports, but does not strongly reconfirm, the 1998 result (1998 abstract read live via Europe PMC).
- **Note 2026-11-15 (science audit), D1 and D3:** [D-a] and [D-b] were re-read from Keenable index copies (acquired 2026-10-24 and 2026-10-17); both say what the row says, and [D-b] found the power function fit best in every case. [D-e] is confirmed live but is one subject (70 hours of lists). [D-i] and [D-j] are confirmed live: blocking Rac stretched early memory "from a few hours to more than one day"; dopamine (DAMB) is needed for forgetting.

### What is protected: hibernation

| Mechanism | Organism | What it computes | Evidence strength | Sources |
|---|---|---|---|---|
| Synapse loss under torpor, then recovery | Ground squirrels; mice in induced hibernation | Torpor removes 50–65% of synapses; they regrow within ~2 h of arousal. In mice, over half of hippocampal synapses go yet memory stays; clusters of memory-cell synapses on multisynaptic boutons are preferentially kept. Spine size does not predict survival. | **Mixed:** retention spared in three studies, conditioned tasks impaired in one. Mouse finding correlational. | [D-o] [D-p] [D-q] [D-r] [D-s] [D-t] |

Principle under all of Stage D: **availability is not accessibility.** "Forgotten" engrams can still be reactivated [D-u]. Transience exists to drop outdated information and avoid overfitting, not to destroy records [D-v].

### Comparison

- **D1** has the strongest evidence and the cleanest rule: one closed-form equation, used in ACT-R for decades, default decay 0.5 [D-w].
- **D2** measures something else: how long content stays *true*. ScrubJay-MEM folds it into one exponential, mixing "rarely needed" with "probably stale". Keep two fields.
- **D3** shows rates differ by memory class. That justifies per-class parameters in D1; it adds no separate rule.
- **D4** should not be built: hiding competitors after one retrieval creates path dependence, and FAUNA handles real competition by supersession (FR-7). Keep it as a negative test.
- **Hibernation** supports one narrow rule: shed rebuildable structure, keep the multiply-linked core. The mouse data point to "multiply-linked", not "strongest".

### Recommendation: D1 primary with per-class rates (D3); D2 as a freshness flag; hibernation rule for budget pruning

**FAUNA rule (proposed; no model call):**

1. **Accessibility, a separate field.** A(now) = ln Σ (now − tⱼ)^(−d_class). The tⱼ are creation time plus each verified use: the consumer acknowledged using the record, or a verified outcome cites it. A plain retrieval does not count; untrusted repetition does not count (FR-24, FR-60). Each class declares its own d (FR-6, FR-8). ACT-R's 0.5 is only a start.
2. **Read time only.** A is computed from the log and a caller-supplied `now`. Nothing is rewritten in the background, so the projection stays deterministic and rebuildable (NFR-6).
3. **Three states, never conflated.** *Active* (A ≥ τ_class): eligible for the default compact index (FR-63). *Dormant* (A < τ_class): out of the default index but counted in "items left out"; returned by identifier, an include-dormant read, or an exact key cue. If only dormant records match, the read says so; it does not return the FR-64 not-covered result. *Erased:* only by FR-25 legal erasure, which must reach dormant records.
4. **Exempt.** Pinned rare-event and risk records (FR-9, FR-36) and legal holds do not decay.
5. **Freshness (from D2).** Each class has a horizon h since the last verified observation. Past it, the record is flagged `stale_unverified`, "reobserve". That is not invalidation; FR-7 still needs a sourced contradiction. Like jays updating mid-delay, h may be revised deterministically from counted "was stale at age x" reports.
6. **Budget pruning (hibernation).** Over budget, drop derived index entries in ascending A order, skipping pinned records and records with ≥ L inbound lineage links. Rebuild on demand. Source events are never pruned.
7. **Separation.** Accessibility, confidence, trust and freshness stay separate. Accessibility changes inclusion or rank only through a versioned policy; confidence never does (FR-53).

**Acceptance test.** Three classes with known validity windows: ephemeral (screen coordinates, hours), task-scoped, durable (months). Queries at trained ages and at held-out intermediate ages (the jay interpolation test). Arms: no decay; one global exponential; typed exponential (ScrubJay-like, classes by rule); FAUNA typed power law plus freshness flag. Measure stale-presented-as-current rate, recall of still-valid records, and default-index tokens at 100× growth (NFR-9). Concrete §9 Cache gate: across same-age pairs from different classes, the fresher record ranks above the perished one in ≥ 85% of pairs at held-out ages. Two invariants must hold at 100%: every dormant record returns by identifier with lineage, and erasure removes dormant records. Hibernation sub-test: at a 50% index budget, keep ≥ 90% of the unpruned task score and beat random and plain lowest-A pruning.

**Falsified if:** a single global d matches per-class d (drop per-class rates); exponential beats power law (use exponential; the test wins over the biology prior); the freshness flag adds nothing (merge it); any dormant record is lost or missed by erasure (design wrong, stop); fan-in protection is no better than lowest-A pruning (drop the hibernation analogy).

---

## Wave claims checked (in scope)

| Claim (file, line) | Verdict | Sources |
|---|---|---|
| "Decay knowledge interpolates to unseen intermediate intervals ([Nat Rev Neurosci](https://arxiv.org/html/2608.04746v1))", wave-1 L83 | **Substance correct, citation wrong.** The link is an arXiv preprint. The primary experiment is Clayton, Yu & Dickinson 2003, *JEP: ABP* 29:14–22. The label probably comes from the preprint's citation of a 2003 *Nat Rev Neurosci* review (Clayton, Bussey & Dickinson), which I did not open. | [D-h] [W-a] |
| "jays track per-cache remaining quantity, skipping depleted sites ([APA] 27.1.17)", wave-1 L83 | **Unverifiable as cited.** That abstract covers food perishability and caching time, not quantity or depleted sites. | [D-g] |
| Worms at 4 h, peanuts at 124 h; "reconfirmed 2025", wave-1 L82 | **Correct.** The 2025 replication is from the same group, so it is not independent. | [D-f] |
| ScrubJay-MEM (arXiv:2608.04746), wave-1 L92 | **Correct.** v1 submitted 5 Aug 2026, not peer reviewed. F1 61.58, +2.66 over Mem0, 5.7× GenGap collapse on ablation, reversal on fact consolidation all match. **Missing:** perishability comes from an LLM-prompt classifier (keyword fallback), and decay is exponential. Not usable as-is under FAUNA's no-model rule. | [W-a] |
| "type-conditioned decay beats uniform decay 5.7×", wave-4 P3 | **Wrong.** 5.7× is the internal ablation. The uniform-recency baseline scored GenGap −0.046 against +0.108. | [W-a] |
| "Ant evaporation (~20–24 h half-life)", wave-4 P3 | **Wrong.** 20–24 h is time to decay to control level, not a half-life. Wave-1 L113 is correct. | [D-x] |
| "CA3 dendritic spines — 50–65% synapse loss — reverses within ~2 h", wave-1 L129 | **Partly correct.** 50–65% is synapse loss by marker colocalization across regions (2007); spine density fell 20–30% (2006). Regrowth ~2 h is correct. | [D-o] [D-p] |
| "torpor does not impair spatial task retention (Hensleigh 2022)", wave-1 L129 | **Correct but incomplete.** European ground squirrels lost conditioned-task retention (2001); Columbian ground squirrels kept a maze over 9 months (2026). Mixed. | [D-q] [D-r] [D-s] |
| "Multi-synaptic boutons disproportionately conserved — high-value connections survive", wave-1 L129 | **Wrong species, over-read.** Mice in 48 h induced hibernation (*Science*, 13 Aug 2026), not ground squirrels. Spine size did not predict survival; causation unproven. | [D-t] |
| "Photoperiod manipulations… never change hippocampal size ([Smulders et al. 1995])", wave-1 L89 | **Mis-attributed.** The link is the Sherry & Hoshooley 2010 review; the null results are Krebs et al. 1995 and MacDougall-Shackleton et al. 2003. Smulders 1995 found the October size peak. "Never" overstates two studies. | [W-b] |
| Barnea & Nottebohm 1994, wave-1 L89 | **Correct.** | [W-c] |
| Tse 2007, ~48 h, wave-2 | **Correct as reported**; rodent task unreplicated as of 2026. | [C-f] [C-h] |
| Ryan & Frankland 2022; Richards & Frankland 2017; Girardeau 2009, wave-2 | **Correct.** Ryan & Frankland is linked via a secondary list; the primary is *Nat Rev Neurosci* 23:173–186. | [D-u] [D-v] [C-d] |
| Wave-4 §3 jay and ground-squirrel rows | **Unsourced and partly off.** The jay evidence supports a per-type *validity* model, not per-type memory decay. The squirrel row rests on mixed evidence. | this dossier |

- **Correction 2026-11-15 (science audit), row "Worms at 4 h, peanuts at 124 h; reconfirmed 2025":** "Correct" is too strong for "reconfirmed". See the D2 correction above: the 2025 paper used 76 h, not 124 h, and its result was clear on one measure only.
- **Correction 2026-11-15 (science audit), row "ScrubJay-MEM":** the numbers are right, but they need context. In Table 2 of [W-a] (read live), 5.7× is +0.108 ÷ +0.019 GenGap; the overall temporal score moves only from 0.366 to 0.378; the full system's combined score (37.1) is below plain RAG (62.7) and temporal RAG (67.2); the LLM-only baseline's GenGap is higher (+0.181). The uniform-recency baseline with GenGap −0.046 is "Dense + recency" (B5). As of 2026-11-15 the preprint has one version and no venue. The decay design is a hypothesis for FAUNA's own test, not evidence that typed decay helps.
- **Note 2026-11-15 (science audit), mouse hibernation row:** [D-t] is now confirmed from its Europe PMC abstract (read live): mice in artificial hibernation lost many spines and synapses, kept memory, and kept a subset of spines in contact with multisynaptic boutons; the authors say this architecture is "associated with" retention.

## Unknowns and low-confidence items

- **Schema fast path: low.** Rodent result unreplicated as of 2026; keep it switchable.
- **Predictability gate: medium-low.** Go-CLS is theory; my held-out-episodes translation is untested.
- **Free text: open.** Consolidating prose needs a model call and owner approval.
- **Decay shape and rates: open.** Power vs. exponential is disputed. ACT-R's 0.5 fits human lab data over seconds to days, not agent memory.
- **What counts as a "use": design choice.** Biology does not answer it.
- **Hibernation protection: low.** Mixed across species; mouse study correlational.
- **Freshness horizons:** jays learn spoil rates; FAUNA has no staleness data yet, so first horizons are declared policy.
- **Not checked:** Ego-Stengel & Wilson 2010; wave-2's "Current Biology 2026" noise claim; Tse's "~6 weeks"; Zhang 2016 (seen only as a reference); the Clayton, Bussey & Dickinson 2003 review. PubMed and science.org refused live fetches, so those items use cached or secondary copies.

## References

All read 2026-11-09. Cached entries show the Keenable acquired date.

- [C-a] McClelland, McNaughton & O'Reilly 1995, *Psychol Rev* — https://pubmed.ncbi.nlm.nih.gov/7624455 — cached 2026-10-25
- [C-b] Berres & Erdfelder 2021, *Psychol Bull* — https://psycnet.apa.org/record/2022-52851-004 — cached 2026-09-12
- [C-c] Hu et al. 2020, *Psychol Bull* — https://pubmed.ncbi.nlm.nih.gov/32027149 — cached 2026-09-09
- [C-d] Girardeau et al. 2009, *Nat Neurosci* — http://dx.doi.org/10.1038/nn.2384 — cached 2026-10-20
- [C-e] Tse et al. 2007, *Science* — https://pubmed.ncbi.nlm.nih.gov/17412951 — cached 2026-10-24
- [C-f] Squire 2007 commentary — https://whoville.ucsd.edu/PDFs/419_Squire_Science_2007.pdf — cached 2026-10-21
- [C-g] McClelland 2013, *JEP: General* — https://doi.org/10.1037/a0033812 — cached 2026-09-04
- [C-h] 2026 rat transitive-inference paper — https://pmc.ncbi.nlm.nih.gov/articles/PMC13367382 — cached 2026-10-24
- [C-i] HexMaze paper, *eNeuro* 2021 — https://doi.org/10.1523/eneuro.0554-20.2021 — cached 2026-09-09
- [C-j] Sun et al. 2023, *Nat Neurosci* — https://pmc.ncbi.nlm.nih.gov/articles/PMC10400413 — cached 2026-09-04
- [C-k] Richards et al. 2014, *Nat Neurosci* — https://doi.org/10.1038/nn.3736 — cached 2026-10-21
- [C-l] Mattar & Daw 2018, *Nat Neurosci* — https://pubmed.ncbi.nlm.nih.gov/30349103 — cached 2026-10-25
- [C-m] Sekeres et al. 2016, *Learn Mem* — https://pubmed.ncbi.nlm.nih.gov/26773100 — cached 2026-08-31
- [D-a] Anderson & Schooler 1991, *Psychol Sci* — https://psychologicalscience.org/journals/psychological-science/j.1467-9280.1991.tb00174.x — cached 2026-10-25
- [D-b] Anderson, Tweney, Rivardo & Duncan 1997, *Mem Cogn* — https://link.springer.com/content/pdf/10.3758/BF03211331.pdf — cached
- [D-c] Wixted & Ebbesen 1991, *Psychol Sci* — https://psychologicalscience.org/journals/psychological-science/j.1467-9280.1991.tb00175.x — cached 2026-10-28
- [D-d] Wixted & Ebbesen 1997 — https://pubmed.ncbi.nlm.nih.gov/9337591 — cached 2026-10-25
- [D-e] Murre & Dros 2015, *PLoS ONE* — https://pmc.ncbi.nlm.nih.gov/articles/PMC4492928 — cached 2026-10-24
- [D-f] 2025 jay replication, *Learn Behav* 53:65–79 — https://pmc.ncbi.nlm.nih.gov/articles/PMC11880068/ — live
- [D-g] Clayton, Yu & Dickinson 2001, *JEP: ABP* 27:17–29 — https://doi.apa.org/doi/10.1037/0097-7403.27.1.17 — live
- [D-h] Clayton, Yu & Dickinson 2003, *JEP: ABP* 29:14–22 — https://doi.apa.org/doi/10.1037/0097-7403.29.1.14 — cached 2026-10-24; full text https://warwick.ac.uk/fac/soc/philosophy/research/researchcentres/wma/causal/seminars/clayton_reading/clayton_etal_2003.pdf — cached 2026-10-26
- [D-i] Shuai et al. 2010, *Cell* — https://pubmed.ncbi.nlm.nih.gov/20178749 — cached 2026-06-19
- [D-j] Berry et al. 2012, *Neuron* — https://doi.org/10.1016/j.neuron.2012.04.007 — cached 2026-09-10
- [D-k] Gao et al. 2019, *PNAS* — https://pnas.org/doi/full/10.1073/pnas.1903763116 — cached 2026-10-24
- [D-l] Davis & Zhong 2017, *Neuron* — https://pmc.ncbi.nlm.nih.gov/articles/PMC5657245 — cached 2026-10-24
- [D-m] Akers et al. 2014, *Science* — https://science.org/doi/10.1126/science.1248903 — cached 2026-10-14
- [D-n] Murayama et al. 2014, *Psychol Bull* — https://pubmed.ncbi.nlm.nih.gov/25180807 — cached 2026-10-26
- [D-o] von der Ohe et al. 2006, *J Neurosci* — http://jneurosci.org/content/26/41/10590.full — cached 2018-02-20
- [D-p] von der Ohe et al. 2007, *J Neurosci* — https://mendeley.com/catalogue/a395ce9d-1219-38ea-9fc0-5230d3fe7209 — cached 2026-08-07; Gershman 2023 synthesis https://gershmanlab.com/pubs/memory_synthesis.pdf — cached
- [D-q] Millesi et al. 2001, *J Biol Rhythms* — https://pubmed.ncbi.nlm.nih.gov/11407786 — cached 2026-10-25
- [D-r] Hensleigh et al. 2022, *Physiol Biochem Zool* — https://pubmed.ncbi.nlm.nih.gov/35930827 — cached 2026-07-18 (live fetch refused)
- [D-s] Beauvieux et al. 2026, *Biol Lett* (n = 18) — https://pmc.ncbi.nlm.nih.gov/articles/PMC13641912 — live
- [D-t] Lin et al. 2026, *Science*, doi 10.1126/science.aee7004 — abstract https://pure.fujita-hu.ac.jp/en/publications/artificial-hibernation-reveals-synaptic-engram-architecture-assoc — cached 2026-10-10; coverage https://www.genengnews.com/topics/translational-medicine/long-term-memory-loss-secrets-revealed-with-artificial-hibernation/ — live (science.org refused)
- [D-u] Ryan & Frankland 2022, *Nat Rev Neurosci* — https://pubmed.ncbi.nlm.nih.gov/35027710 — cached 2026-10-25
- [D-v] Richards & Frankland 2017, *Neuron* — https://doi.org/10.1016/j.neuron.2017.04.037 — cached 2026-10-24
- [D-w] ACT-R base-level equation, d = 0.5 — https://people.ucsc.edu/~abrsvn/ACT-R_subsymbolic_3.pdf — cached 2026-04-25
- [D-x] *Lasius niger* trail decay, *Behav Ecol Sociobiol* 2008 — https://link.springer.com/article/10.1007/s00265-008-0657-6 — cached 2026-10-14
- [W-a] ScrubJay-MEM, arXiv:2608.04746 — https://arxiv.org/abs/2608.04746 and https://arxiv.org/html/2608.04746v1 — live
- [W-b] Sherry & Hoshooley 2010, *Phil Trans R Soc B* — https://pmc.ncbi.nlm.nih.gov/articles/PMC2830249/ — live
- [W-c] Barnea & Nottebohm 1994, *PNAS* — https://pmc.ncbi.nlm.nih.gov/articles/PMC45198/ — live
