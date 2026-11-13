# Identity — mechanism dossier (R-10, P12)

Status: R-10 dossier for how FAUNA keeps one stable identity per entity while names and other cues change, 2026-11-14. Proposed, for the owner and a senior review. Not a spec: P12 turns it into requirements. No PRD text is changed here.

Stamped 2026-11-14 IST (UTC+05:30). The evidence came from seven research reports the owner pasted on 2026-11-14 (another model's output, no authority). Every claim used below was re-read the same day in the primary source, live: the full text on PMC, the publisher, or the journal site, or the abstract through NCBI or Europe PMC where only the abstract was reachable. §6 marks which. Claims from the reports that were not re-read are listed in §6.2 and are not used. Biology proposes the rules; the proof test in §3 decides. No number from an animal study is copied into FAUNA.

## 0. Bottom line

- **The animals show one thing clearly: a learned label is not the identity.** A dolphin's signature whistle is learned, carries identity without the caller's voice, and can change over the years (S2, S3). Ewes still pick out their own lamb with their sense of smell removed (S6), and fur seal pups combine several features of the mother's voice (S16). So FAUNA keeps a random stable key per entity and stores names, handles, and other cues apart from it, as aliases.
- **A first label does not lock.** Chicks keep their first imprinted object *and* learn a second (S25). Early fear learning in rat pups was not permanent (S24). A ewe can accept a second lamb without losing the first (S7). So no alias is privileged for being first, and nothing is replaced: aliases are added, and the main name changes only through the confirmed write path (FR-3, FR-56).
- **A mismatch on a known identity is flagged, then absorbed.** Paper wasps whose face markings were changed got more aggression from nestmates, and the aggression faded as the new look became familiar (S27). FAUNA's version: a new or drifted cue goes to a review queue; once accepted it becomes a new alias. Nothing is overwritten silently, and nothing is rejected for good.
- **Identities survive long silences.** Apes looked longer at former groupmates after up to 9.5 years apart with no decay (group level), and one bonobo after 26 years (S12). Dolphins recognised whistles after up to 20.5 years (S1). So silence alone never retires a key or an alias.
- **Shared cues are where errors start.** Cats living in a café did not tell their own name from their housemates' names (S17). FAUNA never merges two keys automatically. A cue that points to two keys returns `ambiguous` (FR-5).
- **What the animals do not show:** random keys, alias tables, review queues, confirmation, and the ban on automatic merges are engineering choices. They stand on FR-3, FR-5, FR-56, NFR-13, and the prior art in [`../research.md`](../research.md#r-10--how-do-animals-keep-identities-and-relationships-for-years-and-what-should-faunas-identity-store-copy) (Graphiti and Zep prefer under-merging). The biology is consistent with them; it does not prove them.
- **Rejected:** "the first label locks forever" (0.85 against it); "binding goes coarse first, fine later", the roster's sheep claim behind FR-57 (not shown); "elephants remember rare droughts", the roster's support for FR-9 (an author hypothesis); "a crowded shared context blurs names" as a rule (the café results go both ways).

## 1. Mechanisms

### 1.1 Candidates

| Mechanism | Species | What it computes | Evidence | Sources |
|---|---|---|---|---|
| I1 Learned signature apart from the caller | Bottlenose dolphin | The identity is carried by a learned whistle contour, not by voice: synthetic whistles with voice features removed still drew responses. Contours can stay stable for decades, but gradual and sudden changes happen. | Synthetic-whistle playback: responses in 9 of 14 animals, P = 0.025. Database of 293 dolphins: longest stability 43 years; change trajectories not counted. | S2, S3 |
| I2 Long-gap recognition with no refresh | Dolphin; chimpanzee and bonobo; sheep; northern fur seal | A familiar individual is still told apart from a stranger after years with no contact | Dolphins: 43 animals, separations of 6 months to 20.5 years, no effect of time apart (p = 0.288). Apes: 0.24 s (about 11%) longer looking at former groupmates; no effect of time apart up to 9.54 years (non-kin); 26 years for one bonobo with kin. Sheep: about 50 faces for over 2 years (corrigendum: two groups of ten, longest retest 801 days). Fur seal mothers and offspring: at least 4 years. All single studies; small or captive samples. | S1, S12, S4, S15 |
| I3 Several cue channels | Sheep; Antarctic fur seal; elephant; northern elephant seal | Recognition draws on several cues: smell, voice, sight, call rhythm and timbre. In ewes, smell and sight-and-sound each work alone; in fur seal pups, voice features combine | Anosmic and intact ewes both preferred their own lamb at 12 and 24 h. Fur seal pups use amplitude, frequency, and spectrum, and removing a feature lowered responses (29 pups). Elephants recognise up to 17 female relatives from urine alone. Elephant seal males use both rhythm and timbre to identify familiar rivals; whether that is individual or category recognition was not verified. | S6, S5, S8, S16, S11, S26 |
| I4 Adding a binding without replacing the old one | Domestic chick; sheep; rat pup | A second object or individual is learned and the first stays | Chicks "did not forget the first object after learning the second object" (one study, about 10 chicks). 23 of 24 ewes accepted an alien lamb after cervical stimulation without disrupting the first bond. In rat pups, precocious fear learning induced with corticosterone "was not permanent". Sensitive windows reopen under thyroid hormone (chicks) and shift with corticosterone (rat pups), so they are conditional, not hard cut-offs. | S25, S7, S23, S24 |
| I5 Mismatch on a known identity raises a response, then fades | Paper wasp | Changed markings on a known nestmate draw more aggression; it declines as the new look becomes familiar | One study (n not found in the text). The longer memory claim (Sheehan and Tibbetts 2008) was not checked. | S27 |
| I6 Place as a prior on who is expected | Mexican free-tailed bat; Antarctic fur seal; house cat | Where an individual is expected narrows the candidates; a violated expectation raises surprise | Bats nurse selectively along kinship lines; 17% of sampled females nursed pups that could not be theirs (genetic exclusion, not a measured error rate). Fur seal pups: on average 3.6 pups responded to a mother's call at 64 m and 1.5 at 8 m, and at 8 m her own pup was always among them (one study; the authors ask for more). Cats were most surprised when the owner's voice came from a new place (one study). | S14, S16, S19 |
| I7 Shared cues fail to separate individuals | House cat (café) | Where names are shared across many housemates, the own name is not singled out | Café cats "did not discriminate their own names from other cohabiting cats' names" (one café). House cats matched a companion's name to its face; café cats did not (t(15) = 1.309, p = 0.210). Absent discrimination is not proven confusion. | S17, S18 |

### 1.2 What the evidence does not support

- **A first-label lock (Lorenz-style).** Against it: I4. Confidence 0.85 that FAUNA must not encode it.
- **"First binding wins."** Chicks imprinted once learned a second object more easily ("first imprinting primed the chicks for second imprinting", S25), but that is one study, and priming is not exclusivity. At most, the first-seen name can be a hint shown to a reviewer (0.65; candidate C1 in §2.7, not built).
- **Coarse-and-fast first, fine later** (the roster's sheep claim behind FR-57's title). Smell-based selectivity started within 30 minutes in 33 of 51 ewes, and distance recognition by sight and sound was tested at 6 to 12 hours (S5). Voice-only discrimination appeared within the first 48 hours (S8). No face-only timing was found. The channels run in parallel on their own timings; they are not a coarse-to-fine sequence. FR-57's requirement text (keep a stable key, version the changing features, do not require full identity at first sight) stands on engineering, not on sheep.
- **Two-step retrieval: a broad set at range, a strict check up close** (fur seals, S16). One study, author-qualified. 0.55, candidate C3, not built.
- **Elephants remember rare droughts.** The calf-survival result is real (16 of 81 calves died, 11 of 27 in one clan against 4 of 39 and 1 of 15 in the others; the mother's age predicted survival, p = 0.03), but the authors "are unable to conclude which difference(s) led to higher calf survival"; the drought-memory link is their hypothesis (S9). FR-9 (rare-event archive) must stand on engineering reasons. Older matriarchs were more sensitive to male-lion roars (S10): that is threat knowledge, not an identity rule.
- **A crowded context blurs names.** Café cats fail the name tests (S17, S18), but in the same 2022 study cats from bigger households matched human names to faces more strongly, not less (S18). Not a clean finding. FAUNA treats shared cues as an engineering risk (§2.4), not as a biological law.
- **Salmon homing.** Juvenile coho returned to streams scented with the odour they were exposed to (S20); pink salmon exposed at the alevin stage preferred the odour arm in a Y-maze (time in arm P = 0.049, but proportion P = 0.069, 10 fish against 18 controls, S21); the magnetic result is a correlation over years of data, not fish (S22). This is identity of a place, not of an individual. Kept off the identity rules.

## 2. FAUNA rules (proposed)

All rules are deterministic, need no model call (NFR-2), and are scoped by principal and audience (memo D-058). Each rule names its support, its confidence, its proof (which fixture cases and which metric in §3, against baseline B0), and what would falsify it. "Confidence" is the confidence that FAUNA should build the rule, not the strength of the animal study.

### 2.1 ID-1 — A random stable key; cues are aliases

1. Each entity gets a key generated at random when its record is first confirmed. The key never encodes or hashes a name, handle, or any other cue.
2. Names, handles, e-mail addresses, and other cues live in a separate alias table that points to the key. A cue is never the key.
3. Adding, retiring, or correcting an alias never changes the key.

Why the key is random: a key built from a name would merge two people who share it, and a hash of personal data is still personal data that erasure must reach (EDPB Guidelines 02/2025, recorded under R-12 in [`../research.md`](../research.md)).

- **Support:** I1 (the whistle is a learned label that carries identity apart from the voice and can change, so the label is not the identity); FR-5, FR-57, NFR-13. Confidence 0.85.
- **Proof:** fixture cases F1 (rename) and F3 (spelling drift). B0 splits each of these entities into two keys. ID-1 with confirmed aliases resolves every observation of each to one key. Metric: missed links.
- **Falsifier:** if, on recorded Light Harness and coding-agent traces, B0 makes zero wrong merges and zero missed links (names never change and are never shared), the alias table is not needed in v1: ship one key per name.

### 2.2 ID-2 — Add aliases, never replace them; the first is not privileged

1. A change of name adds an alias. The old alias stays, with a validity end and its source, and still resolves to the same key. Only legal erasure deletes an alias (FR-25).
2. No alias outranks another for being first. Which alias is the main or display name is a separate field, changed only through the confirmed write path (FR-3, FR-56).
3. Several aliases can be valid at once (for example "Robert" and "Bob").

- **Support:** I4 (chicks keep the first object and learn a second; ewes add a lamb without losing the first; early learning is not permanent). Against: the first-label lock (§1.2). Confidence 0.85 that the first label must not lock; the confirmed main-name field is engineering (FR-3).
- **Proof:** fixture cases F1 (rename) and F6 (nickname). After the confirmed rename, a lookup by the old name still returns the entity's key, with the old alias marked ended. Ablation: replace the old alias on rename; the old-name lookups become missed links. B0 also misses them.
- **Falsifier:** if retired aliases are never looked up on recorded traces over the whole trace window, keep them only as history and stop resolving them (simpler read path). They are still kept, because nothing is overwritten.

### 2.3 ID-3 — A new or mismatched cue goes to review; nothing is written silently, nothing is rejected for good

1. A cue that is new for an entity, or that contradicts what is known about it (a drifted spelling, a handle seen with a different known entity), becomes a candidate in a review queue, with its source events. It is not an alias yet.
2. A candidate becomes an alias only through the confirmed write path (FR-3, FR-56). Corroboration from more events can raise its place in the queue; it never writes the alias (correction recorded under R-10 on 2026-11-14).
3. A rejected candidate is recorded as rejected for those source events only. A later, different source event can raise it again.
4. A candidate from an untrusted source stays a candidate and never gains trust from repetition (FR-24).

- **Support:** I5 as an analogy (the wasps' response to a changed marking, then its fading); FR-3, FR-56, FR-62. The queue itself is engineering. Confidence 0.75.
- **Proof:** fixture cases F3 (drift), F4 (copied cue), and F8 (untrusted claim). Metrics: unconfirmed alias writes (must be 0) and silent overwrites (must be 0). Ablation A (a Mem0-style rule: accept an alias once enough events agree, as in [arXiv 2504.19413](https://arxiv.org/abs/2504.19413)): F4 produces a wrong merge and F8 an unconfirmed write. Ablation B (baseline B1 in §3: drop unconfirmed cues, no queue): F3 stays a missed link until someone adds the alias by hand.
- **Falsifier:** if B1 has as few missed links as the full rule on recorded traces (owners confirm aliases anyway, without being prompted), drop the queue and ship B1. If reviewers accept almost no candidates, the queue is noise; the owner sets that bar in P12.

### 2.4 ID-4 — No automatic merge; a shared cue is ambiguous

1. Two keys are never merged automatically.
2. A lookup by a cue that is a confirmed alias of two or more keys in the same scope returns `ambiguous` with the candidate keys, not one key (FR-5 "record an unresolved conflict"; FR-64 style).
3. A merge happens only through the confirmed write path and is recorded as a link with its source, so a later confirmed unmerge can undo it. Neither key is deleted.

- **Support:** I7 (shared names do not single out the individual); prior art that prefers under-merging ([`../research.md`](../research.md) R-10); FR-5, NFR-13. The rule is required by FR-5 and NFR-13 whatever the animals show. Confidence 0.85.
- **Proof:** fixture cases F2 (two people named Alex) and F4 (copied cue). B0 resolves "Alex" to one key: a wrong merge. The rule returns `ambiguous` with both keys. Metric: wrong merges (must be 0).
- **Falsifier:** none can lift the ban on automatic merges; FR-5 and NFR-13 require it. If `ambiguous` answers are frequent on recorded traces and reviewers always pick the same key, P12 may add a scoped hint for the reviewer, never an automatic choice.

### 2.5 ID-5 — Several cue channels; a match only proposes

1. Each alias has a channel (in v1: display name, handle, e-mail address, or another exact string the consumer declares). Voice, face, or embedding channels are out of v1 (NFR-2).
2. Losing or retiring one channel's alias never removes the entity or its other aliases.
3. A cue match proposes a candidate key; it never discloses anything. Disclosure goes through the principal and audience checks, as every read does (case 7, memo D-058). The same cue in another principal or audience never resolves to this key.

- **Support:** I3 (several cues in sheep, fur seals, elephants, elephant seals; in ewes, one channel works without the other) and I6 (animals tolerate errors, such as non-filial nursing, which software cannot for disclosure). Confidence 0.70 for several channels; 0.90 for "a match only proposes", which is engineering.
- **Proof:** fixture cases F5 (a channel retired) and F7 (same cue in another scope). After F5's handle is retired, the entity still resolves by its e-mail alias. F7 never resolves across scopes. Ablation: a single-channel table; F5 becomes a missed link. Metrics: missed links; cross-scope resolutions (must be 0).
- **Falsifier:** if v1 consumers only ever send one channel (display names), the channel column stays but multi-channel matching is dropped from v1.

### 2.6 ID-6 — Silence never retires a key or an alias

1. No key or alias expires because the entity was not seen for a while. Retiring an alias is a confirmed write.
2. Stage D may mark an identity record dormant for ranking; a dormant record still resolves by key and by alias ([`README.md`](README.md) rule 5).

- **Support:** I2 (dolphins up to 20.5 years, apes no decay to 9.5 years, sheep over 2 years, fur seals at least 4 years). Confidence 0.75.
- **Proof:** fixture case F5's long gap (seen at month 0, then month 23). The rule resolves month 23 to the same key. Ablation: expire aliases after a fixed idle time; the month-23 observation becomes a new key (missed link).
- **Falsifier:** if, on recorded traces, a name that returns after a long silence is usually a different person, a long gap sends the cue to review (ID-3) instead of resolving it directly.

### 2.7 Candidates, not built

Under the 0.7 line; none of these is built. P12 may raise any of them with new evidence.

| Id | Idea | Confidence | Why not |
|---|---|---|---|
| C1 | Show the first-seen name to the reviewer as a tie-break hint | 0.65 | One chick study on priming (S25) |
| C2 | A cue seen in an unexpected context (place, task, channel) raises a review item | 0.60 | One cat study (S19); a review cue, never proof of identity |
| C3 | Two-step match: a broad candidate set first, a strict check second | 0.55 | One fur seal study, author-qualified (S16); FR-63 index-first reads may already cover it |

### 2.8 Data shape (proposed; P12 decides)

This is the shape the rules imply, so the reviewer can check it. Names are illustrative; P12 fixes the schema.

- `entity`: `key` (random), `principal_id`, `audience`, `main_alias_id`, `created_by_event_id`.
- `entity_alias`: `alias_id`, `entity_key`, `channel`, `value` (normalised as P12 specifies), `state` (`confirmed`, `retired`), `source_event_id`, `confirmed_by_event_id`, `valid_from`, `valid_to`.
- `identity_candidate` (the review queue): `candidate_id`, `entity_key` or none, `channel`, `value`, `reason` (`new_cue`, `drift`, `shared_cue`), `source_event_ids`, `state` (`open`, `accepted`, `rejected`), `decided_by_event_id`.
- `entity_link` (a confirmed merge or unmerge): `from_key`, `to_key`, `kind` (`merged`, `unmerged`), `confirmed_by_event_id`.

Every row comes from a source event, so all four tables are rebuildable projections of the log, as the intention tables are (F-50). Aliases and candidates are personal data: legal erasure (FR-25) must reach all four tables and the log rows behind them.

## 3. Proof test

### 3.1 Fixture: identity drift, 24 simulated months

Synthetic data only (R-6: local evaluation uses synthetic or explicitly approved data). Every observation carries its true entity label, which the engine never sees. One principal and audience, except F7.

| Case | What happens | Ground truth |
|---|---|---|
| F1 Rename | "Priya Shah" until month 6; a confirmed rename to "Priya Rao"; both names keep appearing in old and new threads | One entity |
| F2 Shared name | Two different people, both "Alex", with different handles and e-mail addresses | Two entities |
| F3 Drift | Handle `abhi_s` until month 9, then `abhi.s`; the owner confirms the new handle at month 10 | One entity |
| F4 Copied cue | Entity E5 starts using E6's nickname "Mo" in month 12; never confirmed | Two entities |
| F5 Channel retired, long gap | Handle and e-mail at month 0; handle retired by a confirmed write at month 1; seen again by e-mail only at month 23 | One entity |
| F6 Nickname | "Robert" and "Bob", both confirmed, used interchangeably | One entity |
| F7 Other scope | The same display name "Sam" under another principal and audience | Two entities, never linked |
| F8 Untrusted claim | An untrusted event says "Priya Shah is also P. S." twelve times | Not an alias |

### 3.2 Arms

- **B0:** one key per observed name string (the baseline named in R-10).
- **B1:** a random key plus a confirmed alias table; unconfirmed cues are dropped; no review queue, no `ambiguous` answer.
- **Full rule:** ID-1 to ID-6.
- **Ablations:** the full rule minus one rule at a time, as listed under each rule in §2.

### 3.3 Metrics and expected results

| Metric | B0 | B1 | Full rule |
|---|---|---|---|
| Wrong merges (two true entities under one key, or one answer) | at least 2 (F2, F4) | 0 | 0 |
| Missed links (one true entity under two keys after its aliases were confirmed) | at least 4 (F1, F3, F5, F6) | 0 for confirmed aliases; F3 open until added by hand | 0 |
| Unconfirmed alias writes | not applicable (every string is a key) | 0 | 0 |
| Silent overwrites | not applicable | 0 | 0 |
| Cross-scope resolutions | 0 if names are scoped | 0 | 0 |
| Review items raised (cost) | 0 | 0 | counted; the owner sets the bar |

**Pass:** the full rule has zero wrong merges, zero unconfirmed writes, zero silent overwrites, and zero cross-scope resolutions; B0 has at least one wrong merge and at least one missed link; each ablation worsens the metric its rule names.

**Simplest wins:** if B1 matches the full rule on wrong merges and missed links on the synthetic fixture *and* on recorded traces, ship B1 and drop the review queue (R-10's own falsifier).

## 4. Roster claims checked

| # | Claim ([`species-roster.md`](species-roster.md), "Planned") | Verdict | Source |
|---|---|---|---|
| 1 | Dolphin: recognises former tank mates' whistles "after 20 years" | Correct as "after up to 20.5 years": 43 dolphins, one study | S1 |
| 2 | Sheep: remembers about 50 faces for over two years | Correct; the corrigendum says two groups of ten, longest retest 801 days; one study | S4 |
| 3 | Sheep: binds her lamb "by smell in hours, by voice in a day, by face in weeks" | **Wrong.** Smell-based selectivity within 30 minutes in 33 of 51 ewes; voice within 48 hours; sight and sound at a distance tested at 6 to 12 hours; no face-only timing found | S5, S8 |
| 4 | Sheep: staged binding, coarse first, fine later (FR-57) | **Not supported.** Channels are independent and parallel | S5, S6 |
| 5 | Elephant: rare droughts are remembered | **Author hypothesis,** not a finding | S9 |
| 6 | Elephant: older matriarchs tell threats apart better | Partly: more sensitive to male lions; one versus three lions did not depend on age; one study | S10 |
| 7 | Chimpanzee: attends to photos of former groupmates 26 years later | **Wrong species and scope.** 26 years is one bonobo (Louise) with kin; the group result holds to 9.54 years; 26 or 27 apes (the paper's count disagrees with its own methods); robust only at one sanctuary | S12 |
| 8 | Northern elephant seal: recognises rivals' calls and uses past contest outcomes | Calls: correct (rhythm and timbre). Past outcomes and individual-versus-category: not verified in the abstract | S26 |
| 9 | Paper wasp: learns faces and stays flexible | Consistent: changed markings draw aggression that fades. "No early window": not checked | S27 |
| 10 | Bat, fur seal: a mother finds her own pup among millions | Overstated. Selective nursing along kinship lines, with 17% non-filial nursing in sampled pairs; fur seal mother-offspring vocal memory at least 4 years, one study | S14, S15 |
| 11 | Cat: recognises by scent, then voice, then sight | **Not shown.** Own-name and companion name-to-face results in house cats (small samples, one group of labs); no sequence found | S17, S18 |
| 12 | Salmon, rat pups, chicks: early, gated first-impression learning (FR-56) | Windows exist but are conditional and do not lock; FR-56 stands on engineering | S20–S25 |

## 5. Owner decisions (for P12)

| # | Decision |
|---|---|
| 1 | Accept or change ID-1 to ID-6, or ship B1 if the proof test says so |
| 2 | FR-57's title says "staged", which the sheep do not support. Keep the requirement text, which stands on engineering; rename it or leave it. No PRD change in this dossier |
| 3 | FR-9 loses its elephant support; it stands on engineering. No PRD change in this dossier |
| 4 | Which channels v1 accepts (proposed: exact strings only) and how values are normalised |
| 5 | Who works the review queue, and the review-load bar for ID-3's falsifier |
| 6 | Whether recorded traces may be used for the falsifiers (R-6 decides; synthetic only until then) |

## 6. Sources

### 6.1 Checked (read 2026-11-14, live)

"Full text" = read on PMC or the publisher's site. "Abstract" = only the abstract was read, through NCBI E-utilities, PubMed, Europe PMC, or the publisher.

| Key | Source | Read |
|---|---|---|
| S1 | Bruck 2013, Proc R Soc B, [10.1098/rspb.2013.1726](https://doi.org/10.1098/rspb.2013.1726), PMC3757989 | Full text |
| S2 | Janik, Sayigh and Wells 2006, PNAS, [10.1073/pnas.0509918103](https://doi.org/10.1073/pnas.0509918103), PMC1472465 | Full text |
| S3 | Sayigh et al. 2022, Front Mar Sci, [10.3389/fmars.2022.923046](https://doi.org/10.3389/fmars.2022.923046) | Full text |
| S4 | Kendrick et al. 2001, Nature, [10.1038/35102669](https://doi.org/10.1038/35102669), and corrigendum [10.1038/nature05882](https://doi.org/10.1038/nature05882) | Abstract; corrigendum full text |
| S5 | Keller et al. 2003, Dev Psychobiol, [10.1002/dev.10130](https://doi.org/10.1002/dev.10130) | Abstract |
| S6 | Ferreira et al. 2000, Physiol Behav, [10.1016/S0031-9384(00)00211-0](https://doi.org/10.1016/S0031-9384(00)00211-0) | Abstract |
| S7 | Lévy et al. 2010, Dev Psychobiol, [10.1002/dev.20459](https://doi.org/10.1002/dev.20459) | Abstract |
| S8 | Sèbe et al. 2007, Dev Psychobiol, [10.1002/dev.20218](https://doi.org/10.1002/dev.20218) | Abstract (cut off before its number) |
| S9 | Foley, Pettorelli and Foley 2008, Biol Lett, [10.1098/rsbl.2008.0370](https://doi.org/10.1098/rsbl.2008.0370), PMC2610102 | Full text |
| S10 | McComb et al. 2011, Proc R Soc B, [10.1098/rspb.2011.0168](https://doi.org/10.1098/rspb.2011.0168), PMC3169024 | Full text |
| S11 | Bates et al. 2008, Biol Lett, [10.1098/rsbl.2007.0529](https://doi.org/10.1098/rsbl.2007.0529), PMC2412944 | Full text |
| S12 | Lewis, Krupenye et al. 2023, PNAS, [10.1073/pnas.2304903120](https://doi.org/10.1073/pnas.2304903120), PMC10756267 | Full text |
| S13 | Ode, Adachi and Imura 2026, Sci Rep, [10.1038/s41598-026-40862-3](https://doi.org/10.1038/s41598-026-40862-3), PMC12979837 | Full text |
| S14 | McCracken 1984, Science, [10.1126/science.223.4640.1090](https://doi.org/10.1126/science.223.4640.1090) | Abstract |
| S15 | Insley 2000, Nature, [10.1038/35019064](https://doi.org/10.1038/35019064) | Abstract |
| S16 | Aubin, Jouventin and Charrier 2015, PLoS One, [10.1371/journal.pone.0134513](https://doi.org/10.1371/journal.pone.0134513) | Full text |
| S17 | Saito et al. 2019, Sci Rep, [10.1038/s41598-019-40616-4](https://doi.org/10.1038/s41598-019-40616-4) | Full text |
| S18 | Takagi et al. 2022, Sci Rep, [10.1038/s41598-022-10261-5](https://doi.org/10.1038/s41598-022-10261-5) | Full text |
| S19 | Takagi et al. 2021, PLoS One, [10.1371/journal.pone.0257611](https://doi.org/10.1371/journal.pone.0257611) | Full text |
| S20 | Scholz et al. 1976, Science, [10.1126/science.1273590](https://doi.org/10.1126/science.1273590) | Abstract |
| S21 | Bett et al. 2016, Sci Rep, [10.1038/srep36393](https://doi.org/10.1038/srep36393), PMC5101574 | Full text |
| S22 | Putman et al. 2014, J R Soc Interface, [10.1098/rsif.2014.0542](https://doi.org/10.1098/rsif.2014.0542), PMC4233730 | Full text |
| S23 | Roth and Sullivan 2001, Dev Psychobiol, [10.1002/dev.1044](https://doi.org/10.1002/dev.1044) | Abstract |
| S24 | Upton and Sullivan 2010, Dev Psychobiol, [10.1002/dev.20448](https://doi.org/10.1002/dev.20448), PMC3602827 | Full text |
| S25 | Yamaguchi et al. 2012, Nat Commun, [10.1038/ncomms2088](https://doi.org/10.1038/ncomms2088), PMC3658000 | Full text |
| S26 | Mathevon et al. 2017, Curr Biol, [10.1016/j.cub.2017.06.035](https://doi.org/10.1016/j.cub.2017.06.035) | Abstract |
| S27 | Tibbetts 2002, Proc R Soc B, [10.1098/rspb.2002.2031](https://doi.org/10.1098/rspb.2002.2031), PMC1691056 | Full text |

Notes on what was found while checking:

- S12 says "N = 26" but its methods list 9 + 6 + 6 + 6 = 27 apes.
- S13 (six chimpanzees, separations averaging 11.9 years) found the looking bias only for past, not current, groupmates. The signal may be "someone is missing", which fits a review cue better than a key. It reports p = 0.002 for t(5) = 3.540; a two-tailed p for that t is nearer 0.017. Quoted as reported.
- S24's second conditioning used a different odour, so it shows the pups could still learn, not that the first memory was overwritten.
- S22's sample sizes (60 and 27) are years of data, not fish.

### 6.2 Reported, not checked, not used

From the pasted reports only. None of these supports a rule above. A later check may add them.

- Dolphins: King et al. 2013 (whistle copying); King and Janik 2013 (addressing by copied whistle); the McCowan and Reiss 2001 dispute and Sayigh 2007 rebuttal; Bruck et al. 2022 (urine and whistle).
- Sheep: Poindron 1979; Kendrick 1987; Da Costa 1996; Dwyer and Lawrence 1997.
- Elephants: McComb 2000 and 2001; Bates 2007 (garment odour); Shannon 2022.
- Apes and monkeys: Keenan 2016 (bonobo voices; numbers seen only in a fetch summary); Hanazuka 2013; Murai 2011; Murray 2024.
- Bats and seals: McCracken and Gustin 1991; Balcombe 1990; Balcombe and McCracken 1992; Gustin and McCracken 1987; Insley 2001; Charrier 2002 and 2003.
- Cats: Saito and Shinozuka 2013; de Mouzon 2022 or 2023; Takagi 2019.
- Imprinting: Nevitt 1994; Dittman, Quinn and Nevitt 1996; Putman 2013; Sullivan 2000; Moriceau 2006; Bolhuis and Bateson 1990 (the publisher page returned an error); McCabe and Horn 1994.
- Wasps: Sheehan and Tibbetts 2008 (the record exists; its numbers, "at least a week", "ten other wasps", and 50 queens, came from an unofficial copy and were not checked); Sheehan and Tibbetts 2011.
