# Science audit — 2026-11-15

Stamped 2026-11-15 22:10 IST (UTC+05:30). Scope: the animal and human memory research that FAUNA's stage map rests on ([`../mechanisms/README.md`](../mechanisms/README.md) stages A–G and I), the wave claims that PRD requirements cite, and the citations themselves. This is a research audit, not a spec change. FAUNA's own rule still holds: biology proposes a rule, and a test against a simpler baseline decides.

How sources were read. "Live" means fetched from the source on 2026-11-15: PMC full text, arXiv abstract or HTML, publisher or author PDF, or the Europe PMC REST record (which gives the abstract, so those rows also say "abstract only"). "Cached" means a Keenable index copy, with its acquired date. PubMed pages refused live fetches, so Europe PMC records stood in for them. Line numbers below are the lines **before** this audit added its notes.

## Summary

- 68 claims checked across 6 dossiers, 6 wave files, and the stage map.
- Verdicts: **confirmed 48**, **overstated 12**, **mis-cited 1**, **contested 2**, **wrong 3**, **could not verify 2**.
- Most load-bearing numbers hold: Schiller replication failure, commission-error rates, Gilbert figures, Rac1 forgetting, dolphin 20.5 years, ewes 23 of 24, PM-Bench, AWM 51.1%.
- Two stage-map rows overstated their evidence and were reworded: A (the "15-lab" review; human novelty-first blame) and C (the "predicts new cases" gate is theory only).
- The ScrubJay-MEM "5.7×" is real but small in effect: it is a ratio of two small GenGap values, and the overall score barely moves.
- Three wave lines were wrong: Bruck's dolphin n, the "LLM interrogators ~3× vs humans" comparison, and "taste aversion is permanent".
- No rule or proof test has to be dropped. Two proof tests should be sharpened (stages A and C); see Per-stage impact.
- 31 dated notes were added (17 in six wave files, 14 in two dossiers), plus a dated block in the species roster and two paragraphs in the mechanism map.

## Claim table

Verdicts: confirmed, overstated, mis-cited, contested / failed replication, wrong, could not verify. All dates read are 2026-11-15.

