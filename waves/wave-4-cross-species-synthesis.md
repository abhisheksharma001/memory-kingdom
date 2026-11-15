# Wave 4 — Cross-Species Synthesis: Universal Principles & Bio→AI Mapping

*This is the analysis layer: Waves 1–3 evidence, reduced to convergent principles and an explicit mapping from each biological memory strategy to a FAUNA subsystem.*

---

## 1. The similarity finding

Across ~12 taxa spanning 500M years of evolution, every durable memory system converges on the **same seven properties**:

| Property | Dog | Elephant | Cat/Jay | Octopus | Ant/Bee | Worm/Slime mold | Human |
|---|---|---|---|---|---|---|---|
| Multiple timescales, separated stores | odometry vs route graph | working vs lifetime social records | 60 s WM vs years identity | arm-local vs vertical lobe | minutes ST vs colony lifetime | short-term vs inherited sRNA | hippocampus vs neocortex |
| Offline consolidation via replay | SWR route replay | social learning from elders | sleep-independent decay tracking | serotonin-gated LTP | — | dormancy-persistent habituation | sleep ripples + spindles |
| Forgetting as feature | odometry error growth | soft deprecation of strangers | perishability-tracked caches | unused tube pruning (slime) | pheromone evaporation ~20 h | tube pruning | adaptive transience (Richards-Frankland) |
| Salience gates retention | landmark at decision points | threat-class memories permanent | emotionally charged events persist | reward-gated reinforcement | risk-suppressed dances | pathogen avoidance priority | amygdala/noradrenaline modulation |
| Entity-indexed, multi-modal keys | landmark identity | voice+scent+sight per individual | scent-first recognition hierarchy | chemical self-recognition | flower-type constancy | odorant-specific aversion | index theory: keys→cortical values |
| Graph/spatial organization | territory graph of nodes | drought-refuge map | cache-site map | — | trail topology | tube network morphology | cognitive map (place/grid cells) |
| External/shared memory | — | infrasonic broadcast beacons | witness-aware re-caching | — | stigmergy, symbolic dance | environment-borne sRNA transfer | language/culture |

And two anti-patterns converge as well:

- **Perfect recall is pathological.** HSAM humans suffer OCD-level intrusiveness and are no more resistant to false memories; nutcrackers degrade under interference. → Target gist-biased, decision-optimized recall.
- **Single exposure ≠ mastery.** Guide dogs need 3–4 traversals for one 300–400 m route; merely-viewed cache sites are remembered worse than visited ones. → Weight first-encounter traces low; promote through repetition-with-engagement.

## 2. Twelve universal design principles

**P1 — Separated timescales (CLS everywhere).** Fast transient store + slow consolidated store, never mutated inline. Catastrophic interference is why biology splits them; it's why naive chat-memory pollutes.

**P2 — Consolidation is offline, replay-driven, salience-budgeted.** Sleep ripples, awake replay, songbird practice, Letta sleep-time compute all agree: refinement happens between interactions, prioritized by importance, never blocking the hot path.

