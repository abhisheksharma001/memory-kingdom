# Species roster

Status: 2026-11-09. Every species or brain system named in the research (waves 1–7 and the four dossiers in this folder) with one verdict each. The owner's principle, the same day: for each job the engine does, use the species whose brain does that job best, wherever the engine needs that job. The rule from [`README.md`](README.md) still decides: FAUNA copies what the mechanism computes, never neurons, and a mechanism stays only if it beats a simpler baseline in a test.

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

## Planned

| Species | Best ability (as recorded) | FAUNA job | PRD |
|---|---|---|---|
| African elephant | Matriarchs keep decades of social memory; older matriarchs tell threats apart better; rare droughts are remembered | Long-lived entity records; the rare-event archive (FR-9) | P12; P02 |
| Dolphin | Recognises former tank mates' whistles after 20 years | A stable identity key, kept apart from features that change (NFR-13) | P12 |
| Sheep | Remembers about 50 faces for over two years; a ewe binds her lamb by smell in hours, by voice in a day, by face in weeks | Staged binding: coarse and fast first, fine later (FR-57) | P12 |
| Chimpanzee | Attends to photos of former groupmates 26 years later | Identity after long gaps | P12 |
| Northern elephant seal | Recognises rivals' calls and uses past contest outcomes (checked, wave 7) | Link an identity record to its own history, never to a global score | P12 |
| Paper wasp | Learns faces and stays flexible, with no early window (checked, wave 7) | Recognition features keep updating; durable preferences need confirmation (FR-62) | P12 |
| Mexican free-tailed bat; fur seal | A mother finds her own pup by voice among millions | Identity recognition at scale (NFR-13) | P12 |
| Cat | Recognises by scent, then voice, then sight; place is a common recall cue (thin sources) | Context cues for preferences | P12 |
| Pacific salmon; rat pups; domestic chicks | Early, gated "first impression" learning (imprinting) | Onboarding gates before identity or preferences become durable (FR-56) | P12 |
| Zebra finch | Memorises a tutor's song, then practises against that fixed template | A procedure is promoted only after repeated verified success against a reference (FR-13) | P05 |
| Honeybee | Remembers when and where food is available (checked, wave 7) | Availability windows on places (FR-61, candidate) | P09 |

P12 waits for its dossier, [R-10](../research.md#r-10--how-do-animals-keep-identities-and-relationships-for-years-and-what-should-faunas-identity-store-copy).

## Shapes a rule

| Species | Best ability | Effect on FAUNA |
|---|---|---|
| American crow | Learns dangerous faces directly and from others; first-hand learning is more precise (checked, wave 7) | Keep first-hand and second-hand evidence apart; a shared warning stays unverified (FR-40, which no PRD covers yet) |
| Vervet and green monkeys | One exposure tags a new danger; alarm calls name the predator | One-shot tagging is already the rat rule; typed shared alerts belong to shared memory, kept off |
| Cuttlefish | Remembers what, where, and when while foraging (checked, wave 7) | Supports the episode shape in P03; no module of its own |
| Clark's nutcracker; mountain chickadee | Recover thousands of caches; the memory region grows with demand | Scale evidence only |
| Fruit fly (odour learning) | Links an odour to an outcome | Covered by the association rules above |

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

## Weakened or rejected

| Species | Claim | What the check found | Effect |
|---|---|---|---|
| Street dog, wolf | Dogs navigate by maps and shortcuts | The key paper was about dogs learning which floor they are on; "96% shortcuts" could not be verified | Places rest on human VR and rat evidence |
| Honeybee (dance) | Dances are imprecise on purpose, which helps the colony | The tuned-error idea did not fit measured dances; the benefit came from a model | The compact pointer idea survives in index-first reads |
| Amygdala (human, rodent) | A "recency × relevance × surprise × affect" score | The formula has no source | Raising priority after encoding is a candidate (A4), not chosen |
| Human, rat (reconsolidation) | Recalling a memory lets it be rewritten in place | The famous 2010 human result failed a pre-registered replication | Rejected; it would also break FR-7 |
| Human (context recall) | Divers recall better where they learned | Numbers right, effect overstated: failed replication, meta-analytic d ≈ 0.28 | Not a rule |

## No species

Erasure (stage H, P08). No animal deletes memories verifiably, so this is engineering and law.

## Keeping this list honest

A new species enters this file with a verdict when research names it. "Planned" moves to "Used" only through a dossier with a proof test and a falsifier, and to "Weakened or rejected" when a check fails. The 27 dated corrections in the wave files are the evidence for the last table.
