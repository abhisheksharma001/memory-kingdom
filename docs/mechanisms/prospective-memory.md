# Prospective memory — mechanism dossier (R-8)

Status: answer to R-8 in [`../research.md`](../research.md), 2026-11-09. Written by a research pass with every source read that day (live or cached marked per source). Reviewed by the planner the same day; the Scullin 2012 commission-error rates were re-read live and match ([PMC3295914](https://pmc.ncbi.nlm.nih.gov/articles/PMC3295914/)). Design changes it proposes are listed in [`../intentions-v1.md`](../intentions-v1.md) §12; those that change an owner decision wait for Abhishek.

Written 2026-11-09 (IST); all sources read that day. "Live" = fetched from the source; "cached" = Keenable index copy (index date in the source list). Scope: what each mechanism computes and how (Marr's computational/algorithmic levels), never neuron simulation.

---

## 1. Mechanisms table

| # | Mechanism | What it computes (plain English) | Evidence strength | Sources |
|---|---|---|---|---|
| M1 | **Multiprocess retrieval** | Two routes. *Spontaneous retrieval*: the cue pulls the intention into mind; cheap, nothing held in between. *Strategic monitoring*: attention keeps checking for the cue; costs effort every step. Which route is used depends on cue, task and person. | Replicated. Theory **disputed**: PAM says some monitoring is always needed; "delay theory" says costs are a speed/accuracy trade. A 2023 review: all current theories fit lab data and all are tied to one paradigm. | S1, S3, S4, S5 |
| M2 | **Focal vs nonfocal cues** | A cue is *focal* when the ongoing work already processes the exact stored feature (reading words; cue is a word). Focal cues are detected more often at little or no ongoing cost. Nonfocal cues need monitoring. | **Meta-analysis**: costs mainly for nonfocal cues; more nonfocal cues raised cost, more focal cues lowered accuracy instead (read via secondary sources). | S2 (via S2a, S2b), S1 |
| M3 | **Cue specificity / number of cues** | Specific cue ("dog") beats category cue ("animal"). Holding 1–2 cue words cost nothing measurable; costs appeared at 3+ and rose linearly. | Single study (count); specificity effect well replicated | S6, S2b |
| M4 | **Intention-superiority effect** | Pending intentions rest at higher-than-normal activation, even when rehearsal is blocked. | Replicated across labs | S7, S8 |
| M5 | **Deactivation after completion** | Early work: completed-intention material drops *below* baseline (inhibited; replicated 5 times per S9). Newer work: completed intentions keep being retrieved, and are switched off gradually as the old cue is met again and re-linked to normal responses. They do **not** fade with time alone. | **Systematic review** (Möschl 2020); accounts conflict, review calls them a continuum. | S8, S9, S12 |
| M6 | **Commission errors** | Re-doing a finished or cancelled intention when its old cue reappears. Scullin 2012: 18% error rate with a salient cue *and* same task as before, vs 2–3% otherwise; older adults 26% vs younger 10% made at least one. If-then encoding *doubled* commission errors. Cancelled, suspended or never-performed intentions carry more risk than completed ones; fatigue and divided attention raise it. | Replicated lab effect; systematic review. Rates are paradigm-specific. | S10, S11, S12 |
| M7 | **Cancelled intentions** | Marsh 1999: cancelling inhibits like completing. Möschl 2020: cancelled intentions give *more* aftereffects and commission errors. | **Conflicting** (both reported, not averaged) | S9, S12 |
| M8 | **Time-based monitoring** | Clock checks follow a U shape: calibrate early, check rarely mid-way, check often near the deadline. In week-long real tasks, most thoughts of a time-based intention were triggered by incidental cues, not deliberate checks. | Small classic studies + one naturalistic diary study | S13, S14 |
| M9 | **Implementation intentions** ("if X, then I will Y") | Pre-binds cue to action so the cue triggers it more automatically. | **Meta-analyses**: goal attainment d = .65 (94 studies); prospective memory d = 0.45 (36 studies, via secondary). Did *not* stop rapid forgetting after interruptions; doubled commission errors (M6). | S15, S16, S11 |
| M10 | **Interruptions and delays** | Intentions held 5–40 s under load or interruption are forgotten fast; rehearsal and if-then plans did not help. A 15 s interruption inside a 40 s delay lowered performance "an additional 25%" over the delay alone. A small always-visible external cue (a blue dot) removed the cost without slowing other work. | Replicated (3 + 2 experiments, related work) | S17, S18, S19 |
| M11 | **External reminders (offloading)** | Storing the intention outside the head. Unaided accuracy ~55–57% vs ~92–94% with reminders. People *over*-use reminders even when it costs them points ("reminder bias"), partly from underrating their memory. | Replicated within one lab's online paradigm (seconds-long delays, high load) | S20, S21 |
| M12 | **Context binding** | Linking an intention to an expected context removed its ongoing cost until that context came, but caused misses when the chance came *before* or *outside* it. | Two studies, one lab | S22, S23 |
| M13 | **Neural division of labour** (algorithmic reading only) | Nonfocal: *sustained* anterior PFC (BA10) and dorsal frontoparietal activity, i.e. a maintained, costly check. Focal: only *transient* parietal/ventral activity at the cue, i.e. cheap input-triggered capture. Hippocampal/MTL volume tracked focal-cue accuracy (r = .47, n = 39 older adults), consistent with the hippocampus binding cue to intention. "Gateway" idea: BA10 switches attention between inner, self-maintained thought and incoming input. | Meta-analysis + single studies, all correlational; gateway is a **hypothesis** | S24, S25, S26, S27 |
| M14 | **Animal future-directed memory** | Scrub jays cached more where they would be hungry next morning (8 birds) and stored the food a room would lack (9 birds); they cached food they were sated on if they would want it later. Bonobos and orangutans saved a tool for use 1 h and 14 h later. Rats reactivated a pending-meal representation on cue (ongoing accuracy ~91% → <70%). Rat hippocampal sequences play out paths to remembered goals before moving. | Single small studies. **Disputed**: critics say jay and ape results fit learned association, not planning. "Preplay" before experience was not found in a larger recording study. | S28–S34 |

**Computational summary.** Biology uses two modes. Mode 1: a cue-indexed associative lookup, triggered by input, whose cost scales with *firings* not *holdings*, and which works only when the input carries the stored feature. Mode 2: a maintained check, paid every step, growing with the number of things watched, needed when the cue is not directly in the input. FAUNA v1 implements Mode 1 plus a clock compare. That is the right cheap choice. Its blind spot is the "nonfocal" cue: paraphrases and synonyms.

---

## 2. Design check against FAUNA v1

### D1. Word cue: 1–5 focal words, all must appear as whole words, same principal/audience, optional same task; fires once
- **Supported:** specific, focal cues give the best detection at the lowest cost (M1–M3, M13). Principal/task scoping matches context binding (M12), which cuts cross-talk.
- **Silent:** human studies fire on *any one* of several targets. Nothing tests "all N words must co-occur". Each extra word lowers false alarms *and* raises misses; FAUNA must measure that trade itself.
- **Risk, nonfocal misses:** literal whole-word matching misses "Invoices" for cue "invoice", and any paraphrase. This is the nonfocal case, and v1 has no Mode 2.
  - *Change:* identical deterministic normalisation at store and match time (case-fold, Unicode NFKC, strip punctuation); consider rule-based plural folding (no model call).
  - *Test:* fixed set of paraphrased and inflected events per reminder; publish the miss rate as a known limit.
- **Risk, over-firing:** a very common word behaves like a category cue (M3).
  - *Change:* reject stop-words; warn when every focal word is high-frequency.
  - *Test:* a lure corpus (cue words in another sense, in negation like "don't email Sam", in quoted or forwarded text) with a target false-alarm rate.
- **Risk, injected early fire:** untrusted text with the focal words can spend "fires once" at the wrong moment. It is not lost (it stays due until a trusted ack), but it will not fire at the real moment.
  - *Change:* store the trigger event's id and origin on the fire record; let a trusted origin *re-arm*, not only acknowledge.
- **Optional same-task scope:** M12 predicts misses when the chance comes in another task. *Test:* deliver the cue in a different task with scope on and off; document both outcomes.

### D2. Time cue: fires when caller-supplied `now` ≥ `due_at`
- **Supported:** an exact clock compare avoids the costly U-shaped clock-watching humans need (M8).
- **Gap:** FAUNA only "looks at the clock" when called. If the host goes quiet, the reminder fires late.
  - *Change 1:* evaluate time cues on *every* call, including event ingest (humans' time intentions are mostly triggered incidentally, M8).
  - *Change 2:* expose `next_due_at()` so the host can set one OS timer, offloading the monitoring (M11).
- *Tests:* lateness (first evaluation minus `due_at`) under sparse calls; a `now` that goes *backwards* must not un-fire or double-fire.

### D3. Fired reminders stay "due" until acknowledged
- **Strongly supported.** Intentions vanish within seconds under interruption or load, and a persistent external cue fixed it (M10). Reminders cut lab forgetting roughly 6–9× (M11).
- **Commission-error risk at the consumer.** The agent acts, crashes before ack, sees the reminder again, and acts twice: the software form of M6.
  - *Change:* due items carry `first_presented_at` and `presented_count`; ack is idempotent; consumers use `reminder_id` as the idempotency key for the action.
  - *Test:* "act, crash, restart" yields exactly one action.
- **Cheap signal:** per the blue-dot result (M10), show an always-on "N due" marker each turn and load full text on demand.

### D4. Fires once, plus deactivation on acknowledge or cancel
- **Do not rely on fading** (M5). Human deactivation is imperfect. Commission risk peaks with same context, salient cue, strong if-then binding, and cancelled or never-performed intentions (M6, M7). Use an explicit "stop tag": a tombstone with a reason (`completed`, `cancelled`, `expired`) checked on the match path.
- **Commission-error acceptance suite** (each must give zero fires):
  1. After ack, replay the *exact* triggering event in the same principal and task (the highest-risk human condition).
  2. Same, after cancel.
  3. Same, after an unfired expiry.
  4. Restart and replay the whole event log.
  5. Cancel and a matching event arrive together: exactly one outcome.
  6. Re-submit the identical create request soon after completion: flag it as a duplicate of the tombstone, never silently recreate. This is the realistic agent version of M6, where an LLM re-reads old history and re-creates the task.

### D5. Anyone may create; cancel and acknowledge need a trusted origin
- **Silent on security.** Indirect support from M7: cancellation is the most error-prone human case, so making accidental cancels hard fits.
- **Spam risk on create:** people over-create reminders (M11), and injected text can create them too. *Change:* per-principal cap on active reminders; dedupe on (principal, normalised focal-word set, action text).

### D6. Optional `expires_at` (word cue only)
- **Mostly silent.** Never-performed intentions are the hardest to switch off (M6), so a late cue after expiry is a real risk (test 3 covers it).
- **Proposal** (engineering judgment, not literature): record `expired_unfired` where the owner can see it, so a silent omission becomes visible.
- **Addendum 2026-11-09 (owner asked how the brain does it).** Two findings bear on an intention whose chance has passed. (1) People tend to resume interrupted tasks: a 2025 meta-analysis found the resumption tendency (Ovsiankina effect) general, while the better-memory-for-unfinished-tasks claim (Zeigarnik effect) did not reliably replicate (S40). (2) An unfulfilled goal keeps intruding on unrelated work (intrusive thoughts, raised accessibility of goal words, interference) until the person closes it with a specific plan (S41; one paper, five studies; replication not checked). Reading: the brain keeps an unfinished commitment surfacing until it is explicitly closed; it does not drop it silently. Combined with M6 (never-performed intentions are the hardest to switch off), the software rule is: an expired, unfired reminder surfaces once as "expired without its cue" until a trusted acknowledgement closes it, and a late cue never revives it. The scrub-jay spoilage result (retention dossier D2) fits the second half: the cache record stays, but its value flips once the food has spoiled. No study tests notifications for expired software reminders; this mapping is our reading, medium confidence.

### D7. No model call, no embeddings
- **Supported** by the cost evidence (Section 3). The price is D1's nonfocal misses; state it as a v1 limit and track it with the paraphrase test.

---

## 3. Token and cost angle

- **Monitoring is paid every step, cue or no cue.** Holding six target words slowed word judgments from 736 to 1,061 ms, ~44% (Smith 2003, via S1). Costs rose from 3+ cues (S6). Sustained BA10 activity appears only in the nonfocal, monitoring case (S26).
- **Spontaneous retrieval costs almost nothing until the cue arrives**, then a brief transient burst (S26).
- **Agent translation:** putting active reminders into the LLM prompt every turn *is* monitoring. It costs tokens every turn, grows linearly with holdings, and attention may degrade as the list grows. The cheap form is Mode 1: an inverted index from normalised focal word to reminder ids, matched in code outside the model. Inject only *fired* items plus a one-line "N due" marker. Token cost then scales with firings, not holdings.
- **Acceptance test:** per-event match time and injected tokens stay flat as active reminders grow from 10 to 10,000.
- **Caveat:** delay theory disputes whether lab costs reflect monitoring (S3). The software argument does not depend on that debate.

---

## 4. Verified and corrected repo claims

1. **"50–70% of everyday memory failures are PM failures" (Gilbert 2022).** Quoted *accurately*, but weakly grounded.
   - Exact text: "diary studies suggest that 50–70% of everyday memory failures reflect a failure to remember delayed intentions, rather than other forms of memory such as remembering facts or names (Crovitz & Daniel, 1984; Terry, 1988)" (S20, live).
   - The paper is Gilbert, Boldt, Sachdeva, Scarampi & Tsai, *Psychonomic Bulletin & Review* 30:60–76 (online July 2022, issue 2023): five authors.
   - The figure is second-hand from two 1980s diary studies. Terry (1988): 50 people logged 750 self-noticed forgettings (S36). Diaries miss unnoticed failures. Not a meta-analysis. Suggested wording: "old diary studies suggest…".
2. **"Offloading cuts forgetting ~45%→~5% (Gilbert et al. 2020)."** The review says exactly this: "a forgetting rate of about 45% when using their own memory but only around 5% using external reminders" (S20, live).
   - Primary paper (S21), Experiment 2: accuracy 54.6–57.5% forced-own-memory vs 92.4–94.0% forced-reminder, i.e. forgetting ~43–45% vs ~6–8%. Online lab task, seconds-long delays, high load.
   - **Error:** wave-6 line 15 says "measured ~9× reliability gain". Forgetting fell roughly 6–9×; *success* rose only ~1.7×. Nor does this show real-world forgetting "collapsing".
3. **arXiv:2608.04746 exists.** "Caching for the Future: Scrub Jay Episodic Memory Principles for Agent Memory Systems", Bhandari, Wadhwani, Kumar & Narang; submitted 5 Aug 2026, cs.CL/cs.IR; a preprint, not peer-reviewed (S37, live). The repo's numbers (+2.66 F1 over Mem0, 5.7× decay ablation, gains narrow or reverse) match the abstract.
4. **"Nat Rev Neurosci" label: wrong.** The link is that arXiv preprint. The preprint credits "jays generalise decay to unseen intervals" to Clayton, Bussey & Dickinson 2003, a *Nat Rev Neurosci* review (S37, live). The primary experiment is Clayton, Yu & Dickinson 2003, *J Exp Psychol: Anim Behav Process* 29:14–22: jays "generalized their search preference for crickets to intermediate RIs" (S38). Cite that.

**Other errors found:**
- **(5)** wave-1 line 85: jays "carry novel tools to rooms where needed (spontaneous Spoon Test)". Raby et al. 2007 has no tools; the jays cached food (S29, live). Tool saving is the ape study (S31).
- **(6)** Same line: the Correia 2007 link goes to a 2013 *Frontiers in Behavioral Neuroscience* PDF labelled "Curr Biol". Correct DOI: 10.1016/j.cub.2007.03.063. "Bischof-Köhler falsified" overstates a disputed result (S30).

---

## 5. Unknowns and low-confidence items

- I did not read Crovitz & Daniel (1984). The 50–70% range is not checked against both of its original sources. **Low confidence.**
- The Anderson 2019 meta-analysis results (S2) and the Chen 2015 d = 0.45 (S16) were read through citing papers, not the originals. **Medium.**
- I did not check whether publication bias inflates the effect sizes for implementation intentions.
- No human study tests conjunctive multi-word cues, which is FAUNA's design. Lure (false-alarm) rates in human prospective memory are not quantified here.
- Cancelled intentions: inhibited (S9) or harder to deactivate (S12)? The sources conflict, and this is unresolved.
- Commission-error rates are specific to each lab paradigm. They are not targets for software; the software target is zero.
- The neural evidence is correlational and from small samples. The BA10 gateway account is a hypothesis.
- Animal planning is disputed. The jay studies used 8–9 birds.
- As of 2026-11-09, LLM-agent prospective-memory benchmarks exist. PM-Bench (COLM 2026) includes lures and cancel/override/reschedule events, and its best agent reached 65.1% F1 (S39, live). It could serve as an outside acceptance test. I did not evaluate it.

---

## Sources (all read 2026-11-09; cached = Keenable index, with its date)

- S1 Einstein et al. 2005, JEP:General: https://pubmed.ncbi.nlm.nih.gov/16131267 (cached 2026-10-24)
- S2 Anderson, Strube & McDaniel 2019, Psych Bull: https://pubmed.ncbi.nlm.nih.gov/31464456 (cached 2026-09-09). Results via S2a https://link.springer.com/article/10.3758/s13423-024-02568-3 (cached 2026-09-29) and S2b https://pmc.ncbi.nlm.nih.gov/articles/PMC9366850 (cached 2026-10-14), https://pmc.ncbi.nlm.nih.gov/articles/PMC11781985 (cached 2026-09-10)
- S3 Smith 2010 reply (PAM): https://doi.apa.org/doi/10.1037/a0019183 (cached 2026-10-23)
- S4 Rummel & Kvavilashvili 2023, Nat Rev Psychol: https://doi.org/10.1038/s44159-022-00121-4 (cached 2026-10-14)
- S5 Einstein & McDaniel 2010 commentary: https://doi.apa.org/doi/10.1037/a0019184 (cached 2026-10-24)
- S6 Cohen, Jaudas & Gollwitzer 2008: https://pubmed.ncbi.nlm.nih.gov/18323071 (cached 2026-08-19)
- S7 Goschke & Kuhl 1993: https://doi.org/10.1037/0278-7393.19.5.1211 (cached 2026-10-23)
- S8 Marsh, Hicks & Bink 1998: https://ovid.com/journals/jeplm/fulltext/00004786-199803000-00006 (cached 2026-05-26)
- S9 Marsh, Hicks & Bryan 1999 (cancelled): https://link.springer.com/content/pdf/10.3758/BF03211415.pdf (cached 2026-05-28)
- S10 Scullin, Bugg & McDaniel 2012: https://pmc.ncbi.nlm.nih.gov/articles/PMC3295914/ (live)
- S11 Bugg, Scullin & McDaniel 2013: https://sites.wustl.edu/ccalab/files/2020/03/bugg_etal_2013_pbr_iices.pdf (cached 2026-05-01)
- S12 Möschl et al. 2020, Psych Bull: https://pmc.ncbi.nlm.nih.gov/articles/PMC7007322/ (live)
- S13 Ceci & Bronfenbrenner 1985 (cites Harris & Wilkins 1982): https://jstor.org/stable/1130182 (cached 2026-09-10)
- S14 Kvavilashvili & Fisher 2007: https://ncbi.nlm.nih.gov/pubmed/17324087 (cached 2026-07-04)
- S15 Gollwitzer & Sheeran 2006: https://psycnet.apa.org/record/2007-19538-002 (cached 2026-09-14)
- S16 Secondary for d = .65 and Chen 2015 d = 0.45: https://pmc.ncbi.nlm.nih.gov/articles/PMC4500900 (cached 2026-10-24)
- S17 Einstein et al. 2003: https://pubmed.ncbi.nlm.nih.gov/14570509 (cached 2026-10-25)
- S18 McDaniel et al. 2004: https://interruptions.net/literature/McDaniel-ACP04.pdf (cached 2026-11-05)
- S19 Dodhia & Dismukes 2009: https://doi.org/10.1002/acp.1441 (cached 2026-10-24)
- S20 Gilbert et al. 2022/2023 review: https://pmc.ncbi.nlm.nih.gov/articles/PMC9971128/ (live)
- S21 Gilbert et al. 2020, accepted manuscript: https://discovery.ucl.ac.uk/id/eprint/10080846/1/optimal%20reminders.pdf (cached 2026-07-08)
- S22 Marsh, Hicks & Cook 2006: https://pubmed.ncbi.nlm.nih.gov/17128602 (cached 2026-10-23)
- S23 Cook, Marsh & Hicks 2005: https://doi.org/10.1002/acp.1082 (cached 2026-08-19)
- S24 Burgess, Dumontheil & Gilbert 2007, TICS: https://doi.org/10.1016/j.tics.2007.05.004 (cached 2026-10-24)
- S25 Cona et al. 2015 meta-analysis: http://ncbi.nlm.nih.gov/pubmed/25704073 (cached 2026-06-12)
- S26 McDaniel et al. 2013, Psych Sci: https://pmc.ncbi.nlm.nih.gov/articles/PMC4398313 (cached 2026-10-24)
- S27 Gordon et al. 2011: https://doi.org/10.1016/j.neuropsychologia.2011.09.035 (cached 2026-08-19)
- S28 Raby et al. 2007, Nature: https://nature.com/articles/nature05575 (cached 2026-11-01)
- S29 Raby et al. 2007, full PDF: https://bec.ucla.edu/wp-content/uploads/sites/108/archive/papers/Clayton_4.25.07a.pdf (live)
- S30 Correia et al. 2007: https://doi.org/10.1016/j.cub.2007.03.063 (cached 2026-08-19). Critique, Suddendorf & Corballis 2008: https://doi.org/10.1016/j.anbehav.2008.01.006 (cached 2026-09-09)
- S31 Mulcahy & Call 2006: https://pubmed.ncbi.nlm.nih.gov/16709782 (cached 2026-10-25). Critique, Suddendorf et al. 2009: https://link.springer.com/doi/10.1007/s10071-009-0253-9 (cached 2026-07-07)
- S32 Wilson, Pizzo & Crystal 2013: https://doi.org/10.1016/j.cub.2013.04.067 (cached 2026-09-10)
- S33 Pfeiffer & Foster 2013: https://ncbi.nlm.nih.gov/pubmed/23594744 (cached 2026-06-12)
- S34 Silva, Feng & Foster 2015 (no preplay): https://pmc.ncbi.nlm.nih.gov/articles/PMC6095134 (cached 2026-09-04)
- S36 Terry 1988: https://doi.org/10.2466/pr0.1988.62.1.299 (cached 2026-10-24)
- S37 arXiv:2608.04746: https://arxiv.org/abs/2608.04746 and https://arxiv.org/html/2608.04746v1 (both live)
- S38 Clayton, Yu & Dickinson 2003: https://doi.org/10.1037/0097-7403.29.1.14 (cached 2026-10-24)
- S39 PM-Bench, arXiv:2607.12385: https://arxiv.org/abs/2607.12385 (live)
- S40 Interruption, recall and resumption: a meta-analysis of the Zeigarnik and Ovsiankina effects, 2025: https://doi.org/10.1057/s41599-025-05000-w (cached 2026-10-22, read 2026-11-09)
- S41 Masicampo & Baumeister 2011, Consider it done!: https://pubmed.ncbi.nlm.nih.gov/21688924 (cached 2026-10-24, read 2026-11-09)
