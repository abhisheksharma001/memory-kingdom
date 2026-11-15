# Wave 2b — Human Context Memory: How Humans Bind, Link, Store & Deploy

*Deep dive on human memory mechanics requested for PRD: how context works, how things get linked and stored, and what humans actually do with memory while living. Research base: 4 web-research agents (Aug 2026), citations inline.*

---

## 1. Episodic binding & linking mechanics

### Key/value split confirmed at circuit level
- Hippocampal engrams act as **keys**, cortical traces as **values**; without the key system cortex is retrievable only by gist → remote fear memory overgeneralizes to similar contexts (Winocur 2009) ([Key-value memory in the brain, Neuron 2025](https://www.sciencedirect.com/science/article/abs/pii/S0896627325001722)).
- **Use in life:** store cheap pointers, rebuild full scene from any fragment — recognize predator from rustle alone.

### Relational binding (Eichenbaum)
- Hippocampus binds **arbitrary relations** (item↔context, item↔item) into flexible networks; damage spares simple recognition but devastates relational recognition. Output property = **representational flexibility**: relations usable in new situations, not just re-experienced ([Eichenbaum 2004](https://pubmed.ncbi.nlm.nih.gov/15486316/)).
- **Use in life:** navigate by remembered landmarks from a different starting point than learning.

### Pattern separation vs completion
- Dentate gyrus sparse-expands (separation); CA3 recurrent-autoassociates (completion) ([review](https://pmc.ncbi.nlm.nih.gov/articles/PMC7189760/)). Human fMRI: DG/CA3 respond linearly to big changes but separate subtly similar items; CA3 completes when cues very similar (Bakker/Kirwan, Science 2008). Aging degrades separation first (Yassa/Stark).
- **Use in life:** yesterday's safe bush ≠ today's identical-looking dangerous one; few syllables recover whole episode.

### Associative & transitive inference — the linking payoff
- Learn A−B, B−C… organisms infer B>D, A>E never experienced. Hippocampus required (Dusek & Eichenbaum 1997). Two mechanisms: **integrative encoding** (overlapping episodes merged during learning; inferred associations retrieved as FAST as trained ones — Shohamy & Wagner 2008) vs on-demand recombination at retrieval ([Zeithamova review](https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2012.00070/full)). SWR replay chains sequences supporting inference; vmPFC arbitrates which memories integrate (Spalding 2018).
- **Use in life:** social hierarchies, food chains, route planning — act on UNOBSERVED relations instead of paying trial-and-error.

### Temporal linkage machinery
- **Time cells** fire at successive moments, bridging discontiguous events, rescaling to interval duration (MacDonald/Eichenbaum 2011).
- **Temporal Context Model** (Howard & Kahana 2002): slowly drifting internal context vector associated with each item; recalling an item reinstates its context, which cues neighbors — explains recency + contiguity effects.
- **Contiguity effect:** recall transitions biased toward items studied nearby in time; holds seconds to days including everyday events ([review](https://pmc.ncbi.nlm.nih.gov/articles/PMC6529295/)).
- **Engram-overlap linking** (Cai et al. 2016, Science): learning makes allocated cells hyperexcitable for ~hours; second event inside window recruits OVERLAPPING cells; only close-in-time memories become behaviorally linked; forced reactivation forces linking across gaps. Moderate overlap = linkage/generalization; excess = interference/false memories.
  - **Correction 2026-11-15 (science audit):** mis-cited journal. Cai et al. 2016 is in *Nature* 534:115, not *Science* ([doi:10.1038/nature17955](https://doi.org/10.1038/nature17955), Europe PMC record read live, abstract only). The abstract is a mouse study comparing two contexts learned "within a day" against "across a week"; it gives no hour figure. Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).
- **Use in life:** "what did I eat right before feeling sick?" reconstructs causal chains driving avoidance; events close in time inherit each other's affect — danger taints nearby places preemptively.

### Encoding specificity, state dependence, TAP
- Tulving & Thomson 1973: a cue helps ONLY if encoded with the trace — retrieval is cue-driven, not strength-driven. Godden & Baddeley 1975: divers' matched-context recall ≈40% better (13.5 vs 8.6 words); recognition showed little effect — match must be at level of retrieval operation. Internal states too (sedation, mood, music). Transfer-appropriate processing: performance tracks encoding↔test operation match.
  - **Note 2026-11-09 (R-9):** the Godden & Baddeley numbers are right, but the effect failed a 2021 replication (Murre) and the context-reinstatement meta-analysis gives a small effect (d ≈ 0.28). Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md).
- **Use in life:** skills practiced hungry retrieve better hungry; memory access opportunistic, keyed to current sensory/motivational context.

## 2. Autobiographical architecture (how a lifetime organizes)

### Conway's Self-Memory System — three tiers
- Nothing stored as finished copy; memories are "transitory dynamic mental constructions" from a knowledge base ([Williams review](https://pmc.ncbi.nlm.nih.gov/articles/PMC2834574/)):
  1. **Lifetime periods** (years; theme+goal-defined: "when I lived in X")
  2. **General events** (weeks–months; routines: "my commute")
  3. **Event-specific knowledge** (seconds–minutes; sensory-perceptual imagery)
- Retrieval DESCENDS the tree: cue → period → general event → specifics. Search stalling at general events = overgeneral memory, trait marker predicting poor depression course.
- **Use in life:** classify "what is happening?" under period/routine FIRST, then pull only details needed for immediate action.

### Working self + two retrieval modes
- **Working self** = transient goal hierarchy gating what encodes/retrieves; memories must cohere with active goals to surface (Conway 2005).
- **Generative retrieval:** deliberate top-down iterative search, ~10 s average. **Direct retrieval:** cue strikes instantly, no search — faster, more emotional, sometimes less specific ([Berntsen 2021](https://royalsocietypublishing.org/rstb/article/376/1817/20190693/31394/Involuntary-autobiographical-memories-and-their)).
- **Use in life:** routine behavior runs on cheap direct remindings; expensive hierarchical walk spent only on novelty/planning/failure analysis.

### Event segmentation theory (Zacks)
- Event model predicts near future; prediction-error spike above threshold = **event boundary** triggering model reset; hierarchical — multiple models parse fine acts and coarse intentions simultaneously.
- Hippocampal transient responses fire exactly AT boundaries ("hippocampal film editor," Ben-Yakov & Henson 2018) and predict later memory ([replication](https://www.biorxiv.org/content/10.1101/2024.10.02.616238v1.full-text)); moments at boundaries encode best; associations strengthen WITHIN events, weaken ACROSS them.
- **Use in life:** experience files itself as discrete task-scoped episodes keyed at transitions — "what happened during that attempt?" answerable; stale context dies at doorways instead of contaminating next activity.

### Reminiscence bump & narrative identity
- Adults over-recall ages ~10–30; bump marks formation of stable self — those memories carry identity load; priming self-identity shifts the bump ([Rathbone 2008](http://www.selfdefiningmemories.com/Rathbone__Moulin__Conway_2008_Self-centered-memories-the-reminiscence-bump-and-the-self.pdf)).
- Ross 1989: implicit stability/change theories make people reconstruct histories to MATCH current self-view; memory doubles as motivational self-justification. Improving story coherence predicts mental-health trajectories (Adler longitudinal).
- **Use in life:** old episodes re-summarized toward whichever story keeps current goals coherent.

### Involuntary memory — the DOMINANT mode
- Unbidden memories outnumber deliberate retrievals **>2:1** daily; cues usually external, CONCRETE, distinctive; **cue-overload kills activation** (shared cues retrieve nothing); PTSD flashbacks = dysfunctional subclass breaking cue-distinctiveness constraints ([Berntsen 2021](https://royalsocietypublishing.org/rstb/article/376/1817/20190693/31394/Involuntary-autobiographical-memories-and-their)).
- **Use in life:** environmental remindings deliver fast affect-charged guidance — approach/avoidance without any search. This is how the brain delivers most usable memory.

### Family narratives install the indexing scheme
- Elaborative reminiscing predicts richer childhood memory, causally (parent-training trials); joint retelling compresses shared experience into reusable scripts + value labels — **human memory curation is social and performed aloud** (Fivush).

## 3. Working context & skilled memory

### Baddeley + Cowan views
- Phonological loop (~2 s decay), visuospatial sketchpad, central executive, **episodic buffer** (Baddeley 2000): limited multimodal binding space producing the integrated "now." Cowan alternative: WM = activated LTM + focus of attention holding **~4 chunks**; better empirical fit in children (Gray 2017).
- Chunking bypasses span: unrelated words span ~5–6; grammatical sentences ~15.
- **Use in life:** loop/sketchpad hold current-action materials; executive arbitrates competing tasks; buffer fuses scene+narration snapshot committed to episodic LTM. The organism never copies data to scratchpad — it re-lights existing traces.

### Long-term working memory (Ericsson & Kintsch 1995)
- Experts build **retrieval structures**: domain-shaped semantic slots in LTM linked to current chunks — storage/recovery near-instant within domain. SF: digit span 7→82 digits over 230+ h; chess masters recall real positions ~91% vs novices 41%, advantage vanishing on random boards; ~10⁵ chunks per master.
  - **Correction 2026-11-09 (R-9):** SF's digit span in the 1980 *Science* paper is 79 after more than 230 hours, not 82.
- **Use in life:** mid-game master doesn't reason from raw pieces — pattern recognition retrieves candidate moves from LTM. Skill = pre-built index making WM effectively unbounded INSIDE one domain only.

### Situation models (Zwaan)
- Readers track five dimensions continuously: **protagonist, time, space, causality, intentionality**; more dimension shifts → slower processing, worse memory. **Doorway effect:** crossing an event boundary wipes current-object memory even at matched distance (Radvansky 2011).
- **Use in life:** comprehension IS state tracking; boundaries deliberately flush stale context so next episode starts clean.

### Scripts & case-based reasoning (Schank)
- Scripts → MOPs: packets simultaneously processors AND indexes, reorganized by experience (Dynamic Memory 1982). Core learning rule: **expectation failure drives indexing** — memories indexed by goal + unexpected outcome; failures filed under the structure that produced them so next anomaly retrieves the old case (Schank & Leake 1989). Script responses: reinforcement / revision / replacement.
- **Use in life:** living = predicting via scripts; surprise is the primary ENCODING SIGNAL — failed-expectation episode filed where it will be found next time same context recurs.

### Goal stacks & interruption
- **Memory-for-Goals** (Altmann & Trafton 2002, ACT-R): suspended goals decay below threshold under retroactive interference; resumption requires associative retrieval cues to reactivate above threshold. Resumption lag grows with interruption duration; goal pre-encoding minimizes loss.
- **Use in life:** juggle stacked goals by letting lower ones go dormant; rebuild context from environmental breadcrumbs (open file, cursor position) — external world doubles as resume-state storage.

### Prospective memory — the dominant failure class
- PM = remembering TO DO: prospective (when) + retrospective (what). Event-based (cue appears) vs time-based (clock-checking, harder). **Multiprocess theory** (McDaniel & Einstein): spontaneous resource-free retrieval when a FOCAL cue matches intention; nonfocal cues force costly monitoring.
- Diary studies: **50–70% of everyday memory failures are PM failures** ([Gilbert 2022 review](https://pmc.ncbi.nlm.nih.gov/articles/PMC9971128/)).
  - **Note 2026-11-09 (R-8):** quoted accurately, but the review cites two 1980s diary studies (Crovitz & Daniel 1984; Terry 1988, 50 people) that capture only failures people noticed. Read as "old diary studies suggest". Evidence: [`../docs/mechanisms/prospective-memory.md`](../docs/mechanisms/prospective-memory.md) §4.
- Intention offloading: external reminders collapse forgetting **~45% → ~5%** (Gilbert et al. 2020); implementation intentions ("when X, do Y") strengthen cue→action links; places-as-cues canonical.
- **Use in life:** intentions sit dormant until environment fires them; organism manufactures reliable external triggers rather than trusting internal ones — trading setup cost for guaranteed firing.

## 4. Social-emotional deployment & error modes

### Mood as retrieval lens
- Mood-congruent memory (Bower 1981 network): emotion nodes link to propositions encoded under that emotion; current mood biases encoding/retrieval/consolidation; mismatched recall drops (positive events 37%→26%). Depression = pathological case: pervasive negative-tone recall → doom loops.
- **Use in life:** archive re-queried through current affective lens; powerful for coherence, pathological without countermeasures.

### Flashbulb memories: vividness ≠ accuracy
- Challenger study (Neisser & Harsch): 2–3 years later **25% zero consistency**, mean confidence still ceiling. 9/11 (Talarico & Rubin): consistency declined SAME as everyday event; vividness/belief stayed high only for 9/11. Hirst et al. 2015 (N=3,246, 10-year follow): consistency fell to ~0.63 by year 1 then flattened; confidence NEVER dropped; inconsistent flashbulbs were REPEATED not corrected; media/conversation predicted fact accuracy, NOTHING predicted flashbulb consistency.
  - **Correction 2026-11-15 (science audit):** the 0.63 one-year consistency, the flat curve after year one, high confidence, and inconsistencies being repeated rather than corrected are all confirmed (Hirst et al. 2015, *JEP: General* 144:604–623, [author PDF](https://scan.psych.columbia.edu/papers/Hirst_et_al_2015.pdf), read live). "N=3,246, 10-year follow" is overstated: 3,246 is the total over the first three surveys, and only 202 people took all four, so the 10-year result rests on 202. "Nothing predicted" means none of the five factors the authors tested. Mean confidence was high (about 4.2 to 4.6 out of 5), not literally at ceiling. The Challenger figures (25% zero, confidence 4.17 of 5) appear only in secondary sources here; the primary book chapter was not read. Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).
- **Use in life:** high-arousal events flagged "keep forever + trust absolutely" — anchors for identity/inference even when content silently drifted; confidence tracks rehearsal, not truth.

### Misinformation effect — social input is unsupervised write-access
- Loftus & Palmer: verb changed speed estimates + false glass recall 32% vs 14%. "Lost in the mall": ~25% developed coherent false childhood memory via suggestion. Mechanism: source-monitoring failure (imagined vs experienced indistinguishable).
- **2024 AI-relevant replication:** LLM interrogators asking misleading questions amplified false memories **~3× vs humans** in witness simulation ([arXiv 2408.04681](https://arxiv.org/html/2408.04681v1)); chatbot injections raise false-memory formation ([ACM IUI 2025](https://dl.acm.org/doi/abs/10.1145/3708359.3712112)).
  - **Correction 2026-11-15 (science audit):** wrong comparison, and not a replication. Chan et al. 2024 ([arXiv:2408.04681](https://arxiv.org/abs/2408.04681), read live; N = 200) had no human interviewer. The generative chatbot produced "over 3 times more immediate false memories than the control" (no interview) and 1.7 times more than a survey with the same misleading questions. It is a new experiment, not a replication of an older one. The IUI 2025 link was not opened. Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).
- **Use in life:** post-event chatter written INTO the trace — organism cannot distinguish "what happened" from "what was told afterward."

### Gossip as the transmission layer
- Rimé: 88–96% of emotional episodes socially shared, ~58–60% same day. Mesoudi 2006: social/gossip content survives serial retelling with greater accuracy than nonsocial info; ~70% of natural conversation is social topics. Prosocial gossip = low-cost reputation system sustaining cooperation (Feinberg).
- **Use in life:** emotionally hot episodes broadcast immediately; the NETWORK decides what persists — gossip doubles as compression filter and trust/avoidance database.

### Group remembering hazards
- **Collaborative inhibition:** groups recall more than best individual but LESS than summed nominal groups (cross-cuing disrupts strategies). **Socially shared retrieval-induced forgetting** (Cuc 2007; Coman 2009): listeners co-FORGET what speaker leaves unmentioned — conversation synchronizes community memory toward the talked-about version. Silences actively delete.
- Institutions (archives, memorials) = society's error-correction layer; individuals defer to canonical records for disputed facts.

### Engineered extensions
- Method of loci: world-top-50 memory athletes have normal brains; 9/10 use loci recruiting spatial-navigation circuitry (Maguire 2003). 6 weeks loci training: naive subjects 16.6→42.3 words, rewiring toward athlete patterns, durable 4 months (Dresler 2017 Neuron).
- **Use in life:** deliberately built spatial/index structures convert hard-to-recall material into navigable routes — engineered prosthetics reusing hippocampal machinery for arbitrary payloads.