| ID | File:line | Claim, short | Verdict | Primary source | Read | Note |
|---|---|---|---|---|---|---|
| SA-01 | README:13; write-gate:23 | Habituation rests on a "15-lab consensus review" | overstated | https://pmc.ncbi.nlm.nih.gov/articles/PMC2754195/ | live, full text | "a group of 15 researchers" at one Aug 2007 workshop; 4-page review (*Neurobiol Learn Mem* 92:135–138) |
| SA-02 | write-gate:23 | Habituation is stimulus-specific, recovers with time, dishabituates, seen across species | confirmed | same | live, full text | Quotes for spontaneous recovery, dishabituation, frequency effects |
| SA-03 | README:13; write-gate:24 | Novelty-first blame shown in chemotherapy patients ("human field data") | contested | Andrykowski & Otis 1990, PMID 2337341, via https://www.ebi.ac.uk/europepmc/webservices/rest/search | live, abstract only | n = 63; familiar and less-preferred items were not more likely to become targets |
| SA-04 | write-gate:33 | A novel "scapegoat" food absorbed aversion and protected the usual diet | confirmed | Mattes 1994, PMID 8183719, Europe PMC | live, abstract only | 209 patients; 30% fewer dietary aversions; supports novelty, modest size |
| SA-05 | wave-1b:47 | ~55% of chemo patients averse to foods eaten up to 48 h before; durable | overstated | Mattes, Arnold & Boraas 1987, PMID 3478121, Europe PMC | live, abstract only | "over 50%", 48 h *surrounding* treatment, "of short duration" |
| SA-06 | write-gate:114 (earlier verdict) | "A stricter 1990 study found 21%" | could not verify | PMID 2337341, Europe PMC | live, abstract only | No rate in the abstract; full text paywalled |
| SA-07 | wave-6:22 | Taste aversion is "one-trial permanent" | wrong | PMID 3478121; write-gate S3 | live, abstract only | Aversions extinguish (S3, live 2026-11-09) and were short in patients |
| SA-08 | write-gate:44 | Repetition raises truth ratings (truth effect meta-analysis, 51 studies) | confirmed | Dechêne et al. 2010, doi:10.1177/1088868309352251, Europe PMC | live, abstract only | 51 studies confirmed; "medium effect" not in the abstract |
| SA-09 | README:14; write-gate:71 | Schiller 2010 failed a pre-registered direct replication | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC7115861/ and doi:10.1016/j.cortex.2020.04.017 | live, full text and abstract | Chalkia et al. 2020, n = 124; misrepresented exclusion criteria in the original |
| SA-10 | write-gate:71 | Human post-retrieval extinction meta-analysis g = 0.40 | confirmed | Kredlow et al. 2016, doi:10.1037/bul0000034, Europe PMC | live, abstract only | 63 comparisons in total |
| SA-11 | write-gate:71 | Reconsolidation in animals "replicated" | overstated | same | live, abstract only | Post-retrieval extinction for animal fear: g = 0.21, non-significant; drug blockade not re-checked beyond Nader |
| SA-12 | write-gate:116; wave-1b:35 | Propranolol RCT had 60 people, not 61 | confirmed | Brunet et al. 2018, doi:10.1176/appi.ajp.2017.17050481, Europe PMC | live, abstract only | 38% vs 24% not in abstract; not re-checked |
| SA-13 | write-gate:119 | Nader 2000: reactivation 1 or 14 days after training | confirmed | PMID 10963596, Europe PMC | live, abstract only | 6 h delay gave no amnesia |
| SA-14 | write-gate:72 | Extinction is new, context-dependent learning; original stays | confirmed | Bouton 2004, doi:10.1101/lm.78804, Europe PMC | live, abstract only | |
| SA-15 | write-gate:74 | First-test confidence predicts accuracy | confirmed | Wixted & Wells 2017, doi:10.1177/1529100616686966, Europe PMC | live, abstract only | Scope: pristine adult lineup IDs |
| SA-16 | write-gate:118 | MDMA therapy not approved; resubmitted Aug 2026 | confirmed | https://gooddrugpolicy.org/mdma-therapy-fda (2026-10-29); https://nypost.com/2026/10/23/health/mdma-assisted-therapy-could-get-fda-approval-as-soon-as-january-advocate | cached (acq. 2026-11-07, 2026-11-14), news leads | As of 2026-11-15 no approval found; not a primary FDA record |
| SA-17 | README:15; retention:24 | Predictability gate rests on "theory plus one mouse study" | overstated | https://pmc.ncbi.nlm.nih.gov/articles/PMC10400413/; Richards et al. 2014, doi:10.1038/nn.3736, Europe PMC | live, full text; live, abstract only | Go-CLS "did not collect any experimental data"; the mouse paper shows pattern extraction over 30 days, not the gate |
| SA-18 | README:15; retention:23 | Schema fast path: one rat study, unreplicated | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC13367382/; https://www.eneuro.org/content/8/4/ENEURO.0554-20.2021 | live, full text | As of 2026-11-15; HexMaze authors: "not enough evidence" it is a schema effect; difficulty confound named |
| SA-19 | retention:22 | Sleep benefit g = 0.44 from 271 samples | overstated | Berres & Erdfelder 2021, https://psycnet.apa.org/doi/10.1037/bul0000350 | cached (acq. 2026-09-22) | Same abstract: bias-corrected g = 0.28 |
| SA-20 | retention:22 | Cued replay in sleep g = 0.29, 91 experiments | confirmed | Hu et al. 2020, PMID 32027149, Europe PMC | live, abstract only | |
| SA-21 | retention:22 | Suppressing ripples impairs memory | confirmed | Girardeau et al. 2009, doi:10.1038/nn.2384, Europe PMC | live, abstract only | Rats |
| SA-22 | retention:27 | Gist outlives detail over 7 days; reminders bring details back | confirmed | Sekeres et al. 2016, PMID 26773100, Europe PMC | live, abstract only | |
| SA-23 | README:16; retention:60 | Need probability follows recency and frequency as power functions | confirmed | Anderson & Schooler 1991, https://psychologicalscience.org/journals/psychological-science/j.1467-9280.1991.tb00174.x | cached (acq. 2026-10-25) | |
| SA-24 | retention:60 | Changing need changed the forgetting slope (direct test) | confirmed | Anderson et al. 1997, https://link.springer.com/content/pdf/10.3758/BF03211331.pdf | cached (acq. 2026-10-17) | Power function fit best in all cases |
| SA-25 | retention:60 | Ebbinghaus replicated 2015 | confirmed | Murre & Dros 2015, doi:10.1371/journal.pone.0120644, Europe PMC | live, abstract only | One subject, 70 hours |
| SA-26 | README:16; retention:62 | Blocking Rac1 stretches early memory from hours to over a day (flies) | confirmed | Shuai et al. 2010, doi:10.1016/j.cell.2009.12.044, Europe PMC | live, abstract only | |
| SA-27 | retention:62 | Dopamine needed for forgetting (second fly lab) | confirmed | Berry et al. 2012, doi:10.1016/j.neuron.2012.04.007, Europe PMC | live, abstract only | |
| SA-28 | wave-1:85 | Jays prefer fresh worms after short delay, avoid them after worms decay | confirmed | Clayton & Dickinson 1998, doi:10.1038/26216, Europe PMC | live, abstract only | 124 h not stated in the abstract |
| SA-29 | wave-1:85; retention:61, 105 | Jay result "reconfirmed 2025" | overstated | https://pmc.ncbi.nlm.nih.gov/articles/PMC11880068/ | live, full text | Same lab; 4 h and 76 h; pine nuts; significant only in pokes; "proof of concept" |
| SA-30 | wave-1:99; retention:106 | ScrubJay-MEM: v1 preprint, F1 +2.66 over Mem0, 5.7× ablation | confirmed | https://arxiv.org/abs/2608.04746 | live | As of 2026-11-15 v1 only, no venue |
| SA-31 | wave-1:99, 102 | Removing decay "collapses temporal generalization 5.7×"; "uniform decay measurably fails" | overstated | https://arxiv.org/html/2608.04746v1 Table 2 | live, full text | +0.108 ÷ +0.019; TGS 0.378 vs 0.366; combined 37.1 vs RAG 62.7–67.2; LLM-only GenGap +0.181 |
| SA-32 | wave-4:34 (earlier correction) | Uniform-recency baseline GenGap −0.046 | confirmed | same | live, full text | It is "Dense + recency" (B5) |
| SA-33 | retention:69; wave-4:48 | Multisynaptic boutons kept through hibernation; "pins high-value connections" | overstated | Lin et al. 2026, doi:10.1126/science.aee7004, Europe PMC | live, abstract only | Mice, artificial hibernation; "associated with" retention |
| SA-34 | README:17; retrieval:17 | Hippocampal index: partial cue reactivates neocortical pattern | confirmed | Teyler & Rudy 2007, doi:10.1002/hipo.20350, Europe PMC | live, abstract only | |
| SA-35 | retrieval:17; wave-2b:10 | Key/value split as a 2025 theory review | confirmed | Gershman, Fiete & Irie 2025, doi:10.1016/j.neuron.2025.02.029, Europe PMC | live, abstract only | "We review" |
| SA-36 | retrieval:18 | Context reinstatement meta-analysis d ≈ 0.28 | confirmed | https://people.it.tamu.edu/~stevesmith/SmithMemory/Smith&Vela2001.pdf | live, full text | 93 effect sizes from 75 studies; "reliable" |
| SA-37 | retrieval:18; wave-2b:33 | The diver study failed replication | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC8568063/ | live, full text | Murre 2021, 16 divers |
| SA-38 | wave-2:15 | HippoRAG "~20-point gains on multi-hop QA" | overstated | https://arxiv.org/abs/2405.14831 | live | Abstract: "up to 20%"; retrieval, not QA points; needs an LLM |
| SA-39 | README:18; retrieval:67 | Cognitive graph, no global coordinates (human VR) | confirmed | Warren 2019, doi:10.1242/jeb.187971, Europe PMC | live, abstract only | |
| SA-40 | retrieval:68 | Landmark trusted as much as it proved stable (rats) | confirmed | Knierim et al. 1995, doi:10.1523/jneurosci.15-03-01648.1995, Europe PMC | live, abstract only | Single study |
| SA-41 | retrieval:69 | Place learning shifts to response habit; map stays intact | confirmed | Packard & McGaugh 1996, doi:10.1006/nlme.1996.0007, Europe PMC | live, abstract only | |
| SA-42 | retrieval:72 | Workflow memory: 51.1% relative gain on WebArena | confirmed | https://arxiv.org/abs/2409.07429 | live | |
| SA-43 | README:19; pm:18 | Commission errors 18% vs 2–3%; older 26% vs younger 10% | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC3295914/ | live, full text | N = 145; *Psychol Aging* (epub 2011, issue 2012) |
| SA-44 | pm:21 | If-then plans doubled commission errors | confirmed | https://sites.wustl.edu/ccalab/files/2020/03/bugg_etal_2013_pbr_iices.pdf | live, full text | Bugg, Scullin & McDaniel 2013 |
| SA-45 | README:19; pm:17, 19 | Aftereffects fade with repeated cues, not time; cancelled intentions riskier | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC7007322/ | live, full text | Systematic review |
| SA-46 | pm:13 | Multiprocess theory: spontaneous retrieval vs monitoring | confirmed | Einstein et al. 2005, PMID 16131267, Europe PMC | live, abstract only | |
| SA-47 | pm:15 | 1–2 cue words cost nothing; costs from 3 rising linearly | confirmed | Cohen, Jaudas & Gollwitzer 2008, PMID 18323071, Europe PMC | live, abstract only | |
| SA-48 | pm:22 | Intentions over 5–40 s forgotten fast; rehearsal and if-then did not help | confirmed | Einstein et al. 2003, PMID 14570509, Europe PMC | live, abstract only | |
| SA-49 | pm:22 | 15 s interruption: "an additional 25%"; reminder removed the cost | confirmed | https://interruptions.net/literature/McDaniel-ACP04.pdf | live, full text | McDaniel et al. 2004 |
| SA-50 | pm:98; wave-2b:95 | Gilbert 2022: "diary studies suggest that 50–70%…" | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC9971128/ | live, full text | Exact quote; second-hand from 1984 and 1988 diaries |
| SA-51 | wave-6:9 | "50–70% of everyday human memory failures are failures to DO things" (flat) | overstated | same | live, full text | Source says "diary studies suggest" |
| SA-52 | pm:101–103; wave-6:15 | Gilbert 2020 Exp. 2: 54.6–57.5% unaided vs 92.4–94.0% with reminders | confirmed | https://discovery.ucl.ac.uk/id/eprint/10080846/1/optimal%20reminders.pdf | live, full text | |
| SA-53 | pm:78 | Zeigarnik effect did not hold; Ovsiankina resumption did | confirmed | https://doi.org/10.1057/s41599-025-05000-w | live | Ghibellini & Meier 2025; Zeigarnik dz = 0.15 |
| SA-54 | pm:78 | Plan making ends intrusions from unfulfilled goals | confirmed | Masicampo & Baumeister 2011, PMID 21688924, Europe PMC | live, abstract only | Replication status not checked |
| SA-55 | pm:123 | PM-Bench at COLM 2026; best agent 65.1% F1 | confirmed | https://arxiv.org/abs/2607.12385 | live | |
| SA-56 | README:21; identity:24 | Dolphins: 43 animals, up to 20.5 years, p = 0.288 | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC3757989/ | live, full text | |
| SA-57 | wave-1b:72 | Bruck 2013 "n=53" | wrong | same | live, full text | 43 subjects; 56 animals' relationships |
| SA-58 | README:21; identity:22 | Voice-free synthetic whistles: 9 of 14, P = 0.025 | confirmed | https://pmc.ncbi.nlm.nih.gov/articles/PMC1472465/ | live, full text | |
| SA-59 | README:21; identity:26 | 23 of 24 ewes accepted an alien lamb, first bond kept | confirmed | Lévy et al. 2010, doi:10.1002/dev.20459, Europe PMC | live, abstract only | |
| SA-60 | wave-1b:75 | Sheep remember 50 faces for over 2 years | confirmed | Kendrick et al. 2001, doi:10.1038/35102669, Europe PMC | live, abstract only | |
| SA-61 | wave-2b:107; wave-6:88 | Flashbulb consistency 0.63 at year 1, then flat; confidence high; errors repeated | confirmed | https://scan.psych.columbia.edu/papers/Hirst_et_al_2015.pdf | live, full text | |
| SA-62 | wave-2b:107 | Hirst 2015 "N=3,246, 10-year follow" | overstated | same | live, full text | 3,246 over first three surveys; 202 took all four |
| SA-63 | wave-2b:112; wave-6:88 | "LLM interrogators amplified false memories ~3× vs humans"; a "replication" | wrong | https://arxiv.org/abs/2408.04681 | live | No human interviewer; 3× vs no-interview control, 1.7× vs survey; new study |
| SA-64 | wave-2b:29 | Cai et al. 2016 in *Science* | mis-cited | doi:10.1038/nature17955, Europe PMC | live, abstract only | *Nature* 534:115 |
| SA-65 | wave-6:60 (FR-43) | Engram linking "~hours"; default window ~4 h | overstated | same | live, abstract only | Abstract compares "within a day" vs a week; no hour figure |
| SA-66 | wave-2b:77 (earlier correction) | SF's digit span 79 after 230+ hours | confirmed | Ericsson, Chase & Faloon 1980, PMID 7375930, Europe PMC | live, abstract only | The 2026-11-09 correction stands |
| SA-67 | wave-2b:124 | Loci training: 16.6 → 42.3 words, durable 4 months | could not verify | Dresler et al. 2017, doi:10.1016/j.neuron.2017.02.003, Europe PMC | live, abstract only | Abstract has no word counts; full text not read |
| SA-68 | wave-4:46 (P9) | "Recall reopens the trace" as a universal principle | contested | PMC7115861; doi:10.1037/bul0000034 | live | Human result failed replication; animal fear effect n.s. in meta-analysis |

