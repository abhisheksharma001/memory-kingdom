# Species roster

Status: 2026-11-09; identity rows (P12) moved out of "Planned" on 2026-11-14 by the R-10 dossier [`identity.md`](identity.md), whose claims were checked live that day. Since then a species can sit in more than one table when one claim about it holds and another failed a check. Every species or brain system named in the research (waves 1–7 and the dossiers in this folder) with a verdict for each claim. The owner's principle, the same day: for each job the engine does, use the species whose brain does that job best, wherever the engine needs that job. The rule from [`README.md`](README.md) still decides: FAUNA copies what the mechanism computes, never neurons, and a mechanism stays only if it beats a simpler baseline in a test.

Verdicts:

- **Used:** a main or second rule in a dossier, with a proof test before it is built.
- **Planned:** it has a FAUNA job in a planned PRD, but no dossier has checked it yet. Claims are as the waves recorded them unless marked "checked".
- **Shapes a rule:** it supports a rule another species already provides; no mechanism of its own.
- **Kept off or later:** its job is one the PRD keeps off for now, or that has no consumer need yet.
- **Weakened or rejected:** a claim failed when checked.

## Used

| Species | Best ability | FAUNA rule | Stage, PRD | Evidence |
|---|---|---|---|---|
| Sea slug (*Aplysia*); nematode worms; mammals | A harmless repeat gets a smaller response; a shock resets it | A repeat in the same scope adds a "seen N times" counter; a verified bad outcome resets the counters and stores a risk record | A, P02 | Main rule, replicated ([write gate](write-gate-and-revision.md) A1) |
| Rat; human chemotherapy patients | One bad meal gives lasting avoidance, and the blame goes to the new food | A verified bad outcome writes a risk record at once; the novel cause ranks first | A, P02 | Second rule (A2) |
| Rat, human, many species | "Unlearning" adds a new memory tied to its context; the old one stays | Revisions add versions; the context decides which applies | B, P04 | Main rule (B2) |
| Crab, human | A memory opens for change only when recall meets a mismatch | Only a sourced contradiction opens a revision; re-reading changes nothing | B, P04 | Part of the main rule (B3) |
| Human | Remembers where a memory came from; confidence at first report predicts accuracy | Each version keeps its source; first-report confidence never changes | B, P04 | Second rule (B4) |
| Human and rodent | Fast episodes, slow general knowledge, promoted only if it predicts new cases | A fact is promoted only when trusted episodes agree and predict held-out ones | C, P05 | Main rule ([retention](retention-and-forgetting.md) C1 and C3; one mouse study) |
| Rat | A fact that fits a known schema consolidates fast | Fast path for declared schemas, switchable | C, P05 | Second rule; one unreplicated study (C2) |
| Human memory statistics; fruit fly | Forget by how likely a memory is to be needed; forgetting is active and differs by memory type | Accessibility from real use, with a rate per memory class; dormant is not erased | D, P06 | Main rule (D1 and D3) |
| Western scrub jay | Learns how fast each food spoils | A "stale, re-observe" flag, separate from forgetting; the expiry logic for reminders | D, P06; G, P01 | Second rule, one lab group (D2); [reminders](prospective-memory.md) D6 addendum |
| Ground squirrel; mouse | Sheds over half its brain connections in hibernation, keeps the well-linked core, regrows | Under budget pressure, drop rebuildable index entries, never pinned or well-linked ones, never source events | D, P06 | Second rule, mixed evidence |
| Human, rat | The hippocampus keeps small keys that point to content stored elsewhere; a quick "do I know this?" check; rare cues beat common ones | A short index under a byte budget; full text by id; "not covered" instead of padding | E, P07 | Main rule ([retrieval](retrieval-and-places.md) E-a, E-b, E-c) |
| Human | Places joined by paths, with no global coordinates | Places joined only by verified actions | F, P09 | Main rule (F-a, VR studies) |
| Rat; desert ant | Trusts a landmark as much as it has proved stable; a practised route becomes a habit, with the map kept as fallback | Landmark trust by stability; a route verified N times is proposed in one step | F, P09 | Second rule (F-b, F-c) |
| Human | The cue in front of you brings the plan back to mind; finished plans need an explicit "done" | Word index; explicit states; zero repeat fires | G, P01 | Main rule (M1–M6) |
| Human | Unfinished commitments keep surfacing until closed | An expired reminder is shown once until acknowledged | G, P01 | D6 addendum, medium confidence |
| Bottlenose dolphin | Responds to former companions' whistles over unfamiliar ones after up to 20.5 years apart (43 dolphins, one study, Bruck 2013); in a separate study, synthetic whistles with the caller's voice features removed still carried identity (14 dolphins, Janik 2006); whistles can change over time | A random stable key; names and other cues are aliases, never the key | I, P12 | Main rule ([identity](identity.md) ID-1), checked |
| Domestic chick; sheep | Learns a second object or lamb and keeps the first (chicks: one study, about 10 animals; ewes: 23 of 24) | Add aliases, never replace them; the first is not privileged | I, P12 | Main rule (ID-2), checked |
| Paper wasp | A wasp with altered markings draws more aggression than painted controls, and it fades as the new markings become familiar (one study) | A new or mismatched cue goes to review; never a silent overwrite, never a permanent reject | I, P12 | Second rule (ID-3), analogy only, checked |
| Sheep; Antarctic fur seal; African elephant | Recognise by several cues: ewes still recognise their lamb without smell; fur seal pups by several voice features (29 pups); elephants by urine (up to 17 relatives) | Several cue channels per entity; a match only proposes, never discloses | I, P12 | Second rule (ID-5), checked |
| Chimpanzee and bonobo; dolphin; sheep; northern fur seal | Tell former companions from strangers after long gaps: apes with no significant effect of time apart up to 9.5 years (26 or 27 captive apes, one site drives it), one bonobo after 26 years; sheep faces over 2 years (20 sheep, 801 days); fur seal mothers and offspring at least 4 years | Silence never retires a key or an alias | I, P12 | Second rule (ID-6), checked |

