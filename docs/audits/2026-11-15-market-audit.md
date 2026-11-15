# Market and competitor audit — 2026-11-15

Stamped 2026-11-15 22:17 IST (UTC+05:30). Audits the market and competitor claims in [`../../TRIAGE.md`](../../TRIAGE.md) and [`../../waves/wave-3-ai-memory-landscape-2026.md`](../../waves/wave-3-ai-memory-landscape-2026.md), written 2026-08-26, against live primary sources. Read only: [`../../PRD.md`](../../PRD.md) §2, §4.3, §12 and [`../research.md`](../research.md) R-1, R-2, R-6. File:line references are to commit `4f1d5b4`, before this audit's edits.

**Source labels.** *live* = fetched from the source on 2026-11-15. *cached (date)* = a search-index copy, with the date the index acquired it. *gh* = GitHub API or npm registry, queried 2026-11-15. *third-party* = a lead only; a vendor claim counts as verified only from the vendor's own page, repo, or paper. Every "as of" below means as of 2026-11-15 unless stated.

## Summary

1. **K5 is triggered.** Google's Gemini Tasks run on Gmail and topic events ("When my flight is delayed, notify me"), and ChatGPT team tasks run on Gmail and Slack events. Both are native, event-triggered follow-up layers. Neither is a deterministic, word-cued intention store tied to the memory store.
2. **K2 is not triggered.** No platform issues erasure receipts. Anthropic's server-side memory stores now keep an audit trail of deletions; its storage geography is US only.
3. **The three "gap" claims fail as written.** Open-source libraries now ship cue-fired reminders (humemory, Cuba-Memorys), signed erasure certificates (inspeximus, Lethe Delete, SuperLocalMemory), and Mem0 ships native decay and expiry.
4. Most of these open-source rivals are tiny (0 to 277 GitHub stars). The leaders by size (Mem0 69,009 stars; Hindsight 61,183) ship neither reminders nor receipts.
5. Wave 3 numbers that moved: Mem0 pricing (no self-serve paid tier now), Letta pricing, all LongMemEval and BEAM figures, the Gartner spend figure, and the EU AI Act high-risk date (now 2 December 2027).
6. The buyer half of the fatal fact is still not done: 0 of 10 interviews. R-1 was parked by the owner on 2026-11-15.
7. FAUNA as described in the brief (binary plus Claude Code hook) is not in this worktree: `engine/` is a library only, and the hook is ticket F-51.5 ([`../intentions-v1.md`](../intentions-v1.md) §11).

## Kill-criteria table