Count check: 68 rows, one claim each. Confirmed 48, overstated 12, mis-cited 1, contested 2, wrong 3, could not verify 2. Some rows split one wave sentence into a part that held and a part that did not (SA-01 and SA-02; SA-30 and SA-31).

Not used as a verdict: the Challenger flashbulb figures (25% scored zero; mean confidence 4.17 of 5). They appear only in secondary sources (a 2015 *New Yorker* piece and teaching pages, cached); the primary (Neisser & Harsch 1992, a book chapter) was not readable. Low confidence; noted in wave 2b.

## Per-stage impact

**A. What to store.** The habituation rule survives; its evidence is fine, only the "15-lab" label was wrong. The secondary rule (novelty-first blame) rests on rats; in humans one study found familiar foods were not less likely to be blamed, and a scapegoat study found a 30% effect. The rule survives because the software test decides, and the dossier already has the right falsifier (novelty-first vs recency-only on labelled incidents). Proof test change, proposed: the current fixture makes the novel command the true cause by construction, so it cannot fail on ranking. Add one fixture variant where the familiar command is the true cause and require that FAUNA still lists it inside the byte budget, and run the novelty-first vs recency-only comparison as an arm, not only as a later falsifier.

**B. Revising facts.** No change. The rejection of in-place rewriting is now better supported (live replication failure; animal fear effect non-significant in the 2016 meta-analysis). The extinction and first-report confidence sources are confirmed. One wording risk: PRD FR-14 is titled "Reconsolidation with history", which names the mechanism FAUNA rejects.