**Science audit 2026-11-15** ([`../audits/2026-11-15-science-audit.md`](../audits/2026-11-15-science-audit.md), sources read live that day):

- *Rat; human chemotherapy patients:* the rat novelty effect stands. In humans the evidence is mixed: a 1990 study of 63 patients found familiar foods were not less likely to become aversion targets, and chemotherapy aversions were "of short duration". The human part supports one-shot aversion, not novelty-first blame.
- *Human and rodent (consolidation):* the "one mouse study" shows patterns extracted over 30 days; it does not test the "only if it predicts" gate, which is theory only.
- *Western scrub jay:* "one lab group" stands; the 2025 paper from that group is a weaker reconfirmation than the waves said (76 h delay, one significant measure).
- *Bottlenose dolphin, chicks and ewes:* the three identity numbers (43 dolphins up to 20.5 years; 9 of 14 dolphins with voice-free whistles; 23 of 24 ewes) were re-read live and match.

## Planned

| Species | Best ability (as recorded) | FAUNA job | PRD |
|---|---|---|---|
| Zebra finch | Memorises a tutor's song, then practises against that fixed template | A procedure is promoted only after repeated verified success against a reference (FR-13) | P05 |
| Honeybee | Remembers when and where food is available (checked, wave 7) | Availability windows on places (FR-61, candidate) | P09 |

P12's dossier is [`identity.md`](identity.md) ([R-10](../research.md#r-10--how-do-animals-keep-identities-and-relationships-for-years-and-what-should-faunas-identity-store-copy)); its identity species now sit in the other tables. P12 itself is not written yet.

## Shapes a rule

| Species | Best ability | Effect on FAUNA |
|---|---|---|
| American crow | Learns dangerous faces directly and from others; first-hand learning is more precise (checked, wave 7) | Keep first-hand and second-hand evidence apart; a shared warning stays unverified (FR-40, which no PRD covers yet) |
| Vervet and green monkeys | One exposure tags a new danger; alarm calls name the predator | One-shot tagging is already the rat rule; typed shared alerts belong to shared memory, kept off |
| Cuttlefish | Remembers what, where, and when while foraging (checked, wave 7) | Supports the episode shape in P03; no module of its own |
| Clark's nutcracker; mountain chickadee | Recover thousands of caches; the memory region grows with demand | Scale evidence only |
| Fruit fly (odour learning) | Links an odour to an outcome | Covered by the association rules above |
| Northern elephant seal | Males identify familiar rivals by call rhythm and timbre together (checked, abstract only; individual or category not verified) | Supports several cue channels (ID-5); "uses past contest outcomes" was not checked, so no rule links identity to contest history |
| House cat | Tells its own name from other words, and looks longer when a companion's name is paired with another cat's face (house cats, small samples); café cats do not single out their own name; surprised when the owner's voice comes from a new place (one study) | Shared cues are a merge risk: no automatic merge, and a shared cue returns `ambiguous` (ID-4). A cue in an unexpected place is candidate C2, not built |

## Kept off or later