| Criterion (`../../TRIAGE.md` lines 97–100, 155–156) | Status | Evidence | Confidence |
|---|---|---|---|
| K1 — ≥4 of 10 interviewees say platform memory covers 12 months | **Not evaluated** | 0 of 10 interviews held. R-1 parked 2026-11-15 ([`../research.md`](../research.md) R-1 Status). | n/a |
| K2 — OpenAI or Anthropic ships residency + verifiable erasure receipts | **Not triggered** (closer than in August) | OpenAI: residency for Enterprise, Edu and API, but "Improved memory is not supported" under it ([help 9903489](https://help.openai.com/en/articles/9903489-data-residency-and-inference-residency-for-chatgpt), cached 2026-11-11); "OpenAI may retain logs of deleted saved memories for up to 30 days"; no receipt ([Memory FAQ](https://help.openai.com/en/articles/8590148-memory-faq), live). Anthropic: "Currently, `"us"` is the only available workspace geo" ([data residency](https://platform.claude.com/docs/en/manage-claude/data-residency), live). Managed Agents memory stores: "Every change to a memory creates an immutable memory version"; redact is for "fulfilling user deletion requests"; versions kept about 30 days ([memory](https://platform.claude.com/docs/en/managed-agents/memory), live); a delete leaves a version with operation `deleted` ([versions list](https://platform.claude.com/docs/en/api/beta/memory_stores/memory_versions/list), cached 2026-10-16). No signed receipt or certificate found. | Medium-high (docs read; no hands-on trial) |
| K3 — lifecycle engine < +5 pts LongMemEval-S over best OSS baseline | **Not run** | No FAUNA retrieval exists. Note: vendors now self-report 90–96 on LongMemEval-S, and one third-party site reports Gemini 3 Pro reading the full history scored 92.0 with no memory system ([aimemorybenchmark.com](http://aimemorybenchmark.com), third-party, cached 2026-11-15). If true, LongMemEval-S cannot show +5 for anyone; the threshold needs rethinking. | Low on the note |
| K4 — buyer pool < 500 orgs above $10k/yr | **Not evaluated** | No new buyer data. Gartner now says "only 17% of organizations have deployed AI agents today" ([Gartner](https://gartner.com/en/articles/hype-cycle-for-artificial-intelligence), cached 2026-11-14); this is not a buyer count. | n/a |
| K5 — OpenAI, Anthropic, or Google ships a native agent intention/follow-up layer | **Triggered** | Google: schedules are "Time-based", "Gmail monitors: schedule tasks to run when you receive an email that satisfies a Gmail filter", and "Topic monitors"; example "When my flight is delayed (condition), notify me"; limit 50; "except in the European Economic Area, Nigeria, Switzerland, and the United Kingdom" ([Gemini help 17094710](https://support.google.com/gemini/answer/17094710), live). OpenAI: team tasks "can respond to supported activity in connected apps, such as a new Gmail email or Slack message"; Business and Enterprise only; "Team tasks don't automatically inherit the creator's personal saved memories" ([help 20001540](https://help.openai.com/en/articles/20001540-creating-and-managing-team-tasks-in-chatgpt), live). Anthropic: time-based only (next table). | Medium-high that these exist; medium on fit (see note) |
| K6 — ≥6 of 10 rank forgotten follow-ups below top 3 | **Not evaluated** | 0 of 10 interviews. | n/a |

**K5 note, stated precisely.** K5's wording asks for "a native agent intention/follow-up layer (not just fact memory)". Gemini Tasks and ChatGPT team tasks meet that wording. What they are not: they watch outside apps (Gmail, Slack, news) rather than the agent's own event stream, a model runs the task, and OpenAI says the tasks do not use personal memory. Google's help page does not say whether schedules read Gemini memory. FAUNA's shape (deterministic word cues on the agent's own events, no model call) is not shipped by a platform, but it is shipped by small open-source projects (Gap claims, item 1). This note describes the difference; it is not a replacement thesis.

### Each lead from the brief, classified

| Product | Kind of follow-up | Source |
|---|---|---|
| OpenAI dots (2026-09-29; update 2026-11-03) | **Model-decided proactive.** "When you aren't actively working with it, your dot looks for ways to help in the background. We call this 'proactive research'", with read-only tools. Rolling out to Pro, Business Premium, Enterprise. No intention store described. | [openai.com](https://openai.com/index/introducing-dots), live |
| ChatGPT Dreaming | **Model-decided.** The page is dated **4 June 2026**, not 13 November (the index date). Users can give "instructions on what topics ChatGPT should bring up and when". First dreaming version April 2025; the new one is "Dreaming V3". | [openai.com](https://openai.com/index/chatgpt-memory-dreaming), live |
| ChatGPT scheduled tasks (personal) | **Time-based** ("at specific times (one-off or recurring) or via API"). Live page rendered only partly. | [help 10291617](https://help.openai.com/en/articles/10291617-scheduled-tasks-in-chatgpt), cached 2026-05-04 |
| ChatGPT team tasks | **Event-triggered** (Gmail, Slack), model runs the task, not tied to memory. | above, live |
| Claude memory | **Fact memory only**; no reminder or trigger text on the page. | [support 11817273](https://support.claude.com/en/articles/11817273), live |
| Claude Cowork scheduled tasks | **Time-based**: "hourly, daily, weekly, on weekdays, or manually". | [support 13854387](https://support.claude.com/en/articles/13854387-schedule-recurring-tasks-in-cowork), cached 2026-11-14 |
| Claude Managed Agents | **Time-based** scheduled deployments ("a cron `expression`"); memory stores have no trigger. | [scheduled deployments](https://platform.claude.com/docs/en/managed-agents/scheduled-deployments), cached 2026-11-14 |
| Meta Muse (US, 2026-09-08) | **Model-decided proactive**: "make suggestions unprompted and act on details that person only mentioned once". Wired quotes the app's memory file as holding "durable facts, preferences, and commitments" (third-party). | [about.fb.com](https://about.fb.com/news/2026/09/introducing-muse-personal-ai-agent/), live; [Wired](https://wired.com/story/metas-muse-is-better-at-surveilling-than-helping-me), cached 2026-11-14 |
| Gemini Tasks | **Event-triggered** (Gmail filter, topic monitor) and time-based; model runs the task. | above, live |

## Platform audit table, redone

Original: `../../TRIAGE.md` lines 177–183 (2026-08-26). Changes from August are in bold.

| Capability | OpenAI | Claude | Gemini |
|---|---|---|---|
| Deletion receipt / verifiable-erasure audit trail | [absent] — no receipt; deleted-memory logs kept up to 30 days (Memory FAQ, live) | **[partial, API only]** — Managed Agents memory versions record deletes and support redaction; no signed receipt (live). Consumer app: [absent] | [absent] in the app. Memory Bank (Cloud) keeps "memory revisions"; no receipt documented ([docs](https://docs.cloud.google.com/gemini-enterprise-agent-platform/scale/memory-bank), live) |
| Erasure propagates to derived artifacts | [absent as a guarantee] — "delete the saved memory and the chat where you first shared it. Also remove the information from any other sources"; "It can take time for deletion ... to propagate" (live) | **[absent]** — "When a conversation is deleted, including under a retention period, memory entries generated from it aren't removed" (live). August said [unclear] | [absent] — reviewed chats "are not deleted when you delete your activity ... retained for up to three years" ([privacy hub](https://support.google.com/gemini/answer/13594961), live) |
| User-selected residency | Enterprise, Edu, API only; **improved memory excluded** (cached 2026-11-11) | **API: storage US only; inference US or global** (live). Enterprise: "US-only inference" ([support 9797531](https://support.claude.com/en/articles/9797531-what-is-the-enterprise-plan), cached 2026-11-03). No EU storage | [absent] in the app; **Gemini Tasks not offered in EEA, CH, UK**. Memory Bank (Cloud) offers `eu` or `us` (live) |
| Event-conditioned prospective memory tied to the memory store | Personal tasks time-based; **team tasks event-triggered but explicitly not using personal memory** | [absent] — scheduled tasks and deployments are time-based | **[event-triggered tasks present]**; tie to memory not stated on the help page |
| Per-project scoping | **[confirmed]** — "Project-only memory to keep memory context limited to a specific project" (live). August said absent | [confirmed] — "Each project has its own memory" (live) | [not found] — account-level memory; **Memory Summary** added 2026-11-13 ([blog.google](https://blog.google/innovation-and-ai/products/gemini-app/google-wallet-gemini-app), cached 2026-11-13) |

What did not change: no platform issues an erasure receipt, and none propagates erasure to derived records as a stated guarantee.

## Gap claims

### 1. "Prospective/intention memory is absent across all ten surveyed products" (`../../TRIAGE.md:122`)

**Verdict: false as of 2026-11-15 for the market; still true for most of the ten named products.**

- Of the ten: Letta now has schedules; "Your agent can also schedule tasks itself", with a `--prompt "Remind me to check staging metrics..." --at "in 45m"` example. Time-based only ([docs.letta.com](https://docs.letta.com/configuration/schedules), cached 2026-11-13). Zep's derived "observations" include a "commitment" type, with no trigger ([help.getzep.com](https://help.getzep.com/observations), cached 2026-11-14). Searches of Mem0 and Supermemory docs found no reminder feature (search only; not a proof of absence).
- Outside the ten, shipped:
  - **humemory** (MIT, TypeScript, npm 0.2.16): "store an *intention* that fires on a **cue** (a time, or an event: opening a file, switching branch, hitting an error)"; a Claude Code `SessionStart` hook injects open loops; "LLMs are optional, not governors" ([npm](https://npmjs.com/package/humemory), cached 2026-09-27; gh: 0 stars, pushed 2026-11-14). This is the closest match to FAUNA v0.1 found.
  - **Cuba-Memorys** (Rust, Apache-2.0, MCP): "Prospective memory: triggers that fire on entity access, session start, or error match" ([glama](https://glama.ai/mcp/servers/LeandroPG19/Memorys/tools/memory_centinela), cached 2026-10-09; gh: 30 stars, pushed 2026-11-12).
- Research, all new since August: Pro-Memory, "a memory framework that separates maintaining future intentions from deciding when and how to realize them" ([arXiv 2611.05731](https://arxiv.org/abs/2611.05731), cached 2026-11-05); ProMemAgent with event- and time-based cues ([arXiv 2610.27400](https://arxiv.org/abs/2610.27400), cached 2026-11-14); Prospective Intention Store, which "puts lifecycle logic in code" and reports PM-Bench Set-F1 82.9% ([arXiv 2609.01272](https://arxiv.org/abs/2609.01272), cached 2026-11-14). PM-Bench is a public test for exactly FAUNA's beachhead.

### 2. "Decay policy native: gap confirmed — Mem0/Letta ship none natively" (`../../TRIAGE.md:39`, wave-3 line 139)

**Verdict: false for Mem0 as of 2026-11-15.** The cited source is a Hindsight blog dated 2026-05-21.

- Mem0 "Memory Decay" (Platform, per project, opt-in) scales ranking by 0.3× to 1.5×; "a soft ranking bias, never a filter" ([docs](https://docs.mem0.ai/platform/features/memory-decay), cached 2026-11-14). Mem0 "Memory Expiration" (Platform and OSS) hides a memory after `expiration_date`; "Expiration hides a memory, it does not delete it" ([docs](https://docs.mem0.ai/platform/features/memory-expiration), cached 2026-10-25).
- Supermemory: "Time-based — temporary facts drop after they expire" ([docs](https://supermemory.ai/docs/concepts/graph-memory), cached 2026-11-14). Zep: "Data expires on the schedule you set. Legal hold blocks deletion" ([getzep.com](https://getzep.com), cached 2026-11-14). Google Memory Bank: TTL (live).
- Letta: no native decay found (search only).

### 3. "Deterministic GDPR erasure cascade with receipts: unverified gap" (`../../TRIAGE.md:40`)

**Verdict: no longer a gap in open source; still a gap among the large vendors and platforms.**

- **inspeximus** (MIT, Python, MCP): "erases by subject including what declares it as lineage, and issues a certificate a reader verifies with the public key alone"; scope stated honestly: "Vector indexes, prompt logs, model weights and backups are outside the store" ([erasure page](https://dancenitra.github.io/inspeximus/erasure.html), live; gh: 8 stars).
- **Lethe Delete** (Apache-2.0, MCP): removes a subject from pgvector, Pinecone, RAG indexes and caches, re-queries, and "emits an Ed25519-signed, tamper-evident deletion certificate" ([llms.txt](https://lethe-delete.com/llms.txt), cached 2026-10-25). The vendor page was not fetched live.
- **SuperLocalMemory 4.0** (AGPL-3.0): per-owner erase with "a live physical re-query", receipt sealed with HMAC-SHA256; "Backup artifacts and remote peers are outside the current scope" ([arXiv 2608.08253](https://arxiv.org/abs/2608.08253), cached 2026-10-24; gh: 277 stars).
- **Mnemom**: cascade deletion with `GET /v1/agents/{agent_id}/deletion-status` and a retained deletion-request record; no certificate on the page ([docs](https://docs.mnemom.ai/guides/gdpr-data-subject-rights), live). It is an agent-trust platform, not a memory store.
- **Obliviate**: a hackathon project with signed, object-locked certificates ([glama](https://glama.ai/mcp/servers/vinayaksonthalia/obliviate), cached 2026-09-07). Low weight.
- IETF: `draft-saihm-memory-protocol-03` defines a FORGET receipt and two erasure classes, and is "not endorsed by the IETF" ([datatracker](https://datatracker.ietf.org/doc/draft-saihm-memory-protocol), cached 2026-10-27). `draft-durga-agent-ephemeral-lineage-00` (2026-11-02) defines signed compaction receipts for right-to-be-forgotten lineage ([datatracker](https://datatracker.ietf.org/doc/html/draft-durga-agent-ephemeral-lineage-00), cached 2026-11-04). Both are individual drafts with no standing.

### Leads checked that do not change a gap

- **Vayl** (Apache-2.0, MCP, SQLite or server): no decay, receipt, or reminder text on its docs page (live).
- **Memro** (source-available, "Developer preview"): `npx memro-cli connect`, MCP, coding agents; its home page does not state "no LLM call on write", so that lead is **not verified** (live).
- **Warp Agent Memory** (research preview): extracts facts when a conversation ends; personal, agent and team stores; no decay or reminder text (live).
- **Databricks Agent Memory** (Beta, 2026-10-20): sessions, memory, background "dreaming pipeline" ([blog](https://databricks.com/blog/introducing-agent-memory-databricks), cached 2026-11-14).
- **Redis Iris Agent Memory** (GA, 2026-11-04): "inspection, audit, and provenance"; "can also forget what it should not keep, such as personally identifiable information" ([PR Newswire](https://prnewswire.com/news-releases/redis-expands-redis-iris-to-give-ai-agents-the-memory-context-and-messaging-they-need-to-get-to-production-302925456.html), cached 2026-11-14). No receipt described.
- **Supermemory memory review queue**: inferred facts are "down-weighted in search until confirmed"; approve, decline, undo ([docs](https://supermemory.ai/docs/recall/memory-review.md), cached 2026-09-02).
- **Zep governance**: RBAC, ABAC on API keys and UserGroups, audit and API logs, content policies (closed beta) ([help.getzep.com](https://help.getzep.com/governance), cached 2026-11-14). ABAC is Enterprise only ([blog](https://getzep.com/blog/attribute-based-access-control), cached 2026-11-14).
- **Hindsight** (MIT, gh 61,183 stars): background consolidation into "observations"; deleting source memories deletes derived observations ([docs](https://hindsight.vectorize.io/0.7/developer/observations), cached 2026-10-22). Decay is a "Recency boost at retrieval"; eviction "None native" (its own table).
- **MemOS** (Apache-2.0, gh 12,406 stars): not read beyond GitHub metadata.
- **Membase**: not checked (no primary source found in the time spent).
- **Graphon Labs**: $35M Series A, total $43.3M, 2026-11-10; claims 93.9% LoCoMo (vendor via press) ([Business Wire on Morningstar](https://morningstar.com/news/business-wire/20261110959095/graphon-labs-raises-35m-series-a-to-accelerate-agi-with-persistent-intelligence), cached 2026-11-10; [TNW](https://thenextweb.com/news/graphon-labs-35m-series-a-ai-agent-memory), cached 2026-11-14). Enterprise multimodal memory; not a rival for reminders.
- Found and not in the brief: Claude Managed Agents **memory stores and Dreams** (above); Claude Code **auto memory**, on by default, per repository, "first 200 lines or 25KB" of the MEMORY.md index loaded each session ([docs](https://code.claude.com/docs/en/memory), cached 2026-11-15); **memcell** (Apache-2.0, npm 2.2.1, hooks + MCP for Claude Code, Cursor, Codex); **Mastra Observational Memory** (BEAM claims below); **Maximem Synap** (LongMemEval claim below).

## Numbers checked

| Claim (file:line) | Verdict | Now | Source |
|---|---|---|---|
| Mem0 cloud $19–249/mo (wave-3:12); "Mem0 self-serve tops at $249/mo" (TRIAGE:26) | **Changed** | Free (10,000 adds and 1,000 retrievals in the first 30 days; 50,000 and 10,000 a month with your own LLM key) and Custom. No listed paid self-serve tier | [mem0.ai/pricing](https://mem0.ai/pricing), live |
| Mem0 ~63k stars, Apache-2.0 (wave-3:12) | Changed / confirmed | 69,009 stars; Apache-2.0 | gh |
| Mem0 LoCoMo 91.6 vendor; ~49 LongMemEval third-party (wave-3:12, 30) | **Changed** | Vendor docs: LoCoMo 92.5, LongMemEval 94.4, BEAM 1M 64.1, BEAM 10M 48.6, at top_200 retrieval | [docs.mem0.ai](https://docs.mem0.ai/core-concepts/memory-evaluation), cached 2026-11-14 |
| Mem0 compliance (research.md R-1 "reported") | Two Mem0 pages disagree | One says "SOC 2 Type I and HIPAA compliant"; another says "SOC 2 Type II, GDPR, and HIPAA support for Enterprise plans". Both reported; not averaged | [mem0.ai/guide/enterprise…](https://mem0.ai/guide/enterprise-ai-memory-security-review-options) and [mem0.ai/guide/ai-memory-regulated…](https://mem0.ai/guide/ai-memory-regulated-workloads-infosec-review), both cached 2026-11-14 |
| Letta cloud ~$0.10/active agent/mo (wave-3:13) | **Changed** | Free (3 agents), Pro $20/mo (20 agents, $20 credits) | [docs.letta.com/pricing](https://docs.letta.com/pricing), live |
| Letta $10M seed, no later round (wave-3:88) | Confirmed (secondary) | $10M seed, Sep 2024 | S&P via search card, cached 2026-11-15 |
| Zep LongMemEval 63.8 (wave-3:14, 30) | **Could not verify current** | Third-party compilations list Zep 90.2 (2026, GPT-5.4) citing getzep.com/research; that page showed no scores on a live fetch | [getzep.com/research](https://www.getzep.com/research/), live; [maximem.ai](https://maximem.ai/evals), third-party, cached 2026-11-14 |
| Zep SOC 2 Type II + HIPAA (wave-3:91) | Confirmed | SOC 2 Type II; "HIPAA BAA (available with the Enterprise plan)"; Flex $125/mo with 50,000 credits; BYOC | [getzep.com/pricing](https://www.getzep.com/pricing/), live |
| Zep ~$2.3M war chest (wave-3:91) | Not checked | — | — |
| Supermemory ~99 research-only, 85.2 independent (wave-3:20, 30) | Partly confirmed | 85.2 now appears as Supermemory's own published LongMemEval (Gemini 3 Pro) in a third-party table; vendor page not read | [maximem.ai](https://maximem.ai/evals), third-party, cached 2026-11-14 |
| Supermemory pricing (research.md R-2 "reported") | **Confirmed** | Free ($5 credits), Pro $19, Max $100, Scale $399 with "SOC 2 · HIPAA BAA"; free self-hosted "supermemory local" up to 10,000 documents | [supermemory.ai/pricing](https://supermemory.ai/pricing), live |
| Supermemory $2.6–3M seed (wave-3:90) | Confirmed (secondary) | $3M across 2 rounds per S&P; TechCrunch $2.6M | S&P card, cached 2026-11-15 |
| Cognee $7.5M seed Feb 2026 (wave-3:16, 89 says €7.5M) | Sources differ | Third-party says "$7.5 million"; S&P says "$8.84M Seed". Both reported | [usecarly](https://usecarly.com/blog/cognee), cached 2026-11-13; S&P card, cached 2026-11-15 |
| Cognee pricing (research.md R-2 "$1.00 per million tokens") | **Changed / not found** | Free with 1M tokens and 1 workspace; $5 per extra workspace; per-million-token price not on the live page | [cognee.ai/pricing](https://www.cognee.ai/pricing), live |
| Licences (wave-3 table) | Confirmed | mem0, letta, graphiti, zep, cognee, MIRIX, memobase, MemOS Apache-2.0; supermemory, langmem, A-mem, hindsight MIT; honcho AGPL-3.0 | gh |
| LongMemEval public scores (wave-3:30) | **Stale** | Vendor self-reports cluster at 90–96 with different answer models: Synap 95.6, Mastra 94.87, Hindsight 94.6, Mem0 94.4, Honcho 90.4, Zep 90.2 | [maximem.ai blog](https://maximem.ai/blog/synap-number-one-longmemeval), vendor table of others' claims, cached 2026-11-14 |
| BEAM "Hindsight 64.1 vs next-best 40.6" (wave-3:32) | **Changed** | Mastra claims 83.3 (100K), 80.6 (1M), 66.4 (10M), top 10M 68.0 (Exabase); Mem0 claims 64.1 (1M), 48.6 (10M) | [mastra.ai](https://mastra.ai/research/observational-memory-beam), vendor, cached 2026-11-02; Mem0 docs above |
| Gartner 2026 agentic spend $201.9B, +141% (wave-3:83) | **Changed** | "AI agent software spending will reach $206.5 billion in 2026 and $376.3 billion in 2027" (May 2026). A 2026-11-12 Gartner table puts "AI Agents and Assistants" at $30B for 2026: a different category. Both reported | [Gartner 2026-05-05](https://gartner.com/en/newsroom/press-releases/2026-05-05-gartner-says-autonomous-business-and-artificial-intelligence-layoffs-may-create-budget-room-but-do-not-deliver-returns), [Gartner 2026-11-12](https://gartner.com/en/newsroom/press-releases/2026-11-12-gartner-forecasts-artificial-intelligence-infrastructure-spending-to-represent-59-percent-of-total-global-artificial-intelligence-spending-in-2027), cached 2026-11-14 and 2026-11-12 |
| >40% agentic projects canceled by end-2027 (wave-3:100) | Confirmed | Same prediction repeated 2026-10-02 | [Gartner](https://gartner.com/en/articles/ai-agent-reality-check), cached 2026-11-14 |
| ~8.6% truly in production, 79% active (wave-3:100; TRIAGE:22) | **Not found at Gartner** | Gartner: "only 17% of organizations have deployed AI agents today" (2026-09-29). The 8.6% came from a third-party summary | [Gartner](https://gartner.com/en/articles/hype-cycle-for-artificial-intelligence), cached 2026-11-14 |
| EU AI Act: Aug 2 2026 Annex III enforceable; Aug 2027 Annex I (wave-3:104; TRIAGE:111) | **Changed** | Regulation (EU) 2026/1744 (in force 27 July 2026): Annex III high-risk from **2 December 2027**; Annex I embedded from **2 August 2028**; Art. 50 transparency still 2 August 2026 | [EUR-Lex 2026/1744](https://eur-lex.europa.eu/eli/reg/2026/1744/oj/eng), cached 2026-11-08; [Cooley](https://cdp.cooley.com/digital-ai-omnibus-delays-key-deadlines-introduces-new-rules), cached 2026-11-13 |
| ChatGPT cross-chat memory unavailable in EU/EEA (wave-3:105; TRIAGE:52) | **Could not verify** | Memory FAQ (live) states no region rule. Dreaming V3 launched "to Plus and Pro users in the US" first | live pages above |
| "Claude/Mem0-style vendors sell EU hosting" (wave-3:105) | **Wrong for Anthropic's API** | Workspace storage geo is US only | live, above |
| ChatGPT Dreaming Jun 2026 (wave-3:24; TRIAGE:37) | Confirmed | Page dated 4 June 2026; "Dreaming V3" | live |
| New: Graphon Labs $35M Series A (2026-11-10) | New | Total $43.3M | above |
| Mem0 35M→186M calls/quarter; Claude Code ARR; 65% context drift; 66% support orgs; 41% AI SDRs; MCP spec revision; A2A 150+ orgs | Not checked | — | — |

## Top-products bar (item E)

FAUNA v0.1 as the brief describes it: a local Rust binary + SQLite + a Claude Code hook that fires word- and time-cued reminders, no model call. **Observation:** this worktree has [`../../engine/src/lib.rs`](../../engine/src/lib.rs) and no binary entry point or hook script. The due command and hook are tickets F-51.4 and F-51.5 ([`../intentions-v1.md`](../intentions-v1.md) §11). The verdicts below assume the brief's description once those land.

Leaders read: Mem0, Zep, Supermemory, Letta, Hindsight, Memro, and Claude Code / ChatGPT native memory.

| Table-stake | What leaders ship (as of 2026-11-15) | FAUNA v0.1 | Verdict |
|---|---|---|---|
| One-command install | Mem0 `npx mcp-add ... --url "https://mcp.mem0.ai/mcp"` ([docs](https://docs.mem0.ai/platform/mem0-mcp), cached 2026-11-14); Supermemory `/plugin install supermemory` ([docs](https://supermemory.ai/docs/integrations/claude-code), cached 2026-11-14); Hindsight `uvx --from hindsight-api hindsight-local-mcp` ([guide](https://hindsight.vectorize.io/guides/2026/04/16/guide-run-hindsight-as-a-local-mcp-server), cached 2026-11-14); Memro `npx memro-cli connect` (live) | No binary or installer yet | **Does not meet. Cheap to meet** (prebuilt binary or `cargo install` plus one hook line). Must have before anyone else uses it |
| Claude Code hooks (recall at session start, capture) | Supermemory plugin: session context, per-prompt recall, Stop-hook capture; humemory `SessionStart` | Session-start hook planned; capture planned (F-51.8b) | **Meets when F-51.5 lands.** Do not compete with Claude Code's built-in auto memory on fact recall; it is on by default |
| MCP server | Mem0 (hosted), Supermemory, Hindsight, Graphiti, Memro, inspeximus, Lethe, Cuba-Memorys | None by design in first steps ([`../research.md`](../research.md) R-7) | **Skip for owner-only use.** Expected by any outside developer; moderate cost later |
| SDKs (Python, TypeScript) | Mem0 `pip install mem0ai`, `npm install mem0ai`; Graphiti `pip install graphiti-core` | Rust library only | **Skip deliberately** while internal |
| Hosted option and free tier | All five vendors | None; invariant forbids a cloud service | **Skip deliberately** |
| Local, no API key | Supermemory local binary; Cognee local; Hindsight local still needs an LLM key ("You'll need an LLM API key"); Claude Code auto memory is local | Local, SQLite, no key | **Meets** |
| No model call on write | Most leaders call a model on write (Mem0 extraction, Hindsight, Graphiti) | Meets | **Real difference from the leaders, not from humemory, Cuba-Memorys, or inspeximus** |
| Published, reproducible benchmark | Mem0 open harness; Hindsight public runs; Mastra; Synap | None (R-3 open) | **Does not meet. Cheap to meet** with PM-Bench (intentions) or FAUNA's own deterministic fixtures. Do not chase LongMemEval-S |
| Docs a stranger can follow (quickstart, per-client pages, `llms.txt`) | Mem0 `llms.txt`; Supermemory per-harness pages | Internal docs only; no README by project rule | **Does not meet. Cheap** once the binary works |
| Licence | Apache-2.0 or MIT for most; Honcho and SuperLocalMemory AGPL; Memro source-available | [`../../engine/Cargo.toml`](../../engine/Cargo.toml) says Apache-2.0; no LICENSE file at repo root | **Cheap: add the LICENSE file** |
| Delete, export, audit | Mem0 audit logs (Custom plan); Zep retention, legal hold, audit logs; Anthropic memory versions; inspeximus and Lethe signed certificates | Planned (case 10 fixture), not built | **Skip for v0.1.** If erasure receipts stay a wedge, FAUNA starts behind open-source rivals |
| Expiry or decay | Mem0 expiry and decay; Supermemory time-based forgetting; Memory Bank TTL | Reminders have `expires_at`; no fact store | **Meets for reminders only** |
| Background consolidation ("dreaming") | OpenAI, Anthropic, Mem0 (Custom), Supermemory, Letta, Databricks | None; no model call by design | **Skip deliberately** |
| Compliance certificates | Zep, Supermemory Scale, Mem0 (claims differ) | None | **Skip** (no hosted service) |
| Works across coding agents | Supermemory, Mem0, Memro, memcell: Claude Code, Cursor, Codex | Claude Code first | **Optional; cheap** for any client with hooks |

Blunt reading: FAUNA v0.1 meets two bars (local, no model call) and misses the three cheapest (installer, docs, licence file). Its one feature, cue-fired reminders, is shipped by at least two small open-source projects and, in event-triggered form, by Google and OpenAI.

## What I did not check

- Hands-on trials of any product. Everything is documentation strength.
- Live vendor pages for Lethe Delete, Hindsight benchmarks, Zep's scores, and Graphon's site. Membase was not found.
- Full text of arXiv 2611.05731, 2610.27400, 2609.01272; abstracts only.
- Whether Gemini Tasks read Gemini memory (a third-party page says they use Personal Intelligence; not verified).
- Whether ChatGPT memory is available in the EU today.
- Claude Code ARR, Cursor ARR, Mem0 call volumes, support and SDR adoption figures, MCP spec revision, A2A membership, EU AI Act fine levels.
- Anthropic's "The components of agent memory" post (reported 2026-11-06 by a third party; not read).
- Buyer demand. No interviews were held.

## Proposed edits for the PRD agent

The PRD agent decides. Old text is quoted exactly from commit `4f1d5b4`. File names in the proposed text are relative to the file being edited, so they are written without links here.

1. **PRD.md §2, paragraph "One wedge".**
   Old: "**One wedge:** make the memory write path and lifecycle explicit, testable, and governable. Intentions are the beachhead use case; provable forgetting and scoped learning are the lifecycle consequences. Biological research informs design hypotheses; evaluations decide whether those hypotheses survive."
   New: keep the text and add: "As of 2026-11-15, TRIAGE kill criterion K5 is triggered: Google (Gemini Tasks with Gmail and topic monitors) and OpenAI (ChatGPT team tasks with Gmail and Slack triggers) ship event-triggered follow-ups, and small open-source libraries ship cue-fired reminders and signed erasure certificates. Intentions stay the first projection for the internal consumers; they are no longer evidence of an unserved market. Evidence: a link to docs/audits/2026-11-15-market-audit.md."
   Reason: the beachhead claim rests on a gap that no longer exists.

2. **PRD.md §2, paragraph "The original market sizing…".**
   Old: "The original market sizing and competitor claims remain historical research, not current facts. No new market or willingness-to-pay claim is made here. [RESEARCH R-1]"
   New: same, then "The 2026-11-15 audit corrects the competitor and regulatory claims; see a link to docs/audits/2026-11-15-market-audit.md."
   Reason: point readers to the dated corrections.

3. **PRD.md §4.3.**
   Old: "Its business continuation remains gated by buyer research. [RESEARCH R-1]"
   New: "Its business continuation remains gated by buyer research [RESEARCH R-1], and TRIAGE K5 was triggered on 2026-11-15 (Re-run #3)."
   Reason: a triggered kill criterion belongs next to the gate it affects.

4. **PRD.md §12, first row.**
   Old: "| Platform-native memory covers buyer needs | Buyer interviews and current-platform audit [RESEARCH R-1] | Apply TRIAGE kill criteria; internal Light Harness value is assessed separately |"
   New: "| Platform-native memory covers buyer needs | Platform audit re-run 2026-11-15: K5 triggered, K2 not; buyer interviews parked [RESEARCH R-1] | K5 applied: the standalone beachhead is dead pending re-triage; internal Light Harness and coding-agent value is assessed separately |"
   Reason: the row still describes the audit as pending.

5. **docs/research.md R-1, the "Not found" bullet.**
   Old: "- *Not found:* no platform or vendor page read offers erasure receipts, per-audience separation, or reminders. That is an absence of evidence, not proof."
   New: add a dated line under it: "- *Correction 2026-11-15 (market audit):* found since: signed erasure certificates in inspeximus, Lethe Delete and SuperLocalMemory; cue-fired reminders in humemory and Cuba-Memorys; event-triggered follow-ups in Gemini Tasks and ChatGPT team tasks. Evidence: a link to audits/2026-11-15-market-audit.md (relative to docs/)."
   Reason: the bullet is now wrong and R-1 is the flag that cites it.

6. **docs/research.md R-2, the "Reported, not checked" bullet.**
   Old begins: "- *Reported, not checked:* Letta $20 a month, or $20 per seat a month for teams; Supermemory $19, $100, and $399 a month plus metered tokens and queries; Cognee $1.00 per million tokens plus $5 per extra workspace;"
   New: add "- *Checked 2026-11-15:* Letta Free and Pro $20; Supermemory $0, $19, $100, $399; Cognee free with 1M tokens and $5 per extra workspace (no per-million-token price on the live page); Mem0 now lists only Free and Custom. Evidence: the audit."
   Reason: moves four anchors from reported to checked and records Mem0's change.

7. **docs/research.md R-6, Evidence list.**
   Add: "- *Checked 2026-11-15:* Anthropic API storage geo is US only; OpenAI data residency excludes improved memory; Google Memory Bank offers `eu`; Gemini Tasks are not offered in the EEA, Switzerland or the UK. Relevant to deployment C."
   Reason: residency facts for the processor question.

8. **docs/research.md R-3, after "Evidence addition (2026-11-14…)".**
   Add: "**Evidence addition (2026-11-15):** PM-Bench is a public prospective-memory benchmark (arXiv 2609.01272, Set-F1 metric); LongMemEval-S self-reports now cluster at 90–96, and one third-party site reports 92.0 with no memory system. The TRIAGE K3 threshold of +5 on LongMemEval-S may be unreachable for any system; consider PM-Bench for the intention projection."
   - **Correction 2026-11-15 (main session, read live):** PM-Bench itself is [arXiv 2607.12385](https://arxiv.org/abs/2607.12385) (Liu and Gabriel, "PM-Bench: Evaluating Prospective Memory in LLM Agents", COLM 2026; best agent 65.1% F1). arXiv 2609.01272 is a separate paper that reports a score on PM-Bench. `../research.md` R-3 and `../../PRD.md` §9 cite it this way.
   Reason: K3 as written may no longer measure anything.

9. **PRD.md and TRIAGE.md, EU AI Act timing.** Any text that says high-risk obligations apply from August 2026 should read 2 December 2027 (Annex III) and 2 August 2028 (Annex I), per Regulation (EU) 2026/1744. Art. 50 transparency stays 2 August 2026. No PRD line was found with the old date; the TRIAGE verdict line 111 has it (corrected in Re-run #3, not rewritten).