**C. Keeping and consolidating.** The primary row overstated its evidence: the "does it predict new cases?" gate is theory only. The rule survives because the proof test already pits it against majority vote with no gate (arm C) and drops the gate if it does not beat it. No proof test change is needed, but the falsifier must stay mandatory, and the schema fast path stays switchable (unreplicated as of 2026-11-15).

**D. Forgetting.** The need-probability power law, the fly forgetting pathways, and the hibernation finding are confirmed (the hibernation one in mice, as "associated with"). The scrub-jay support is weaker than the waves said (2025 paper is a weak reconfirmation), and ScrubJay-MEM's 5.7× is a ratio of small numbers. The freshness flag survives because its own falsifier ("the freshness flag adds nothing: merge it") decides. No rule or proof test change.

**E. Finding things cheaply.** No change. Index theory and the key/value review are confirmed; context reinstatement is small (d = 0.28) and the diver study failed replication, which the dossier already says. The HippoRAG number in wave 2 was overstated but no rule depends on it.

**F. Places and routes.** No change. The cognitive graph, landmark stability, the place-to-habit shift, and AWM's 51.1% are confirmed. Landmark stability is one rat study; the proof test's arm C (all landmarks equal) already decides it.

**G. Remembering to do things.** No change. Every load-bearing number was confirmed live: commission errors, doubled errors with if-then plans, aftereffects that fade with repeated cues not time, focal cue costs, interruption costs, Gilbert's figures, PM-Bench. Wave 6 states the 50–70% figure without "diary studies suggest"; that is wording only.

