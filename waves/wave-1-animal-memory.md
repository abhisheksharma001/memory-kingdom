# Wave 1 — Animal Memory Systems Across Species

*Research base: 4 parallel web-research agents (Aug 2026). Citations inline. This wave covers the biological evidence that motivates every FAUNA design decision.*

---

## 1. Canid spatial memory (the "indie dog" problem)

### Territory structure
- Urban free-ranging dogs hold small, stable home ranges: **2–10 ha** typical (Berkeley strays, Berman & Dunbar 1983; Pal's West Bengal series); non-dispersing adults averaged **4.8 ± 1.7 ha**, dispersers **8.4 ± 1.7 ha** ([Pal et al. 1998](https://www.sciencedirect.com/science/article/abs/pii/S0168159198001853)).
- West Bengal densities **185 ± 19 dogs/km²**, groups of 3–6, predictable daily circuits between sleeping spots and feeders ([Pal 2001](https://yadda.icm.edu.pl/agro/element/bwmeta1.element.agro-article-cd179da0-c272-4740-a1dd-94ab4dcf8930)); GPS-collared Indian free-ranging dogs: mean activity range **9.88 ha** (median 6.09), directionally dependent ranging, repeatedly revisited resource nodes ([Kuruppath et al. 2025](https://www.biorxiv.org/content/10.1101/2025.06.30.662475v1.full-text)).
- Range scales with ecology: rural domestic dogs ~2.3 km², dingoes ~44.8 km² ([Smout et al. 2018](https://researchonline.jcu.edu.au/55744/1/Smout%20et%20al%202018%20TMID.pdf)).
- Strays actively navigate *between* areas rather than staying put — territory knowledge is a **graph of connected places**, not a bounded patch ([Miternique 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7070567/)).

### Cognitive map vs route-following
- Shortcut test (Chapuis & Varlet 1987): dogs led start→two hidden food sites→start ran first to the nearer site, **then directly between the two sites in 96% of trials** — integrating goal-to-goal geometry without a learned connecting path ([ref](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0219816)), though with systematic metric distortions (Poucet 1993).
  - **Note 2026-11-09 (R-9):** the direction of this result stands, but the 96% figure could not be verified and the inference is disputed (landmark-beacon critique). Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md).
- Guide dogs after a **single** journey (Gaunet et al. 2019, n=23): path reproduction 30.4%, homing 43.5%, **shortcut 78–83%**, detour 70–87%; trainers estimate **3–4 traversals** before a 300–400 m route is mastered ([PLOS ONE](https://pmc.ncbi.nlm.nih.gov/articles/PMC6634399/)). Single exposure ≠ mastery.
- Strategy hierarchy: prefer **egocentric/dead-reckoning vectors** when available; fall back to **allocentric landmark relations** otherwise; routes collapse when a landmark at a turn is removed ([Muscosky 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11591085/)).
  - **Correction 2026-11-09 (R-9):** the cited paper does not support this line. It studies whether dogs learn landmarks for which floor they are on (read live, [PMC11591085](https://pmc.ncbi.nlm.nih.gov/articles/PMC11591085/)). Treat the strategy hierarchy and route-collapse claims as unsourced. Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md).
- Cautionary benchmark: even rats fail *novel* shortcuts and succeed only at previously experienced ones ([Grieves & Dudchenko 2016](https://www.researchgate.net/publication/259039078_Cognitive_maps_and_spatial_inference_in_animals_Rats_fail_to_take_a_novel_shortcut_but_can_take_a_previously_experienced_one)) — test "map" claims against shortcut novelty.
  - **Correction 2026-11-09 (R-9):** the paper is Grieves & Dudchenko **2013**, *Learning and Motivation* 44 ([doi:10.1016/j.lmot.2012.08.001](https://doi.org/10.1016/j.lmot.2012.08.001)), not 2016. The finding stands.

### Path integration & compass
- Blindfolded, ear-covered dogs relocate a briefly shown food target via idiothetic path integration alone (Cattet & Étienne protocol [ref](https://www.researchgate.net/publication/229118785_Blindfolded_dogs_relocate_a_target_through_path_integration)).
- 27 hunting dogs, GPS + cameras, ~1,000 free-roaming forest homing trials: homing often via **novel routes/shortcuts**, plus a north–south "**compass run**" consistent with magnetic alignment improving efficiency ([Benediktová et al. 2020, eLife](https://elifesciences.org/articles/55080)).
- Path-integration error accumulates with path length — internal odometry is fast-degrading and must be re-anchored by landmarks ([Redish review](http://redishlab.neuroscience.umn.edu/Papers/1999%20ByCM.pdf)).

### Retention timescales
- Working memory for vanished object: above chance up to **~240 s** ([Fiset et al. 2003](https://pubmed.ncbi.nlm.nih.gov/12658530/)); visible-location memory ~30 min; next-day recall of hidden food site documented (Beritashvili, via [Vetter et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10499247/)).
- Free-ranging dogs re-run habitual circuits daily/weekly → long-lived **graph memory** of feeding/sleeping nodes ([Kuruppath 2025](https://www.biorxiv.org/content/10.1101/2025.06.30.662475v1.full-text)).

### Substrate (conserved circuit)
- Place cells (hippocampus), grid cells (medial entorhinal cortex, hexagonal lattices implementing path integration), head-direction, border, speed cells ([O'Keefe Nobel lecture](https://www.nobelprize.org/uploads/2018/06/okeefe-lecture.pdf); [Moser review](https://pmc.ncbi.nlm.nih.gov/articles/PMC4315928/)). Confirmed in humans too ([Doeller 2010; Jacobs 2013](https://www.sfn.org/sitecore/content/home/brainfacts2/brain-anatomy-and-function/anatomy/2013/human-grid-cells)) — safe architectural template.
- **Replay/preplay**: place-cell sequences reactivate during sharp-wave ripples in sleep/rest, consolidating experienced routes and simulating future paths to goals ([Ólafsdóttir et al. 2018](https://pmc.ncbi.nlm.nih.gov/articles/PMC5847173/); [Pfeiffer & Foster 2013](https://www.biorxiv.org/content/10.1101/2024.04.18.590059.full.pdf)).

### Olfactory second map
- ~200–300M olfactory receptors (vs ~5–6M human); sensitivity 10,000–100,000× ([Jenkins et al. 2018](https://www.frontiersin.org/journals/veterinary-science/articles/10.3389/fvets.2018.00056/full)).
- Mantrailing dogs follow individual-specific trails **days old**; controlled urban tests succeeded at trail ages of **1–6 months** over hundreds-of-meters to 4 km ([Woidtke et al. 2023](https://hal.science/hal-04265617v1/file/forensic%20science%20international%20article%202.pdf)). Observation beats scent when both available — smell is backup channel, not primary ([Vetter 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10499247/)).

### Wolf vs dog
- Wolves outperform dogs at remembering multiple hidden caches (4/6/8 locations); gap attributed to persistence/motivation, not raw capacity ([Vetter et al. 2023, Sci Rep](https://pmc.ncbi.nlm.nih.gov/articles/PMC10499247/)). Wolf homing so strong that translocation requires moving them ≥160 km ([Alaska ADFG](https://www.adfg.alaska.gov/static/research/programs/intensivemanagement/pdfs/refs/3.43_01.pdf)).

**Design implications carried forward:** tiered representation (decaying vectors → landmark-anchored graph); single-exposure traces weighted low until N repetitions; shortcut-composition as THE capability test; odometry re-anchoring at decision points; offline replay for consolidation; multi-channel indexing of same object; small hot territories + sparse cold exploration.

---

## 2. Elephant long-term social memory

### Scale & mechanism
- Amboseli playback experiments (McComb et al. 2000): adult females discriminate infrasonic contact calls of absent females, separating family/bond-group from outsiders, grading responses by encounter frequency — implying voice records for **~14 families ≈ 100 individual adult females** ([paper](https://pubmed.ncbi.nlm.nih.gov/10877888/)).
- McComb et al. 2001 (*Science* 292:491): **matriarch age predicts discrimination quality** — older-matriarch families better distinguished familiar vs unfamiliar calls and male vs female lion roars; age causal via experience ([source](https://unteachablecourses.com/tag/matriarchs-as-repositories-of-social-knowledge/)).
- Multi-modal, durable recognition: scent + sound + sight; documented reunion of Shirley and Jenny after **22 years apart** with immediate mutual recognition ([Elephant Sanctuary TN](https://www.elephants.com/elephants/shirley)). Amboseli Elephant Research Project has tracked individuals since 1972 ([amboseli.ke](https://amboseli.ke/what-research-on-elephants-in-amboseli-national-park-has-taught-us/)).

### Cross-species threat classification
- McComb et al. 2014 (*PNAS*, 142 playbacks / 47 families): Maasai male voices → defensive bunching + investigative smelling vs Kamba males; retreat in 57% of Maasai-male trials; women/boys filtered out. Threat indexed by **language/dialect + speaker category**, learned socially ([full text](https://pmc.ncbi.nlm.nih.gov/articles/PMC3986134/)).
- Resynthesis twist: swapping F0/formants between male/female did NOT flip responses — elephants keyed on socio-phonetic features humans don't use for gender.
- Response modes conditioned on class: humans trigger stealth (audible vocalizing 10% vs 67% after lion roar); lions trigger mobbing-approach. Odor channel too (Bates et al. 2007, Maasai garment odor > Kamba) ([abstract](https://pubmed.ncbi.nlm.nih.gov/17949977/)).

### Drought-survival memory (decades-scale)
- Foley, Pettorelli & Foley 2008 (*Biology Letters*, Tarangire NP): during the 1993 drought (worst in 35 y), calf mortality ~20% vs ~2% normal. The two families that left the park had matriarchs aged **45 and 38**; the family that stayed had a 33-year-old matriarch whose cohort was erased by 1970s–80s poaching — ~70% of deaths fell on the clan that stayed ([paper](https://pmc.ncbi.nlm.nih.gov/articles/PMC2610102/)).
- Tsavo severe droughts at ~10-year intervals (1961, 1971–72: one-third of elephants starved) — selection favors retaining **rare-event memories across decades** ([Douglas-Hamilton thesis](https://www.savetheelephants.org/wp-content/uploads/2023/10/1972-Douglas-Hamilton-The-Ecology-and-Behaviour-of-the-African-Elephant-Douglas-Hamilton-D-Phil-thesis-2B.pdf)).

### Neural substrate
- Brain ~4,618 g, 257B neurons — but 97.5% cerebellar; cortex only **5.6B neurons** vs human 16B despite 2,848 g ([Herculano-Houzel et al. 2014](https://www.frontiersin.org/journals/neuroanatomy/articles/10.3389/fnana.2014.00046/full)). Hippocampus 24.42 g — larger than human absolute, proportionally modest. Advantage attributed to **lifespan + social learning hardware**, not neuron count.
- Temporal lobe disproportionately large, three parallel gyri homologous to human superior/middle/inferior — auditory/social specialization ([Shoshani et al. 2006](https://pubmed.ncbi.nlm.nih.gov/16782503/)). Von Economo neurons present in frontoinsular cortex/anterior cingulate ([Hakeem et al. 2009](https://carta.anthropogeny.org/moca/topics/von-economo-spindle-cells-number-and-size)).
- Infrasonic rumbles ~14–24 Hz propagate up to ~10 km; seismic sensing through feet ([Cornell Elephant Listening Project](https://www.birds.cornell.edu/ccb/elephant-listening-project/sound/)) — always-on low-bandwidth broadcast channel for identity beacons.

### Cost of losing elders
- Gobush et al. 2008 (*Molecular Ecology*): groups whose old related matriarchs were poached showed, **~1.5 decades later**, weaker bonds, elevated stress hormones, reduced reproduction ([PDF](http://faculty.washington.edu/wirsinga/Gobush2008.pdf)) — deleting senior memory nodes causes persistent degradation, not graceful failover.

**Design implications:** entity-indexed memory (~100 named identities per agent, graded familiarity by frequency); permanent archival tier for rare high-stakes events; provenance/experience-age weighting ("elder tier"); multi-modal entity keys resolved before action; risk/affect tags driving proportionate responses; silent-first retrieval on hostile context; soft-deprecate, never hard-delete senior nodes; cheap ambient presence signals.

---

## 3. Felid memory + food-caching episodic-like systems

### Cats
- Working memory decays steeply 0–30 s, above chance to 60 s delay (Fiset & Doré 2006, 24 cats) ([abstract](https://pubmed.ncbi.nlm.nih.gov/16133631/)). Review (McGrath, Horschler & Hancock 2024): WM ≥1 min, "highly developed long-term memory"; salient episodes retained years ([review PDF](https://www.danielhorschler.com/docs/McGrathEtAl-2024-CatCognition.pdf)).
- Recognition hierarchy: **scent primary, voice secondary, vision tertiary** — inverse of human face-first order ([catcognition.com](https://blog.catcognition.com/do-cats-remember-people/)). Cats discriminate owner's voice (Saito & Shinozuka 2013) and match their own name against similar words (Saito et al. 2019); hold mental representations of unseen individuals' locations updated from voice alone (Takagi et al.).
- Survey (Aarhus, 2019): pet everyday-event memories resemble human involuntary autobiographical memory; **location** was the most common retrieval cue ([PDF](https://pure.au.dk/ws/files/181042507/Pet_memoirs_Accepted_manuscript_2019.pdf)).
- Thorndike's cat puzzle boxes founded trial-and-error learning (law of effect) ([history](https://behavioralinquiry.com/2018/09/19/what-cats-taught-thorndike-about-learning/)).

### Scrub jays — integrated what-where-when
- Clayton & Dickinson 1998 (*Nature*): jays form **integrated WWW traces** — preferentially recover perishable wax-worm caches at ~4 h retention but shift to durable peanut caches at ~124 h once worms rot ([paper](https://pubmed.ncbi.nlm.nih.gov/9751053/)); robustness reconfirmed 2025 ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC11880068/)).
  - **Correction 2026-11-15 (science audit):** "reconfirmed 2025" is overstated. The 2025 paper (Cheke, Wilson & Clayton, *Learn Behav* 53:65–79, read live) is from the original lab, used 4 h and 76 h delays with pine nuts, found the expected pattern "numerically" in searches and significantly only in pokes, and calls itself a proof of concept. The 1998 abstract ([doi:10.1038/26216](https://doi.org/10.1038/26216), Europe PMC, read live) states the 4 h result but gives no long-delay number. Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).
- Decay knowledge interpolates to unseen intermediate intervals ([Nat Rev Neurosci](https://arxiv.org/html/2608.04746v1)); jays track per-cache remaining quantity, skipping depleted sites ([APA](https://doi.apa.org/doi/10.1037/0097-7403.27.1.17)).
  - **Correction 2026-11-09 (R-8):** the link labelled "Nat Rev Neurosci" is the arXiv preprint 2608.04746 (not peer-reviewed). The primary experiment is Clayton, Yu & Dickinson 2003, *J Exp Psychol: Anim Behav Process* 29:14–22 ([doi:10.1037/0097-7403.29.1.14](https://doi.org/10.1037/0097-7403.29.1.14)). Evidence: [`../docs/mechanisms/prospective-memory.md`](../docs/mechanisms/prospective-memory.md) §4.
  - **Note 2026-11-09 (R-9):** "jays track per-cache remaining quantity, skipping depleted sites" is not supported by the cited 2001 abstract, which covers perishability and caching time. The jay evidence concerns how fast *food spoils*, not how fast memory fades; FAUNA models it as a freshness flag, not decay. Evidence: [`../docs/mechanisms/retention-and-forgetting.md`](../docs/mechanisms/retention-and-forgetting.md).
- Cache protection: experienced pilferers re-cache items seen by observers (Emery & Clayton 2001) — implicit "who knows what" theory of mind ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC2830244/)); protection directed specifically at witnesses (Dally et al. 2005/06).
- Future planning: Raby et al. 2007 "plan-for-breakfast" — jays cache preferentially in tomorrow's no-food room tonight; also carry novel tools to rooms where needed (spontaneous Spoon Test) ([Nature](https://pubmed.ncbi.nlm.nih.gov/17314979/)). Correia et al. 2007: act on future need independent of current state (Bischof-Köhler falsified) ([Curr Biol](https://www.frontiersin.org/journals/behavioral-neuroscience/articles/10.3389/fnbeh.2013.00063/pdf)).
  - **Correction 2026-11-09 (R-8):** Raby et al. 2007 involves cached food, not tools; tool saving for later use is the ape study (Mulcahy & Call 2006). The Correia 2007 link points to a 2013 Frontiers PDF; the paper is [doi:10.1016/j.cub.2007.03.063](https://doi.org/10.1016/j.cub.2007.03.063). "Bischof-Köhler falsified" overstates a disputed result (Suddendorf & Corballis 2008). Evidence: [`../docs/mechanisms/prospective-memory.md`](../docs/mechanisms/prospective-memory.md) §4.

### Clark's nutcracker & chickadees — scale and demand-driven plasticity
- One nutcracker caches up to **~30,000 seeds across ~5,000 sites**, recovering under snow via spatial memory; field recovery accurate **≥9 months** post-caching ([All About Birds](https://www.allaboutbirds.org/news/how-clarks-nutcrackers-find-buried-seeds-under-a-blanket-of-snow/)). Accuracy declines across sessions; merely-viewed sites remembered worse — motor engagement strengthens traces ([model study](https://rinekeverbrugge.nl/wp-content/uploads/2017/02/vdVaartVerbruggeHemelrijk2011.pdf)). Hippocampal lesions drop retrieval to chance while sparing caching drive ([Sherry & Vaccarino 1989](https://pmc.ncbi.nlm.nih.gov/articles/PMC2830249/)).
- Chickadees: October-born new hippocampal neurons replace old ones (turnover, not net growth); captivity halves recruitment ([Barnea & Nottebohm 1994, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC45198/)). Photoperiod manipulations that change storing behavior never change hippocampal size → plasticity is **use-driven**, not clock-driven ([Smulders et al. 1995](https://pmc.ncbi.nlm.nih.gov/articles/PMC2830249/)). Harsher-winter populations cache more, recover more accurately ([Pravosudov & Clayton 2002](https://pmc.ncbi.nlm.nih.gov/articles/PMC2717531/)).
  - **Correction 2026-11-09 (R-9):** any photoperiod null result here is mis-attributed if credited to Smulders 1995, which found the October size peak; the null results are Krebs et al. 1995 and MacDougall-Shackleton et al. 2003, and "never" overstates two studies. Evidence: [`../docs/mechanisms/retention-and-forgetting.md`](../docs/mechanisms/retention-and-forgetting.md).

### Prior art mapping biology→AI (already published)
- **ScrubJay-MEM** (arXiv:2608.04746, Aug 2026): each memory = What–Where–When tuple with auto-classified perishability π ∈ (0,1] and type horizon ({factual/procedural/task_specific/ephemeral}); type-conditioned exponential decay; query-adaptive weights; retroactive contextual integration; prospective prefetch. EventQA-64k F1 61.58 (+2.66 over Mem0); removing decay collapses temporal generalization 5.7×. Honest scoping: advantage shrinks with stronger backbones and reverses on fact-consolidation tasks ([paper](https://arxiv.org/html/2608.04746v1)).
  - **Note 2026-11-09 (R-8):** the preprint exists (Bhandari et al., submitted 2026-08-05, cs.CL) and its numbers match this line. It is not peer-reviewed.
  - **Correction 2026-11-15 (science audit):** the numbers match, but "collapses temporal generalization 5.7×" is overstated. In the paper's Table 2 ([arXiv:2608.04746v1](https://arxiv.org/html/2608.04746v1), read live) 5.7× is the ratio of two small GenGap values, +0.108 with decay and +0.019 without; the overall temporal score barely moves (TGS 0.378 vs 0.366). On the same benchmark the full system's combined score (37.1) is below plain RAG (62.7) and temporal RAG (67.2), and the LLM-only baseline has a larger GenGap (+0.181). As of 2026-11-15 there is still only v1 and no venue. Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

**Design implications:** per-type perishability coefficient assigned at write time (uniform decay measurably fails); bind content+context+timestamp into ONE retrieval unit at encoding; seconds-scale scratchpad vs lifetime identity facts, promoted by salience not repetition; anticipatory prefetch buffer (plan-for-breakfast); retroactive fact updates instead of stale duplicates; visibility/provenance metadata per memory (anti-pilferage = anti-leak); capacity grows with demonstrated demand, not calendar signals.
  - **Correction 2026-11-15 (science audit):** "uniform decay measurably fails" is overstated. The one measurement is the ScrubJay-MEM preprint's own ablation, a 5.7× ratio of two small GenGap values with a near-flat overall score (see the correction under the ScrubJay-MEM line). FAUNA's freshness flag must earn its place in its own proof test. Evidence: [`../docs/audits/2026-11-15-science-audit.md`](../docs/audits/2026-11-15-science-audit.md).

---

## 4. Exotic and unusual memory systems

### Octopus — distributed cognition
- ~500M neurons total; **~two-thirds (~350M) in the arms**, ~40M central; vertical lobe (memory hub) >25M cells ([octopuscognition.org](https://octopuscognition.org/sections/neuroanatomy-the-distributed-nervous-system/)).
- Arms run autonomous sensorimotor programs — disconnected arms still execute coordinated reaching/fetch (Sumbre et al. 2001); central brain issues coarse commands ([Zullo et al. 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6478645/)).
- Self-recognition is chemical and decentralized: skin molecule inhibits sucker attachment — amputated arms never grab octopus skin (Nesher et al. 2014) ([Curr Biol](https://www.sciencedirect.com/science/article/pii/S096098221400462X)). Central LT memory vertebrate-like: vertical-lobe LTP gated by serotonin reward signal ([review](https://pmc.ncbi.nlm.nih.gov/articles/PMC9303212/)).

### Honeybee — symbolic pointers
- Waggle dance: angle encodes direction relative to sun; duration encodes distance — referential communication about displaced things ([overview](https://hal.science/hal-01460028v1/document)). Decoded via inhibitory interneuron coding ([J Neurosci 2017](https://www.jneurosci.org/content/jneuro/early/2017/10/09/JNEUROSCI.0044-17.2017.full.pdf)).
  - **Note 2026-11-09 (R-9):** "decoded via inhibitory interneuron coding" overstates the 2017 paper, which suggests a role and calls itself a first step. Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md).
- Dance information deliberately imprecise; modeled noise increases colony foraging flexibility ([iMoAD-f model](https://pmc.ncbi.nlm.nih.gov/articles/PMC3935192/)). Dancers encode value/risk: predator presence suppresses dance repetition.
  - **Correction 2026-11-09 (R-9):** the tuned-error ("deliberate imprecision") hypothesis did not fit measured dances (Tanner & Visscher 2010), and the flexibility benefit comes from a model. Experienced foragers ignored the dance location in 93% of conflict cases (Grüter et al. 2008). Evidence: [`../docs/mechanisms/retrieval-and-places.md`](../docs/mechanisms/retrieval-and-places.md).
- Flower constancy (~75.9% in low reward) partly explained by avoiding short-term-memory interference (bee ST memory lasts minutes) ([Grüter et al. 2011](https://journals.biologists.com/jeb/article/214/8/1397/10765/Flower-constancy-in-honey-bee-workers-Apis)).

### Ant colony — stigmergy
- Grassé 1959: coordinate by modifying environment; pheromone trails written by walkers, read by antennae — **environment as memory**, automatic decay expires old info ([Friedman et al. 2021](https://www.frontiersin.org/journals/behavioral-neuroscience/articles/10.3389/fnbeh.2021.647732/full)).
- Reinforcement + evaporation yields shortest-path selection (double bridge); evaporation rate ρ controls escape from suboptimal trails ([Cavallaro et al. 2024](https://www.mdpi.com/1999-4893/17/2/63)).
- Numbers: *Lasius niger* trail pheromone decays to control in ~20–24 h; weaker-used trails decay faster; ants prioritize private route memories over public pheromones on simple trails (Czaczkes et al.) ([route vs pheromone](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0149720)). Negative feedback: crowding reduces trail-following ([PMC7061701](https://pmc.ncbi.nlm.nih.gov/articles/PMC7061701/)).

### Physarum slime mold — morphology as memory
- Nakagaki et al. 2000 (*Nature*): shortest-path maze connection within hours; Tokyo rail network replicated from oat-flake cities (Tero et al., Science 2010) ([explanation](https://arxiv.org/pdf/1106.0423)).
- Mechanism: tubes carrying higher flux thicken, unused vanish (Hebbian flow reinforcement); tube-diameter hierarchy stores memory of past nutrient encounters ([Kramar & Alim, PNAS 2021](https://pubs.acs.org/doi/10.1021/acsomega.3c05560)).
- Habituation: quinine/caffeine recoiling stops after ~6 exposures; substance-specific, persists through dormancy (Boisseau et al. 2016); learned aversion transfers between individuals by cell fusion.

### C. elegans — 302 neurons, portable memory
- Full associative repertoire: attraction to pathogenic PA14 flips to avoidance after hours (Zhang et al., Nature 2005) ([paper](https://www.lulab.gatech.edu/wp-content/uploads/2007/07/nature042161.pdf)).
- Mechanism splits sensory history from preference (EGL-4 nuclear translocation + insulin peptides setting valence) ([Cho et al. eLife 2016](https://elifesciences.org/articles/14000); [Chen et al. Neuron 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC3569836/)).
- Memory substrate can be **external data**: worms read bacterial small RNAs to learn pathogen avoidance (Kaletsky et al., Nature 2020); learned avoidance inherited transgenerationally ~3–4 generations via sRNAs + Cer1 ([Moore et al., Cell 2021](https://www.biorxiv.org/content/10.64898/2026.04.10.717426v1.full-text)).

### Planaria — memory surviving head regeneration
- Automated shock-paired training → decapitation → regenerated worms show **savings** (faster relearning); retrieval required re-exposure to training context (Shomrat & Levin 2013) ([PubMed](https://pubmed.ncbi.nlm.nih.gov/23821717/)). Memory must live outside mature synapses (candidates: RNA/epigenetic marks) — debate unresolved ([review](https://arxiv.org/html/2209.04923v1)).

### Ground squirrels — memory through massive synaptic loss
- Torpor retracts CA3 dendritic spines — 50–65% synapse loss — yet pruning reverses within ~2 h of arousal (Popov et al. 1992; Von der Ohe et al. 2006/07) ([synthesis](https://gershmanlab.com/pubs/memory_synthesis.pdf)); torpor does not impair spatial task retention ([Hensleigh et al. 2022](https://pubmed.ncbi.nlm.nih.gov/35930827/)). Multi-synaptic boutons disproportionately conserved — **high-value connections survive global pruning** ([2026 study coverage](https://www.genengnews.com/topics/translational-medicine/long-term-memory-loss-secrets-revealed-with-artificial-hibernation/)).
  - **Correction 2026-11-09 (R-9):** 50–65% is synapse loss by marker co-location across regions (2007); spine density fell 20–30% (2006). Retention evidence is mixed: spared in three studies, impaired for a conditioned task in European ground squirrels (Millesi 2001). Any "multi-synaptic boutons conserved" claim comes from mice in induced hibernation (*Science*, 2026), not ground squirrels, and spine size did not predict survival. Evidence: [`../docs/mechanisms/retention-and-forgetting.md`](../docs/mechanisms/retention-and-forgetting.md).

### Songbird + imprinting — templates and gated windows
- Zebra finches memorize tutor song in a sensory phase (day ~20–65), then error-correct practice against the stored reference via basal-ganglia loop (HVC→Area X→DLM→LMAN→RA); song fixed for life ([Frontiers review](https://www.frontiersin.org/journals/neural-circuits/articles/10.3389/fncir.2024.1431119/full)).
- Optogenetic NCM stimulation "incepts" false tutor memories — juveniles sing songs they never heard (Zhao et al., Science 2019) ([abstract](https://www.science.org/doi/10.1126/science.aaw4226)) — proof that reference templates can be written directly.
- Filial imprinting: sensitive period ~3 days post-hatch; IMM ablation abolishes acquisition; window hormonally gated (T3) and GABA-controlled; consolidation relocates storage after ~3 h ([mechanisms](https://pmc.ncbi.nlm.nih.gov/articles/PMC4726915/), [T3 gating](https://pmc.ncbi.nlm.nih.gov/articles/PMC3658000/)).

**Design implications:** per-module caches + central summarizer (octopus); stigmergic shared layer with exponential evaporation + reinforcement-on-use + negative feedback on crowding (ants); tiny lossy symbolic pointers improve fleet exploration (bees); habituation as persistent suppression lists mergeable across instances (slime mold); learned aversions as portable importable key-value artifacts (worm sRNA); checkpointable state enabling faster relearning after restore (planaria savings); prune aggressively under pressure but pin high-fan-in cores (hibernation); freeze immutable reference templates before RL practice, and gate durable first-impression writes to explicit onboarding windows (songbird + imprinting).
