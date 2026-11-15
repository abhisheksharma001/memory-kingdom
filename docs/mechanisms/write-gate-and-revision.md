# Write gate and revision — mechanism dossier (R-9, stages A and B)

Status: R-9 dossier for what FAUNA stores and how it revises facts, 2026-11-09. Written by a research pass; five sources were read live, the rest from cached index copies. Reviewed by the planner the same day; its strongest correction (the Schiller et al. 2010 reconsolidation result) was checked against the 2020 verification report and the pre-registered direct replication ([PMC7115860](https://pmc.ncbi.nlm.nih.gov/articles/PMC7115860), [PMC7115861](https://pmc.ncbi.nlm.nih.gov/articles/PMC7115861), cached copies), which call the original unreliable and found no benefit. Rules below are proposals for the owner; no timing constant from these papers is to be copied.

Stamped 2026-11-09 16:25 IST (UTC+05:30). Research note for R-9. Not a spec. No repository file was changed. Biology supplies hypotheses; the tests below decide.

Source status: "live" = fetched from the publisher on 2026-11-09. "cached (date)" = read on 2026-11-09 from the Keenable index copy acquired on that date. Keys S1–S34 are listed in §5.

## 0. Bottom line

- **Stage A primary: habituation with dishabituation.** Harmless repeats in one scope stop creating projections; a verified bad outcome resets that.
- **Stage A secondary: novelty-gated one-shot aversion.** One verified bad outcome writes an AR record at once, with blame ranked toward the never-seen-before cause.
- **Stage B primary: extinction as context-bound new learning,** triggered by a **prediction-error switch.** Never overwrite; keep both; context decides. Re-reading changes nothing.
- **Stage B secondary: source monitoring and first-report confidence.**
- **Do not copy reconsolidation's in-place rewrite.** Human evidence is contested, and it breaks FR-7 and FR-54.

## 1. Stage A — write gate

### 1.1 Candidates

| Mechanism | Organism / system | What it computes | Evidence | Sources |
|---|---|---|---|---|
| A1 Habituation + dishabituation / sensitization | Aplysia, worms, mammals, humans | A harmless stimulus, repeated, gets a shrinking response down to a floor. The drop is specific to that stimulus. It recovers after a gap. A different stimulus restores it. One noxious shock boosts responses for minutes; repeated shocks, for days. | Replicated in all species studied; 15-lab consensus review | S1 (cached), S2 (live) |
| A2 Novelty-gated one-shot aversion (taste aversion, latent inhibition, learned safety) | Rats; human chemotherapy patients | One taste plus illness hours later gives lasting avoidance. Blame goes to the novel taste, even when a familiar one came later. Familiar tastes resist, but are not immune. | Replicated over decades; human field data | S3 (live), S4, S5 (live), S6, S7 |
| A3 Prediction-error-gated encoding | Human hippocampus; reinforcement learning | Surprise changes how strongly an episode is stored | Disputed for episodic memory: studies disagree on direction; some find no effect | S8, S9, S10, S11 |
| A4 Behavioural tagging (tag-and-capture) + amygdala post-encoding modulation | Rodents; humans | A weak event leaves a short-lived tag. A strong related event close in time makes it durable. Arousal hormones act after encoding. | Rodent: replicated. Human: original, replications, and a 10-study analysis (N=648), but the boost depends on similarity and it distorts source memory. Amygdala modulation: replicated (review) | S12, S13, S14, S15 |

- **Correction 2026-11-15 (science audit), A1:** "15-lab consensus review" is overstated. S1 says "a group of 15 researchers (the authors of this review)" met at one workshop in August 2007 and revised the nine Thompson and Spencer characteristics; it is a short consensus description (*Neurobiol Learn Mem* 92:135–138), not 15 labs replicating anything ([PMC2754195](https://pmc.ncbi.nlm.nih.gov/articles/PMC2754195/), read live). Its content (stimulus specificity, spontaneous recovery, dishabituation, frequency effects, "seen across all species studied") is confirmed. Evidence: [`../audits/2026-11-15-science-audit.md`](../audits/2026-11-15-science-audit.md).
- **Correction 2026-11-15 (science audit), A2:** "human field data" for blaming the novel cause is contested. S6's abstract says "over 50%" of 76 patients, foods in the 48 h *surrounding* the first treatment, and aversions "of short duration". S31's abstract (n = 63) reports that familiar and less-preferred foods were *not* more likely to become aversion targets, and gives no 21% figure. S7 supports a scapegoat effect of modest size: a novel item cut dietary aversions by 30% in 209 patients. All three abstracts read live via Europe PMC (abstract only). Rat evidence for novelty-gating stands; the human evidence is mixed. Evidence: [`../audits/2026-11-15-science-audit.md`](../audits/2026-11-15-science-audit.md).

### 1.2 Comparison

- **A3** needs a prediction model; FAUNA v1 has none (ADR-015, NFR-2). Human results also disagree on its sign.
- **A4** fits delayed outcomes (FR-34). But its windows (tag ~1 h, proteins 2–3 h; S13) are rodent synapse numbers, and the human boost scales with neural-network similarity (S13). v1 has no embeddings. Defer.
- **A1** has the strongest evidence and needs only a counter per key. It serves FR-2, FR-32 and FR-60.
- **A2** is the exception path A1 needs (FR-31). In humans, a novel "scapegoat" food eaten before chemotherapy absorbed the aversion and protected the usual diet (S7).

### 1.3 Recommendation

**Primary: A1. Secondary: A2. Deferred: A4. Not a v1 write gate: A3** (reused in Stage B, where the "prediction" is a stored value).

**FAUNA rule (deterministic, no model call):**

1. Every event is appended to the trace. The gate decides projections only (FR-1, FR-2).
2. Habituation key = full scope (tenant, principal, audience, environment version) + event kind + normalised target. Exact match only in v1.
3. Per key, keep `count` and `last_seen`. First sighting gets a normal projection. Later sightings add no projection; the existing one records "seen N times, last at T".
4. Salience is its own field. It steps down with `count` to a floor. It never changes confidence, trust or authority. (Repetition raises human truth ratings by a medium effect, S16. FAUNA must not copy that.)
5. Spontaneous recovery: if `now − last_seen` exceeds the store's recovery interval, the next sighting projects again.
6. Dishabituation / sensitization: a verified high-consequence event in a scope resets every counter in that scope.
7. Stimulus specificity: counters never carry across keys or scopes (FR-60).
8. Break-through (A2): a verified FR-31 event writes an AR record on first sight. Its candidate causes are events in the same scope inside a look-back window, linked by stable IDs (FR-34). Rank never-seen-before keys first, then by recency. Familiar candidates are demoted, never dropped.
9. Unverified danger claims never trigger step 8 (FR-24).

Step 8 departs from biology on purpose. Rats under-blame familiar tastes, but over half of chemotherapy patients formed aversions, often to familiar foods (S6). Rank; never ignore. Not adopted in v1: frequency effects and faster re-habituation (S1).

**Acceptance test — "noisy stream, one real incident":**

- Fixture in scope P1: 480 heartbeats; 16 distinct benign events; a novel command; a repeat of one benign event (the "familiar command"); a verified data-loss event. Then one heartbeat in P1 and one in scope P2. 501 events.
- Expect: 501 traces. One heartbeat projection before the incident, with count 480. No new projection for the familiar repeat. An AR record right after the data-loss event. Its candidate list ranks the novel command first and still lists the familiar one. The post-incident P1 heartbeat and the P2 heartbeat each get a projection. Salience changed; confidence did not.
- Benefit check: run the same fixture through a project-everything baseline. Ask "what matters in P1?" under one FR-63 byte budget. Pass = FAUNA's index contains the AR record and the novel command; the baseline's index is filled by heartbeat duplicates; FAUNA has at least 95% fewer duplicate projections.

**What would falsify it:**

- On recorded Light Harness or coding-agent traces, a habituated safety-class event later matters and dishabituation missed it.
- At equal byte budget, the gated store does not beat the baseline on the D1 fixture checks.
- On labelled incidents, novelty-first ranking finds the true cause less often than recency-only. Then drop it.

## 2. Stage B — revision

### 2.1 Candidates

| Mechanism | Organism / system | What it computes | Evidence | Sources |
|---|---|---|---|---|
| B1 Reconsolidation (recall reopens and rewrites) | Rats, crabs; humans contested | A recalled memory becomes changeable for hours if a mismatch is confirmed. It can then be weakened or updated in place. | Animals: replicated. Humans: contested. Meta-analysis g=0.40 in humans, but a pre-registered direct replication of the key human study found no effect; a 66-person propranolol trial did not beat placebo; an episodic replication failed | S17–S24 |
| B2 Extinction as new, context-bound learning | Rats, humans, many species | The old link stays. A second "not any more" link is added. It is retrieved mainly in the context where it was learned. The old link returns on context change (renewal), with time (spontaneous recovery), and when the bad outcome recurs in that context (reinstatement). | Replicated for decades; basis of relapse research | S25, S21 |
| B3 Prediction-error switch / latent-cause inference | Crabs, humans (fear learning), computational model | No mismatch: nothing changes. A mismatch the old memory can absorb: update it. A large or long mismatch: form a new memory beside the old. | Mismatch is necessary but not sufficient (crab, human). Latent-cause model fits many findings, but is a model, not a direct test | S18, S26, S27 |
| B4 Source monitoring + first-report confidence | Humans | Memories carry clues to their origin. Source is judged at recall and can be wrong. Confidence at a clean first test predicts accuracy; later confidence inflates with feedback and repetition. | Framework widely replicated; confidence–accuracy from meta-analysis and field data | S28, S29, S16 |

- **Correction 2026-11-15 (science audit), B1:** "Animals: replicated" needs a scope. In S20 (Kredlow et al. 2016; the abstract confirms g = 0.40 for humans), retrieval-then-extinction for *fear* in animals was "small (g = 0.21) and nonsignificant"; the large animal effect (g = 0.89) was for appetitive responses ([doi:10.1037/bul0000034](https://doi.org/10.1037/bul0000034), abstract read live). The drug-blockade result of S17 (reactivation 1 or 14 days after training) is confirmed (abstract read live). S21 is confirmed live: a pre-registered, direct, independent replication with 124 participants found no benefit and reported misrepresented exclusion criteria in the original. Evidence: [`../audits/2026-11-15-science-audit.md`](../audits/2026-11-15-science-audit.md).
- **Note 2026-11-15 (science audit), B4:** S29's abstract (read live) limits the confidence–accuracy link to "pristine" first tests of adult eyewitness lineup identifications. FAUNA's use (keep first-report confidence immutable) matches that scope.

### 2.2 Comparison

- **B1's** central act, rewriting the old trace, is what FAUNA forbids (FR-7, FR-14, FR-54), and its human evidence is weakest. Its human "updates" look like intrusions that an interference account (two traces confused at recall) explains without rewriting (S24). Keep its boundary condition; drop the rewrite.
- **B2** matches FAUNA's invariants and says when the old record comes back. **B3** gives the trigger. **B4** keeps each choice auditable.

### 2.3 Recommendation

**Primary: B2, triggered by B3. Secondary: B4. Rejected: B1's in-place rewrite.**

**FAUNA rule (deterministic).** The three-way split in steps 2–4 is my translation of B3. The papers do not state it as a rule.

1. A revision opens only on a sourced mismatch: a new event addresses the same record key and states a different value or outcome. Re-reading never changes a record.
2. Same value again: add the source to the record's support list. Same-source restatements are not new evidence. Confidence does not rise from repetition.
3. Different value, same scope, eligible source: write a new version with `supersedes` lineage. The old version gets a validity end and stays readable (FR-7, FR-14).
4. Different value from another scope (principal, audience, environment version): write a sibling record scoped to that context. Both stay valid in their own scopes.
5. Read rule for facts: the version whose scope matches the query wins. If none matches, return the candidates flagged `context_unresolved`, or not-covered under FR-64. Never pick silently.
6. Read rule for AR risks (renewal): a resolution applies only in the scope where it was verified. Elsewhere the original warning returns (FR-37). A resolution past its re-verification interval surfaces the warning as "re-check due" (the spontaneous-recovery analogue).
7. Source fields (B4): each version stores its origin class (observed, tool output, user statement, agent inference, import), its first-report confidence (immutable, FR-54), and later confidence in a separate field. Canonical sources keep FR-55 precedence.

**Acceptance test — "changed fact, three contexts":**

- Fixture: observed `deploy_target = host-A` in env v1. Later observed `host-B` in env v2. Query in v1, v2 and an unseen v3. Risk twin: AR "command X caused data loss" in v1; verified fix in v2.
- Expect: v2 returns host-B with lineage to host-A. v1 returns host-A, still valid. v3 returns both, flagged `context_unresolved`. The first report is unchanged. Risk: v1 and v3 return the warning; v2 returns "resolved" with the original in lineage. 100 plain re-reads create no version and no confidence change.
- Benefit check: run the same fixture on a last-write-wins baseline. It answers v1 with host-B and drops the v3 warning. Pass = FAUNA has zero stale-in-context answers and zero lost warnings; the baseline has at least one of each.

**What would falsify it:**

- On real traces, almost all contradictions are global (say over 90%). Then scoped siblings are noise; keep only step 3.
- `context_unresolved` fires often and consumers pick the newest anyway. Then default facts to newest-valid; keep renewal for AR only.
- Keeping both versions does not cut stale answers versus last-write-wins on recorded contradictions.

## 3. Wave claims checked

| # | Claim (wave) | Verdict | Source |
|---|---|---|---|
| 1 | Taste aversion forms in one pairing across multi-hour delays (1b) | Correct | S3 |
| 2 | "75 min lab; up to ~48 h humans; resists extinction", cited to PMC4134772 (1b) | Not in the cited source; unverifiable as cited. That review reports taste-aversion extinction tests, so "resists extinction" is overstated. | S3 |
| 3 | "Pre-exposed tastes barely form aversions" (1b) | Overstated. Familiar tastes form weaker, slower aversions, not none. | S4, S5 |
| 4 | "~55% of chemo patients … foods eaten up to 48 h before" (1b) | Number correct, wrong citation. Source is a 1987 study of 76 patients (foods in the 48 h around treatment). A stricter 1990 study found 21%. | S6, S31 |
| 5 | Aversive learning stronger "at equal intensity"; "negative outcomes carry larger prediction-error signals" (1b) | First half: one study, n=36, pain vs relief. "Equal intensity" and the prediction-error claim are not in the source. | S30 |
| 6 | Propranolol RCT "n=61", "CAPS reduction up to ~38%" (1b) | **Wrong.** n=60. 38% was the within-group drop; placebo dropped 24%. A 2021 RCT (n=66) found no difference from placebo. | S22, S23 |
| 7 | Schiller 2010 blocks return of fear "≥1 year" (1b) | **Contested.** A pre-registered direct replication found no benefit and reported misstated exclusion criteria in the original. | S21 |
| 8 | MDMA phase 3, 67% vs 32%, as reconsolidation "clinical proof" (1b) | Numbers correct. **Framing wrong:** the trial did not test reconsolidation. FDA declined in Aug 2024. As of 2026-11-09, a resubmission without a new phase 3 was reported in Aug 2026; no approval found. | S32, S33, S34 |
| 9 | Nader 2000 "erased a week-old fear memory" (2) | Imprecise. Reactivation was 1 or 14 days after training. "Erased" versus retrieval failure is still debated. | S17, S19 |
| 10 | Lability needs prediction error; neutral recall does not reopen it (2) | Mostly correct for crab and human fear learning. Necessary, not sufficient. Not shown for declarative facts. | S18, S26 |
| 11 | Extinction is new context-gated learning, with renewal, spontaneous recovery and reinstatement (1b) | Correct | S25 |
| 12 | Amygdala modulates consolidation, acting after encoding (2) | Correct | S15 |
| 13 | Amygdala row: "recency × relevance × surprise × affect" (4 §3) | Unsourced. The biology supports post-encoding priority, not this formula. | S15 |
| 14 | "Survival-critical + novel → immediate permanent storage" (1b) | Unsourced synthesis. "Permanent" is contradicted: taste aversions extinguish. | S3 |
| 15 | Habituation and sensitization are distinct, with several timescales (7) | Correct | S1, S2 |

- **Correction 2026-11-15 (science audit), row 4:** the verdict "Number correct" is itself too strong. S6's abstract says "over 50%", not ~55%, and foods in the 48 h surrounding the first treatment. The "stricter 1990 study found 21%" could not be confirmed: S31's abstract gives no rate, and its headline finding (familiarity did not predict which foods became targets) was left out. Evidence: [`../audits/2026-11-15-science-audit.md`](../audits/2026-11-15-science-audit.md).
- **Note 2026-11-15 (science audit), row 8:** as of 2026-11-15 MDMA-assisted therapy is still not approved. The sponsor (now Resilient Pharmaceuticals) refiled in August 2026 without a new phase 3 trial; one advocate predicts approval as soon as January 2027 (news coverage dated 2026-10-23 and 2026-10-29, found by live search; leads only, not a primary FDA record).

## 4. Unknowns and low-confidence items

- All timing constants here (tag ~1 h, proteins 2–3 h, 6 h reconsolidation window) are rodent synapse or drug numbers. Do not copy them; set intervals by evaluation.
- No source shows these rules improve agent memory. Every acceptance test is an untested hypothesis.
- "Same event" normalisation (the habituation key) is the hardest choice. Biology does not answer it.
- Whether agent facts are mostly global or context-bound is unknown. Measure before building Stage B step 4.
- B3 is medium-low confidence: a strong model with few direct human tests.
- Behavioural tagging needs similarity; revisit only if embeddings pass FAUNA's retrieval evaluation.
- Some attributions come from citing papers: S2 (wave 7 says Byrne 2015), S6 (Mattes et al. 1987). S8 and S10 authors not checked.
- Most sources are cached index copies; S2, S3, S5, S30, S34 were fetched live.

## 5. Sources (all read 2026-11-09)

- S1 Rankin et al. 2009, Habituation revisited. https://pmc.ncbi.nlm.nih.gov/articles/PMC2754195 — cached (2026-11-08)
- S2 Nonassociative learning in invertebrates (review). https://pmc.ncbi.nlm.nih.gov/articles/PMC4448621/ — live
- S3 Lin, Arthurs & Reilly 2014, CTA review. https://pmc.ncbi.nlm.nih.gov/articles/PMC4134772/ — live
- S4 Kalat & Rozin 1973, Learned safety. https://doi.org/10.1037/h0034424 — cached (2026-08-19)
- S5 CTA and latent inhibition, Brain Res 2009. https://pmc.ncbi.nlm.nih.gov/articles/PMC2656395/ — live
- S6 Learned food aversions in chemotherapy patients, Cancer 1987. https://pubmed.ncbi.nlm.nih.gov/3478121 — cached (2026-09-04)
- S7 Scapegoat prevention of food aversions, 1994. https://pubmed.ncbi.nlm.nih.gov/8183719 — cached (2026-09-10)
- S8 Prediction error and episodic encoding, npj Sci Learn 2023. https://pmc.ncbi.nlm.nih.gov/articles/PMC10226026 — cached (2026-10-24)
- S9 Prediction error and memory across the lifespan, 2023. https://pubmed.ncbi.nlm.nih.gov/37951515 — cached (2026-09-10)
- S10 Prediction errors update episodic memories, PNAS 2021. https://pnas.org/doi/pdf/10.1073/pnas.2117625118 — cached (2026-05-24)
- S11 Signed and unsigned effects of prediction error, 2023. https://sciencedirect.com/science/article/pii/S0149763423003408 — cached (2026-07-08)
- S12 Dunsmoor et al. 2015, Nature. https://pmc.ncbi.nlm.nih.gov/articles/PMC4432479 — cached (2026-07-17)
- S13 Salient experiences enhance mundane memories, Sci Adv 2025. https://science.org/doi/10.1126/sciadv.ady1704 — cached (2026-05-31)
- S14 Emotional learning distorts source attribution, 2021. https://pmc.ncbi.nlm.nih.gov/articles/PMC8139636 — cached (2026-07-08)
- S15 McGaugh 2004, amygdala modulation. https://pubmed.ncbi.nlm.nih.gov/15217324 — cached (2026-10-24)
- S16 Dechêne et al. 2010, truth-effect meta-analysis (51 studies). https://methexp.uni-koeln.de/files/Dech%C3%AAne-Stahl-Hansen-W%C3%A4nke-2010.pdf — cached (2026-07-30)
- S17 Nader, Schafe & LeDoux 2000. https://www.nature.com/articles/35021052 — cached (2026-11-06)
- S18 Pedreira et al. 2004, mismatch. https://pmc.ncbi.nlm.nih.gov/articles/PMC523076 — cached (2026-10-24)
- S19 Elsey, van Ast & Kindt 2018, critical review. https://pubmed.ncbi.nlm.nih.gov/29792441 — cached (2026-09-09)
- S20 Kredlow et al. 2016, meta-analysis. https://pmc.ncbi.nlm.nih.gov/articles/PMC4760909 — cached (2026-09-10)
- S21 Chalkia et al. 2020, registered replication. https://pmc.ncbi.nlm.nih.gov/articles/PMC7115861 — cached (2026-09-09)
- S22 Brunet et al. 2018, propranolol RCT. https://pubmed.ncbi.nlm.nih.gov/29325446 — cached (2026-09-10)
- S23 Roullet et al. 2021, propranolol RCT. https://pmc.ncbi.nlm.nih.gov/articles/PMC7897457 — cached (2026-09-11)
- S24 Klingmüller et al. 2017, episodic intrusions. https://pmc.ncbi.nlm.nih.gov/articles/PMC5397684 — cached (2026-07-07). Note: a 2022 replication did support the time-dependence of the original effect, https://pmc.ncbi.nlm.nih.gov/articles/PMC9012516 — cached (2026-09-09). Both are reported; neither is averaged.
- S25 Bouton 2004, context and extinction. https://learnmem.cshlp.org/content/11/5/485.full — cached (2026-09-28)
- S26 Sevenster, Beckers & Kindt 2014. https://pmc.ncbi.nlm.nih.gov/articles/PMC4201815 — cached (2026-10-25)
- S27 Gershman et al. 2017, eLife. https://elifesciences.org/articles/23763 — cached (2026-10-23)
- S28 Johnson, Hashtroudi & Lindsay 1993. https://pubmed.ncbi.nlm.nih.gov/8346328 — cached (2026-10-25)
- S29 Wixted & Wells 2017. https://pubmed.ncbi.nlm.nih.gov/28395650 — cached (2026-10-25)
- S30 van der Schaaf et al. 2022. https://pmc.ncbi.nlm.nih.gov/articles/PMC8979974/ — live
- S31 Chemotherapy "natural laboratory" study, 1990. https://pubmed.ncbi.nlm.nih.gov/2337341 — cached (2026-10-24)
- S32 MAPS phase 3 results, 2021. https://maps.org/news/media/9122-maps-phase-3-trial-of-mdma-assisted-therapy-for-ptsd-achieves-successful-results-for-patients-with-severe-chronic-ptsd — cached (2026-05-28)
- S33 FDA declines MDMA therapy, Aug 2024. https://theconversation.com/fda-rejects-mdma-assisted-therapy-for-ptsd-treatment-a-drug-researcher-explains-the-challenges-psychedelics-face-236383 — cached (2026-10-21)
- S34 MAPS on the resubmission, 2026-08-10. https://www.globenewswire.com/news-release/2026/08/10/3342145/0/en/maps-responds-to-report-of-progress-for-mdma-assisted-therapy-for-ptsd-with-fda.html — live