**H. Erasure.** No biology; not audited.

**I. Identity.** Spot-check of the three most load-bearing numbers (dolphins 43 animals up to 20.5 years; 9 of 14 voice-free whistles; 23 of 24 ewes) all confirmed live. Only wave 1b's "n=53" was wrong. No change.

## Corrections to earlier corrections

1. [`../mechanisms/write-gate-and-revision.md`](../mechanisms/write-gate-and-revision.md) §3 row 4 said the chemotherapy figure was "Number correct" and that "a stricter 1990 study found 21%". The 1987 abstract says "over 50%" and "short duration"; the 1990 abstract gives no 21% and its main finding (familiarity did not predict targets) was left out. Note added under the table.
2. [`../mechanisms/retention-and-forgetting.md`](../mechanisms/retention-and-forgetting.md) "Wave claims checked" marked "Worms at 4 h, peanuts at 124 h; reconfirmed 2025" as **Correct**. The 2025 paper used 76 h and was clear on one measure. Note added.
3. [`../../waves/wave-1-animal-memory.md`](../../waves/wave-1-animal-memory.md), the 2026-11-09 note under ScrubJay-MEM ("its numbers match this line") is true but missed that the 5.7× is a ratio of small GenGap values. Note added under it.
4. [`../../waves/wave-1b-mammalian-memory-types.md`](../../waves/wave-1b-mammalian-memory-types.md), the 2026-11-09 chemotherapy note repeats the unverified "21%". Note added under it.
5. [`../mechanisms/README.md`](../mechanisms/README.md) "Evidence quality" said the Schiller replication failure was checked only from cached copies. It has now been read live (PMC full text and Europe PMC record); the line was left as written and a 2026-11-15 paragraph was added.

