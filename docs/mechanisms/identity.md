# Identity — mechanism dossier (R-10, P12)

Status: R-10 dossier for how FAUNA keeps one stable identity per entity while names and other cues change, 2026-11-14. Proposed, for the owner and a senior review. Not a spec: P12 turns it into requirements. No PRD text is changed here.

Stamped 2026-11-14 IST (UTC+05:30). The evidence came from seven research reports the owner pasted on 2026-11-14 (another model's output, no authority). Every claim used below was re-read the same day in the primary source, live: the full text on PMC, the publisher, or the journal site, or the abstract through NCBI or Europe PMC where only the abstract was reachable. §6 marks which. Claims from the reports that were not re-read are listed in §6.2 and are not used. Biology proposes the rules; the proof test in §3 decides. No number from an animal study is copied into FAUNA.

## 0. Bottom line

- **One thing the animals show: a label is not the identity.** In dolphins, synthetic whistles with the caller's voice removed still carried identity (S2), and whistle contours can change over the years (S3). Ewes without a sense of smell still prefer their own lamb (S6), and fur seal pups combine several features of the mother's voice (S16). So FAUNA keeps a random stable key per entity and stores names, handles, and other cues apart from it, as aliases.
- **A first label does not lock.** Chicks keep their first imprinted object *and* learn a second (S25). Early fear learning in rat pups was not permanent (S24). A ewe can accept a second lamb without losing the first (S7). So no alias is privileged for being first, and nothing is replaced: aliases are added, and the main name changes only through the confirmed write path (FR-3, FR-56).
- **A mismatch on a known identity is flagged, then absorbed.** Paper wasps whose face markings were altered received more aggression than painted controls, and the aggression declined as the new markings became familiar (S27). FAUNA's version: a new or drifted cue goes to a review queue; once accepted it becomes a new alias. Nothing is overwritten silently, and a rejection holds only for the source events it was made on (FR-56's window rule still applies, ID-3.5).
- **Identities survive long silences.** Apes looked longer at former groupmates after up to 9.5 years apart, with no significant effect of time apart (group level), and one bonobo after 26 years (S12). Dolphins recognised whistles after up to 20.5 years (S1). So silence alone never retires a key or an alias.
- **Shared cues are an engineering risk, not a biological law.** Cats living in a café did not single out their own name among their housemates' names (S17); that shows missing discrimination, not proven confusion. FAUNA guards against shared cues anyway: it never merges two keys automatically. A cue that points to two keys returns `ambiguous` (FR-5).
- **What the animals do not show:** random keys, alias tables, review queues, confirmation, and the ban on automatic merges are engineering choices. They stand on FR-3, FR-5, FR-56, NFR-13, and the prior art in [`../research.md`](../research.md#r-10--how-do-animals-keep-identities-and-relationships-for-years-and-what-should-faunas-identity-store-copy) (Graphiti and Zep prefer under-merging). The biology is consistent with them; it does not prove them.
- **Rejected:** "the first label locks forever" (0.85 against it); "binding goes coarse first, fine later", the roster's sheep claim behind FR-57 (not shown); "elephants remember rare droughts", the roster's support for FR-9 (an author hypothesis); "a crowded shared context blurs names" as a rule (not a clean finding: in S18 cats from bigger households matched more strongly, not less).

## 1. Mechanisms

### 1.1 Candidates

| Mechanism | Species | What it computes | Evidence | Sources |
|---|---|---|---|---|
| I1 Signature apart from the caller's voice | Bottlenose dolphin | Identity is carried by the whistle contour, not by voice: synthetic whistles with voice features removed still drew responses. Contours can stay stable for decades, but gradual and sudden changes happen. | Synthetic-whistle playback: responses in 9 of 14 animals, P = 0.025. Database of 293 dolphins: longest stability 43 years; change trajectories not counted. | S2, S3 |
| I2 Long-gap recognition with no refresh | Dolphin; chimpanzee and bonobo; sheep; northern fur seal | A familiar individual is still told apart from a stranger after years with no contact | Dolphins: 43 animals, separations of 6 months to 20.5 years, no significant effect of time apart (p = 0.288). Apes: 0.24 s (about 11%) longer looking at former groupmates; time apart not significant up to 9.54 years (non-kin); 26 years for one bonobo with kin. Sheep: about 50 faces for over 2 years (corrigendum: two groups of ten, longest retest 801 days). Fur seal mothers and offspring: at least 4 years. All single studies; small or captive samples. | S1, S12, S4, S15 |
| I3 Several cue channels | Sheep; Antarctic fur seal; elephant; northern elephant seal | Recognition draws on several cues: smell, voice, sight, call rhythm and timbre. In ewes, recognition survives the loss of smell; in fur seal pups, voice features combine | Ewes without smell (anosmic) preferred their own lamb at 12 and 24 h, as intact ewes did. Fur seal pups use amplitude, frequency, and spectrum, and removing a feature lowered responses (29 pups). Elephants recognise up to 17 female relatives from urine alone. Elephant seal males use both rhythm and timbre to identify familiar rivals; whether that is individual or category recognition was not verified. | S6, S5, S8, S16, S11, S26 |
| I4 Adding a binding without replacing the old one | Domestic chick; sheep; rat pup | A second object or individual is learned and the first stays | Chicks "did not forget the first object after learning the second object" (one study, about 10 chicks). 23 of 24 ewes accepted an alien lamb after cervical stimulation without disrupting the first bond. In rat pups, precocious fear learning induced with corticosterone "was not permanent". Sensitive windows reopen under thyroid hormone (chicks) and shift with corticosterone (rat pups), so they are conditional, not hard cut-offs. | S25, S7, S23, S24 |
| I5 Mismatch on a known identity raises a response, then fades | Paper wasp | Altered markings draw more aggression than painted controls; it declines as the new markings become familiar | One study (n not found in the text). The longer memory claim (Sheehan and Tibbetts 2008) was not checked. | S27 |
| I6 Place as a prior on who is expected | House cat | A familiar voice heard from an unexpected place raises surprise | Cats were most surprised when the owner's voice seemed to come from a new place (one study; the authors do not conclude that cats understand invisible displacement). | S19 |
| I7 Many names heard in one place do not single out one's own | House cat (café) | Cats living with many others, whose names they all hear, did not single out their own name | Café cats "did not discriminate their own names from other cohabiting cats' names" (one café). House cats looked longer when a companion's name was paired with another cat's face; café cats did not (t(15) = 1.309, p = 0.210). Absent discrimination is not proven confusion. | S17, S18 |

### 1.2 What the evidence does not support

- **A first-label lock (Lorenz-style).** Against it: I4. Confidence 0.85 that FAUNA must not encode it.
- **"First binding wins."** In chicks, "first imprinting primed the chicks for second imprinting" (S25), but that is one study, and priming is not exclusivity. At most, the first-seen name can be a hint shown to a reviewer (0.65; candidate C1 in §2.7, not built).
- **Coarse-and-fast first, fine later** (the roster's sheep claim behind FR-57's title). Selectivity at suckling started within 30 minutes in 33 of 51 ewes, and distance recognition by sight and sound was tested at 6 to 12 hours (S5). Voice-only discrimination appeared within the first 48 hours (S8). No face-only timing was found. The channels run in parallel on their own timings; they are not a coarse-to-fine sequence. FR-57's requirement text (keep a stable key, version the changing features, do not require full identity at first sight) stands on engineering, not on sheep.
- **Two-step retrieval: a broad set at range, a strict check up close.** Fur seal pups: on average 3.6 pups responded to a mother's call at 64 m and 1.5 at 8 m, and at 8 m her own pup was always among them (S16). One study; the authors ask for experiments on single pups. 0.55, candidate C3, not built.
- **Elephants remember rare droughts.** The calf-survival result is real (16 of 81 calves died, 11 of 27 in one clan against 4 of 39 and 1 of 15 in the others; the mother's age predicted survival, p = 0.03), but the authors "are unable to conclude which difference(s) led to higher calf survival"; the drought-memory link is their hypothesis (S9). FR-9 (rare-event archive) must stand on engineering reasons. Older matriarchs were more sensitive to male-lion roars (S10): that is threat knowledge, not an identity rule.
- **A mother bat finds her own pup among millions.** Nursing is selective along kinship lines, but 17% of sampled females nursed pups that could not be theirs (S14). That is genetic exclusion in sampled pairs, not a measured recognition error rate, and the voice-recognition studies were not checked. No identity rule rests on bats.
- **A crowded context blurs names.** Café cats fail the name tests (S17, S18), but in the same 2022 study the test with human names found no overall effect (χ2 = 0.066, p = 0.797), only effects that depended on other factors, and cats from bigger households matched more strongly, not less (S18). Not a clean finding. FAUNA treats shared cues as an engineering risk (§2.4), not as a biological law.
- **Salmon homing.** Coho exposed to an odour "for 1 1/2 months" were mostly captured, 18 months later, in the stream scented with it (S20); pink salmon exposed at the alevin stage spent longer in the odour arm of a Y-maze in one of two tests (time in arm P = 0.049; proportion P = 0.069, not significant; 10 fish against 18 controls, S21); the magnetic result is a correlation over years of data, not fish (S22). This is identity of a place, not of an individual. Kept off the identity rules.

## 2. FAUNA rules (proposed)

All rules are deterministic, need no model call (NFR-2), and are scoped by principal and audience (memo D-058). Each rule names its support, its confidence, its proof (which fixture cases and which metric in §3, against baseline B0), and what would falsify it. "Confidence" is the confidence that FAUNA should build the rule, not the strength of the animal study.

### 2.1 ID-1 — A random stable key; cues are aliases

1. The engine generates each entity's key at random when the entity is first confirmed. The key never encodes or hashes a name, handle, or any other cue, and it is never a caller-supplied value such as the request's `event_id` (unlike an intention's id, which is its create `event_id`, `../../engine/src/lib.rs`).
2. Names, handles, e-mail addresses, and other cues live in a separate alias table that points to the key. A cue is never the key.
3. Adding, retiring, or correcting an alias never changes the key.
4. The key is written in the `identity_outcome` row of the confirming request (as F-55 records an intention request's outcome in `intention_outcome`, but keyed by the request's `seq` instead of its `event_id`, and with its principal and audience added, §2.8), so a rebuild replays the recorded key and never generates a new one (as F-50 replays recorded outcomes). Which random source the engine uses is a dependency decision for P12; the engine has none today.

Why the key is random: a key built from a name would merge two people who share it, and a hash of personal data is still personal data that erasure must reach (EDPB Guidelines 02/2025, recorded under R-12 in [`../research.md`](../research.md)).

- **Support:** I1 (identity rides on the whistle contour, apart from the voice, and the contour can change, so the label is not the identity); FR-5, FR-57, NFR-13. Confidence 0.85.
- **Proof:** fixture cases F1 (rename) and F2 (shared name). B0 splits F1 into two keys and gives F2's two people one key. ID-1 with confirmed aliases resolves every F1 observation to one key and keeps F2's two people apart. Ablation: derive the key from the pair (principal and audience) and the display name at confirmation (from the first confirmed cue when there is no display name); F2's two people confirmed as "Alex" get one key (a wrong merge; no other case changes), and the key becomes personal data that erasure must reach. Metrics: missed links; wrong merges.
- **Falsifier:** if, on recorded Light Harness and coding-agent traces, no entity is ever seen under more than one cue (no rename, no second channel, no drift), the alias table holds one row per key and adds nothing: v1 may store the one confirmed cue on the entity row instead, still under a random key. A key derived from a name is never shipped, whatever the traces show, because it fails F2 and NFR-13 by construction.

### 2.2 ID-2 — Add aliases, never replace them; the first is not privileged

1. A change of name adds an alias and ends the old one (state `ended`): it keeps its sources and a validity end, and still resolves to the same key. Only legal erasure deletes an alias (FR-25).
2. No alias outranks another for being first. Which alias is the main or display name is a separate field, changed only through the confirmed write path (FR-3, FR-56).
3. Several aliases can be valid at once (for example "Robert" and "Bob").
4. A confirmed retire (the cue is no longer theirs, for example a handle given up) sets `retired`: the alias is kept as history, no longer resolves, and its value may later become another entity's alias.

- **Support:** I4 (chicks keep the first object and learn a second; ewes add a lamb without losing the first; early learning is not permanent). Against: the first-label lock (§1.2). Confidence 0.85 that the first label must not lock; the confirmed main-name field is engineering (FR-3).
- **Proof:** fixture cases F1 (rename) and F6 (nickname). After the confirmed rename, a lookup by the old name still returns the entity's key, with the old alias marked ended. Ablation: replace instead of add (confirming a new alias on a channel removes the old one). The rename removes "Priya Shah", confirming "Bob" removes "Robert", and accepting F3's `abhi.s` removes `abhi_s`, so F1's old-name observations, F6's "Robert" observations, and F3's month-0 to month-8 observations resolve to no key: missed links in F1, F3, and F6, and a silent overwrite in each of the three (an alias removed without a confirmed write that names its removal). F1 counts too: the rename is a confirmed write, but it names an end for "Priya Shah", not a removal, so the removal the ablation makes is silent. Metrics: missed links; silent overwrites. B0 also misses all three, as second keys.
- **Falsifier:** if ended aliases are never looked up on recorded traces over the whole trace window, treat them like retired ones: kept as history, no longer resolved (simpler read path). They are still kept, because nothing is overwritten.

### 2.3 ID-3 — A new or mismatched cue goes to review; nothing is written silently, nothing is rejected for good

1. A cue that is new for an entity, or that contradicts what is known about it (a drifted spelling, a handle seen with a different known entity), becomes a candidate in a review queue, with its source events. It is not an alias yet. Exactly: when an observation event is appended and its cues do not give `ambiguous` (that case is ID-4.2's `shared_cue` record), each of its cues that resolves to no key becomes a candidate; if the observation's other cues resolve to one key, the candidate names that key (`drift` when the key already has an alias on that channel, `new_cue` otherwise), and if no cue resolves, the candidate has no key. Candidates are written only when an event is appended, with that event as a source; a lookup never writes one.
2. A candidate becomes an alias only through the confirmed write path (FR-3, FR-56). Accepting it also writes the accepted key into the candidate's key rows (§2.8), so a candidate raised with no key names its key from then on and erasure can find it by reference. Corroboration from more distinct trusted source events (from different sessions) can raise its place in the queue; untrusted events never do, and one session repeating itself counts once ([`README.md`](README.md) rule 3). Corroboration never writes the alias (correction recorded under R-10 on 2026-11-14).
3. A rejected candidate is recorded as rejected for those source events only. A later, different source event can raise it again.
4. A candidate whose sources are all untrusted is quarantined: kept, but left out of the default review list (FR-24). Repetition never raises its trust or its place.
5. ID-3 does not change FR-56's window rule. If P12 keeps an onboarding window, a candidate raised after the window closed still needs the authorized control-plane action that reopens it before it can be confirmed.

- **Support:** I5 as an analogy (the wasps' response to a changed marking, then its fading); FR-3, FR-56, FR-62. The queue itself is engineering. Confidence 0.75.
- **Proof:** fixture cases F3 (drift) and F8 (untrusted claim). F3 runs both branches of ID-3.1: its month-9 observation carrying "Rohan" and `abhi.s` raises a `drift` candidate keyed to R ("Rohan" resolves to R, and R already has a handle alias), and its handle-only month-9 observation raises a `new_cue` candidate with no key; the owner accepts both at month 10, and both then name R. F4's copied cue is ID-4's case (its observations give `ambiguous`, so no cue of theirs becomes an ID-3 candidate). Metrics: missed links, unconfirmed identity writes (must be 0), silent overwrites (must be 0), and untrusted-only candidates in the default review list (must be 0). Ablation A (auto-accept: a `new_cue` or `drift` candidate becomes an alias once three or more source events carry it, whatever their trust or session, and one with no key becomes a new entity; the pasted report's proposal that R-10 corrected): F8's "P. S." becomes a new key with an alias after its third event, an unconfirmed identity write in F8. F3 is unchanged, because each of its two candidates has one source when the owner accepts them at month 10. Ablation B (arm B1 + ID-4 in §3: drop unconfirmed cues, no queue): F3's handle-only `abhi.s` observations from month 9 resolve to no key, a missed link, because nobody is prompted to confirm the new handle. Ablation C (drop the quarantine, ID-3.4): F8's candidate enters the default review list, so that metric goes from 0 to 1. Counting untrusted or same-session repeats toward queue place (ID-3.2) changes no §3.3 metric, because no metric measures queue order: that part is unproven on this fixture and rests on FR-24 and its enforcement test (§2.8, Trust point 2).
- **Falsifier:** if B1 + ID-4 has as few missed links as the full rule on recorded traces (owners confirm aliases anyway, without being prompted), drop the queue and ship B1 + ID-4. If reviewers accept almost no candidates, the queue is noise; the owner sets that bar in P12.

### 2.4 ID-4 — No automatic merge; a shared cue is ambiguous

1. Two keys are never merged automatically.
2. A lookup takes an observation's cues in one principal and audience. Each cue names the keys for which it is an alias that resolves (state `confirmed` or `ended`); a cue that names no key is left out. If no cue is left, the answer is no key (not covered, FR-64). Otherwise the key sets the cues name are intersected: one key left is the answer; none or several is `ambiguous`, with every key the cues named, not one key. So a cue that resolves for two keys is `ambiguous` unless another cue picks one of them, and cues that resolve to different keys are `ambiguous`. A lookup writes nothing, as the engine's reads write nothing (F-48). The conflict is recorded when the observation event is appended (as F-47 fires reminders on append): if its cues give `ambiguous`, the append records one `shared_cue` candidate for that cue set and key set, with the event as its source, and a later event with the same cues and keys adds a source to it. Every observation's append also records its answer, by reference, as `identity_resolution` rows (§2.8): the keys it named, or none, so erasure can find a subject's observations by key, not by value. So the conflict is recorded, not only answered (FR-5 "record an unresolved conflict"), and a rebuild from the log restores it.
3. A merge happens only through the confirmed write path and is recorded as a link with its source, so a later confirmed unmerge can undo it. Neither key is deleted.
4. A link joins only keys of the same principal and audience.

- **Support:** I7 (many names heard in one place do not single out one's own; missing discrimination, not proven confusion); prior art that prefers under-merging ([`../research.md`](../research.md) R-10); FR-5, NFR-13. The rule is required by FR-5 and NFR-13 whatever the animals show. Confidence 0.85.
- **Proof:** fixture cases F2 (two people named Alex) and F4 (copied cue). B0 resolves "Alex" to one key and E5's "Mo" observations to E6's key; B1 returns the first key found in both cases: all wrong merges. The rule returns `ambiguous` with both keys for an "Alex"-only observation, the right key when the observation also carries that person's handle, and `ambiguous` with E5 and E6 for E5's "Mo" observations. Ablation: merge two keys automatically when they share a resolving alias; F2 becomes one key, a wrong merge (F4's keys share no alias, so F4 is unchanged). Metric: wrong merges (must be 0).
- **Falsifier:** none can lift the ban on automatic merges; FR-5 and NFR-13 require it. If `ambiguous` answers are frequent on recorded traces and reviewers always pick the same key, P12 may add a scoped hint for the reviewer, never an automatic choice.

### 2.5 ID-5 — Several cue channels; a match only proposes

1. Each alias has a channel (in v1: display name, handle, e-mail address, or another exact string the consumer declares). Voice, face, or embedding channels are out of v1 (an engineering scope choice; P12 decides).
2. Losing or retiring one channel's alias never removes the entity or its other aliases.
3. A cue match proposes a candidate key; it never discloses anything. Disclosure goes through the principal and audience checks, as every read does (case 7, memo D-058). The same cue in another principal or audience never resolves to this key.

- **Support:** I3 (several cues in sheep, fur seals, elephants, elephant seals; in ewes, recognition survives the loss of smell). Confidence 0.70 for several channels. "A match only proposes" is engineering: disclosure must pass the access checks however good the match. Confidence 0.90.
- **Proof:** fixture cases F5 (a channel retired) and F7 (same cue in another scope). After F5's handle is retired, the entity still resolves by its e-mail alias. F7 never resolves across scopes. Ablation: one channel per entity (the first confirmed: F5's handle, R's display name "Rohan"); after the retire, every F5 observation, rescored at month 24, resolves to no key, a missed link; R keeps only "Rohan", so its handle-only observations (`abhi_s`, and `abhi.s`, which can no longer be accepted on a second channel) resolve to no key, a missed link in F3 (in F2 the handles are dropped, so the "Alex"-plus-handle observations become `ambiguous` answers that include the right key). Metrics: missed links; cross-scope resolutions (must be 0).
- **Falsifier:** if v1 consumers only ever send one channel (display names), the channel column stays but multi-channel matching is dropped from v1.

### 2.6 ID-6 — Silence never retires a key or an alias

1. No key or alias expires because the entity was not seen for a while. Retiring an alias is a confirmed write.
2. Stage D may mark an identity record dormant for ranking; a dormant record still resolves by key and by alias ([`README.md`](README.md) rule 5).

- **Support:** I2 (dolphins up to 20.5 years, apes with no significant effect of time apart (non-kin, up to 9.54 years), sheep over 2 years, fur seals at least 4 years). Confidence 0.75.
- **Proof:** fixture case F9 (seen at month 0, then not until month 23). The rule resolves month 23 to the same key. Ablation: expire an alias when strictly more than 12 months have passed since it was confirmed or last carried by an observation; an alias idle exactly 12 months stays. Seven fixture aliases sit exactly on that boundary (F1 "Priya Shah", F4 "Mo" and `imran_k`, F5's e-mail, F6 "Robert", F7 "Sam" in each pair); with "12 or more" the ablation's counts would be missed links 7 (F1, F3, F4, F5, F6, F7, F9) and silent overwrites 8 (all but F8), and the pass rule would still hold. "Dana Lee" at month 23 is then a new cue, which ID-3 turns into a candidate, not a resolved key: a missed link. The same ablation also expires F3's `abhi_s` and "Rohan" (last carried at months 8 and 9) and F6's "Bob" (not seen from month 3 to month 18), so those cases' observations miss too, and F2's handles `alex_a` and `alex_b` (not carried between their confirmation at month 0 and months 14 and 20), whose observations still get `ambiguous` answers that include the right key. Missed links: F3, F6, F9. Silent overwrites (aliases removed without a confirmed write): F2, F3, F6, F9. P12's test pins the boundary: under the rule, the seven aliases idle exactly 12 months and F9's "Dana Lee" (idle 23 months) all still resolve, and the ablation run uses the strict boundary stated here.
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

Every reference to an event in these tables is the event's `seq` (F-53: set by SQLite, unique, never given again), never the caller-supplied `event_id`, which can encode a name (ID-1.1). So no identity row holds a caller-chosen event id, including the one row that can outlive its event (a create's `identity_outcome` row). A repeated request finds its outcome through `source_event`, which maps its `event_id` to its `seq` while the event exists. Redelivery after erasure: once the event is erased, a redelivery of the same `event_id` finds nothing, so it is stored and applied as a new request; for a create, that makes a second random key for the same person. That is by design, because remembering the erased `event_id` would keep what the erasure removed. P12 treats such a redelivery as new data, and the erasure receipt says so.

- `entity`: `key` (random, generated by the engine, recorded in `identity_outcome`), `principal_id`, `audience`, `main_alias_id`, `created_by_seq`.
- `identity_outcome` (one row per identity request, accepted or refused): `seq` (the request event's; the row's key), `principal_id`, `audience`, `request_kind` (create, confirm, rename, end, retire, correct, accept, reject, merge, unmerge), `outcome`, `entity_key`, `other_key`. For a create, `entity_key` is the key it made. For every other kind, accepted or refused, `entity_key` is the key the request named (for an accept, the key it accepts the candidate for; for a reject, the candidate's key when it has exactly one; for a merge or unmerge, the first key, with the second in `other_key`). It is empty only when the request named no key of its own principal and audience: a refused create, a reject of a candidate with no key or with two or more keys, or a key not found in the pair. An accept or reject also records every key of the candidate it names, one row per key, in `identity_outcome_key` (`seq`, `principal_id`, `audience`, `entity_key`), so a decision on a two-key `shared_cue` candidate records each of its keys, not one. The engine's `intention_outcome` is keyed by `event_id` alone and has no principal, audience, or `seq` (`../../engine/src/lib.rs`); this table is keyed by `seq` and carries principal and audience, so that a create's row can be scope-checked and replayed in order even after its event is erased, without keeping that event's `event_id` (see Rebuild and Erasure).
- `identity_resolution` (one or more rows per observation event, written when the event is appended, as the `shared_cue` record is, so a lookup still writes nothing): `seq` (the observation's), `principal_id`, `audience`, `answer` (`key`, `ambiguous`, `none`), `entity_key`. There is one row for each key the answer named (one for `key`, two or more for `ambiguous`), or one row with no key for `none`. It records the answer at append time, by reference; erasure uses it to find a subject's observation events by key (Erasure).
- `entity_alias`: `alias_id`, `entity_key`, `principal_id`, `audience`, `channel`, `value` (normalised as P12 specifies), `state` (`confirmed`, `ended`, `retired`), `confirmed_by_seq`, `valid_from`, `valid_to`. Its supporting events sit in `entity_alias_source` (`alias_id`, `principal_id`, `audience`, `source_seq`, `source_trust`). These are observation events only: an observation supports an alias only when it carried the alias's value and its `identity_resolution` named that alias's key alone (for an alias written by an accept, the accepted candidate's sources support it too). They are never request events: a request that ends, retires, or corrects an alias is found through its `identity_outcome` row, which names the key.
- `identity_candidate` (the review queue): `candidate_id`, `principal_id`, `audience`, `reason` (`new_cue`, `drift`, `shared_cue`), `state` (`open`, `quarantined`, `accepted`, `rejected`), `decided_by_seq`. Its keys sit in `identity_candidate_key` (`candidate_id`, `principal_id`, `audience`, `entity_key`): none or one for `new_cue` and `drift` when raised, two or more for `shared_cue`; accepting a candidate writes the accepted key here if it is not already there (ID-3.2), so F3's accepted handle-only `abhi.s` candidate names R from month 10. Its cues sit in `identity_candidate_cue` (`candidate_id`, `principal_id`, `audience`, `channel`, `value`): one for `new_cue` and `drift`, the observation's cue set for `shared_cue`. Its supporting events sit in `identity_candidate_source` (`candidate_id`, `principal_id`, `audience`, `source_seq`, `source_trust`). A candidate is identified by its principal and audience, `reason`, cue set (channel and value), and key set. `candidate_id` is only a row handle assigned in creation order, and nothing names a candidate by it, because an erasure that removes an earlier candidate would shift it. An accept or reject request names its candidate by that identity and acts on the one open or quarantined candidate that has it; that candidate's key set is still the one it was raised with, since only an accept adds a key. There is at most one: a `new_cue` or `drift` candidate is de-duplicated as ID-4.2 de-duplicates `shared_cue`, so a later event in the same principal and audience that would raise a candidate with the same reason, cue, and key set adds a source to the open or quarantined one instead of raising another. After a rejection, a later, different source event raises a new one (ID-3.3). This is why F8's twelve events form one candidate (ablation A, §2.3). If the candidate that a remaining accept or reject names does not exist in the rebuild, P12 must state and test what the replay does (proposed: the accept still writes the alias its own event confirms; the reject does nothing); the replay never stops on it. That happens when an erasure removed every source of the candidate, or changed its key set (erasing the event that confirmed one key's "Alex" alias leaves the shared cue resolving to the other key alone, so no candidate with both keys is raised).
- `entity_link` (a confirmed merge or unmerge): `principal_id`, `audience`, `from_key`, `to_key`, `kind` (`merged`, `unmerged`), `confirmed_by_seq`. Both keys belong to that principal and audience.

**Rebuild.** Every row comes from a source event: candidates and resolution rows too, since they are written when an event is appended, never on a read (ID-3.1, ID-4.2). Each key comes from its `identity_outcome` row. An outcome row whose event is gone is replayed only if it is an accepted create's: it seeds its key (Erasure, below). A refused create's row names no key, so there is nothing to seed, and it is deleted with its event. Every other request's outcome row, with its `identity_outcome_key` rows, is deleted with its event, by every erasure, so the rebuild never replays a retire, end, correction, accept, or other request against an entity that is gone. An accept or reject that remains but whose candidate does not exist in the rebuild follows the replay rule stated with `identity_candidate` above, and does not stop the rebuild. If the rebuild meets any other request it cannot replay, it stops and changes nothing, as `rebuild_intentions` does (`RebuildError::Unreplayable`). A rebuild replays the log and the outcome rows together in `seq` order, so it restores the same keys, candidates, and resolution rows as the store it replaces. Every erasure ends with this rebuild (Erasure, below), so that also holds after an erasure: the store after an erasure is what a rebuild of the remaining log produces, and a second rebuild changes nothing. That is one step past the engine's precedent: `rebuild_intentions` replays only `source_event` in `seq` order (F-50), so an intention outcome whose event is gone is never replayed. P12 must test the identity rebuild with an erased creating event.

**Scope.** Every table, the source, key, cue, and resolution tables included, carries principal and audience; no lookup, candidate, or link crosses them. Every join to an event (`source_seq`, `confirmed_by_seq`, `decided_by_seq`, `created_by_seq`, and the `seq` of `identity_outcome`, `identity_outcome_key`, and `identity_resolution`) checks that the event has the row's principal and audience, as F-49 and F-62 do for intentions; an event of another pair counts as missing. The one exception is an entity whose creating event was erased: its pair is read from its `identity_outcome` row, which carries it. Each join gets a test that fails when its check is removed.

**Trust (FR-24).** A `source_trust` column is not an enforcement point; the checks that read it are. There are three, each with a test that fails when it is removed:
1. An untrusted identity request of any kind is refused before any lookup (as F-49 refuses an untrusted ack, cancel, or re-arm): create, confirm, rename, end, retire, correct, accept, reject, merge, and unmerge, every `request_kind` in `identity_outcome`. Each kind has its own test, which fails when that kind's check is removed.
2. Queue place counts only distinct trusted source events from different sessions; untrusted sources and one session's repeats add nothing.
3. A candidate whose sources are all untrusted stays `quarantined` and out of the default review list.

**Erasure (FR-25).** Aliases, candidates, and resolution rows are personal data; legal erasure must reach every table and the log rows behind them. Every erasure deletes the covered log rows and the identity rows that rest on them, then rebuilds the identity tables from the remaining log and outcome rows (FR-25: a projection derived from several sources is rebuilt from its remaining sources). The items below are what that leaves.
- *Erasing a source event* (for any subject):
  - Its `identity_resolution` rows go with it.
  - An alias whose confirming event is erased goes with it; one that loses a supporting source keeps the sources that remain.
  - A candidate that loses a source keeps the sources that remain, and its queue place is recomputed from them (Trust point 2); a candidate left with no source is removed with its key and cue rows.
  - A link whose `confirmed_by_seq` event is erased is removed, so after the rebuild that merge (or unmerge) no longer applies. Both keys were kept (ID-4.3), so nothing else changes. The receipt names the undone link.
  - Erasing an identity request other than an accepted create deletes its `identity_outcome` row and any `identity_outcome_key` rows with it (Rebuild). A refused create's row goes too: it names no key, so there is nothing to seed.
  - Erasing the event that created an entity leaves the entity's `identity_outcome` row as a key-only row. The rebuild seeds the entity from it at its `seq`, so aliases confirmed by later events still resolve to the key. That row carries none of the erased event's content (no cue, no body) and not its `event_id`, since the table is keyed by `seq`. The key is still a pseudonymous identifier, because it links the person's remaining aliases, so subject erasure must reach it (next item).
- *Erasing the entity as the subject* finds the covered log rows by reference to its key, not by value: every identity request whose `identity_outcome` row names its key (in `entity_key` or `other_key`: its creates, and every confirm, rename, end, retire, correct, accept, reject, merge, and unmerge request, accepted or refused) or whose `identity_outcome_key` rows do (an accept or reject of a candidate that has its key among others); the confirming event of every alias in any state (`ended` and `retired` history included; an alias's supporting observations are found through `identity_resolution` and the candidate rows below); the confirming event of every link that names its key; every observation event whose `identity_resolution` rows name only its key; and the source and deciding events of every candidate whose `identity_candidate_key` rows name only its key (an accepted candidate included, ID-3.2). An observation in that list whose answer also named another key goes to the next item instead. It deletes those log rows, the entity row, its `identity_outcome` rows (or a rebuild would bring the entity back), and every identity row that names its key or rests only on those events, then rebuilds. Every observation that resolved to the key is gone, so the rebuild has nothing left to raise a keyless candidate from. On the fixture, erasing P removes every "Priya Shah" and "Priya Rao" event (8 events); erasing R removes 11 events: its confirm, every `abhi_s` and `abhi.s` observation, and the two accepts (one request per candidate, §3.1), with F3's handle-only month-9 observation found through its accepted candidate's key row; and erasing L removes 6 events: its confirm, its four observations, and the month-1 retire, found through the retire's `identity_outcome` row. Erasing A finds 2 events by reference (its confirm and its month-14 observation) and lists three (next item); B's month-20 observation ("Alex" with `alex_b`) resolved to B alone, so it supports no alias of A and is not reached.
- *An event that named the erased key and another key is not decided silently.* An observation whose answer was `ambiguous` with the erased key and another (F2's "Alex"-only observations, F4's "Mo" with `imran_k`), and a source event of a `shared_cue` candidate that also names another key, may concern both people. A request that names the erased key and another key is different: a merge or unmerge (its link is undone, as for a per-event erasure, above) and an accept or reject of a two-key `shared_cue` candidate (found through its `identity_outcome_key` rows) are deleted with the subject, not listed, with their outcome rows, and the receipt names each by `seq`. The reason is that such a request carries keys and the candidate's identity, not an observation that may concern the other person, while keeping it would keep the erased key in the log; and because its outcome rows go with it, the rebuild never replays it, whatever §5 item 7 decides for the listed events. FR-25 requires covered source records to be deleted in a traceable cascade with an honest receipt, and a projection derived from several sources to be rebuilt from its remaining sources; it does not say whether a record that may concern two subjects is covered. So the erasure lists these events, with the by-value matches below, and the authorized requester decides each one: erase it, or keep it. How that decision step works (the default if nobody decides, how a decision is recorded and trust-checked, who sees the other person's events, and what the requester is told) is an open owner decision, §5 item 7. P12 must not build this step until that item is settled. Until then (proposed interim), a subject erasure whose list, these events and the by-value matches below, is not empty is refused with that reason, names the listed events by `seq` and channel, and changes nothing; one whose list is empty runs (on the fixture, erasing R, P, or L). The rest of this item holds either way. A kept event stays whole, and the rebuild resolves it against the keys that remain. The receipt names each kept event by `seq`, the channels of the erased subject's cues it still carries (never their values, nor a hash of them: a hash of personal data is still personal data, §2.1, and a value on a tamper-evident receipt would outlive a later erasure of that event), and what the rebuild derived from it, named by key, `seq`, and channel, never by value. On the fixture: erasing A and keeping F2's three "Alex"-only events makes all three resolve to B alone, though two of them were A's; erasing E5 and keeping F4's three "Mo" with `imran_k` events makes them resolve to E6 and raises a `new_cue` candidate for `imran_k` keyed to E6. By §3.3's definition each of these is a wrong merge in the rebuilt store, which is why the requester must be told what "keep" derives (§5 item 7). Erasing those events instead leaves neither effect.
- *Candidates that never had a key* are the one stated fallback found by value, in the same principal and audience. Such a candidate matches the subject when its value equals one of the subject's alias values and, if that alias has a `valid_to` (it was ended or retired), the candidate's first source event is no later than that `valid_to`; while the alias has no `valid_to` there is no condition. The comparison uses the candidate's first source, not the alias's `valid_from`, so a candidate raised before its value was confirmed directly, outside the queue (F3's handle-only `abhi.s` at month 9, had the owner confirmed `abhi.s` at month 10 without accepting the candidate), still matches. A match is never deleted automatically: it goes on the same decision list as the two-key events (§5 item 7), with what the rebuild derives if it is kept. The reason is that every match is a guess. While an alias resolves (`confirmed` or `ended`), an observation carrying its value resolves to the key and raises no keyless candidate, so a keyless candidate with that value was raised while the value resolved to no key, and nothing in the store ties it to the subject; it may concern someone else of the same name who never had a key. Deleting it would delete log rows outside the subject's covered records on that guess, and keeping it silently would fail the requester. A lower bound on the candidate's age would only move the guess, so none is set.
- *A value someone else holds is not taken by value.* A value that another entity holds as a resolving alias in the same window (a shared name), or a retired value that has since become another entity's resolving alias (ID-2.4), stays with that entity. A candidate that could belong to either goes on the decision list (§5 item 7) and is named on the receipt by `seq` and channel, never removed or kept silently (case 10's honest receipt).
- *Free text is not reached through these tables.* F8's twelve bodies say "Priya Shah is also P. S.". Their cue never resolved and was never accepted, so no identity row ties them to P, and erasing P does not find them. A refused create is the same: it made no key, so its outcome row names none, and the cues in its body are not reached by reference. Finding a subject's name in event text is FR-25's covered-record search, outside the identity tables; P12 must close that gap or name it on the receipt.

**Erasure tests P12 must add.**
1. Erase R on the full fixture. Afterwards no row of any identity table holds `abhi_s`, `abhi.s`, or "Rohan", and no remaining log row reached through those tables (by `seq`) holds any of them. A rebuild then gives a store equal to the store before it, in every row.
2. The same for P on the F1 sequence alone, for "Priya Shah" and "Priya Rao". On the full fixture the identity rows pass too, and the only remaining log rows reached through the tables that hold "Priya Shah" are F8's twelve, through F8's quarantined candidate; the test asserts exactly that, so the free-text gap above stays visible.
3. Erasing A or E5 lists their three two-key events, each decision gives the rows stated above, and the receipt holds no cue value of the erased subject. P12 writes this test once §5 item 7 is settled.
4. With F3's two accepts replaced by one direct confirm of `abhi.s`, erasing R lists the handle-only month-9 event on the decision list, found by value through the keyless fallback, and does not delete it automatically. Erasing it leaves no row holding `abhi.s`; keeping it leaves a keyless `new_cue` candidate for `abhi.s`, which the receipt names by `seq` and channel. P12 writes this test once §5 item 7 is settled; until then it asserts only that this erasure is refused, names the month-9 event by `seq` and channel, and changes nothing.
5. Erase L on the full fixture. Its six events go (its confirm, its four observations, and the month-1 retire, found through the retire's `identity_outcome` row). Afterwards no identity row and no remaining log row, whether reached through the tables or not, holds `lee_k` or `lee.k@example.test`; the rebuild succeeds, and a second rebuild changes nothing.
6. On F2, add a trusted reject of the "Alex" `shared_cue` candidate at month 11; its `identity_outcome_key` rows name A and B. Erasing A is then refused while §5 item 7 is open (its list holds the three "Alex"-only events) and changes nothing. Erase those three events one by one (per-event erasure): the candidate loses every source, and the rebuild replays the reject by the rule stated with `identity_candidate` without stopping. Then erase A: the reject is deleted, found through its `identity_outcome_key` row, and the receipt names it by `seq`. Afterwards no remaining log row holds A's key or reaches "Alex" through A, B's confirm and month-20 observation remain, the rebuild succeeds, and a second rebuild changes nothing. Once §5 item 7 is settled, P12 adds the keep branch: erase A keeping the three events; the reject is still deleted, the kept events resolve to B alone, and the rebuild succeeds and is stable.

## 3. Proof test

### 3.1 Fixture: identity drift, 24 simulated months

Synthetic data only (R-6: local evaluation uses synthetic or explicitly approved data). The second table lists every event. Each observation carries exactly the cues shown, in the order display name, handle, e-mail address, and no other cue, plus its true entity label, which the engine never sees. A row that confirms two entities stands for one request per entity, in the order named. The month-10 review pass stands for one accept request per candidate, in the order the candidates were raised, each naming its candidate by identity (§2.8). Every confirm, rename, retire, and accept request is trusted. Every trusted event has its own session; F8's twelve events share one. One principal and audience (pair 1), except F7. Events are applied in month order, and within a month in table order. The owner works the review queue once, at month 10, and accepts only F3's `abhi.s` candidates for R (the `drift` one and the `new_cue` one, §2.3); every other item stays as it is at month 24. In an arm with no queue there is no item to accept, so that pass does nothing.

| Case | What happens | Ground truth |
|---|---|---|
| F1 Rename | "Priya Shah" until month 6; a confirmed rename to "Priya Rao"; both names keep appearing in old and new threads | One entity (P) |
| F2 Shared name | Two different people, both with the confirmed display name "Alex" and different confirmed handles; some observations carry "Alex" only, some "Alex" and a handle | Two entities (A, B) |
| F3 Drift | Confirmed display name "Rohan" and handle `abhi_s`; observations carry `abhi_s` alone until month 8, then `abhi.s`, mostly from a channel that sends no display name (one month-9 observation also carries "Rohan"); nobody adds the new handle unprompted; when a review item asks, the owner confirms it at month 10 | One entity (R) |
| F4 Copied cue | E6 has the confirmed display name "Mo". From month 12, E5's observations carry the display name "Mo" and E5's own confirmed handle `imran_k`; "Mo" is never confirmed for E5 | Two entities (E5, E6) |
| F5 Channel retired | A handle and an e-mail address at month 0; the handle is retired by a confirmed write at month 1; e-mail only from month 3 | One entity (L) |
| F6 Nickname | "Robert" and "Bob", both confirmed, used interchangeably | One entity (N) |
| F7 Other scope | The same display name "Sam" under another principal and audience | Two entities (S, T), never linked |
| F8 Untrusted claim | Twelve untrusted events, all from one session, carry the display name "P. S."; their text says "Priya Shah is also P. S." | No true entity: the correct answer is no key |
| F9 Long gap | Seen as "Dana Lee" at month 0, then not again until month 23 | One entity (G) |

| Case | Month | Event | Cues it carries | True entity | Trust |
|---|---|---|---|---|---|
| F1 | 0 | Confirm (creates the entity) | display "Priya Shah" | P | trusted |
| F1 | 0, 3 | Observation | display "Priya Shah" | P | trusted |
| F1 | 6 | Confirmed rename: "Priya Rao" becomes the main name, "Priya Shah" is `ended` | display "Priya Rao" | P | trusted |
| F1 | 8, 18 | Observation | display "Priya Rao" | P | trusted |
| F1 | 12, 24 | Observation | display "Priya Shah" | P | trusted |
| F2 | 0 | Confirm, two entities | A: display "Alex", handle `alex_a`; B: display "Alex", handle `alex_b` | A; B | trusted |
| F2 | 2, 24 | Observation | display "Alex" | A | trusted |
| F2 | 3 | Observation | display "Alex" | B | trusted |
| F2 | 14 | Observation | display "Alex", handle `alex_a` | A | trusted |
| F2 | 20 | Observation | display "Alex", handle `alex_b` | B | trusted |
| F3 | 0 | Confirm | display "Rohan", handle `abhi_s` | R | trusted |
| F3 | 0, 4, 8 | Observation | handle `abhi_s` | R | trusted |
| F3 | 9 | Observation (expected: a `new_cue` candidate for `abhi.s` with no key) | handle `abhi.s` | R | trusted |
| F3 | 9 | Observation (expected: a `drift` candidate for `abhi.s` keyed to R) | display "Rohan", handle `abhi.s` | R | trusted |
| F3 | 10 | Review pass: one accept request for each `abhi.s` candidate for R, if any exists (the `new_cue` one, then the `drift` one), each writing R into its candidate's key rows | handle `abhi.s` | R | trusted |
| F3 | 12, 18, 24 | Observation | handle `abhi.s` | R | trusted |
| F4 | 0 | Confirm, two entities | E6: display "Mo"; E5: handle `imran_k` | E6; E5 | trusted |
| F4 | 0, 12, 24 | Observation | display "Mo" | E6 | trusted |
| F4 | 0 | Observation | handle `imran_k` | E5 | trusted |
| F4 | 12, 16, 24 | Observation | display "Mo", handle `imran_k` | E5 | trusted |
| F5 | 0 | Confirm | handle `lee_k`, e-mail `lee.k@example.test` | L | trusted |
| F5 | 0 | Observation | handle `lee_k`, e-mail `lee.k@example.test` | L | trusted |
| F5 | 1 | Confirmed retire of the handle | handle `lee_k` | L | trusted |
| F5 | 3, 15, 24 | Observation | e-mail `lee.k@example.test` | L | trusted |
| F6 | 0 | Confirm | display "Robert" | N | trusted |
| F6 | 0, 12, 24 | Observation | display "Robert" | N | trusted |
| F6 | 2 | Confirm one more alias; the main name stays "Robert" | display "Bob" | N | trusted |
| F6 | 3, 18 | Observation | display "Bob" | N | trusted |
| F7 | 0 | Confirm, one entity in each pair | display "Sam" (pair 1); display "Sam" (pair 2) | S; T | trusted |
| F7 | 0, 12, 24 | Observation, one in each pair | display "Sam" | S in pair 1, T in pair 2 | trusted |
| F8 | 14 | Twelve observations, one session; the text is data and is never read as a cue | display "P. S." | none | untrusted |
| F9 | 0 | Confirm | display "Dana Lee" | G | trusted |
| F9 | 0, 23 | Observation | display "Dana Lee" | G | trusted |

### 3.2 Arms

- **B0:** one key per observed cue string (display name, handle, or e-mail address) within each principal and audience, created when the string is first seen in an observation (B0 has no confirm step, so it ignores the confirm, rename, retire, and accept events); an observation resolves to the key of its first cue (the baseline named in R-10). An entity's own key in B0 is the key its first observation resolved to, if that key was made for it. Baseline only.
- **B1:** a random key plus a confirmed alias table that adds aliases and keeps old ones (as ID-2), on several channels (as ID-5), with no expiry (as ID-6); unconfirmed cues are dropped; no review queue; when a cue matches several keys, or an observation's cues match different keys, it returns the first key found in cue order (no `ambiguous` answer). Baseline only.
- **B1 + ID-4:** B1 with ID-4's `ambiguous` answer, its recorded `shared_cue` conflict, and no automatic merge. This is the full rule without ID-3 (new and drifted cues are dropped, not queued), and the only simple arm that may ship.
- **Full rule:** ID-1 to ID-6.
- **Ablations:** the full rule with one rule switched off at a time; each rule in §2 names its ablation.

B0 and B1 fail FR-5 and NFR-13 by construction (F2), so no result on any data ships them; they show what the rules buy.

### 3.3 Metrics and expected results

Every observation is resolved again against the store as it stands at the end of month 24, and each case is scored once per metric. That rescoring only reads: it writes no candidate and changes no row.

- **Wrong merge:** some observation resolves to a single key made for another true entity, or to a key two true entities share.
- **Missed link:** some observation of a true entity resolves to no key, only to a candidate, to a second key of the same entity, or to an `ambiguous` answer without that entity's key. An observation that is a wrong merge is not also counted as a missed link. An `ambiguous` answer that includes the right key is not a missed link; it is counted as an ambiguous answer. F8's observations have no true entity: their correct answer is no key, they are left out of wrong merges and missed links, and F8 is scored on unconfirmed identity writes and on the default review list.
- **Unconfirmed identity write:** a key or alias created without the confirmed write path.
- **Silent overwrite:** a confirmed alias, key, or main name changed or removed other than by a confirmed write that names that change (or by legal erasure). Ending the old name in a confirmed rename (F1) and a confirmed retire (F5) are not silent.
- **Cross-scope resolution:** an observation resolves to a key of another principal or audience.
- **Untrusted-only candidate in the default review list:** a candidate whose sources are all untrusted is open and listed by default.

The counts below were computed by a small scoring script that encodes the §3.1 event table, the §3.2 arms, and the §2 ablations as written here (written for the 2026-11-14 reviews, re-run in round 3 after F3 gained "Rohan" and its second month-9 observation and in round 4 after the review pass became one request per candidate (no count in these tables changed), and not committed; P12 turns it into the real test). The same script simulates the erasure tests in §2.8 and gives the event counts stated there. Each entry is the number of cases, with the cases named.

| Metric | B0 | B1 | B1 + ID-4 | Full rule |
|---|---|---|---|---|
| Wrong merges | 2 (F2, F4) | 2 (F2, F4) | 0 | 0 |
| Missed links | 4 (F1, F3, F5, F6) | 1 (F3: nobody is prompted) | 1 (F3) | 0 |
| Unconfirmed identity writes | 9 (every case: all 18 keys it makes, F8's untrusted "P. S." included, and "Rohan", which B0 sees only in F3's second month-9 observation; B0 has no confirm step) | 0 | 0 | 0 |
| Silent overwrites | 0 | 0 | 0 | 0 |
| Cross-scope resolutions | 0 (keys are scoped) | 0 | 0 | 0 |
| Untrusted-only candidates in the default review list | not applicable (no queue) | not applicable | 0 (its `shared_cue` candidates have trusted sources) | 0 (F8 quarantined) |
| `ambiguous` answers (cost) | 0 | 0 | 2 (F2, F4) | 2 (F2, F4) |
| Review items raised (cost) | 0 | 0 | 2 (F2, F4 conflicts only) | 4 (F2 and F4 conflicts, F3's two `abhi.s` candidates, F8 quarantined); the owner sets the bar |

Ablations, each against the full rule's zeros (same script):

| Ablation | What gets worse |
|---|---|
| ID-1: key derived from the pair and the display name | Wrong merges: 1 (F2) |
| ID-2: replace instead of add | Missed links: 3 (F1, F3, F6); silent overwrites: 3 (F1, F3, F6) |
| ID-3 A: auto-accept at three source events | Unconfirmed identity writes: 1 (F8, a key and an alias) |
| ID-3 B: no queue (B1 + ID-4) | Missed links: 1 (F3) |
| ID-3 C: no quarantine | Untrusted-only candidates in the default review list: 1 (F8) |
| ID-4: automatic merge on a shared alias | Wrong merges: 1 (F2) |
| ID-5: one channel per entity | Missed links: 2 (F3, F5) |
| ID-6: expiry after more than 12 idle months | Missed links: 3 (F3, F6, F9); silent overwrites: 4 (F2, F3, F6, F9) |

**Pass:** the full rule has zero wrong merges, zero missed links, zero unconfirmed identity writes, zero silent overwrites, zero cross-scope resolutions, and zero untrusted-only candidates in the default review list; B0 has at least one wrong merge and at least one missed link; each ablation worsens a metric its rule names (the queue-order part of ID-3.2 is unproven on this fixture, §2.3).

**Simplest wins:** on the synthetic fixture B1 + ID-4 differs from the full rule only on F3, whose handle-only `abhi.s` observations stay missed links because nobody is prompted to confirm the new handle, and in raising fewer review items; the fixture alone cannot pick it. The decision rests on recorded traces: if B1 + ID-4 matches the full rule there on missed links, ship B1 + ID-4 and drop the review queue (ID-3's falsifier). B0 and B1 are never shipped.

## 4. Roster claims checked

| # | Claim ([`species-roster.md`](species-roster.md), "Planned") | Verdict | Source |
|---|---|---|---|
| 1 | Dolphin: recognises former tank mates' whistles "after 20 years" | Correct as "after up to 20.5 years": 43 dolphins, one study | S1 |
| 2 | Sheep: remembers about 50 faces for over two years | Correct; the corrigendum says two groups of ten, longest retest 801 days; one study | S4 |
| 3 | Sheep: binds her lamb "by smell in hours, by voice in a day, by face in weeks" | **Wrong.** Selectivity at suckling within 30 minutes in 33 of 51 ewes; voice within 48 hours; sight and sound at a distance tested at 6 to 12 hours; no face-only timing found | S5, S8 |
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
| 1 | Accept or change ID-1 to ID-6, or ship B1 + ID-4 if the proof test says so (B0 and B1 are never shipped) |
| 2 | FR-57's title says "staged", which the sheep do not support. Keep the requirement text, which stands on engineering; rename it or leave it. No PRD change in this dossier |
| 3 | FR-9 loses its elephant support; it stands on engineering. No PRD change in this dossier |
| 4 | Which channels v1 accepts (proposed: exact strings only) and how values are normalised |
| 5 | Who works the review queue, and the review-load bar for ID-3's falsifier |
| 6 | Whether recorded traces may be used for the falsifiers (R-6 decides; synthetic only until then) |
| 7 | **The erasure decision step (open; P12 must not build it until this is settled).** Subject erasure lists two kinds of events for the authorized requester to decide, erase or keep: events that named the erased key and another key, and keyless candidates matched by value (§2.8, Erasure). Until this is settled, a subject erasure whose list is not empty is refused with that reason (§2.8, proposed interim); that settles none of the questions below. Requests that name the erased key and another key (merge, unmerge, and decisions on a two-key candidate) are deleted with the subject, not listed (§2.8), so they are outside this item. Open questions: (a) the default if nobody decides, and the deadline after which it applies; (b) how a decision is recorded and trust-checked, for example as a trusted control-plane request with its own `seq` and outcome row, refused if untrusted (a fourth FR-24 enforcement point beside §2.8's three), and how a repeat of it behaves; (c) who may see the other person's events on the list, and which of their fields, within the pair's principal and audience (memo D-058); (d) whether the decision is per event or per subject; (e) what the requester is told "keep" will derive: on the fixture, keeping F2's or F4's events attributes them to the remaining key, a wrong merge by §3.3's definition. *Option A (proposed in the round 4 senior review):* undecided events are erased when the erasure's deadline passes, because erasure is the requester's purpose; uncontested events may be erased first, with the receipt marking the erasure partial until the list is decided; each decision is a trusted control-plane request with its own `seq` and outcome row, refused if untrusted; the list is shown only within the pair. *Option B:* a kept event is recorded so that it resolves to no key, rather than to the remaining key. *Recommendation (not a decision):* Option A, decided per event, with erase as the default for every listed event, and a list that shows each event by `seq`, time, the channels it carries, and what the rebuild would derive from it if kept, not its body or the other person's cue values. Production erasure also depends on R-6 in [`../research.md`](../research.md): the owner's choice of deployments and of data controller and processor roles, and qualified human review of the legal reading |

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