**P3 — Forgetting is a scheduled, typed operation — not absence of storage.** Per-type perishability assigned at write time (jay worm-vs-peanut; ScrubJay-MEM's type-conditioned decay beats uniform decay 5.7× on temporal generalization). Ant evaporation (~20–24 h half-life) with reinforcement-on-use.

**Correction 2026-11-09 (R-9):** in P3, "beats uniform 5.7×" is wrong: 5.7× is the preprint's own decay ablation, and its uniform-recency baseline scored a GenGap of −0.046 against +0.108. "~20–24 h half-life" for ant trails is the time to decay to control level, not a half-life. Evidence: [`../docs/mechanisms/retention-and-forgetting.md`](../docs/mechanisms/retention-and-forgetting.md).

**P4 — Writes are gated by surprise/importance/sensitive-period.** Titans' surprise gate ≈ Generative Agents' write-time importance score ≈ imprinting's T3-gated window. Write-everything guarantees junk.

**P5 — Entities are first-class citizens with multi-modal keys.** Elephant identity = voice+scent+sight resolved before action. AI analog: person/project/API bound across text, code style, endpoint signatures; conflicts resolved before acting.

**P6 — Knowledge lives in graphs with spatial semantics.** Place/grid cells → territory graph → cache map → KG + spreading activation. Retrieval = traversal, not just cosine.

**P7 — Memory extends outside the individual.** Stigmergy (ants), symbolic pointers (bees), data-borne transfer (worm sRNAs). AI analog: shared team/org layers via MCP, portable importable memory artifacts, tiny lossy inter-agent messages that improve fleet exploration.

**P8 — Distributed local caches, weak central coordination.** Octopus arms hold ⅔ of neurons; central brain sets goals, not micro-management. AI analog: subsystem-scoped stores summarizing upward.

**P9 — Recall reopens the trace (reconsolidation).** Prediction-error-gated lability windows let corrections apply to old memories; A-MEM's retroactive updates and Zep invalidation are engineering versions. Silent overwrite is always wrong.

**Correction 2026-11-15 (science audit):** P9 states as a universal principle something that is contested in humans. A pre-registered direct replication of the key human result (Schiller et al. 2010) found no benefit (Chalkia et al. 2020, *Cortex* 129:496–509, n = 124, Europe PMC abstract and [PMC7115861](https://pmc.ncbi.nlm.nih.gov/articles/PMC7115861/), read live). In a 2016 meta-analysis, retrieval-then-extinction had a small effect in humans (g = 0.40) and a small, non-significant one for fear in animals (g = 0.21) (Kredlow et al., *Psychol Bull*, [doi:10.1037/bul0000034](https://doi.org/10.1037/bul0000034), abstract read live). FAUNA rejects in-place rewriting on recall; it keeps only the part that a sourced mismatch opens a revision. Evidence: [`../docs/mechanisms/write-gate-and-revision.md`](../docs/mechanisms/write-gate-and-revision.md) §2; [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

**P10 — Protect the core under pressure; regenerate the periphery.** Hibernation pins multi-synaptic boutons while losing 50%+ synapses; planaria keep "savings" outside the brain. AI analog: pin high-fan-in/high-value traces during cost crunches; checkpoint state so restores relearn faster, not from zero.

**Correction 2026-11-15 (science audit):** P10 overstates the hibernation result. The multisynaptic-bouton finding is in mice under induced (artificial) hibernation, not hibernating ground squirrels, and the authors say this spine subset is "maintained" and "associated with" memory retention, not that the brain pins it on purpose (Lin et al. 2026, *Science*, [doi:10.1126/science.aee7004](https://doi.org/10.1126/science.aee7004), Europe PMC abstract read live). Evidence: [`../docs/mechanisms/retention-and-forgetting.md`](../docs/mechanisms/retention-and-forgetting.md); [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

**P11 — Authority comes from experience depth.** Matriarch-age effect: retrieval results should carry provenance/experience-age weights; elder-tier traces consulted before novel action; rare-event memories (incidents, outages) archived exempt from decay.

**P12 — Never hard-delete senior nodes.** Poached matriarchs degraded herd fitness for 15+ years. Soft-deprecate, archive, tombstone — value of old memory is unpredictable-but-large. (Also the GDPR-compatible posture.)

## 3. Species → FAUNA subsystem mapping

| Biological system | Strategy | FAUNA subsystem |
|---|---|---|
| Street dog navigation | Tiered spatial representation; egocentric→allocentric fallback; landmark re-anchoring; shortcut composition | **Spatial/Cognitive-Map module** for codebases & environments: decaying trajectory vectors → landmark-anchored topological graph; shortcut-composition eval |
| Elephant matriarch | ~100-entity social memory, decades; age-tiered authority; rare-event permanence | **Entity/Social store**: persistent entity records w/ familiarity scores, provenance age, rare-event archival tier, elder-authority weighting |
| Cat | Scent-first recognition; location-as-retrieval-cue; self-referential attachment ("own special thing") | **Identity & preference store**: user/agent self-model, preferences, secure-attachment-style continuity; context-location indexed recall |
| Scrub jay / nutcracker | Integrated what-where-when tuples; per-item perishability; future-planning prefetch | **Episodic store**: WWW-integrated event tuples w/ per-type decay constants; prospective prefetch buffer |
| Honeybee | Symbolic lossy pointers (direction+distance+quality); deliberate imprecision aids fleet flexibility | **Inter-agent message format**: compact structured pointers, bounded noise tolerated |
| Ant colony | Stigmergy: evaporating reinforced trails in shared medium; negative feedback on crowding | **Org/team shared layer**: confidence-weighted marks w/ exponential evaporation, use-reinforcement, duplicate suppression |
| Octopus | ⅔ neurons peripheral; autonomous arms; chemical self-recognition | **Distributed deployment model**: per-service local caches + central indexer; self-write suppression keys |
| Slime mold | Flux-thickened tubes = topology-as-memory; substance-specific habituation; fusion-transferred learning | **Infrastructure memory**: connection/route strength history; persistent suppression lists; instance-state merge |
| C. elegans | Data-borne memory (sRNAs); transgenerational inheritance; preference/history split | **Portable memory artifacts**: import/export KV bundles for fresh models/child agents; features vs labels split |
| Planaria | Savings survive head regeneration; retrieval needs context re-exposure | **Checkpoint/restore protocol**: savings-scored snapshots; restore = faster relearning with cue replay |
| Ground squirrel | 50–65% synaptic loss survived by pinning high-fan-in boutons; rapid regrowth | **Cost-pressure pruning policy**: pinned protected set; fast rebuild of peripheral indexes on wake |
| Songbird + imprinting | Freeze reference template, then RL practice against it; hormonally gated write window | **Procedural skill pipeline**: verified versioned skill library (Voyager-style); gated onboarding windows for durable first impressions |
| Hippocampus (human) | Indexing theory: small keys → cortical values; PPR pattern completion | **Index architecture**: episodic pointers into entity/relation graph; Personalized-PageRank retrieval |
| Neocortex + schemas | Slow statistical accumulation; schema-consistent facts consolidate in 48 h | **Semantic store**: schema-aware promotion fast-path within one consolidation cycle |
| Amygdala | Arousal-biased competition; salience modulates consolidation priority post-encoding | **Salience scoring service**: recency × relevance × surprise × affect, applied up to hours after capture |

**Correction 2026-11-09 (R-9):** the Scrub jay row supports a per-type *validity* (freshness) model, not per-type memory decay; the Ground squirrel row rests on mixed evidence. Evidence: [`../docs/mechanisms/retention-and-forgetting.md`](../docs/mechanisms/retention-and-forgetting.md).

**Correction 2026-11-09 (R-9):** the Amygdala row's "recency × relevance × surprise × affect" formula has no source; the biology supports raising priority after encoding, not that formula. Evidence: [`../docs/mechanisms/write-gate-and-revision.md`](../docs/mechanisms/write-gate-and-revision.md) §3.

**Correction 2026-11-09 (R-9):** the Honeybee row's "deliberate imprecision aids fleet flexibility" is partly wrong: a dance pointer helps receivers that lack the information, the tuned-error hypothesis failed on measured dances, and the benefit varies by landscape. Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md).

## 4. Where current products sit on this map

- Mem0: P1 partial (two tiers), P3 weak (no native decay), P9 partial (ADD/UPDATE router).
- Letta/MemGPT: P2 strong (sleep-time compute), P8 partial (core/archival paging).
- Zep/Graphiti: P6 + P9 strong (bi-temporal graph, invalidation).
- MIRIX: taxonomy breadth (six typed stores) without cross-cutting principles.
- OpenAI Dreaming (Jun 2026): P2 at consumer scale.
- Nobody ships P3+P5+P10+P11+P12 together with governance. **That composite is FAUNA's differentiation.**

Full requirements follow in Wave 5 and the PRD.