| Species | Best ability | FAUNA job | Why not now |
|---|---|---|---|
| Ant colony | Shared trails that fade unless reused | Shared memory marks (FR-19) | PRD §0 rules out unrestricted shared memory; shared memory is off by default |
| Orca | Pod dialects learned from the mother | A shared, culturally updated identity table | Shared memory is off |
| Vampire bat | Shares food by remembered give-and-take | A ledger of how reliable each source is (FR-39) | Later shared memory |
| Meerkat | Teaches pups step by step, from dead to live scorpions | Staged practice (FR-58, play mode) | Later evaluation |
| Octopus | Its arms act on their own; skin chemistry stops self-grabbing | Many independent workers | NFR-10: no multi-worker design until demand is measured |
| Nematode (*C. elegans*) | Learns from bacterial RNA and passes avoidance to its offspring | Exporting and importing memory | No consumer needs it; no PRD |
| Planaria | Relearns faster after regrowing its head | Memory-only checkpoints (FR-20) | Later |
| Slime mold | Tubes thicken with use; habituates to each substance separately | Route strength | The rat and ant habit rule already covers practised routes |
| Baboon | Infers rank between pairs never seen fighting | Inferring relations nobody observed | FAUNA never invents facts; P09 chains only verified edges |
| Horse | Remembers a person's anger for hours | Emotional history per entity | No consumer need; affect weighting has no source |
| Chimpanzee, bonobo, orangutan, scrub jay (planning) | Save a tool or food for a future need | Prefetching for future needs (FR-18) | Later; whether this is planning is disputed |
| Pacific salmon | Returns to the stream whose odour it learned young (coho; pink salmon in a Y-maze, 10 fish, one of two tests significant); the magnetic link is a correlation over years of data | Identity of a place, not of an individual | Weak relevance to identity; checked in [`identity.md`](identity.md) §1.2 |

## Weakened or rejected

| Species | Claim | What the check found | Effect |
|---|---|---|---|
| Street dog, wolf | Dogs navigate by maps and shortcuts | The key paper was about dogs learning which floor they are on; "96% shortcuts" could not be verified | Places rest on human VR and rat evidence |
| Honeybee (dance) | Dances are imprecise on purpose, which helps the colony | The tuned-error idea did not fit measured dances; the benefit came from a model | The compact pointer idea survives in index-first reads |
| Amygdala (human, rodent) | A "recency × relevance × surprise × affect" score | The formula has no source | Raising priority after encoding is a candidate (A4), not chosen |
| Human, rat (reconsolidation) | Recalling a memory lets it be rewritten in place | The famous 2010 human result failed a pre-registered replication | Rejected; it would also break FR-7 |
| Human (context recall) | Divers recall better where they learned | Numbers right, effect overstated: failed replication, meta-analytic d ≈ 0.28 | Not a rule |
| Domestic chick, rat pup, Pacific salmon (imprinting) | A first impression locks and gates when identity becomes durable (was the FAUNA job for FR-56) | Chicks keep the first object and learn a second; rat pup early fear learning was not permanent; windows reopen or shift under hormones | Rejected as a lock (0.85). FR-56 stands on engineering ([`identity.md`](identity.md) §1.2) |
| Sheep | Binds her lamb by smell in hours, by voice in a day, by face in weeks, so binding goes coarse first, fine later (was the support for FR-57) | Selectivity at suckling within 30 minutes in 33 of 51 ewes; voice within 48 hours; no face-only timing; channels run in parallel | Not a sequence. FR-57's text stands on engineering; its title is an owner decision ([`identity.md`](identity.md) §5) |
| African elephant | Rare droughts are remembered (was the support for FR-9) | Calf survival differed by clan and mother's age, but the authors could not say why; drought memory is their hypothesis | FR-9 stands on engineering, not elephants |
| Mexican free-tailed bat | A mother finds her own pup by voice among millions (was the support for identity at scale, NFR-13) | Nursing is selective along kinship lines, but 17% of sampled females nursed pups that could not be theirs: genetic exclusion, not a measured error rate; the voice studies were not checked | No identity rule rests on bats |
| Chimpanzee | Attends to former groupmates 26 years later | 26 years is one bonobo with kin; the group result holds to 9.5 years | Kept, corrected, in "Used" (ID-6) |

## No species

Erasure (stage H, P08). No animal deletes memories verifiably, so this is engineering and law.

## Keeping this list honest

A new species enters this file with a verdict when research names it. "Planned" moves to "Used" only through a dossier with a proof test and a falsifier, and to "Weakened or rejected" when a check fails. The 27 dated corrections in the wave files are the evidence for the last table.
