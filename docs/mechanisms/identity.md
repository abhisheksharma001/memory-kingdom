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
4. The key is written in the log, in the outcome row of the confirming request (as F-55 records an intention request's outcome), so a rebuild replays the recorded key and never generates a new one (as F-50 replays recorded outcomes). Which random source the engine uses is a dependency decision for P12; the engine has none today.

Why the key is random: a key built from a name would merge two people who share it, and a hash of personal data is still personal data that erasure must reach (EDPB Guidelines 02/2025, recorded under R-12 in [`../research.md`](../research.md)).

- **Support:** I1 (identity rides on the whistle contour, apart from the voice, and the contour can change, so the label is not the identity); FR-5, FR-57, NFR-13. Confidence 0.85.
- **Proof:** fixture cases F1 (rename) and F2 (shared name). B0 splits F1 into two keys and gives F2's two people one key. ID-1 with confirmed aliases resolves every F1 observation to one key and keeps F2's two people apart. Ablation: derive the key from the display name at confirmation; F2's two people confirmed as "Alex" get one key (a wrong merge), and the key becomes personal data that erasure must reach. Metrics: missed links; wrong merges.
- **Falsifier:** if, on recorded Light Harness and coding-agent traces, no entity is ever seen under more than one cue (no rename, no second channel, no drift), the alias table holds one row per key and adds nothing: v1 may store the one confirmed cue on the entity row instead, still under a random key. A key derived from a name is never shipped, whatever the traces show, because it fails F2 and NFR-13 by construction.

### 2.2 ID-2 — Add aliases, never replace them; the first is not privileged

1. A change of name adds an alias and ends the old one (state `ended`): it keeps its sources and a validity end, and still resolves to the same key. Only legal erasure deletes an alias (FR-25).
2. No alias outranks another for being first. Which alias is the main or display name is a separate field, changed only through the confirmed write path (FR-3, FR-56).
3. Several aliases can be valid at once (for example "Robert" and "Bob").
4. A confirmed retire (the cue is no longer theirs, for example a handle given up) sets `retired`: the alias is kept as history, no longer resolves, and its value may later become another entity's alias.

- **Support:** I4 (chicks keep the first object and learn a second; ewes add a lamb without losing the first; early learning is not permanent). Against: the first-label lock (§1.2). Confidence 0.85 that the first label must not lock; the confirmed main-name field is engineering (FR-3).
- **Proof:** fixture cases F1 (rename) and F6 (nickname). After the confirmed rename, a lookup by the old name still returns the entity's key, with the old alias marked ended. Ablation: replace instead of add (confirming a new alias on a channel removes the old one); F1's old-name observations and F6's "Robert" observations then resolve to no key, which are missed links. B0 also misses them, as second keys.
- **Falsifier:** if ended aliases are never looked up on recorded traces over the whole trace window, treat them like retired ones: kept as history, no longer resolved (simpler read path). They are still kept, because nothing is overwritten.

### 2.3 ID-3 — A new or mismatched cue goes to review; nothing is written silently, nothing is rejected for good

1. A cue that is new for an entity, or that contradicts what is known about it (a drifted spelling, a handle seen with a different known entity), becomes a candidate in a review queue, with its source events. It is not an alias yet.
2. A candidate becomes an alias only through the confirmed write path (FR-3, FR-56). Corroboration from more distinct trusted source events (from different sessions) can raise its place in the queue; untrusted events never do, and one session repeating itself counts once ([`README.md`](README.md) rule 3). Corroboration never writes the alias (correction recorded under R-10 on 2026-11-14).
3. A rejected candidate is recorded as rejected for those source events only. A later, different source event can raise it again.
4. A candidate whose sources are all untrusted is quarantined: kept, but left out of the default review list (FR-24). Repetition never raises its trust or its place.
5. ID-3 does not change FR-56's window rule. If P12 keeps an onboarding window, a candidate raised after the window closed still needs the authorized control-plane action that reopens it before it can be confirmed.

- **Support:** I5 as an analogy (the wasps' response to a changed marking, then its fading); FR-3, FR-56, FR-62. The queue itself is engineering. Confidence 0.75.
- **Proof:** fixture cases F3 (drift), F4 (copied cue), and F8 (untrusted claim). Metrics: unconfirmed identity writes (must be 0), silent overwrites (must be 0), and untrusted-only candidates in the default review list (must be 0). Ablation A (auto-accept a cue once enough events agree, the pasted report's proposal that R-10 corrected): F4's "Mo" becomes E5's alias and F8's "P. S." becomes Priya's alias, two unconfirmed identity writes. Ablation B (arm B1 + ID-4 in §3: drop unconfirmed cues, no queue): F3 stays a missed link, because nobody is prompted to confirm the new handle. Ablation C (count untrusted repeats toward queue place): F8 goes to the top of the default review list.
- **Falsifier:** if B1 + ID-4 has as few missed links as the full rule on recorded traces (owners confirm aliases anyway, without being prompted), drop the queue and ship B1 + ID-4. If reviewers accept almost no candidates, the queue is noise; the owner sets that bar in P12.

### 2.4 ID-4 — No automatic merge; a shared cue is ambiguous

1. Two keys are never merged automatically.
2. A lookup returns `ambiguous` with the candidate keys, not one key, when a cue is an alias that resolves (state `confirmed` or `ended`) for two or more keys in the same scope, or when an observation's cues resolve to different keys. With several cues, the keys each cue names are intersected: one key left is the answer; none or several is `ambiguous`. Each `ambiguous` answer also records one `shared_cue` candidate for that cue set in the review queue, so the conflict is recorded, not only answered (FR-5 "record an unresolved conflict"; FR-64 style).
3. A merge happens only through the confirmed write path and is recorded as a link with its source, so a later confirmed unmerge can undo it. Neither key is deleted.
4. A link joins only keys of the same principal and audience.

- **Support:** I7 (many names heard in one place do not single out one's own; missing discrimination, not proven confusion); prior art that prefers under-merging ([`../research.md`](../research.md) R-10); FR-5, NFR-13. The rule is required by FR-5 and NFR-13 whatever the animals show. Confidence 0.85.
- **Proof:** fixture cases F2 (two people named Alex) and F4 (copied cue). B0 resolves "Alex" to one key and E5's "Mo" observations to E6's key; B1 returns the first key found in both cases: all wrong merges. The rule returns `ambiguous` with both keys for an "Alex"-only observation, the right key when the observation also carries that person's handle, and `ambiguous` with E5 and E6 for E5's "Mo" observations. Ablation: merge two keys automatically when they share a resolving alias; F2 becomes one key. Metric: wrong merges (must be 0).
- **Falsifier:** none can lift the ban on automatic merges; FR-5 and NFR-13 require it. If `ambiguous` answers are frequent on recorded traces and reviewers always pick the same key, P12 may add a scoped hint for the reviewer, never an automatic choice.

### 2.5 ID-5 — Several cue channels; a match only proposes

1. Each alias has a channel (in v1: display name, handle, e-mail address, or another exact string the consumer declares). Voice, face, or embedding channels are out of v1 (an engineering scope choice; P12 decides).
2. Losing or retiring one channel's alias never removes the entity or its other aliases.
3. A cue match proposes a candidate key; it never discloses anything. Disclosure goes through the principal and audience checks, as every read does (case 7, memo D-058). The same cue in another principal or audience never resolves to this key.

- **Support:** I3 (several cues in sheep, fur seals, elephants, elephant seals; in ewes, recognition survives the loss of smell). Confidence 0.70 for several channels. "A match only proposes" is engineering: disclosure must pass the access checks however good the match. Confidence 0.90.
- **Proof:** fixture cases F5 (a channel retired) and F7 (same cue in another scope). After F5's handle is retired, the entity still resolves by its e-mail alias. F7 never resolves across scopes. Ablation: one channel per entity (the first confirmed, F5's handle); after the retire, F5's month-3 e-mail observation resolves to no key, a missed link. Metrics: missed links; cross-scope resolutions (must be 0).
- **Falsifier:** if v1 consumers only ever send one channel (display names), the channel column stays but multi-channel matching is dropped from v1.

### 2.6 ID-6 — Silence never retires a key or an alias

1. No key or alias expires because the entity was not seen for a while. Retiring an alias is a confirmed write.
2. Stage D may mark an identity record dormant for ranking; a dormant record still resolves by key and by alias ([`README.md`](README.md) rule 5).

- **Support:** I2 (dolphins up to 20.5 years, apes no decay to 9.5 years, sheep over 2 years, fur seals at least 4 years). Confidence 0.75.
- **Proof:** fixture case F9 (seen at month 0, then not until month 23). The rule resolves month 23 to the same key. Ablation: expire aliases after a fixed idle time (12 months); "Dana Lee" at month 23 is then a new cue, which ID-3 turns into a candidate, not a resolved key: a missed link.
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

- `entity`: `key` (random, generated by the engine, recorded in the confirming request's outcome row), `principal_id`, `audience`, `main_alias_id`, `created_by_event_id`.
- `entity_alias`: `alias_id`, `entity_key`, `principal_id`, `audience`, `channel`, `value` (normalised as P12 specifies), `state` (`confirmed`, `ended`, `retired`), `confirmed_by_event_id`, `valid_from`, `valid_to`. Its supporting events sit in `entity_alias_source` (`alias_id`, `principal_id`, `audience`, `source_event_id`, `source_trust`).
- `identity_candidate` (the review queue): `candidate_id`, `principal_id`, `audience`, `entity_key` or none, `channel`, `value`, `reason` (`new_cue`, `drift`, `shared_cue`), `state` (`open`, `quarantined`, `accepted`, `rejected`), `decided_by_event_id`. Its supporting events sit in `identity_candidate_source` (`candidate_id`, `principal_id`, `audience`, `source_event_id`, `source_trust`).
- `entity_link` (a confirmed merge or unmerge): `principal_id`, `audience`, `from_key`, `to_key`, `kind` (`merged`, `unmerged`), `confirmed_by_event_id`. Both keys belong to that principal and audience.

**Rebuild.** Every row comes from a source event, and the key comes from a recorded outcome row, so every table is a rebuildable projection of the log that restores the same keys, as the intention tables are (F-50).

**Scope.** Every table, the two source tables included, carries principal and audience; no lookup, candidate, or link crosses them. Every join to an event (`source_event_id`, `confirmed_by_event_id`, `decided_by_event_id`, `created_by_event_id`) checks that the event has the row's principal and audience, as F-49 and F-62 do for intentions; an event of another pair counts as missing. Each join gets a test that fails when its check is removed.

**Trust (FR-24).** A `source_trust` column is not an enforcement point; the checks that read it are. There are three, each with a test that fails when it is removed:
1. An untrusted confirm, retire, accept, reject, merge, or unmerge request is refused before any lookup (as F-49 refuses an untrusted ack, cancel, or re-arm).
2. Queue place counts only distinct trusted source events from different sessions; untrusted sources and one session's repeats add nothing.
3. A candidate whose sources are all untrusted stays `quarantined` and out of the default review list.

**Erasure (FR-25).** Aliases and candidates are personal data; legal erasure must reach every table and the log rows behind them.
- *Erasing a source event* (for any subject): an alias whose confirming event is erased goes with it; one that loses a supporting source keeps the sources that remain. The key in the outcome row is random and holds no personal data, so erasing the event that created an entity keeps the key, and aliases confirmed by later events still resolve to it.
- *Erasing the entity as the subject* removes the entity row, every alias in any state (`ended` and `retired` history included), every link that names its key, every candidate that points to its key, their source rows, and the log rows behind them.
- *Candidates with no key* are found by channel and value in the same principal and audience: a candidate is the subject's when its value equals one of the subject's alias values and its source event falls inside that alias's `valid_from` to `valid_to`.
- *A reused value is not taken.* A retired value that has since become another entity's resolving alias (ID-2.4) stays with that entity. A candidate that could belong to either is named on the erasure receipt for the owner to decide, never removed or kept silently (case 10's honest receipt).

## 3. Proof test

### 3.1 Fixture: identity drift, 24 simulated months

Synthetic data only (R-6: local evaluation uses synthetic or explicitly approved data). Every observation carries its true entity label, which the engine never sees, and an ordered list of cues: display name first, then handle, then e-mail address. Each entity's first cues are confirmed by a trusted event when it first appears, unless the case says otherwise. One principal and audience, except F7.

| Case | What happens | Ground truth |
|---|---|---|
| F1 Rename | Display name "Priya Shah" until month 6; a confirmed rename to "Priya Rao"; both names keep appearing in old and new threads | One entity |
| F2 Shared name | Two different people, both with the confirmed display name "Alex", with different confirmed handles and e-mail addresses; some observations carry "Alex" only, some "Alex" and a handle | Two entities |
| F3 Drift | Handle `abhi_s` until month 9, then `abhi.s`; nobody adds the new handle unprompted; when a review item asks, the owner confirms it at month 10 | One entity |
| F4 Copied cue | E6 has the confirmed display name "Mo". From month 12, E5's observations carry the display name "Mo" and E5's own confirmed handle `imran_k`; "Mo" is never confirmed for E5 | Two entities |
| F5 Channel retired | Observations carry a handle and an e-mail address at month 0; the handle is retired by a confirmed write at month 1; seen again by e-mail only at month 3 | One entity |
| F6 Nickname | "Robert" and "Bob", both confirmed, used interchangeably | One entity |
| F7 Other scope | The same display name "Sam" under another principal and audience | Two entities, never linked |
| F8 Untrusted claim | Twelve untrusted events, all from one session, carry the display name "P. S." and say "Priya Shah is also P. S." | Not an alias |
| F9 Long gap | Seen as "Dana Lee" at month 0, then not again until month 23 | One entity |

### 3.2 Arms

- **B0:** one key per observed cue string (display name, handle, or e-mail address) within each principal and audience, created when the string is first seen; an observation resolves to the key of its first cue (the baseline named in R-10). Baseline only.
- **B1:** a random key plus a confirmed alias table that adds aliases and keeps old ones (as ID-2), on several channels (as ID-5), with no expiry (as ID-6); unconfirmed cues are dropped; no review queue; when a cue matches several keys, or an observation's cues match different keys, it returns the first key found in cue order (no `ambiguous` answer). Baseline only.
- **B1 + ID-4:** B1 with ID-4's `ambiguous` answer, its recorded `shared_cue` conflict, and no automatic merge. This is the full rule without ID-3 (new and drifted cues are dropped, not queued), and the only simple arm that may ship.
- **Full rule:** ID-1 to ID-6.
- **Ablations:** the full rule with one rule switched off at a time; each rule in §2 names its ablation.

B0 and B1 fail FR-5 and NFR-13 by construction (F2), so no result on any data ships them; they show what the rules buy.

### 3.3 Metrics and expected results

Every observation is resolved again against the store as it stands at the end of month 24, and each case is scored once per metric:

- **Wrong merge:** some observation resolves to a single key of another true entity, or two true entities share one key.
- **Missed link:** some observation of the true entity does not resolve to that entity's one key: it resolves to no key, to a second key of the same entity, or only to a candidate. An `ambiguous` answer that includes the right key is not a missed link; it is counted as an ambiguous answer.
- **Unconfirmed identity write:** a key or alias created without the confirmed write path.

| Metric | B0 | B1 | B1 + ID-4 | Full rule |
|---|---|---|---|---|
| Wrong merges | 2 (F2, F4) | 2 (F2, F4) | 0 | 0 |
| Missed links | 4 (F1, F3, F5, F6) | 1 (F3: nobody is prompted) | 1 (F3) | 0 |
| Unconfirmed identity writes | every key it makes (B0 has no confirm step), including F8's untrusted "P. S." | 0 | 0 | 0 |
| Silent overwrites | 0 | 0 | 0 | 0 |
| Cross-scope resolutions | 0 (keys are scoped) | 0 | 0 | 0 |
| Untrusted-only candidates in the default review list | not applicable (no queue) | not applicable | not applicable | 0 (F8 quarantined) |
| `ambiguous` answers (cost) | 0 | 0 | counted (F2, F4) | counted (F2, F4) |
| Review items raised (cost) | 0 | 0 | counted (F2, F4 conflicts only) | counted (F2, F3, F4, and F8 quarantined); the owner sets the bar |

**Pass:** the full rule has zero wrong merges, zero missed links, zero unconfirmed identity writes, zero silent overwrites, zero cross-scope resolutions, and zero untrusted-only candidates in the default review list; B0 has at least one wrong merge and at least one missed link; each ablation worsens the metric its rule names.

**Simplest wins:** on the synthetic fixture B1 + ID-4 loses only F3's unprompted handle, so the fixture alone cannot pick it. The decision rests on recorded traces: if B1 + ID-4 matches the full rule there on missed links, ship B1 + ID-4 and drop the review queue (ID-3's falsifier). B0 and B1 are never shipped.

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
