# Retrieval and places — mechanism dossier (R-9, stages E and F)

Status: R-9 dossier for retrieval and for place/route memory, 2026-11-09. Written by a research pass; most sources are cached index copies, one was read live. Reviewed by the planner the same day; its strongest correction (the "Muscosky 2024" citation in wave 1) was re-read live and confirmed: the cited paper studies dogs learning which building floor they are on ([PMC11591085](https://pmc.ncbi.nlm.nih.gov/articles/PMC11591085/)). Thresholds below are proposals for owner review; biology supplies none of them.

Written 2026-11-09 16:25 IST. Research input for R-9; not a spec change. All sources were read 2026-11-09 from Keenable's index (cached; acquisition date in the source list) unless marked **live**. Biology supplies hypotheses. Only the tests below can show software benefit.

Evidence labels: **meta-analysis**, **replicated**, **single study**, **disputed**, **model** (a computer model that fits behaviour; not proof of mechanism).

---

## Stage E — Finding the right memory without loading everything

### Candidates

| Mechanism | System | What it computes | Evidence | Sources |
|---|---|---|---|---|
| E-a Hippocampal index (key/value split) | Human/rat hippocampus + neocortex | Each episode gets a small, fast-made **key**. A partial cue hits the key; the key reinstates content stored elsewhere. Keys are tuned to tell memories apart, values to keep detail. The index is likely **hierarchical**. | Components replicated; key/value framing is a 2025 theory review | [E1] [E2] |
| E-b Cue diagnosticity (encoding specificity + cue overload) | Human | Recall chance = cue's match to the target ÷ its match to all competitors. A cue shared by many memories retrieves little. | Cue overload replicated. Context reinstatement: **meta-analysis**, small (d ≈ 0.28); the diver study **failed replication** | [E6] [E7] [E3] [E4] |
| E-c Feeling of knowing (pre-retrieval check) | Human | A yes/no "do I know this?" in under 850 ms, before search, based on familiarity of the question's parts, not the answer. Decides whether to search. Familiar parts with no stored answer cause false "yes". | **Replicated** (1992, 1997, 2009 ERP) | [E10] [E11] [E12] |
| E-d Capacity limit + chunking | Human working memory | Attention holds about 3–5 chunks. A chunk can be any size if built from long-term knowledge. | Estimates replicated; fixed item count **disputed** by resource models | [E8] [E9] [E20] |

Also reviewed:
- **Waggle dance as a pointer.** Recruits do fly toward the decoded site [E13]. But experienced foragers ignored the dance location in 93% of conflict cases and used their own route memory [E14]. Colony benefit varies by landscape [E16]. "Tuned" imprecision did not fit measured dances [E15]. Lesson: a pointer helps a receiver who lacks the information and is wasted on one who has it.
- **Pattern separation/completion** [E17]. Lesson: look-alike memories need distinct keys; a partial cue should complete to one record, not a blend. Folded into E-a.

### Comparison

- Only E-a directly cuts tokens: keys are cheap, content is paid for on request. FR-63 already has this shape.
- E-b decides which keys deserve a slot. Cue overload is solid; context reinstatement is weak. Use context as a scope filter and tie-breaker only.
- E-c is the cleanest basis for FR-64: a cheap gate, then a real check. The gate alone over-claims.
- E-d supports a small default (FR-17's four), not a law. Long-context LLMs degrade when the answer sits mid-context [E19], which favours small K but does not fix it.
- Honest note: E-b's scoring is inverse document frequency (BM25). Biology lands on a known search rule. Useful, not novel.

### Recommendation

**Primary: E-a, a hierarchical key/value index. Secondary: E-c as the FR-64 gate, with E-b as the applicability rule.** E-d stays a tunable default.

### FAUNA rule (deterministic, no model call)

1. **Key/value split.** Each record has a key row (id, store, scope, event time, type, distinctive terms, short preview) and a value (body). Reads return keys within the byte budget and item limit; bodies only via `get(id)` (FR-63).
2. **Previews discriminate.** Show what separates a record from its nearest neighbours (type, scope, date, rarest matched terms), not its first N bytes [E2].
3. **Gate (stage 1).** Keep in-scope query terms found in ≤ F_max of in-scope records. If none is known, return `not_covered`, reason `no distinctive cue`. Cost: one term-count lookup, zero body tokens.
4. **Check (stage 2).** Score = Σ log(N / fan(term)) over matched distinctive terms. Pass only if the top score is ≥ ρ of all candidate scores and above a floor [E6]; then return ≤ K keys. Ties → keys plus `ambiguous` and a count. Otherwise `not_covered`, reason `only common cues matched`. Never pad (FR-64).
5. **Two levels.** Over budget → return group keys (task or period) with counts; caller drills down [E1].
6. **Proposed:** skip records the consumer says it already holds (needs a new MemoryPort field).

F_max, ρ, floor and K are fixture-tuned parameters. No biological constant applies.

**Token arithmetic (illustrative, not measured):** keys ≈ 50 tokens, bodies ≈ 400. Top-10 bodies ≈ 4,000 tokens; four keys plus one `get` ≈ 600. A gated uncovered query costs one short reply.

### Acceptance test (E)

Fixture: 500 records; 100 covered queries (answer in one record); 50 uncovered queries sharing common words with stored records. Same model and prompt; deterministic answer checker. Arms: (A) no memory, (B) top-10 bodies, (C) BM25 top-1 body, (D) FAUNA index-first with gate. Measure per query: memory tokens entering the model (consumer tokenizer; bytes ÷ 4 only as a labelled fallback), accuracy, `not_covered` precision/recall, false `not_covered` on covered queries, `get` calls.

Proposed bar (owner to confirm): D uses ≥ 60% fewer memory tokens than B; accuracy ≤ 2 points below B; uncovered recall ≥ 0.90; false `not_covered` ≤ 5%; at 100× store size, D's tokens per turn grow < 5% (NFR-9).

**Falsified if:** D loses > 2 points to B (previews too lossy); `get` calls push D's tokens near B's; false `not_covered` > 5%; or C ties D on every measure (then call it BM25 and drop the animal label).

---

## Stage F — Where things are and how to get there

### Candidates

| Mechanism | System | What it computes | Evidence | Sources |
|---|---|---|---|---|
| F-a Cognitive graph | Human (immersive VR) | Places are nodes; paths are edges with rough local labels. No global coordinates; the graph may be geometrically inconsistent. Detours come from recombining known segments. | Replicated within one lab's programme; **disputed** whether maps and graphs coexist | [F1] [F2] [F3] |
| F-b Re-anchoring with learned landmark stability | Rat place/head-direction cells; humans; desert ants | Landmarks reset the position estimate, but only landmarks that proved stable. Ants weight path integration more as the home vector grows, using vector length as a proxy. | Rat: **single study**, with consistent human findings; ants: **single study** | [F4] [F1] [F5] |
| F-c Route as habit, map as fallback | Rat hippocampus vs caudate; ant model | Early behaviour follows the place map; extended training shifts it to a fixed response while the map stays intact. Ant model: move where the view looks most familiar, without self-localisation. | Rat shift replicated; ant mechanism is a **model** | [F7] [F6] |
| F-d Remapping (rate vs global) | Rat hippocampus | Small change: same map, new firing strengths. Large multi-cue change: an unrelated new map. | Replicated; trigger conditions inconsistent across studies | [F8] |

Also reviewed: rats took a shortcut only after prior exposure [F9]; the honeybee cognitive map is **disputed** (view matching may explain it) [F10]; the dog shortcut study faces a landmark-beacon critique [F13]. Software echo: reusing induced web routines gave a 51.1% relative success gain on WebArena [F11], with a model call.

### What transfers to screens

**Transfers:** topology (a UI is discrete states linked by actions, so a graph); landmarks (accessibility roles, stable labels, origin, window title) whose stability can be counted; re-observe and match before acting (§9.3); habit vs map; remap thresholds.

**Does not transfer:** metric coordinates and grid cells (§9.2 already bans coordinates as identity); path integration (one click can jump anywhere — treat "actions since the last confirmed place" > 0 as uncertainty, not position); panoramic views (an accessibility tree is symbolic, so "familiarity" means element overlap); honest landmarks (screen text can be planted, so landmark text is untrusted data, FR-24); biological constants.

### Recommendation

**Primary: F-a, the labelled place graph** (matches §9.1). **Secondary: F-b stability-weighted re-anchoring, with F-d as the remap rule.** F-c decides when a route may be proposed without fresh search.

### FAUNA rule (deterministic, no model call)

1. **Verified edges only.** An edge exists only after a verified transition. FAUNA may chain verified edges into a new path [F1]; it never invents an unseen edge [F9].
2. **Landmark stability** = times present ÷ times the place was observed. Under M observations, weight zero.
3. **Place match** = Σ stability of landmarks present ÷ Σ stability of all stable landmarks.
   - ≥ θ_hi: same place; update attributes, bump environment version (rate remap).
   - θ_lo to θ_hi: ambiguous; re-observe; replay nothing.
   - < θ_lo: new place version (global remap); mark old outgoing edges stale, keep them for audit, require fresh verified transitions.
4. **Habit vs map.** An edge with ≥ N verified successes in the current environment version and no failure since is a habit edge; recall returns only that next edge (few tokens). Any failure or version change demotes it, and FAUNA returns a shortest path over verified edges scored by success and failure counts.
5. **Proposals only.** Each reply carries preconditions and expected postconditions; Rust authorizes the fresh action (§9.3).

M, N, θ_lo, θ_hi are tunable. N ≥ 3 is a proposed start, consistent with FR-13; it is not a biological constant.

### Acceptance test (F)

Fixture: a local static web app, about 20 pages, 30 tasks, one model for all arms. Phases: (1) learn; (2) repeat, unchanged UI; (3a) cosmetic change (reworded labels, reordered elements); (3b) structural change (menu moved, a page split). Arms: (A) no memory; (B) SP graph with stability weighting; (C) SP graph, all landmarks weighted equally. Measure: completion, steps to goal, wrong-place actions (actions against a misidentified place), recovery actions, memory tokens per step, latency.

Proposed bar (owner to confirm): phase 2, B cuts steps ≥ 30% with no completion loss; phase 3a, B still saves steps with wrong-place actions ≤ A; phase 3b, B re-observes at ≥ 95% of changed places with wrong-place actions ≤ A; B beats C on wrong-place actions in 3a or 3b.

**Falsified if:** B does not cut steps in phase 2; B makes more wrong-place actions than A in 3b (memory harmful after change); or C ties B (drop stability weighting).

---

## Wave claims checked in scope

| Claim (file) | Verdict | Source |
|---|---|---|
| Hippocampus stores an index, not content (wave-2) | **Correct** as theory; 2007 update adds a hierarchical index | [E1] |
| Key/value split (wave-2, 2b) | **Correct** as a 2025 theory review, not settled fact | [E2] |
| HippoRAG "~20-point gains" (wave-2) | **Correct with nuance**: ~3 and ~20 points retrieval recall; QA F1 up to 17; needs an LLM, which v1 excludes | [E18] |
| Cowan 4 ± 1 (wave-2, 2b) | **Correct** as Cowan's estimate; resource-model dispute omitted | [E8] [E9] |
| Cowan fits children better, Gray 2017 (wave-2b) | **Correct, but only "slightly"** better than Baddeley–Hitch | [E21] |
| Godden & Baddeley 13.5 vs 8.6, ≈ 40% (wave-2b) | **Numbers correct; reliability overstated**: failed replication, meta-analytic d ≈ 0.28 | [E5] [E4] [E3] |
| Bakker/Kirwan Science 2008 (wave-2b) | **Correct** | [E17] |
| SF digit span 7 → 82 (wave-2b) | **Minor error**: the 1980 paper says 79 after 230+ h | [E20] |
| Cue overload kills activation (wave-2b) | **Correct** | [E7] |
| Dance imprecision "deliberate", aids flexibility (wave-1 §4, wave-4 §3) | **Wrong as stated**: tuned-error hypothesis failed on measured dances; flexibility is a model result | [E15] |
| Dance "decoded via inhibitory interneuron coding" (wave-1 §4) | **Overstated**: the paper "suggests" a role; calls itself a first step | [E22] |
| Grieves & Dudchenko **2016** (wave-1 §1) | **Year wrong**: 2013; substance correct | [F9] |
| Dogs shortcut in **96%** (wave-1 §1) | Direction correct; 96% **unverifiable**; inference **disputed** | [F13] [F9] |
| "Muscosky 2024" dog strategy hierarchy and route collapse (wave-1 §1) | **Not supported**: the cited paper is about elevator-floor landmarks; live read found no such claims | [F12] |
| Bees: lossy pointers aid fleet flexibility (wave-4 §3) | **Partly wrong**: value depends on receiver knowledge and landscape | [E14] [E16] |

Not rechecked: Tulving & Thomson 1973; chess 91% vs 41%; "~10⁵ chunks"; Eichenbaum 2004.

---

## Unknowns and low confidence

- Every threshold (F_max, ρ, floor, K, M, N, θ_lo, θ_hi) is unset. Biology gives no constants.
- The feeling-of-knowing gate may equal a plain term lookup. Still worth building for FR-64, under its engineering name.
- K = 4 for an LLM is a convenience default. Low confidence that it is optimal.
- Context matching should give small gains at best (d ≈ 0.28 in humans).
- The ant route mechanism is a model. The landmark-stability rule rests on one rat study plus consistent findings: medium confidence it transfers.
- Rule E6 needs a MemoryPort field that does not exist.
- Authors unverified for [E16] and the 2011 test in [E6]; cited by title.
- Only [F12] was fetched live; the rest are cached index copies.

---

## Sources (read 2026-11-09; cached unless marked live; "acq" = Keenable acquisition date)

- [E1] Teyler & Rudy 2007, Hippocampus — https://onlinelibrary.wiley.com/doi/10.1002/hipo.20350 — acq 2026-09-04
- [E2] Gershman, Fiete & Irie 2025, Neuron — https://doi.org/10.1016/j.neuron.2025.02.029 — acq 2026-09-11
- [E3] Smith & Vela 2001 meta-analysis — https://people.it.tamu.edu/~stevesmith/SmithMemory/Smith&Vela2001.pdf — acq 2026-09-23
- [E4] Murre 2021 replication — https://pmc.ncbi.nlm.nih.gov/articles/PMC8568063 — acq 2026-10-24; addendum https://europepmc.org/article/PMC/PMC8728159 — acq 2026-11-04
- [E5] Godden & Baddeley 1975 — https://open.unisq.edu.au/pluginfile.php/92783/mod_folder/content/0/Memory%20Reading%20Files/Godden%20%20Baddeley,%201975.pdf — acq 2026-09-23
- [E6] Nairne 2002 — https://pubmed.ncbi.nlm.nih.gov/12396651 — acq 2026-09-09; "Testing the myth…", Mem Cogn 2011 — https://link.springer.com/article/10.3758/s13421-011-0133-9 — acq 2026-10-05
- [E7] Watkins & Watkins 1975 — https://psycnet.apa.org/record/1975-28897-001 — acq 2026-10-27
- [E8] Cowan 2001 — https://pubmed.ncbi.nlm.nih.gov/11515286 — acq 2026-10-23
- [E9] Ma, Husain & Bays 2014 — http://ncbi.nlm.nih.gov/pmc/articles/PMC4159388 — acq 2026-07-18
- [E10] Reder & Ritter 1992 — https://doi.org/10.1037/0278-7393.18.3.435 — acq 2026-09-11
- [E11] Schunn et al. 1997 — https://doi.apa.org/doi/10.1037/0278-7393.23.1.3 — acq 2026-09-09
- [E12] Paynter, Reder & Kieffaber 2009 — https://sciencedirect.com/science/article/pii/S0028393208004879 — acq 2026-07-07
- [E13] Riley et al. 2005 (abstract) — https://nature.com/articles/nature03526 — acq 2026-10-29
- [E14] Grüter, Balbuena & Farina 2008 — https://pmc.ncbi.nlm.nih.gov/articles/PMC2602683 — acq 2026-07-19
- [E15] Tanner & Visscher 2010 — https://pmc.ncbi.nlm.nih.gov/articles/PMC2855438 — acq 2026-07-08
- [E16] Waggle-dance recruitment vs landscape, Commun Biol 2024 — https://nature.com/articles/s42003-024-06987-9 — acq 2026-10-24
- [E17] Bakker et al. 2008 — https://pubmed.ncbi.nlm.nih.gov/18356518 — acq 2026-06-04
- [E18] HippoRAG 2024 — https://arxiv.org/html/2405.14831v1 — acq 2026-10-21
- [E19] Liu et al. 2024, Lost in the Middle — https://aclanthology.org/2024.tacl-1.9.pdf — acq 2026-11-08
- [E20] Ericsson, Chase & Faloon 1980 — https://pubmed.ncbi.nlm.nih.gov/7375930 — acq 2026-06-17
- [E21] Gray et al. 2017 — https://pmc.ncbi.nlm.nih.gov/articles/PMC5157932 — acq 2026-10-24
- [E22] Ai et al. 2017 — https://pubmed.ncbi.nlm.nih.gov/28993484 — acq 2026-05-05
- [F1] Warren 2019, Non-Euclidean navigation — https://doi.org/10.1242/jeb.187971 — acq 2026-10-24
- [F2] Warren et al. 2017, Wormholes — https://experts.bentley.edu/en/publications/wormholes-in-virtual-space-from-cognitive-maps-to-cognitive-graph-7 — acq 2025-12-11
- [F3] Peer et al. 2021 — https://pubmed.ncbi.nlm.nih.gov/33248898 — acq 2026-06-08
- [F4] Knierim, Kudrimoti & McNaughton 1995 — https://pure.johnshopkins.edu/en/publications/place-cells-head-direction-cells-and-the-learning-of-landmark-sta-4 — acq 2026-05-25
- [F5] Wystrach, Mangan & Webb 2015 — https://pubmed.ncbi.nlm.nih.gov/26400741 — acq 2026-06-18
- [F6] Baddeley et al. 2012 — https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1002336 — acq 2026-05-24
- [F7] Packard & McGaugh 1996 — https://pubmed.ncbi.nlm.nih.gov/8673408 — acq 2026-09-10
- [F8] Colgin, Moser & Moser 2008 — https://doi.org/10.1016/j.tins.2008.06.008 — acq 2026-10-23; remapping review https://europepmc.org/article/MED/29354038 — acq 2026-11-04
- [F9] Grieves & Dudchenko 2013 — https://doi.org/10.1016/j.lmot.2012.08.001 — acq 2026-10-23
- [F10] Cheung et al. 2014 — https://pnas.org/doi/10.1073/pnas.1413581111 — acq 2026-05-19
- [F11] Agent Workflow Memory 2024 — https://arxiv.org/abs/2409.07429 — acq 2026-11-09
- [F12] Dog elevator-floor landmarks 2024 — https://pmc.ncbi.nlm.nih.gov/articles/PMC11591085/ — **live** 2026-11-09
- [F13] "Rats take correct novel routes and shortcuts…" (describes Chapuis & Varlet, Bennett critique) — https://pubmed.ncbi.nlm.nih.gov/17469957 — acq 2026-10-24
