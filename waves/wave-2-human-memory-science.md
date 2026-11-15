# Wave 2 — Human Memory Science for System Design

*Research base: dedicated web-research agent (Aug 2026), citations inline. Human memory is the only biological system understood at both circuit and computational level — it supplies FAUNA's core algorithms.*

---

## Two timescales: Complementary Learning Systems (CLS)
- McClelland, McNaughton & O'Reilly 1995: two stores — a **hippocampus** learning episodes rapidly via sparse, pattern-separated codes, and a **neocortex** slowly accumulating statistical structure. Rapid learning in an overlapping distributed network produces catastrophic interference (shown in backprop nets) — hence biology separates the timescales ([AGI review](https://arxiv.org/pdf/2401.10904.pdf); [McClelland retrospective](https://arxiv.org/html/2603.14588v1)).
- Dentate gyrus **pattern separation** orthogonalizes similar experiences; **pattern completion** retrieves whole episodes from partial cues ([paper](https://arxiv.org/html/2507.11393v1)).
- CLS is already the default blueprint for continual-learning agent memory (wake-sleep consolidated learning; hare/tortoise dual-rate networks; shipped projects like [hippo-memory](https://github.com/kitfunso/hippo-memory)) ([2401.08623](https://arxiv.org/html/2401.08623v1); [2406.02596](https://arxiv.org/html/2406.02596v2)).

## Hippocampal indexing theory
- Teyler & DiScenna 1986 (updated 2007): the hippocampus **stores no content** — it stores an *index*: a compressed record of which neocortical regions were co-active during an event. A partial cue reactivates the index, reinstating the distributed cortical pattern ([thesis ref](https://ora.ox.ac.uk/objects/uuid:eaf5b766-5281-4ac2-aab9-6223cb1c3ee2/files/ds4655h39c); [PMC review](https://pmc.ncbi.nlm.nih.gov/articles/PMC7305946/)).
- Cortical reinstatement depends on the hippocampus and predicts successful recall → **key/value split: hippocampus = keys, cortex = values** ([key-value memory in the brain](https://arxiv.org/html/2501.02950v2)).
- Operationalized by **HippoRAG** (OSU, NeurIPS 2024): LLM-built KG as "index," Personalized PageRank as pattern completion — up to ~20-point gains on multi-hop QA over strong retrievers ([paper](https://arxiv.org/abs/2405.14831)).
  - **Correction 2026-11-15 (science audit):** overstated. The abstract (v3, NeurIPS 2024, read live) says HippoRAG beats prior methods "by up to 20%"; the retrieval dossier found that the ~20-point gain is retrieval recall on one dataset and QA F1 gains reach about 17. It also needs an LLM to build its graph, which FAUNA v1 excludes. Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md); [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

## Consolidation & sleep replay
- Sharp-wave ripples (SWRs): ~50–150 ms CA3→CA1 events during NREM/quiet rest replaying waking experience compressed (Wilson & McNaughton 1993; Lee & Wilson 2002; awake reverse replay: Foster & Wilson 2006) ([review: Joo & Frank 2018](https://pmc.ncbi.nlm.nih.gov/articles/PMC6794196/)).
- Causality: suppressing sleep SWRs impairs next-day spatial memory (Girardeau et al. 2009; Ego-Stengel & Wilson 2010) ([Brandeis PDF](https://scholarworks.brandeis.edu/view/pdfCoverPage?instCode=01BRAND_INST&filePid=13440677500001921&download=true)). Consolidation is gated by coordination with cortical slow oscillations + spindles ([Jiang et al. 2019](https://www.jneurosci.org/content/39/44/8744)); even broadband NREM noise disrupts SWRs and consolidation ([Current Biology 2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC13390500/)).
- Timescales: weeks-to-months in rodents, years-long retrograde gradients in humans; newer evidence that neocortex can also learn fast under some conditions ([eLife reviewed preprint](https://elifesciences.org/reviewed-preprints/100084v1/pdf)).

## Forgetting as adaptive feature
- Richards & Frankland 2017 (*Neuron*): memory's goal is optimizing decisions, not perfect transmission. Transience (1) discards outdated info → flexibility in nonstationary environments; (2) prevents overfitting to particular episodes → generalization (= regularization). Mechanisms: synaptic weakening + adult neurogenesis rewiring dentate circuits ([abstract](https://www.sherpapg.com/studies/persistence-and-transience-of-memory/)).
- Ryan & Frankland 2022 (*Nat Rev Neurosci*): forgetting often leaves engrams intact but inaccessible — **availability ≠ accessibility** ([ref list](http://www.cls.edu.cn/info/1266/5913.htm)).

## Schemas accelerate learning
- Tse et al. 2007 (*Science*): after ~6 weeks of flavor-place paired associates, rats held a schema; new schema-consistent pairs became hippocampus-independent within **~48 h**, vs weeks for schema-free material ([Squire 2007 commentary](https://pmc.ncbi.nlm.nih.gov/articles/PMC2271071/)).
- Prior knowledge stabilizes memories overnight; sleep-spindle density predicts the effect ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC4812136/)). **Fast mapping** — inferring a new item through a known associate — integrates into cortical networks far faster than slow encoding ([Coutanche & Thompson-Schill 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4244253/)).

## Predictive processing framing
- Barron et al. 2020: one hippocampal code serves memory AND imagination/prediction — the hippocampus is a generative model amplifying gain on prediction errors. **Memory exists to simulate futures, not archive pasts** ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC7305946/)).

## Patient H.M.: multiple dissociable systems
- Scoville & Milner 1957: bilateral medial temporal resection → dense anterograde amnesia + graded retrograde loss, while IQ, perception, language, digit span stayed normal ([Squire 2009](https://pmc.ncbi.nlm.nih.gov/articles/PMC2649674/)).
- Milner's mirror-drawing: error rate fell across three days with zero recollection of practicing — declarative vs procedural dissociation; working memory also dissociates from LTM ([summary](https://www.simplypsychology.org/henry-molaison-patient-hm.html)).

## HSAM: cost of perfect recall
- First case "AJ" (Parker et al. 2006): date-based automatic recall described as "non-stop, uncontrollable and totally exhausting"; ~100 cases since ([systematic review: Talbot 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11965258/)).
- Costs cluster: obsessive-compulsive traits at levels indistinguishable from OCD norms (LePort 2016), elevated trait anxiety (Patihis 2015), executive-function weaknesses (AJ failed Wisconsin Card Sorting). Superiority narrow: HSAM subjects equally susceptible to false memories (DRM), slightly MORE suggestible under misinformation (Patihis 2013); recall involuntary, ignores importance/salience, uses no mnemonics; neural signature = overactivation of normal autobiographical network, not special hardware.

## Amygdala: salience sets priority
- McGaugh 2004: basolateral amygdala modulates how strongly arousing events consolidate elsewhere — driven by noradrenaline + stress hormones; BLA is a modulator, not a storage site ([PubMed](https://pubmed.ncbi.nlm.nih.gov/15217324/)).
- Norepinephrine creates local "hotspots": arousal sharpens memory for prioritized salient items while degrading peripheral detail (Arousal-Biased Competition, Mather et al. 2016) ([PDF](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/A1750B4C91812D0CC7F6D42872DC05AD/S0140525X15000667a.pdf/norepinephrine_ignites_local_hotspots_of_neuronal_excitation_how_arousal_amplifies_selectivity_in_perception_and_memory.pdf)). Modulation window extends minutes–hours AFTER encoding.

## Reconsolidation: recall rewrites
- Nader, Schafe & LeDoux 2000 (*Nature*): blocking protein synthesis right after reactivation erased a week-old fear memory — retrieval returns a consolidated trace to a **labile state** for hours before re-stabilization ([Frontiers overview](https://www.frontiersin.org/journals/behavioral-neuroscience/articles/10.3389/fnbeh.2013.00118/full)).
  - **Note 2026-11-09 (R-9):** reactivation was 1 or 14 days after training, and whether the memory was erased or became hard to retrieve is still debated. Evidence: [`../docs/mechanisms/write-gate-and-revision.md`](../docs/mechanisms/write-gate-and-revision.md) §3.
- Lability triggered only by prediction error/disconfirming information (Pedreira 2004) — neutral recall alone doesn't reopen the window; reconsolidation permits strengthening, weakening, or updating ([theory ref](https://bmc-theory.org/theory/bm/)).

## Working memory limits and chunking
- Miller 1956: 7±2 items, but items are chunks; Cowan 2001: raw capacity ≈ **4±1 chunks** once rehearsal strategies are controlled ([review](https://www.polyu.edu.hk/cbs/rclcn/images/cdl_articles/S/Schneider-Garce_et_al._2010.pdf)). Chunking raises effective capacity by compressing groups into single addressable units; Baddeley-Hitch adds an episodic buffer binding multimodal traces ([hierarchical WM models](https://arxiv.org/html/2408.07637v1)).
  - **Note 2026-11-09 (R-9):** 4±1 is Cowan's estimate; resource models dispute any fixed item count. FAUNA treats FR-17's four as a tunable default. Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md).

---

## Wave 2 design implications

1. Ship two stores: append-only episodic buffer (fast, pattern-separated, indexed) + slow semantic store updated only by offline consolidation jobs — never mutate the slow store inline per message (CLS / catastrophic interference).
2. Episodic records = small pointers/keys into a shared content graph (entities + relations), retrieved via spreading activation (Personalized PageRank à la HippoRAG), not duplicated blobs.
3. Scheduled "sleep": batch replays extracting gists, updating schemas, pruning — replay volume gated by salience score (recency × user emphasis × surprise).
4. Forgetting as first-class operation: decay + usage-frequency retention tuned to domain volatility; keep tombstones/provenance so "forgotten" content stays inaccessible-but-recoverable.
5. Schema-aware write routing: facts slotting into existing entity/schema get promoted within one consolidation cycle (Tse 48-h fast path); novel material stays episodic longer until related structure accrues (fast mapping).
6. Every retrieval is a rewrite opportunity: recalled memories enter a short labile window where corrections/conflicts apply, then re-versioned with timestamps + source links (reconsolidation, prediction-error-gated).
7. Cap context assembly near 4 coherent chunks (Cowan); hierarchical summaries over raw logs; distinct working-memory scratchpad.
8. Do NOT aim for verbatim total recall — HSAM shows perfect involuntary memory is intrusive, costly, and no guard against confabulation. Target gist-biased decision-optimized recall with selective verbatim persistence for high-stakes facts only.