## What I did not check

- [`../mechanisms/identity.md`](../mechanisms/identity.md) beyond its three most load-bearing numbers. The wave 1b chimpanzee "≥26 years" and sheep "staged binding" notes relay that dossier's live findings of 2026-11-14 and were not re-read today.
- Wave 1 §1 (dogs), §2 (elephants), §4 (octopus, ants, slime mold, worms, planaria, songbirds); wave 1b §1 fear circuitry, landscape of fear, social transmission, §4 developmental items; wave 2 HSAM, H.M., predictive processing; wave 2b §2 autobiographical memory, §3 Zwaan, Schank, memory-for-goals, §4 mood, misinformation (Loftus), gossip, group remembering; wave 7 §4 sources (crows, wasps, honeybees, elephant seals, cuttlefish).
- Wave-6 requirement rationales for FR-36 (LeDoux low road), FR-38–42 (social transmission), FR-44–52 (event segmentation, Conway, Ericsson-Kintsch, Schank) and FR-56–59 (developmental gating).
- In the dossiers: S2, S4, S10–S14, S18, S19, S22–S28, S30, S32–S34 (write gate); C-a, C-e to C-g, C-l, D-c, D-d, D-g, D-h, D-k to D-s, D-u to D-x (retention); E6 to E22 except E3 and E4, F2, F3, F5 to F10, F13 (retrieval); S2 to S11, S13 to S19, S22 to S34, S36, S41 replication status (prospective memory).
- Kalat & Rozin 1973; Klingmüller 2017 and its 2022 replication; Chen 2015 d = 0.45; Smith 2003 (736 to 1,061 ms); Brunet's 38% vs 24%; the IUI 2025 chatbot paper.
- [`../research.md`](../research.md) R-8 to R-10 were read only; no edit was made there.

