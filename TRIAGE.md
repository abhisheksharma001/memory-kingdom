# Opportunity Triage — FAUNA Bio-Inspired Agent Memory Layer

Date: 2026-08-26
Method: [opportunity-triage](https://github.com/maxmcfadden88/opportunity-triage)
Subject: `~/Projects/fauna-memory` — PRD v1 + 5-wave research (Waves 1–5) for a bio-inspired memory layer for AI agents.
Original thesis: *"A bio-inspired composite memory system (perishability + entity indexing + authority weighting + governance) differentiates because nobody ships the whole stack."*

Provenance labels: **[audited]** filing/regulator · **[reported]** credible journalism citing sources · **[vendor-claimed]** self-reported marketing · **[estimated]** ours, method shown.

**Protocol-deviation disclosure:** this triage runs AFTER the PRD was written — the exact anti-pattern the skill warns about ("market sizing after the deck is built"). Mitigation: this document treats PRD §13/§14 claims as suspects, not assets, and demotes everything that fails the tests below. No document goes external until its checklist passes.

---

## Phase 0

### 1. Buyers counted, ceiling calculated

Actual rows, not TAM:

| Buyer segment | Count basis | Notes |
|---|---|---|
| Enterprises with agents in production | ~8.6% of enterprises truly in production, 79% report active deployments **[reported]** ([Gartner summary](https://singularity.kiwi/gartner-agentic-ai-40-percent-canceled-2027/)); ~100k+ enterprises >1k employees globally **[estimated]** | ~5k–15k orgs today |
| Of those, regulated industries (health/fintech/legal) with retention obligations | Healthcare breach cost avg $10.93M **[reported]**; HIPAA BAA tiers exist at Zep/Mem0 **[vendor-claimed]** | Highest willingness-to-pay |
| Agent-platform teams at AI-native startups (support copilots, AI SDRs) | 66% support orgs run agents 2026, 41% B2B teams have AI SDRs **[reported]** ([digitalapplied](https://www.digitalapplied.com/blog/ai-customer-support-statistics-2026-adoption-roi-data)) | Self-serve tier candidates |

Arithmetic out loud: 5k–15k production orgs × 20–40% need standalone governed memory **[estimated]** × $20k–60k/yr enterprise price (anchored: Mem0 self-serve tops at $249/mo **[vendor-claimed]**; enterprise multiples assumed) × 1–3% achievable share =
**Ceiling ≈ $8M–$30M ARR within reach; >$100M only if the category expands beyond the current buyer set.** Niche infra business, not automatically a venture-scale outcome. Discovering this in week one: done.

### 2. Does it already exist? Yes — largely

Wave 3 already operated near help-centre strength (architecture papers, pricing pages, benchmark dispute audits read — not homepages). What the protocol adds:

| Incumbent capability | Status | Source strength |
|---|---|---|
| Memory-as-API | Sold as API by Mem0/Supermemory/Zep — **commodity test triggered** | Pricing pages, read this project |
| Bi-temporal invalidation, graph memory | Shipped (Graphiti) | Architecture paper + docs — strongest available short of trial |
| Offline consolidation ("sleep-time compute") | Shipped (Letta arXiv:2504.13171; OpenAI Dreaming Jun 2026) | Papers + vendor announcements |
| Typed multi-store taxonomy | Shipped (MIRIX six stores) | Paper |
| Decay policy native | **Gap confirmed** — Mem0/Letta ship none natively **[reported]** ([Hindsight consolidation analysis](https://hindsight.vectorize.io/blog/2026/05/21/agent-memory-consolidation)) | Help-centre-equivalent |
| Deterministic GDPR erasure cascade w/ receipts | **Unverified gap** — argued from GDPR-inversion literature; NOT verified against incumbent changelogs this week | Below threshold — flagged, not asserted |
| Reproducible published evals | Gap confirmed by benchmark-integrity dispute **[reported]** | Strong |

**The dangerous sentence in our own PRD:** "nobody ships the composite." Composite-of-five is also the five-wedges tell. Demoted (see §4).

### 3. The single fatal fact

Question form: *Will enterprises run agent memory on dedicated third-party infrastructure, or will platform-native memory (OpenAI/Anthropic) + in-house pgvector absorb the need?*

**Status: UNANSWERED.** This is the fact the thesis dies without, and it was not answered before documents were written.

Evidence pointing each way:
- For dedicated infra: ChatGPT cross-chat memory unavailable in EU/EEA **[reported]**; Zep wins on SOC 2/HIPAA despite smallest war chest **[reported]**; "identity vacuum" — tenant isolation cannot be assumed downstream **[reported]**; 65% of agent failures attributed to context drift **[vendor-claimed]**.
- Against: Anthropic ships customer-controlled file-based memory tool **[reported]** — platform absorbing the governance objection; Mem0 growth 35M→186M calls/quarter **[vendor-claimed]** shows the API-commodity lane is crowded and fast.

Cheap test defined BEFORE further build (runs first): 10 interviews with agent-platform engineers at regulated orgs + help-centre audit of OpenAI/Anthropic memory docs for residency/erasure-receipt capabilities this week. Walk-away trigger in §Kill criteria.

### 4. Insight test

Original composite thesis — **fails**:
- Five-wedges tell triggered: PRD lists perishability + entity keys + authority weighting + governance + reproducible evals + 8-store taxonomy = six differentiators = none load-bearing. Sophisticated readers decode the hedge.
- "Bio-inspired" is narrative, not insight — nothing about it is falsifiable.

Surviving insight, one sentence:

> **Agent-memory quality is decided by the write path — consolidation, decay, invalidation, erasure — which every current product leaves implicit while competing on retrieval; therefore the winning product is a memory-lifecycle engine that makes the write path explicit, provable, and saleable.**

Five-criteria check:
1. World-claim, could be false — yes (retrieval might actually be the bottleneck; testable).
2. Surprising — knowledgeable builders argue "the vector index/reranker decides quality"; leaderboard spread suggests otherwise (LongMemEval spread driven by consolidation policy **[reported]**; uniform-decay removal collapses temporal generalization 5.7× **[reported]**).
3. Explains puzzles — why near-identical architectures score wildly differently; why pilots stall (stale facts + cost + no governance), matching Gartner's cancellation drivers.
4. Names ONE product — a lifecycle/forgetting engine with erasure receipts; the 8 stores, stigmergy, spatial map become consequences/roadmap, not the pitch.
5. Killable — see kill criteria.

Value proposition vs defensibility, separate:
- **Value prop:** pass enterprise procurement (residency, erasure receipts, audit trail); flat tokens-per-turn cuts cost drift; wrong-recall drops.
- **Defensibility (honest, weak-moderate):** no structural moat vs hyperscalers on tech. Structural conflict argument: platform vendors monetize retained data and are structurally reluctant to ship adversarially-auditable erasure receipts — the feature conflicts with their incentive. OSS core + accumulated eval corpus + certifications = execution moat only.

---

## Checklist

| Item | Status | Notes |
|---|---|---|
| Buyers counted, ceiling written | PASS | §Phase 0.1 |
| Top 3–5 competitors beyond homepages | PASS (mostly) | Papers/pricing/benchmarks read; free-trial step NOT executed — flagged **[blocked]** |
| Core capability available as API | CHECKED | Yes — commodity; wedge must be lifecycle+trust, not "a memory API" |
| Single fatal fact named AND answered | **OPEN** | §Phase 0.3 — interview + help-centre audit runs before any M1 spend |
| Insight in one sentence passing all five | PASS | Revised thesis; original failed |
| Exactly one wedge | PASS NOW | Wedge = provable forgetting / lifecycle engine. PRD §5 goals, §8 model, M4/M5 scope demoted to consequences |
| Defensibility ≠ value prop | PASS | Stated separately above |
| Numbers labelled | PASS | Throughout |
| Kill criteria written before work starts | PASS | Below |
| Manual version identified | PASS | Below |

## Kill criteria (written before further work)

1. ≥4 of 10 interviewees say platform-native memory covers their 12-month needs → kill the company frame; continue as OSS library only.
2. OpenAI or Anthropic ships residency + verifiable erasure receipts before M1 → wedge dies; re-triage from scratch, no same-session replacement thesis.
3. Like-for-like harness: lifecycle engine < +5 pts LongMemEval-S over best OSS baseline (Graphiti) → technical premise dead.
4. Realistic buyer pool < 500 orgs above $10k/yr → craft/open-source project, not a business (retro-site precedent applies).

## Manual version (before building)

Run the lifecycle BY HAND for 2–3 design partners: weekly human consolidation review over Graphiti/Mem0 exports, spreadsheet validity ledger, scripted erasure drill producing a manual "receipt." Proves willingness-to-pay for provable forgetting at ~zero build cost.

## Verdict

**CONDITIONAL GO — repositioned to one wedge; fatal-fact test gates all further build.**

Dead: *"bio-inspired composite stack differentiates"* (five-wedges tell; bio-framing = positioning).
Alive: the write-path insight, the Wave 3 evidence base (unusually strong — papers and pricing pages, not homepages), and the timing (EU AI Act Aug 2026; Gartner governance-driven cancellations). The biology survives as internal design rationale (Wave 4 mapping), never as the pitch.

---

# Triage Re-run #2 — 2026-08-26 (after deep-dive Waves 1b/2b/6)

**Protocol note:** the skill warns that re-running triage after generating more documents risks motivated reasoning. Discipline applied: only evidence-backed status changes listed; fatal-fact status reported exactly as-is; what WOULD have flipped the verdict is stated explicitly and was not achieved.

## What actually changed

**1. Existence check — one new confirmed gap (strongest "nobody does X" in the project).**
Prospective/intention memory is absent across all ten surveyed products: Mem0, Letta/MemGPT, Zep/Graphiti, LangMem, Cognee, MIRIX (six typed stores, none for intentions), A-MEM, Memobase, Supermemory, Honcho — plus consumer platforms (ChatGPT/Claude/Gemini memory = fact/profile stores, no commitment tracking). Source strength: architecture papers + docs read **[help-centre-equivalent]**; free-trial step still NOT executed, so claim stays below the external-release bar. Human-side evidence: 50–70% of everyday memory failures are failures-to-do ([Gilbert 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9971128/)) — the dominant real-world failure class has no AI-memory counterpart shipping.

**2. Insight v2 (one sentence, replaces v1):**
> *Agents fail mostly on the WRITE side of memory — missed commitments, stale facts, unverifiable erasure — while every vendor competes on the READ side (retrieval); FAUNA sells the write side as infrastructure, entering through intention-tracking, exiting through compliance-grade forgetting.*

Five-criteria recheck: world-claim (could be false: retrieval might dominate observed failures — measurable) · surprising (category obsessed with recall quality) · explains puzzles (demo-impress/user-churn gap; pilot stalls on staleness/cost) · names one product (write-path memory infra with intention layer as entry surface) · killable (criteria below).

**3. Wedge stress-test against the five-wedges tell — held at ONE.**
The new intention-layer finding tempts a second wedge. **Rejected as wedge** (API-commodity rule: a scheduler-plus-prompt pattern is copyable in days once shown). Adopted instead as the **beachhead entry feature inside the existing wedge**: intentions are pure lifecycle artifacts (dormant → fired → expired → cancelled; expiry IS forgetting of commitments). Wedge remains provable forgetting / lifecycle engine. Defensibility argument unchanged: platforms structurally reluctant to ship adversarially-auditable erasure; intentions deepen daily-use pull toward that moat.

**4. Evidence that STRENGTHENED the governance lane:** confidence ≠ accuracy at circuit-behavior level (flashbulb consistency 0.63 forever, confidence never drops); LLM interrogators amplify false memory formation ~3× **[reported]** — direct ammunition for FR-53..55 (confidence/content separation, first-report immutability).

## What did NOT change

- **Fatal fact: STILL UNANSWERED.** No interviews conducted. No OpenAI/Anthropic help-centre residency/erasure audit executed this week. The gate on all further build stands.
- Buyer counts, ceiling arithmetic: unchanged (no new buyer data — and per protocol, none invented).
- Compliance timing (EU AI Act Aug 2026), competitive funding picture: unchanged.

## Checklist deltas

| Item | Run #1 | Run #2 |
|---|---|---|
| Buyers counted, ceiling written | PASS | PASS (unchanged) |
| Competitors beyond homepages | PASS | PASS + intentions-gap check added at docs strength |
| Capability available as API | CHECKED (commodity) | unchanged |
| Single fatal fact named AND answered | OPEN | **OPEN — unchanged, still gates everything** |
| Insight passing five tests | PASS (v1) | PASS (v2, sharper) |
| Exactly one wedge | PASS | PASS (intention layer demoted to beachhead consequence) |
| Kill criteria written | PASS | +2 criteria below |
| Manual version identified | PASS | simplified (see below) |

## Kill criteria — additions

- **K5:** OpenAI, Anthropic, or Google ships a native agent intention/follow-up layer (not just fact memory) before our M1 → beachhead dies; wedge continues on compliance alone; re-assess viability honestly.
- **K6:** ≥6 of 10 interviewees rank forgotten-follow-ups BELOW their top-3 agent pain points → demote intention beachhead; lead with erasure receipts + residency instead.

## Manual version v2

Intention ledger BY HAND for 2–3 design partners: shared document where the partner's agent writes commitments; weekly human-produced digest of fired/missed/expired. Zero build cost; directly measures whether follow-through visibility is something people check twice.

## Verdict #2

**CONDITIONAL GO — verdict unchanged, content sharpened.**
Sequence locked: (1) fatal-fact test — 10 regulated-org interviews + platform help-centre audit, ~one week, cheapest-lethal-first; (2) if passed → build beachhead: IN intention store (FR-27..30) + Prospective Test; (3) moat accumulation → erasure receipts/residency/audit (compliance wedge).

**What would have flipped this run to GO and didn't happen:** completed interview panel showing ≥7/10 naming forgotten-follow-ups as recurring top pain AND no platform-native coverage found in help centres. Both remain open by sequencing choice, not by avoidance. No same-session replacement thesis was manufactured; the thesis evolved only along its own kill-criteria axis.

---

# Re-run #2b — Platform Help-Centre Audit Results (2026-08-26)

The automatable half of the fatal-fact test is now DONE. Method: official help centres/docs only ([audit protocol](https://github.com/maxmcfadden88/opportunity-triage) step 2), three platforms, every answer source-cited.

## Findings (all at help-centre strength — the strongest tier short of hands-on trial)

| Capability | OpenAI | Claude | Gemini |
|---|---|---|---|
| Deletion receipt / verifiable-erasure audit trail | **[absent]** | **[absent]** | **[absent]** |
| Verified propagation of erasure to derived artifacts | [unclear] — burden pushed to user deleting every source | [unclear] | **[absent]** — reviewer copies retained ≤3y post-deletion |
| User-selected residency, consumer tier | Enterprise/Edu only | API-only (client-side tool) | **[absent]** |
| Event-conditioned prospective memory tied to memory store ("when X do Y") | **[absent]** — Scheduled Tasks are time-based, separate from memory, ≤1 run/hour | **[absent]** — memory = fact recall only; memory tool has no trigger mechanism | **[absent]** — scheduled follow-ups exist but time-based, not memory-integrated |
| Per-project scoping | [absent] (account-global) | [confirmed] ships it | [absent] (account-global) |

## Gate status change

- Fatal fact, PLATFORM half: **ANSWERED, in our favor.** All four wedge/beachhead capabilities confirmed missing platform-native at consumer tier. Kill criterion K5 NOT triggered (no native intention layer anywhere; scheduling is time-based and disjoint from memory).
- Fatal fact, BUYER half (10 interviews): **still open.** This remains the sole remaining gate between CONDITIONAL GO and GO.

## Revised verdict

**CONDITIONAL GO — gate narrowed from two unknowns to one.** The existence-check that killed most pre-build assumptions (skill's own history: "four products already shipped it") came back clean on all four counts. Riskiest remaining assumption is now purely demand-side. Build of the beachhead (IN intention store + Prospective Test) and wedge core (trace log + bi-temporal facts + erasure receipts) is de-risked enough to proceed — and has been built (`mvp/`, 12 acceptance tests green). Interviews decide GO vs kill before any go-to-market spend.

**2026-11-06 correction to the MVP evidence claim:** the historical 12-test pass did not prove FR-53. Its confidence test checked field presence while confidence still influenced ranking. F-B1 and F-01 in `docs/steps.md` now govern that defect. Do not cite the old pass as confidence/content/rank separation or production-readiness evidence.

---

# Re-run #3 — Market and platform recheck (2026-11-15)

**Protocol note:** same discipline as Re-run #2. Only evidence-backed status changes are listed. Every source, with its URL, date read, and live or cached status, is in [`docs/audits/2026-11-15-market-audit.md`](docs/audits/2026-11-15-market-audit.md). Documentation strength only; no product was trialled. No replacement thesis is offered here.

## What changed

**1. A native follow-up layer now ships (K5).** Google's Gemini Tasks run on a schedule, on a Gmail filter match, or on a topic-monitor event ("When my flight is delayed (condition), notify me"); not offered in the EEA, Switzerland, the UK, or Nigeria. ChatGPT team tasks (Business and Enterprise) run on a new Gmail email or Slack message and do not use personal memory. OpenAI dots and Meta Muse act proactively, decided by a model. Claude's scheduled tasks and Managed Agents deployments are time-based only.

**2. The Re-run #2 existence claim is false.** "Prospective/intention memory is absent across all ten surveyed products" no longer holds for the market. Letta now lets an agent schedule its own time-based reminders. Outside the ten, humemory (MIT; file, branch and error cues through a Claude Code session-start hook) and Cuba-Memorys (Rust, Apache-2.0; triggers on entity access, session start, error match) ship cue-fired reminders. Both are very small (0 and 30 GitHub stars). Three new papers and a public benchmark (PM-Bench) cover prospective memory for agents.

**3. Phase 0 table rows that changed.** "Decay policy native — gap confirmed": false; Mem0 ships decay (Platform, opt-in) and expiry (Platform and open source), Supermemory and Zep ship time-based expiry. "Deterministic GDPR erasure cascade w/ receipts — unverified gap": open-source libraries now ship it (inspeximus and Lethe Delete with public-key-verifiable certificates; SuperLocalMemory with HMAC-sealed receipts). The large vendors and the platforms still do not.

**4. Platform help-centre audit (Re-run #2b table), redone.** Erasure receipts: still absent on all three platforms; Anthropic's API memory stores now keep an immutable version history that records deletes and supports redaction, with no signed receipt. Erasure propagation: Claude now states that deleting a conversation does not remove memory entries made from it (absent, was unclear). Residency: Anthropic API storage is US only; OpenAI residency excludes improved memory. Per-project scoping: OpenAI now ships project-only memory (was absent).

**5. Numbers that moved.** Mem0 no longer lists a paid self-serve tier (Free and Custom only), so the §Phase 0.1 anchor "$249/mo" is out of date. Gartner's "8.6% truly in production" was not found at Gartner; Gartner now says 17% of organizations have deployed agents. The EU AI Act high-risk date is 2 December 2027 (Regulation (EU) 2026/1744), not August 2026; Art. 50 transparency still applies from 2 August 2026. Graphon Labs raised a $35M Series A on 2026-11-10.

## What did NOT change

- **Fatal fact, buyer half: still not done. 0 of 10 interviews.** R-1 was parked by the owner on 2026-11-15 (`docs/research.md` R-1). Nothing in this re-run is buyer evidence.
- Buyer counts and the ceiling arithmetic: no new buyer data, so not recomputed. The ceiling's price anchor is now stale (point 5).
- No platform issues verifiable erasure receipts, and none states that erasure reaches derived records.
- The technical-premise test (K3) has not been run.

## Kill-criteria deltas

| Criterion | Re-run #2b | Re-run #3 |
|---|---|---|
| K1 — platform covers 12-month needs (interviews) | open | **open — 0 of 10, R-1 parked** |
| K2 — OpenAI or Anthropic ships residency + verifiable erasure receipts | not triggered | **not triggered** (Anthropic has a deletion audit trail and US-only storage; OpenAI has residency without receipts) |
| K3 — < +5 LongMemEval-S over best OSS baseline | not run | **not run**; vendor self-reports now sit at 90–96, so the +5 threshold may be unreachable for anyone |
| K4 — buyer pool < 500 orgs above $10k/yr | not evaluated | **not evaluated** |
| K5 — native intention/follow-up layer from OpenAI, Anthropic, or Google | not triggered | **TRIGGERED** (Google Gemini Tasks; OpenAI team tasks) |
| K6 — follow-ups below top 3 (interviews) | open | **open — 0 of 10** |

K5 is triggered by its own wording. The shipped layers watch outside apps and run a model; they are not deterministic word cues on the agent's own events. That difference is recorded, not used to argue K5 away. K5's own consequence applies: "beachhead dies; wedge continues on compliance alone; re-assess viability honestly." On the compliance lane, the open-source rivals in point 3 already ship what the wedge planned to sell.

## Checklist deltas

| Item | Re-run #2b | Re-run #3 |
|---|---|---|
| Competitors beyond homepages | PASS | PASS — re-read live; three gap claims failed |
| Single fatal fact named AND answered | platform half answered; buyer half open | **platform half re-answered against us on K5; buyer half open (0/10)** |
| Exactly one wedge | PASS | **beachhead removed by K5; wedge = compliance only, now contested by open source** |
| Numbers labelled | PASS | PASS — stale numbers marked in wave 3 with dated corrections |

## Verdict #3

**Standalone business: K5 triggered. The intention beachhead is dead for the standalone business case. Re-triage from scratch before any go-to-market work; no replacement thesis in this session.** The compliance-only wedge is not re-asserted here: it faces open-source erasure-certificate libraries and still has no buyer evidence.

**Internal use is unaffected by this verdict.** FAUNA as an internal tool for Light Harness and the coding agent was never gated by K5 (`PRD.md` §12 already separates it). Whether that internal use is worth the build is the owner's call, not a market question.

**What would change this verdict:** the interviews (K1, K6) showing regulated buyers who reject the platform task layers for a stated reason (residency, auditability, no model call) and would pay for the difference. They have not been run.
