# Wave 7 — Supplied Species Report Reconciliation

Checked 2026-11-06. Scope: targeted verification of the supplied species table against existing FAUNA research and accessible primary/review sources. This is not an exhaustive systematic review. The supplied table had source-domain labels but no exact URLs, so claims were independently traced where they might change the design.

Biological findings below support engineering analogies only. They do not prove conscious recollection in animals, literal neural emulation, or software benefit.

## 1. What the report changes

| Supplied evidence | Current FAUNA coverage | Decision |
|---|---|---|
| Humans; scrub-jays; rats/mice; elephants | Episodic context, WWW/perishability, spatial/risk learning, long-lived social/rare-event memory already covered | No new subsystem |
| Mountain chickadees and Clark's nutcrackers | Large-scale cache/site recovery already covered in Wave 1 | No new subsystem |
| Dolphins; chimpanzees/bonobos | Durable identity and long-separated companion recognition already covered in Waves 1b/6 | No new subsystem |
| Cuttlefish | New cephalopod convergence for what/where/when foraging memory | Strengthens E evidence; no new store |
| Fruit flies | Odor–outcome associations are another associative-learning example | Existing valence/association design covers it |
| Paper wasps | Individual face learning is specialized and can remain plastic rather than tied to an early sensitive period | Proposed FR-62 |
| Aplysia | Habituation and sensitization provide a clear nonassociative asymmetric-response model | Proposed FR-60 |
| American crows | Direct and social danger learning differ in discrimination precision | Strengthen existing FR-38..40 trust policy |
| Pacific salmon | Early odor learning supports imprinting and stable home-context cues | Existing onboarding/imprinting design covers it |
| Honeybees | Time-and-place foraging adds temporal availability to environmental memory | Proposed FR-61 |
| Northern elephant seals | Individual acoustic signatures plus prior contest outcomes modulate later responses | Strengthens ID+AR linkage; no new store |

A 2025 cuttlefish-behavior simulation may be useful as a computational model, but it is not independent biological evidence of cuttlefish memory. Likewise, a recent citation is not automatically stronger evidence than the original controlled study.

## 2. Proposed requirement deltas

These are candidates for later implementation steps, not claims about existing MVP behavior.

### FR-60 — Habituation/sensitization-aware write gate

**Evidence:** Byrne's review defines nonassociative habituation as gradual response reduction after repeated weak/moderate stimulation and distinguishes sensitization; Aplysia work shows multiple timescales and mechanisms rather than one undifferentiated memory score.

**Engineering delta:**

- Repeated benign events with the same scoped signature reduce duplicate projection creation and novelty/salience, while the append-only source traces remain available.
- A verified high-consequence event can create or reinforce a context-scoped AR record immediately. Sensitization changes review/retrieval priority, never OS permission.
- Habituation must not suppress risk warnings, erase source traces, or turn an unfamiliar event into a familiar one across another principal, application, account, or environment version.
- Untrusted claims of danger remain quarantined; they cannot self-promote to verified AR records.

**Acceptance candidate:** WHEN the same benign synthetic event repeats in one scope THEN duplicate projections and salience SHALL decrease without deleting traces; WHEN the event signature crosses a principal or environment boundary THEN habituation SHALL not carry over; WHEN an untrusted danger claim repeats THEN its trust and authorization effects SHALL remain unchanged.

### FR-61 — Temporal availability attached to places

**Evidence:** honeybee time-memory research links recurring resource availability with time and place. This differs from generic recency decay: the expected availability itself depends on time context.

**Engineering delta:**

- Later SP `PlaceRecord` profiles may carry observed availability windows, timezone, valid-from/to times, and provenance. These are learned observations, not guarantees.
- IN intentions may reference a place plus time window, but firing still produces only a notification or proposal.
- Route retrieval must distinguish `currently plausible`, `outside learned availability`, and `unknown`; it must reobserve before action.