## Proposed edits for the PRD agent

| File | Section | Old text | New text | Reason |
|---|---|---|---|---|
| `../../PRD.md` | §7.2, FR-14 title | "FR-14 — Reconsolidation with history (lifecycle)." | "FR-14 — Revision with history (lifecycle)." | The stage map rejects reconsolidation's in-place rewrite; the human result failed a pre-registered replication (SA-09). The requirement text itself is fine. |
| `../../PRD.md` | §7.7, FR-35 | (no change to text) | Add after the EARS line: "Engineering priority, not a biological constant; the human asymmetry evidence is one study of 36 people." | Wave 1b correction 2026-11-09 and SA-07; keeps the rationale honest. |
| `../../PRD.md` | §7.9, FR-43 | "WHEN episodes are linked because they occurred close in time THEN FAUNA SHALL use a configurable window and degree cap…" | Keep; add: "The default window is fitted on fixtures; the mouse study behind it compares within a day with a week and gives no hour figure." | SA-65; wave 6 still proposes "~4 h". |
| `../research.md` | R-8, Status | "answered 2026-11-09 for v1." | Append: "Re-checked live 2026-11-15 (science audit): every load-bearing number confirmed; confidence stays 0.80." | SA-43 to SA-55. |
| `../research.md` | R-9, Answer | "Confidence after: 0.70 — primary sources mostly read from cached copies, one high-impact claim per dossier re-checked; no rule is yet shown to help agent memory." | "Confidence after: 0.70 — the 2026-11-15 science audit re-read the load-bearing claims live; two stage-map rows were reworded (A: human novelty-first blame is mixed; C: the predictability gate is theory only); no rule is yet shown to help agent memory." | Confidence unchanged: sources are stronger, two supports weaker, and the tests still decide. |
| `../research.md` | R-10, Status | (append) | "Spot-check 2026-11-15: the three load-bearing numbers (43 dolphins up to 20.5 years; 9 of 14 voice-free whistles; 23 of 24 ewes) re-read live and confirmed. Confidence stays 0.40 until the proof test runs." | SA-56, SA-58, SA-59. |
| `../mechanisms/README.md` | Stage map row C, proof test | "200 sessions: episode-level accuracy at half the tokens or less, fewer false generalisations than a majority vote, identical result on rerun" | No text change; already applied this audit to the primary column. The PRD for P05 should state that the gate is dropped if it does not beat majority vote, since biology gives it no direct support. | SA-17. |
| `../mechanisms/README.md` | Stage map row A, proof test | "One real incident in 480 heartbeats: …with the risk record and the novel cause inside one byte budget" | "…with the risk record, the novel cause, and the familiar cause inside one byte budget; a variant where the familiar command is the true cause must still list it; novelty-first ranking is compared with recency-only" | SA-03; the current fixture cannot fail on ranking. Needs owner approval in the write-gate PRD. |
