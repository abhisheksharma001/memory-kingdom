# FAUNA research flags

Status: active v3 research log. These are unknowns, not implied facts or permission to build the blocked work.

This is the legacy single-writer research log. R-1 through R-6 were allocated together during the v3 reconciliation before lane activation. Do not issue competing IDs from parallel sessions. After Git and collision-safe lane tooling exist, new lane record IDs must come from that tool; this log remains history unless deliberately migrated.

## R-1 — Does standalone governed agent memory have sufficient buyer demand?

**Where:** `PRD.md` §0 Money ceiling, §2 Problem and product wedge, §10 D6 · standalone business continuation.
**Find out:** Interview ten agent-platform engineers at regulated organizations using the TRIAGE panel and kill criteria. Establish whether platform-native memory plus in-house infrastructure covers their next twelve months, whether forgotten follow-ups rank among their top three pains, and whether erasure receipts/residency change procurement. Different answers decide between standalone product, open-source library, internal-only FAUNA, or stopping the business track.
**Depends on:** owner-approved interview panel and recruitment.
**Blocks:** D6 standalone server investment, go-to-market spend, standalone GO claim.
**Research:** deep · primary interviews plus current official platform documentation.
**Model:** strongest available model for synthesis only; human interviews supply the missing evidence.
**Confidence:** 0.35 (low) — no buyer interviews have been completed; historical platform documentation cannot answer demand. Raised to 0.40 by the 2026-11-14 desk evidence below; only the interviews can take it past 0.7.
**Review:** higher model after evidence collection; model review cannot substitute for interviews.
**Serves:** frozen-goal business viability and money ceiling.
**Status:** open.
**Answer:** unknown. TRIAGE remains CONDITIONAL GO for the standalone business; internal Light Harness reuse is a separate value hypothesis.
**Evidence (2026-11-14, not a change of conclusion):** from research reports the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day). Desk evidence only; it does not replace the interviews.
- *Checked:* platform memory already covers part of the governance wedge. Google's Memory Bank keeps "an isolated collection of memories" per scope, deletes by a time to live, and keeps data at rest in an `eu` or `us` location ([docs](https://docs.cloud.google.com/gemini-enterprise-agent-platform/scale/memory-bank)). Anthropic's memory tool runs client-side ("your application runs them") and is marked ZDR eligible, with the note "Excludes Covered Models", and HIPAA eligible ([docs](https://platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool)).
- *Checked:* Zep's pricing page lists SOC 2 Type II and says "HIPAA BAAs are available with the Enterprise plan" ([pricing](https://www.getzep.com/pricing/)). The report had said only Mem0 showed compliance claims; that was wrong.
- *Checked (GitHub API, 2026-11-14):* mem0 68,922 stars (Apache-2.0); cognee 33,295 (Apache-2.0, release 2026-11-12); graphiti 32,794 (Apache-2.0); supermemory 31,611 (MIT, now ships a self-hosted "Supermemory Local"); letta 25,432 (Apache-2.0, no release since 2026-05-14); langmem 1,766 (MIT).
- *Checked:* DORA, Regulation (EU) 2022/2554 ([EUR-Lex](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554)), applies under Art. 2 to EU financial entities (credit institutions, payment institutions, and the others listed there), so it matters only when such an entity is the buyer. Art. 3(21): ICT services are "digital and data services provided through ICT systems to one or more internal or external users on an ongoing basis", including "technical support via software or firmware updates". A library the buyer runs alone looks outside that; a paid support plan with ongoing updates may make the seller an ICT third-party service provider. Its contract must then meet Art. 30(2), including (b) the locations where data is processed, with advance notice of a change, and (d) return of data "in an easily accessible format" on termination. A lawyer decides the classification.
- *Reported, not checked:* Mem0 claims SOC 2 Type I, a Type II audit under way, and "HIPAA-compliant"; Supermemory's Scale plan lists SOC 2 and a HIPAA BAA; OpenAI says its improved ChatGPT memory "is not covered under your BAA"; the one survey found (LangChain, 1,340 self-selected responses, Nov–Dec 2025) puts quality first at 32% and does not rank memory.
- *Not found:* no platform or vendor page read offers erasure receipts, per-audience separation, or reminders. That is an absence of evidence, not proof.
- **Interview kit:** the reports drafted a screener, a 12-question script about past behaviour, the four Van Westendorp price questions, numeric kill criteria, and a scoring sheet. It is not adopted: the owner sets the kill thresholds and approves the panel before the first interview, so results cannot move them.
- **Effect:** confidence 0.35 to 0.40. No source compares the four options; the interviews decide between them.

## R-2 — What pricing and packaging would buyers accept?

**Where:** `PRD.md` §3 Users and jobs and §10 D6 · standalone offer.
**Find out:** Determine whether interviewed buyers value local software, self-hosted server, managed service, support, or compliance operations; obtain acceptable pricing units and ranges rather than anchoring on vendor list prices. The answer changes packaging and whether a managed control plane is justified.
**Depends on:** R-1 interview panel.
**Blocks:** pricing page, managed-cloud business case, revenue forecasts.
**Research:** deep · buyer evidence and current primary-source competitor pricing at decision time.
**Model:** strongest available model for trade-off synthesis after evidence exists.
**Confidence:** 0.20 (low) — no FAUNA-specific willingness-to-pay evidence exists. Raised to 0.25 by the 2026-11-14 price anchors below.
**Review:** higher model and Abhishek business decision.
**Serves:** standalone product viability; not required for F-01 or local internal evaluation.
**Status:** open.
**Answer:** unknown; no price is adopted in PRD v3.
**Evidence (2026-11-14, not a change of conclusion):** price units competitors use, from research reports the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day). Anchors only; they say nothing about what FAUNA's buyers would pay.
- *Checked:* AWS AgentCore Memory: "$0.75 per 1,000 records/month" for built-in long-term storage, $0.25 when self-managed, "$0.50 per 1,000 retrievals", and $0.20 per GB of short-term retrieval ([pricing](https://aws.amazon.com/bedrock/agentcore/pricing/), page dated 2026-11-13). Zep: free with 10,000 credits a month; Flex "$125/ month" with 50,000 credits; storage and users unmetered ([pricing](https://www.getzep.com/pricing/)).
- *Reported, not checked:* Letta $20 a month, or $20 per seat a month for teams; Supermemory $19, $100, and $399 a month plus metered tokens and queries; Cognee $1.00 per million tokens plus $5 per extra workspace; Google Memory Bank $0.30 per GiB-month of storage; Temporal Cloud from $50 per million actions; Grafana Enterprise priced by sales.
- **Effect:** hosted services price per record, call, credit, or token; a self-hosted library fits a support contract or a per-seat fee better. No public example of per-principal pricing was found. Confidence 0.20 to 0.25.

## R-3 — Do FAUNA lifecycle and recovery policies improve results against simpler baselines?

**Where:** `PRD.md` FR-50..53, FR-60, §9 Evaluation gates, §10 D4 · retrieval and recovery design.
**Find out:** On labelled fixtures, compare no memory, raw transcript retrieval, the frozen MVP where applicable, and the core FAUNA contract. Measure correct/wrong recovery retrieval, task completion, tokens, latency, duplicate projections, and confidence-rank invariance. Determine which policy causes any improvement or regression.
**Depends on:** F-01 for any MVP-ranking reuse; D1/D2 for production-contract evaluation.
**Blocks:** FR-60 implementation, standalone technical-premise claim, D4 exit.
**Research:** deep · local reproducible experiment first; external benchmark only with a disclosed rig and approved spend.
**Model:** strongest available model for evaluation design and anomaly review; Sonnet may implement a fully specified fixture.
**Confidence:** 0.40 (low) — design analogies and prototype behavior do not establish comparative software benefit.
**Review:** higher model on fixture design and unexpected results.
**Serves:** Success 4–5 and the lifecycle/write-path wedge.
**Status:** open.
**Answer:** unknown; no comparative evaluation has been run for the v3 contract.
**Method addition (2026-11-09, not a change of conclusion):** run each case twice with the same model, without and with FAUNA; score both with a deterministic checker, not an LLM judge; list per case what FAUNA fixed and what it broke; report input tokens per turn beside correctness. Source: [`prior-art/auto-ontology.md`](prior-art/auto-ontology.md) row 4.
**Evidence addition (2026-11-14, not a change of conclusion):** published agent-memory results do not pick one winner between keyword (BM25) and vector retrieval. *Checked:* MemoryAgentBench ([arXiv 2507.05257](https://arxiv.org/html/2507.05257) v4) reports overall scores of BM25 41.5 against 38.2 for the best embedding model tested, but 45.3 against 50.3 on its LongMemEval-derived subset; LongMemEval ([arXiv 2410.10813](https://arxiv.org/html/2410.10813) Table 3, session values) reports Recall@5 of 0.634 for BM25 against 0.723 (Contriever) and 0.706 (Stella V5), and its time-aware query method uses an LLM. The report's other LongMemEval figures (0.683, 0.762, 0.732) were not found in that read. So R-3 keeps engine-native keyword search as FAUNA's baseline and adds one local embedding baseline beside it, scoring evidence recall apart from answer accuracy, under the same token budget. Source: a deep-research report the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).

## R-4 — Can the local Rust sidecar be packaged and contained safely on a clean target Mac?

**Where:** `PRD.md` NFR-14..15 and §10 D3 · first Light Harness transport · ADR-013.
**Find out:** Verify Rust binary packaging, startup and shutdown, Unix-socket directory and file permissions, ownership checks, request/size/time limits, bounded restart, crash recovery, duplicate outbox delivery, no TCP fallback, and behavior under FAUNA outage. The answer determines whether the sidecar is viable or the transport/packaging design must change. Python packaging is not the production question.
**Depends on:** D1 contract approval and a separately specified Rust sidecar implementation ticket.
**Blocks:** D3 exit and any clean-machine distribution claim.
**Research:** lookup plus local spike · primary dependency documentation and hands-on clean-Mac test.
**Model:** strongest available model for socket/authority threat review; Sonnet for a fully specified implementation step.
**Confidence:** 0.65 (low) — transport is documented but not implemented or tested on a clean machine. The design is at 0.75 after the 2026-11-14 evidence below; the item stays at 0.65 until the clean-Mac spike runs.
**Review:** higher model required for the containment boundary and test results.
**Serves:** Success 5 and NFR-14..15 without changing Light Harness Rust authority.
**Status:** open.
**Answer:** unknown; current sidecar is a proposed Rust transport only (ADR-013).
**Evidence (2026-11-14, not a change of conclusion):** from research reports the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked (macOS SDK on the owner's Mac):* `sys/un.h` declares `char sun_path[104];`, so a socket path is at most 103 bytes plus the terminating NUL. The same header defines `LOCAL_PEERCRED`, `LOCAL_PEERPID`, `LOCAL_PEEREPID`, `LOCAL_PEERUUID`, `LOCAL_PEEREUUID`, and `LOCAL_PEERTOKEN`; their exact guarantees are not checked. The report had left the path limit unverified.
- *Checked (local man pages):* `getpeereid` "returns the effective user and group IDs of the peer", as they were when it called `connect`. In `launchd.plist`, `KeepAlive` true means "unconditionally keep the job alive", and by default "jobs will not be spawned more than once every 10 seconds" (`ThrottleInterval`). launchd slows restarts but never stops them, so a restart budget must live in the parent app.
- *Checked:* tokio's `UnixStream::peer_cred` is stable (feature `net`); the standard library's is "nightly-only experimental" (issue #42839). tokio's `Command` keeps a child running after its handle is dropped (`kill_on_drop` defaults to false). tokio-util's length-delimited codec defaults to an 8 MB frame, so the cap must be set. Rust's standard library sets SIGPIPE to ignore at startup (`std/sys/pal/unix/mod.rs`).
- *Checked:* Apple's notarization page (dated 2026-11-10) requires code-signing "all of the executables you distribute", a Developer ID certificate, the Hardened Runtime "for your app and command line targets", and a secure timestamp. Stripe's idempotency page: retries with the same key "return the saved response, including `500` errors", keys may be pruned after 24 hours, and changed parameters are an error.
- *Reported, not checked:* the helper belongs in `Contents/Helpers` (TN2206), not `Contents/Resources`; a universal binary is two cargo builds joined with `lipo`, then signed; XPC is better documented than a socket for checking the peer's code signature.
- **Design that follows (proposed, nothing built):** the app spawns the sidecar directly and keeps a restart budget outside the database (for example three restarts in ten minutes, with backoff); the socket sits in a private `0700` directory with a `0600` socket and a path checked to fit 103 bytes; every connection's effective user id must equal the sidecar's, or it is closed before any read; a `flock` lock file guards stale-socket cleanup; frames are length-prefixed with an explicit cap; an owned semaphore bounds connections; SIGTERM drains; the client keeps an outbox, and each request id is stored with its result in the same transaction as the write, kept for at least the longest replay window. Same-user is the boundary: another program running as the owner can still connect, unless code identity is checked (XPC).
- **Still to run (the clean-Mac spike):** a quarantined first launch, a universal build, a different local user refused, `kill -9` during a write, a duplicate retry, a store outage, no TCP socket at any point, and a clean uninstall.

## R-5 — Does SP place/route memory improve navigation without wrong-place actions?

**Where:** `PRD.md` Success 6, §4.4, FR-33, FR-61, §9 SP gate, §10 D5 · computer place/route memory.
**Find out:** On local browser and desktop fixtures with changed layouts and separate fixture accounts, compare identical no-memory and SP-memory runs. Measure recovery actions, wrong-place actions, completion, latency, scope leaks, stale-ref rejection, and sensitive-URL redaction. Determine whether semantic landmarks and verified route edges help or merely add stale state.
**Depends on:** D1–D3 core path, local fixtures, no-memory baseline, approved SP design.
**Blocks:** SP production enablement, FR-61 implementation, any navigation-memory advantage claim.
**Research:** deep · bounded local experiment; no external writes or credentials.
**Model:** strongest available model for experiment design and negative-result review.
**Confidence:** 0.35 (low) — biological analogies and adapter documentation do not prove software value. Raised to 0.40 by the 2026-11-14 evidence below, which sharpens the experiment but cannot replace it.
**Review:** higher model before enabling SP beyond fixtures.
**Serves:** Success 6 and bounded SP consumer scope.
**Status:** open.
**Answer:** unknown; no no-memory versus SP-memory comparison has run.
**Evidence (2026-11-14, not a change of conclusion):** from research reports the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked:* Agent Workflow Memory ([arXiv 2409.07429](https://arxiv.org/pdf/2409.07429)), gpt-4-0613. WebArena (812 tasks, Table 1): 14.9 without memory, 35.5 with. Mind2Web (Table 4), step success and task success for MindAct, AWM offline, AWM online: cross-task 36.2/2.0, 45.1/4.8, 43.6/4.0; cross-website 30.1/2.0, 33.7/2.3, 33.9/1.6; cross-domain 18.6/1.0, 32.6/0.7, 35.5/1.7. Step success rises on all three splits (unseen tasks, unseen websites, unseen domains). Whole-task success stays under 5%: it rises on unseen tasks (2.0 to 4.8), is flat on unseen websites (2.0 to 2.3 or 1.6), and falls once on unseen domains (1.0 to 0.7, offline). The paper's online memory is built from runs an LLM judged correct, so it can store wrong workflows.
- *Checked:* Hierarchical Memory Tree ([arXiv 2603.07024](https://arxiv.org/html/2603.07024v1), 2026-03-07) improves cross-website step success by 6.0 over AWM (Table I) and reaches 38.7% on WebArena (Table II).
- *Checked:* StressWeb ([arXiv 2604.16385](https://arxiv.org/html/2604.16385)) changes layouts, DOM noise, pop-ups, and action results: "Under the clean setting, agents achieve success rates between 46.7% and 61.4%. However, across perturbation settings, performance drops to 34.6%–50.1%". No memory or cached-plan arm was found in the parts read.
- *Checked (GitHub API, as of 2026-11-14):* [WebArena-Verified](https://github.com/ServiceNow/webarena-verified) (Apache-2.0) has v1.2.3 (2026-02-07) as its latest release, 69 stars, and a last push on 2026-03-08: a small, quiet project. Its deterministic checkers are as the report described them, not re-read.
- *Reported, not checked:* Hi-Agent ([arXiv 2510.14388](https://arxiv.org/abs/2510.14388)) says a moved start screen dropped DigiRL from 71.9% to 27.6% through "memorized coordinates" (not in the abstract). Test-automation studies of locators (Similo and VON Similo, 2023, and a 2026 replication) report that matching an element on several attributes at once survives UI releases about 89–98% of the time, against much less for single attributes and absolute paths. The report linked these to the wrong papers, so every figure needs re-reading at its own URL. ST-WebAgentBench gives reusable definitions (Completion under Policy; `is_url_match` for leaving allowed places), but its task count is 222 in the paper and 375 on the dataset card.
- *Not found:* no published study measures memory under deliberate layout change. FAUNA's drift arms would be new work. No study compares role plus name with selectors or coordinates.
- **Design that follows (proposed, nothing built):** a landmark is a record of several attributes (role, name, text, neighbours, URL template) matched by a similarity score, never one selector or screen coordinates; it is re-checked before every action, with exploration as the fallback. Fixtures: WebArena-Verified at v1.2.3, learn then freeze then test on held-out tasks, with drift arms (rename a label, move a menu, change a URL with and without a redirect, remove a page, an A/B variant) beside an unchanged control. To detect a 10-point difference (for example 50% against 60%) at a two-sided 5% level with 80% power: about 194 tasks, each run once in both the memory and no-memory arms (uncorrected McNemar approximation, assuming 25% of tasks give different results in the two arms), or about 385 separate runs per arm if unpaired. Both recomputed here. Each drift arm needs its own sample. Wrong-place actions are counted by the proxy, scope leaks at retrieval time, and canary tokens catch stored secrets. URLs are stored as origin plus path template, with no query string or fragment.
- **Kill criteria (proposed, the owner sets them before the run):** under +5 points on the drift arms, any rise in wrong-place actions or scope leaks, or any canary leak.

## R-6 — What retention, residency, export, and erasure policy applies to each deployment?

**Where:** `PRD.md` FR-23..26, NFR-11..12, §10 D6 · data governance.
**Find out:** For each intended deployment, name data classes, operators, principals, storage locations, retention windows, backup rotation, export paths, external processors, residency/jurisdiction, and legal-erasure scope. Obtain qualified legal/security review where required. Different answers change schema, artifact retention, server deployment, and receipts.
**Depends on:** owner selection of deployment and data controller/processor roles.
**Blocks:** production retention defaults, residency claims, external-audit claims, D6 production rollout.
**Research:** latest for changing official regulatory/platform sources; deep for deployment-specific legal interpretation.
**Model:** strongest available model for evidence organization; qualified human review for legal conclusions.
**Confidence:** 0.30 (low) — no concrete production deployment policy or jurisdiction set has been approved. The sources in the 2026-11-14 evidence below are read, but the item stays at 0.30 until the owner picks the deployments and roles and a qualified reviewer reads the result.
**Review:** higher model plus qualified human review where legal interpretation matters.
**Serves:** honest erasure, data minimization, and the governance wedge.
**Status:** open.
**Answer:** unknown; local evaluation must use synthetic or explicitly approved data only.
**Evidence (2026-11-14, not a change of conclusion):** from research reports the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day). Not legal advice; every point below needs a lawyer before it becomes a policy. Deployments as asked: (A) a library on one user's machine, (B) a self-hosted server a company runs, (C) A or B with calls to outside LLM APIs.
- *Checked:* India's DPDP Act commencement notification, G.S.R. 843(E) of 13 November 2025 ([MeitY](https://www.meity.gov.in/static/uploads/2025/11/c56ceae6c383460ca69577428d36828b.pdf)): sections 3 to 5, 7 to 17, and most others come into force "eighteen months from the date of publication", so about May 2027. The duties on retention, erasure, breach, and transfer are notified but not yet in force.
- *Checked:* DPDP Rules 2025 ([MeitY](https://www.meity.gov.in/static/uploads/2025/11/53450e6e5dc0bfa85ebd78686cadad39.pdf)), rule 8: (1) the Third Schedule classes must erase after a period of inactivity; (2) at least 48 hours' notice before that erasure; (3) a fiduciary "shall retain ... such personal data, associated traffic data and other logs of the processing for a minimum period of one year". The Third Schedule has three rows, each three years from the person's last contact or from the Rules' commencement, "whichever is latest": e-commerce entities with at least two crore registered users in India, online gaming intermediaries with at least fifty lakh, and social media intermediaries with at least two crore. The report had left the last two unverified.
- *Checked:* EDPB Guidelines 02/2025 on blockchain, version 2.0, adopted 7 July 2026 ([PDF](https://www.edpb.europa.eu/system/files/2026-07/edpb_guidelines_202502_blockchain_v2_en.pdf)): with a salted or keyed hash, "the hash will also be considered personal data"; after the key or salt is deleted, the hash "should not be linkable to the original data, provided that the algorithm has not been broken, the keys have not been compromised or leaked, and the salt was not leaked or poorly chosen".
- *Checked:* the ICO's [right-to-erasure guidance](https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-to-erasure/) asks that backup data be put "beyond use" when it cannot be overwritten at once.
- *Reported, not checked:* roles follow who decides purposes and means (GDPR Art. 4(7)–(8); EDPB Guidelines 07/2020; DPDP s.2), so writing an open-source library does not by itself make its author a controller or processor; the household exemption (GDPR Art. 2(2)(c); DPDP s.3(c)(i)) may cover deployment A only for purely personal use. Storage limitation (GDPR Art. 5(1)(e); DPDP s.8(7)) requires erasure when the purpose ends or consent is withdrawn, not only on request. The ICO also asks for a replacement schedule and for erased data not to be restored. GDPR Art. 20 portability covers data the person provided, including observed activity, not inferences; the DPDP Act has no portability right. EU-US transfers can rely on the Data Privacy Framework decision (EU) 2023/1795 for certified recipients only; the report says it is in force, not re-checked here. CERT-In's directions of 28 April 2022 require incident reports within 6 hours and ICT logs kept for 180 days in India.
- **Design that follows (proposals for the owner, nothing changed):**
  1. The owner could widen the PRD's rule that legal erasure is the one allowed deletion from the log, to cover retention-window expiry, consent withdrawal, and the end of a purpose, not only erasure requests. It would touch FR-25, FR-59 (pruning without hard deletion), and the repository invariant; whether the law requires it is for a lawyer.
  2. Security and processing logs stay separate from memory text, with retention set per jurisdiction (CERT-In 180 days). DPDP rule 8(3) is wider: it covers "such personal data, associated traffic data and other logs of the processing", so from 2027 it may require keeping memory content itself for a year even when the purpose has ended. How that meets erasure (s.8(7), s.12) is unresolved and needs a lawyer before any retention default is set.
  3. Fingerprints stay keyed per principal and audience (R-12). By analogy with the EDPB's blockchain guidance, not a ruling on FAUNA, deleting the key would make them unlinkable only under its conditions.
  4. An erasure receipt must be tamper-evident (FR-25; the mechanism is not decided) and carries a random id, scope, counts, timestamps, the backup "beyond use" status, and the last rotation date, never content or a fingerprint. A restore-suppression list is applied before a restored backup goes live.
  5. Export is JSON Lines with a JSON Schema and a manifest, each record labelled provided, observed, or inferred, keeping access, portability, and full export distinct.
  6. Deployment C makes each LLM provider a processor or sub-processor and needs a transfer basis; FAUNA's default of no outside model call keeps A and B first.
  7. FAUNA can ship a per-deployment policy template whose fields are marked for the deployer, for their lawyer, or as library facts.

## R-7 — How should a coding agent connect to FAUNA, and how are its calls labelled for trust?

**Where:** `../PRD.md` v3.1 §0 For whom and §4.2, [`intentions-v1.md`](intentions-v1.md) §8 and §11, ADR-015 · coding-agent consumer.
**Find out:** For Abhishek's coding agent (Claude Code first), confirm in the current official documentation how a session-start hook can print text into a session and how a local tool is exposed: a command-line tool the agent runs, or a local MCP server started by the client. Decide where the FAUNA SQLite file lives when Light Harness and the coding agent both use it (one file or one per audience; who holds the write lock; busy-timeout behaviour). Decide which `source_trust` label the adapter gives to calls the model makes, given that the adapter cannot tell a genuine request from one prompted by injected text. Different answers change the adapter's process model, the file layout, and whether model-initiated cancel or acknowledge is allowed at all. Added 2026-11-09 after the owner chose typed prompts and tool output as coding-agent events: how the adapter keeps secrets in tool output (keys, `.env` contents, tokens) out of the log, since PRD §0 rules out credential storage; the size limit per event; and the trust label for a typed prompt (tool output is `untrusted`).
**Depends on:** F-46 (an intention API to wrap).
**Blocks:** F-51 coding-agent adapter only. The engine slices F-44..F-50 do not wait on it.
**Research:** latest · Claude Code hook and MCP behaviour changes over time; read the vendor's current pages, dated, before the brief is final.
**Model:** strongest available for the trust and containment design; Sonnet may implement a fully specified adapter afterwards.
**Confidence:** 0.50 (low) — the hook and tool mechanics are known in outline only, and no design for trust labelling of model-initiated calls exists.
**Review:** higher model on the trust-labelling decision.
**Serves:** Success 1 for the coding-agent consumer without letting injected text cancel or acknowledge real reminders.
**Status:** open.
**Answer:** unknown.

## R-8 — How does the brain remember to do things later, and does FAUNA's reminder design match?

**Where:** [`intentions-v1.md`](intentions-v1.md) §5, §7, and §8; `../PRD.md` FR-27..30; ADR-015 · intention store.
**Find out:** At the level of what the mechanism computes, not neuron simulation (PRD §0 excludes literal neural emulation): how humans and animals hold an intention, detect its cue, retire it once done, and avoid acting on a finished or cancelled one. Cover the multiprocess framework (spontaneous retrieval vs monitoring; focal vs nonfocal cues), cue specificity and false alarms, time-based monitoring, deactivation and commission errors, interruption, and offloading to external reminders. Cover the evidence for future-directed memory in scrub jays, great apes, and rats, including where it is disputed. Check each v1 decision against the evidence and propose acceptance tests. Verify the repository's existing claims: the Gilbert 2022 "50–70%" figure, the offloading "~45%→~5%" figure, and the arXiv:2608.04746 citation labelled "Nat Rev Neurosci" in `../waves/wave-1-animal-memory.md`.
**Depends on:** nothing.
**Blocks:** nothing already registered. F-44..F-46 do not wait on it. If the evidence contradicts a v1 decision, F-47..F-49 are re-filled before they are built.
**Research:** deep · primary papers and reviews, read live and cited with dates.
**Model:** strongest available for synthesis; a higher model reviews any proposed change to ADR-015.
**Confidence:** 0.60 (low) — the existing waves cover prospective memory in four bullets with no neural or deactivation evidence, and one citation label looks wrong.
**Review:** higher model before any spec change.
**Serves:** Success 1 and the PRD rule that biology supplies hypotheses that tests then check.
**Status:** answered 2026-11-09 for v1. The three owner decisions it raised were made the same day (ADR-015 addendum).
**Answer:** [`mechanisms/prospective-memory.md`](mechanisms/prospective-memory.md). The v1 approach matches the brain's cheap mode: a cue in the input triggers the reminder through a lookup, so cost grows with firings, not with how many reminders are held. Keeping active reminders in the model's prompt every turn would be the expensive mode ("monitoring"). Literal word matching misses paraphrases and inflections; that is a published v1 limit. People keep acting on finished intentions ("commission errors", 18% vs 2–3% in Scullin et al. 2012, re-read live), so the spec adds a zero-fire commission test suite. Accepted refinements and the three open owner decisions are in [`intentions-v1.md`](intentions-v1.md) §12. Five wave citations were corrected or qualified with dated notes. Confidence after: 0.80 — primary sources read, with conflicts reported; no human study tests FAUNA's all-words-must-appear cue.

## R-9 — Before each species-inspired feature is built, what does its mechanism actually compute?

**Where:** `../waves/wave-4-cross-species-synthesis.md` §3 (species-to-subsystem map, which cites no sources itself) · every later FAUNA store or policy that borrows from a species: AR one-shot aversive records, SP places and routes, per-type decay, consolidation and replay, shared marks, checkpoint and restore.
**Find out:** For each borrowed feature, one mechanism dossier in the same shape as R-8: what the animal or brain system computes, the strength of evidence, where scientists disagree, the design check against FAUNA's planned rule, and the acceptance test that would show the software benefit. The answer decides whether the analogy survives, changes the rule, or is dropped.
**Depends on:** that feature reaching its D-stage.
**Blocks:** the first build ticket of each such feature, one dossier at a time. It does not block the intention store, which R-8 covers.
**Research:** deep · one dossier per feature, never all at once.
**Model:** strongest available for synthesis.
**Confidence:** 0.40 (low) — the waves describe behaviour with citations, but the mapping to FAUNA rules is unsourced.
**Review:** higher model per dossier.
**Serves:** the PRD rule that biological analogy never counts as proof of software benefit.
**Status:** survey answered 2026-11-09 for six stages; each stage's owner decisions are made in its PRD.
**Answer:** [`mechanisms/README.md`](mechanisms/README.md) maps each stage to a primary mechanism, a FAUNA rule, a proof test, and a falsifier, with dossiers [`mechanisms/write-gate-and-revision.md`](mechanisms/write-gate-and-revision.md), [`mechanisms/retention-and-forgetting.md`](mechanisms/retention-and-forgetting.md), and [`mechanisms/retrieval-and-places.md`](mechanisms/retrieval-and-places.md). Confidence after: 0.70 — primary sources mostly read from cached copies, one high-impact claim per dossier re-checked; no rule is yet shown to help agent memory.

## R-10 — How do animals keep identities and relationships for years, and what should FAUNA's identity store copy?

**Where:** [`prd/index.md`](prd/index.md) row P12 · `../PRD.md` §4.2 (simple confirmed ID records), FR-3, FR-5, FR-56, FR-57, FR-62, NFR-13 · [`mechanisms/species-roster.md`](mechanisms/species-roster.md) (identity rows moved out of "Planned" on 2026-11-14) · [`mechanisms/identity.md`](mechanisms/identity.md).
**Find out:** In the same shape as the R-8 and R-9 dossiers: what elephant, dolphin, sheep, chimpanzee, elephant-seal, paper-wasp, bat, cat, and imprinting studies (salmon, rat pups, chicks) show about keeping a stable identity while recognition features change, binding a new identity in stages, and gating when a first impression becomes durable. Check each wave claim against a primary source, mark disputed or single-study results, and propose a FAUNA rule, a proof test against a simpler baseline (for example one key per observed name), and a falsifier. Confirmed preferences and identity writes still need the explicit confirmed write path (FR-3, FR-56); no biology may loosen that.
**Depends on:** nothing.
**Blocks:** writing P12 only.
**Research:** deep · one dossier.
**Model:** strongest available for synthesis.
**Confidence:** 0.40 (low) — only the elephant-seal and paper-wasp claims were checked (wave 7); the rest are wave claims. The rule shape below is at 0.75 after the 2026-11-14 evidence; the item stays at 0.40, and P12 stays unwritten, until the dossier exists and the proof test runs. (Note 2026-11-14, dossier: the claims the dossier uses have since been checked live, see [`mechanisms/identity.md`](mechanisms/identity.md) §6.1; the item stays at 0.40 because the proof test has not run.)
**Review:** higher model on the proposed rules.
**Serves:** a confirmed identity and preference store that keeps one stable key per entity without merging different entities (NFR-13).
**Status:** open, raised 2026-11-09. The rule shape was found on 2026-11-14. The dossier, [`mechanisms/identity.md`](mechanisms/identity.md), was written the same day from checked sources only (proposed; senior review required); the proof test remains, so confidence stays 0.40.
**Answer:** unknown until the proof test runs; the likely shape is below.
**Evidence (2026-11-14):** from research reports the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked:* Graphiti's node de-duplication prompt (`graphiti_core/prompts/dedupe_nodes.py` at commit `ebef986a`) tells the model to answer "-1 when no match or you are unsure" and never to merge on similar names alone; Zep's documentation says its graph "prefers under-merge over over-merge". Mem0's paper ([arXiv 2504.19413](https://arxiv.org/abs/2504.19413) v1) merges memories with "semantic similarity above a defined threshold t".
- *Checked:* Saito et al. 2019 (Scientific Reports): cats living in cafés "did not discriminate their own names from other cohabiting cats". Recognition can merge two identities when the cues are shared, which is the error NFR-13 forbids. The DOIs for Bruck 2013 (dolphins, [10.1098/rspb.2013.1726](https://doi.org/10.1098/rspb.2013.1726)) and Kendrick 2001 (sheep, [10.1038/35102669](https://doi.org/10.1038/35102669)) resolve.
- *Reported, not checked:* Graphiti has no unmerge; dolphin signature whistles carry identity apart from the caller's voice; paper wasps and elephants recognise through several redundant cue channels; elephant seals tolerate small changes in a known rival's call; Bruck found that how long animals had lived together did not affect recognition; imprinting windows are gated and close (in rat pups by about day 10, through noradrenaline). Data-quality practice (Fellegi–Sunter record linkage) uses two thresholds, with the middle zone sent to human review; master-data tools offer an unmerge with lineage (vendor blog only). (Note 2026-11-14, dossier: since checked live, see [`mechanisms/identity.md`](mechanisms/identity.md) §6.1: dolphin whistles carry identity apart from the caller's voice (S2); Bruck found that "duration of association did not affect recognition" (S1); elephants recognise relatives from urine (S11); paper wasps react to changed markings (S27); that paper wasps and elephants recognise through several *redundant* channels is still unchecked, since S11 tests urine alone and S27 altered markings alone; elephant seals use rhythm and timbre (S26, abstract; tolerance of small changes not checked); imprinting windows are conditional, not hard cut-offs (S23 to S25; the day-10 noradrenaline detail not checked). Graphiti's missing unmerge, the record-linkage practice, and the master-data unmerge remain unchecked.)
- **Correction to the report:** it proposed adding a corroborated alias automatically. That is an identity write without confirmation and breaks FR-3 and FR-56. Corroboration may only move an alias into a review queue; the confirmed write path still decides.
- **Rule shape:** a random stable key per entity, with recognition cues (names, handles, voice or text features) in a separate alias table. A new or drifted cue goes into a review queue as a candidate; it becomes an alias only through the confirmed write path (FR-3, FR-56), and nothing is added automatically. Retiring or adding an alias never re-keys the entity. Two entities are never merged automatically.
- **Correction (2026-11-14, dossier):** "Recognition can merge two identities when the cues are shared" overstates the café-cat result. It shows missing discrimination, not proven confusion ([`mechanisms/identity.md`](mechanisms/identity.md) §1.2). The ban on automatic merges stands on FR-5 and NFR-13, not on cats.
- **Proof test and falsifier:** against baseline B0, one key per observed name string, on fixtures with renamed, shared, and drifting names, count wrong merges and missed links. If a plain random key plus a confirmed alias table does as well as the full rule, ship the simpler one.

## R-11 — Does a Datalog rule layer, such as egglog, beat plain SQLite for FAUNA's recursive problems?

**Where:** [`prior-art/egglog.md`](prior-art/egglog.md) · [`prd/index.md`](prd/index.md) rows P08, P09, P11 · `../PRD.md` FR-25, FR-33, NFR-13.
**Find out:** On fixtures from the P11 harness, compare egglog 3.x (or its successor) with SQLite `WITH RECURSIVE` on three jobs: chaining verified place edges into routes (P09), finding every derived record of an erased source (P08), and serving as a dev-only test oracle that restates FAUNA's written rules and must agree with the Rust engine on random inputs. Report correctness, run time, memory, lines of rule code, and how each handles erasure and rebuild. Re-check live, at that time: whether egglog can save and restore a whole database (issue #833), the state of its proofs (issue #645), its release cadence, and its dependency count. Automatic identity merging (P12) is out of scope: FR-3, FR-56, and NFR-13 already rule it out.
**Depends on:** P11 evaluation harness; P09 or P08 reaching its PRD.
**Blocks:** nothing. No PRD needs a rule engine today.
**Research:** deep · one comparison, run on fixtures.
**Model:** strongest available for the design of the comparison; Sonnet may run it.
**Confidence:** 0.35 (low) — no FAUNA problem has been run through egglog; the fit table in the prior-art note is reasoning from its features, not a measurement.
**Review:** higher model on the comparison method before it runs.
**Serves:** the rule that an extra engine enters only after a measured need (`../.claude/CLAUDE.md` invariants; TECH-PRD "no graph DB before benchmarks").
**Status:** open, raised 2026-11-14. Evidence added the same day; the question stays open.
**Answer:** unknown.
**Evidence (2026-11-14):** from a deep-research report the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked:* egglog's JSON export (`--to-json`) silently keeps only 40 functions and 40 rows of each; the fix, [PR #1050](https://github.com/egraphs-good/egglog/pull/1050), was still open. Its JSON export is not a backup. A whole-database save and restore is still unestablished.
- *Checked:* egg 0.x documents saving and loading an e-graph with its `serde-1` feature, followed by a required `rebuild` ([docs.rs](https://docs.rs/egg/latest/egg/struct.EGraph.html)). egg still fits no FAUNA job.
- *Checked:* other Rust Datalog engines, for the test-oracle use: Ascent 0.8.1 (2026-08-29), Crepe 0.2.0 (2025-12-14), Datafrog 2.0.1 (2026-10-12), and differential-dataflow 0.26.0 (2026-11-05), on crates.io. DDlog's repository is archived (`vmware-archive/differential-datalog`, last pushed 2023-07-07). CozoDB, which markets itself as AI memory, was last pushed 2024-12-04, and its crate 0.7.6 dates from 2023-12-11, so it looks unmaintained.
- *Reported, not checked:* the only published Datalog-versus-SQLite closure numbers (the Soufflé paper) used a SQLite semi-naive solver, not `WITH RECURSIVE`, so no benchmark answers this question yet. Deopt (OOPSLA 2024) found 30 bugs, 13 of them logic bugs, by comparing Datalog engines with a reference evaluation: the closest precedent for a test oracle, though not one for checking a hand-written engine.
- **Effect:** the comparison widens from egglog alone to the lightest maintained engine for each job (Ascent, Crepe, or Datafrog as a dev-only oracle; egglog only if merging by equality is ever needed). Confidence unchanged at 0.35.

## R-12 — Should FAUNA's records carry content fingerprints and checksums, like DNA storage error correction?

**Where:** [`prior-art/dna-storage.md`](prior-art/dna-storage.md) rows 3 and 4 · [`prd/P00-foundation.md`](prd/P00-foundation.md) · [`prd/index.md`](prd/index.md) row P08 · `../PRD.md` FR-25 · memo D-058 (principals and audiences kept apart).
**Find out:** Whether FAUNA should store a fingerprint (a hash of the content) and a checksum per source event and per derived record. Settle: what corruption SQLite already detects and what it does not (for example its optional checksum VFS), which hash and how it is versioned, whether a fingerprint of a short erased text can be guessed back and so counts as erasure residue that FR-25 must reach, and whether content addressing would merge records across principals or audiences, which D-058 forbids. Propose a rule, a proof test (a flipped byte is detected; an erased text leaves no guessable fingerprint), and a falsifier.
**Depends on:** nothing.
**Blocks:** nothing yet; it would add a P00 slice and a P08 rule if answered yes.
**Research:** lookup for SQLite's integrity features; deep for the erasure question.
**Model:** strongest available for the erasure and scope reasoning.
**Confidence:** 0.40 (low) — the DNA idea is sound for archives, but no FAUNA failure has yet been traced to undetected corruption. Raised to 0.55 by the 2026-11-14 evidence below, then to 0.75 by the second round the same day, for the design; the build-time tests below decide whether the slice ships.
**Review:** higher model on the erasure reasoning.
**Serves:** integrity of the source-of-truth log and honest erasure receipts.
**Status:** open, raised 2026-11-14. Partly answered the same day; a design and the owner's decisions remain.
**Answer:** partly answered: the likely shape is in the second round below; the owner decision and the build-time tests remain.
**Evidence (2026-11-14):** from a deep-research report the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked:* SQLite's optional checksum extension, [cksumvfs](https://sqlite.org/cksumvfs.html), adds an 8-byte checksum to every page, checks it on each read, and returns `SQLITE_IOERR_DATA` on a mismatch. It is meant for random bit flips in storage. It is not in the amalgamation, and a database must be set to exactly 8 reserved bytes per page (the default is 0). Whether the engine's rusqlite build can link it is a build question for the slice. It does not stop deliberate tampering.
- *Checked:* the EDPB's adopted [Guidelines 02/2025](https://www.edpb.europa.eu/documents/guideline/guidelines-022025-on-processing-of-personal-data-through-blockchain_en) (page dated 2026-07-07) say "the hash will also be considered personal data" and "technical impossibility cannot be invoked to justify non-compliance with GDPR requirements". A fingerprint of erased text is therefore personal data that erasure must reach, which is the trap this item named. FAUNA already treats legal erasure as the one allowed deletion from the log (`../.claude/CLAUDE.md` invariants), which matches.
- *Reported, not checked:* cross-user deduplication leaks whether content exists (Harnik, Pinkas and Shulman-Peleg 2010; Pulls 2011), and the advice is to keep deduplication inside each user's domain. This supports the D-058 trap: no fingerprint lookup across principals or audiences.
- **Effect:** the likely shape is page checksums from cksumvfs for accidental corruption, plus, if fingerprints are wanted, keyed fingerprints scoped to one principal and audience and deleted by erasure. Confidence 0.55 (medium-low), up from 0.40, after the first round.

**Evidence, second round (2026-11-14):** from research reports the owner pasted on 2026-11-14 (another model's output; only items marked *checked* were re-read live here the same day).
- *Checked:* `cksumvfs.c` has two entry points, `sqlite3_register_cksumvfs` for a static build and `sqlite3_cksumvfs_init` for a loadable extension; the report's "conflict" was these two. cksumvfs used to break WAL recovery by writing into WAL frames; check-in [e3bd1feccaee8ff2](https://sqlite.org/src/info/e3bd1feccaee8ff2) (2025-08-13) makes it "write checksums to the database file only". Diffing `cksumvfs.c` between the 3.50.4 and 3.51.0 tags shows the fix ships in SQLite 3.51.0, so a FAUNA build that uses cksumvfs needs 3.51.0 or later.
- *Checked:* Mem0 at commit `ccbe586` fingerprints memories with unkeyed MD5 (`mem0/memory/main.py`), stored as `metadata["hash"]` and used for de-duplication; FAUNA should not copy that.
- *Checked:* SQLite's [pragma page](https://sqlite.org/pragma.html): `secure_delete=FAST` leaves "forensic traces on freelist pages", and FTS3/FTS5 leave traces even with `secure_delete` on. The ICO's [right-to-erasure guidance](https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-to-erasure/) asks that backups be put "beyond use" when they cannot be overwritten at once.
- **Erasure protocol (input to P08):** `secure_delete=ON` (not FAST), FTS5's own `secure-delete` option, `VACUUM` when old residue must go, then `wal_checkpoint(TRUNCATE)` checked for success after the `VACUUM`. Device snapshots (APFS), Time Machine, and other backups need their own policy, since the engine cannot reach them.
- **Fingerprints:** keyed HMAC-SHA256 with one key per principal and audience; erasure deletes the record's own fingerprint. Deleting a key shared by many records is not record-level erasure.
- **Effect:** the factual questions this item named are answered; the design (cksumvfs pages, keyed scoped fingerprints, the erasure protocol) is at 0.75, and the owner decides whether a P00 slice is written.
- **Still to run (build-time acceptance):** a benchmark of three builds (no reserved bytes, 8 reserved bytes, cksumvfs on) and a fault test that flips a byte on disk and expects `SQLITE_IOERR_DATA`.