**Acceptance candidate:** WHEN a fixture place has a learned availability window THEN retrieval SHALL report its temporal state and timezone without executing a route; WHEN current time or environment differs from the learned context THEN the system SHALL require fresh observation rather than claim availability.

### FR-62 — Plasticity depends on memory class

**Evidence:** a 2024 Polistes fuscatus experiment found social experience improved individual face learning, but early timing did not produce a stronger effect than later experience. This cautions against applying one sensitive-period rule to every kind of learning.

**Engineering delta:**

- Keep stable entity keys separate from mutable recognition features.
- Operational application/window/place recognition may update continuously with provenance and lineage; do not lock it to an onboarding window.
- Durable user preferences, authority policy, and identity confirmations still require the existing explicit/confirmed write path. Operational plasticity cannot change them.

**Acceptance candidate:** WHEN an application's mutable recognition features change THEN the SP/ID projection SHALL create a new valid version with lineage while preserving scope; WHEN the same observation attempts to change a durable preference or permission THEN the system SHALL reject that implicit change.

## 3. Existing policy strengthened, not expanded

- **Crows:** direct experience produced finer discrimination than social learning in the cited study. Keep direct and socially transmitted evidence distinct; social risk memories remain unverified priors under FR-40. Do not convert shared warnings into authority.
- **Elephant seals:** prior experience links individual identity and relative dominance/outcome. FAUNA can link ID records to scoped AR/E evidence, but must not infer a universal risk score from one relationship.
- **Cuttlefish:** convergent WWW evidence supports the existing E shape. No cuttlefish-specific module is justified.

## 4. Evidence trail and limits

| Claim | Source and check | Assessment |
|---|---|---|
| Episodic-like memory across birds and cephalopods has similarities, differences, and gaps | Davies and Clayton, 2024, [full review](https://pmc.ncbi.nlm.nih.gov/articles/PMC11449162/) | Verified as review conclusion; evidence explicitly mixed, so avoid human-equivalence claims |
| Cuttlefish integrate foraging what/where/when | Jozet-Alves et al., 2013, [indexed primary study](https://www.cell.com/current-biology/fulltext/S0960-9822(13)01262-1) | Supported by indexed abstract/search record; publisher extraction blocked; use with the 2024 review's limitations |
| Habituation and sensitization are distinct nonassociative learning forms | Byrne, 2015, [full review](https://pmc.ncbi.nlm.nih.gov/articles/PMC4448621/) | Verified for biological analogy; software salience policy remains unverified |
| Paper-wasp face learning lacks an early sensitive period in the tested paradigm | Collard et al., 2024, [primary abstract and significance](https://link.springer.com/article/10.1007/s00265-024-03527-7) | Supported for this paradigm/species; not a universal claim about all learning |
| Honeybees associate recurring feeding opportunities with time and place | Beer et al., 2024, [review](https://link.springer.com/article/10.1007/s00359-024-01691-9) | Verified as review conclusion; no biological timing constants copied |
| Crows learn dangerous faces directly and socially, with differing precision | Cornell et al., 2012, [full primary study](https://pmc.ncbi.nlm.nih.gov/articles/PMC3234554/) | Verified for study population; supports provenance separation, not automatic threat inference |
| Elephant seals learn rival acoustic signatures and use prior contest relationships | Casey et al., 2015, [full primary study](https://pmc.ncbi.nlm.nih.gov/articles/PMC4555858/) | Verified for study context; supports entity-linked history only |

No conflicting evidence was hidden: the 2024 episodic-like review explicitly reports mixed evidence; the wasp result limits broad sensitive-period generalization; blocked full-text sources are labelled instead of being described as fully read.

## 5. Execution impact

No new store, service, model, agent loop, or Light Harness S-01 expansion. FR-60..62 enter implementation only through later standalone steps after the core contract and no-memory baselines work. FAUNA F-01 remains the correction required before reusing MVP ranking code.
