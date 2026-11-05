# Wave 3 — AI Memory Technology Landscape, Frontier Research & Market Outlook (2024–2027)

*Research base: 4 parallel web-research agents (Aug 2026), citations inline. Covers: product landscape, frontier research, market/compliance outlook, production engineering patterns.*

---

## Part A — Agent memory products (2025–2026)

### Open frameworks
| Product | Architecture | Signature mechanism | Numbers / notes |
|---|---|---|---|
| **Mem0** | Vector-first + optional directed KG ("Mem0ᵍ") | LLM extracts candidate facts per turn; router picks ADD/UPDATE/DELETE/NOOP vs top-k similar existing | Vendor-reported LoCoMo 91.6; third-party run of official pkg ~49 LongMemEval; Apache-2.0; cloud $19–249/mo; most-deployed (~63k stars). [SAGE description](https://arxiv.org/html/2605.30711v2), [cross-system table](https://arxiv.org/html/2605.28969v1), [independent run](https://gamgee.ai/vs/mem0-vs-supermemory/) |
| **Letta (MemGPT)** | OS-style hierarchy: core blocks always in prompt (agent self-edits via `core_memory_append/replace`), recall = searchable transcript, archival = vector store paged via tools | 2025 **sleep-time compute**: idle-time agents asynchronously rewrite/organize memory between chats ([arXiv:2504.13171](https://github.com/noamt/kir/blob/main/PRIOR-ART.md)); cloud ~$0.10/active agent/mo |
| **Zep / Graphiti** | Temporal knowledge graph: episodic subgraph → entity/fact nodes with **bi-temporal edges** (`valid_at` vs ingestion; facts auto-invalidated on supersession) → community summaries | Retrieval composes cosine + BM25 + graph search; backends Neo4j/FalkorDB/Neptune; Graphiti OSS; reported LongMemEval 63.8 vs Mem0 ~49 ([architecture paper](https://arxiv.org/pdf/2603.25097), [note](https://github.com/chf3198/megingjord-harness/issues/3725)) |
| **LangMem** | Thin SDK over LangGraph `BaseStore`; semantic/episodic/**procedural** triad | Differentiator: agent rewrites its own system prompt from feedback; hot-path vs background consolidation; MIT |
| **Cognee** | ECL pipeline (Extract→Cognify→Load) into graph DB (Kuzu) + vector store (LanceDB); queries auto-route across both | $7.5M seed Feb 2026 ([blog](https://www.cognee.ai/blog/cognee-news/cognee-raises-seven-million-five-hundred-thousand-dollars-seed)) |
| **MIRIX** | Six typed stores (Core, Episodic, Semantic, Procedural, Resource, Knowledge Vault), manager agent per type + meta-manager; multimodal incl. screen captures | Paper: 85.4% LoCoMo, +35% over RAG ([arXiv:2507.07957](https://arxiv.org/abs/2507.07957)) |
| **A-MEM** | Zettelkasten: each memory = atomic note auto-linked bidirectionally; insertions **retroactively update** old notes' attributes | NeurIPS 2025; strong multi-hop ([arXiv:2502.12110](https://arxiv.org/abs/2502.12110)) |
| **Memobase** | User-profile memory: chat compiled into topic/subtopic-indexed profile + event timeline; raw transcript deleted by default | Fewest LLM calls; claimed LoCoMo 75.78 ([repo](https://github.com/memodb-io/memobase)) |
| **Supermemory** | Managed API; ASMR runs semantic+temporal+entity searches in parallel w/ LLM reranking every op | ~99 LongMemEval claim flagged research-only + costly; 85.2 independent ([critical analysis](https://arxiv.org/html/2604.21284v1)) |
| **Honcho** | Memory as social cognition: theory-of-mind user model alongside interaction history | ([docs](https://docs.honcho.to/), [benchmarking post](https://plasticlabs.ai/blog/research/Benchmarking-Honcho)) |

### Consumer assistants
- **ChatGPT**: saved memories (Apr 2024) → reference chat history (Apr 2025) → **Dreaming** (Jun 2026): background synthesis curates/stale-busts memories automatically; user-auditable list, per-chat toggles ([FAQ](https://help.openai.com/articles/8590148-memory-faq), [explainer](https://kingy.ai/news/openai-dreaming-chatgpt-memory-explained/)).
- **Claude**: Sep 2025 context editing + client-side **file-based memory tool** (markdown files inside customer-controlled infra) ([article](https://oltre.dev/articles/anthropic-adds-context-editing-and-file-based-memory-to-claude-1759184891957/)). Claude Code: CLAUDE.md/MEMORY.md git-versionable, re-read after compaction; known weaknesses: positional overflow as MEMORY.md grows, post-compaction drift ([issue #31409](https://github.com/anthropics/claude-code/issues/31409)).
- **Gemini**: Personal Context (Aug 2025) → Personal Intelligence (Jan 2026); account-level memory, manual Saved Info, Temporary Chats opt-out ([comparison](https://blog.memoryplugin.com/claude-vs-chatgpt-vs-gemini-memory/)).

### Benchmarks (read scores WITH their rig)
- **LoCoMo** (ACL 2024): multi-session dialogues up to 35 sessions/~600 turns; QA splits single-hop/multi-hop/temporal/open-domain + adversarial anti-hallucination. Caveat: vendors score a ~10-conv subset of the 50-conv release; judge prompt alone moves scores tens of points — read "LoCoMo 90+" with its rig ([counts](https://arxiv.org/html/2608.17911v1), [rig-dependence card](https://mnemoverse.com/docs/technology/benchmarks)).
- **LongMemEval** (ICLR 2025): 500 questions, seven abilities incl. knowledge updates, temporal reasoning, abstention; S=115k / M=1.5M-token histories. Public: Zep 63.8, Mem0 ~49, Supermemory ASMR ~99 (research-only); V2 extends toward task competence ([project page](https://xiaowu0162.github.io/longmemeval-v2/)).
- **MemBench**: does memory help or harm responses; factuality vs hallucination; construction/retrieval/perception; multi-user sessions ([arXiv:2506.21605](https://arxiv.org/abs/2506.21605)).
- **BEAM** (Oct 2025): conversations up to 10M tokens; only benchmark probing contradiction resolution + event ordering. Below ~500k tokens context-stuffing rivals dedicated memory; 10M tier discriminates. Claimed leader Hindsight 64.1 vs next-best 40.6 ([arXiv:2510.27246](https://arxiv.org/abs/2510.27246)).

### Storage layer
pgvector (embeddings co-located with relational data, HNSW since 0.5.0, single-transaction JOINs) · Qdrant (Rust, led filtered-search benchmarks at 100M vectors) · Pinecone (managed serverless) · Weaviate (built-in BM25+vector hybrid) · sqlite-vec (single-file embedded, local-first) · LanceDB (embedded columnar, Cognee default) ([benchmarks roundup](https://inductivee.com/blog/vector-database-performance-benchmarks-2025), [comparison guide](https://www.youngju.dev/blog/culture/2026-03-18-vector-database-comparison-pinecone-weaviate-chroma.en)).

### GraphRAG vs plain RAG
Vector RAG wins cost/latency for localized lookups; graphs win multi-hop, cross-session entity relations, temporal supersession, provenance. Graph indexing costs 5–10× more LLM calls; extraction errors compound; graphs rot without temporal edge management. Hybrid graph+vector reports up to +35% precision — de-facto 2026 posture (Mem0ᵍ, Graphiti, Cognee) ([tradeoff roundup](https://aithinkerlab.com/graphrag-vs-rag-the-ultimate-guide-to-building-reasoning-ai-search-in-2026/), [decision guide](https://usewire.io/blog/knowledge-graphs-vs-rag-when-graphs-win/)).

---

## Part B — Frontier research (2024–2026)

### Test-time memorization
- **Titans** (Behrouz et al., Google, Dec 2024): MLP neural long-term memory trained AT INFERENCE against incoming tokens; attention as short-term memory. Update = surprise-based gating (gradient magnitude of associative-prediction loss) + momentum + weight-decay forgetting; three integration variants (memory-as-context/gate/layer). Beats Transformers and Mamba2-class RNNs; scales beyond **2M-token context** with stronger needle-in-haystack ([arXiv](https://arxiv.org/abs/2501.00663)).
- Titans uses "**cold start**" — measure new token's surprise against prior state before erasing (vs Mamba2's full-erase forget gate); **Miras** generalizes the design space ([Miras](https://arxiv.org/html/2504.13173v1)); Hope/nested learning extends with self-modifying memory at multiple frequency loops.

### Parametric memory at scale
- **Memory Layers at Scale** (Meta FAIR, Dec 2024; ICML 2025): trainable sparse key–value lookup w/ product-key quantization — capacity without extra FLOPs; beats dense models with >2× compute budget; matches/beats MoE at equal compute; biggest gains on factual tasks; scaled to **128B memory parameters on 1T tokens** atop ≤8B bases ([arXiv](https://arxiv.org/abs/2412.09764)). Lesson: dedicate a cheap, editable, sparsely-addressed fact store instead of growing dense weights.

### KV-cache compression as implicit memory
- **MLA** (DeepSeek-V2, May 2024): jointly low-rank K/V compression cuts KV cache ~93.3% while beating GQA quality ([arXiv 2405.04434](https://arxiv.org/abs/2405.04434)).
- **NSA** (DeepSeek, Feb 2025; ACL 2025 Best Paper): natively trainable sparse attention fusing token compression + top-k block selection + sliding window via learned gates; up to **11.6× decode speedup at 64K context** ([arXiv](https://arxiv.org/abs/2502.11089)). Lesson: retention is a learned, gated policy — not a static append-only store.

### Continual learning
- Gradient Episodic Memory (Lopez-Paz & Ranzato 2017): small episode buffer constrains updates so loss on stored episodes never increases; A-GEM cheap variant ([arXiv](https://arxiv.org/abs/1706.08840)); siblings EWC/SI, progressive nets.
- **LoRA adapters as episodic slots**: O-LoRA orthogonality; InfLoRA (CVPR 2024) subspace isolation; 2025–26 sparse experts + GMM routing + replay-free dynamic-memory LoRA ([survey](https://arxiv.org/html/2604.16171v3)).
- Position paper (Feb 2025): **episodic memory is the missing piece** for LLM agents — event segmentation, temporal ordering, consolidation unsolved ([arXiv 2502.06975](https://arxiv.org/abs/2502.06975)).

### Neurobiology-grounded retrieval
- **HippoRAG** (NeurIPS 2024): hippocampal indexing theory operationalized — LLM OpenIE builds KG index, Personalized PageRank spreads activation for single-step multi-hop; ~20% multi-hop gain at fraction of iterative-retrieval cost ([arXiv](https://arxiv.org/abs/2405.14831)).
- **HippoRAG 2 / "From RAG to Memory"** (Feb 2025, ICML): integrates passages deeper into graph; fixes HippoRAG's factual-recall regression; +7% associative accuracy over best embedding model — framed as **non-parametric continual learning** ([arXiv](https://arxiv.org/abs/2502.14802)).
- **MemoRAG** (WWW 2025): light "memory model" holds compressed global KV-cache of corpus, drafts clues steering heavy LLM retrieval; scales to millions of tokens ([arXiv](https://arxiv.org/abs/2409.05591)).

### Agent-memory canon
- **Generative Agents** (Park et al., UIST 2023): retrieve by recency (exp decay) × importance (LLM-judged 1–10 at write time) × relevance (embedding); periodic reflection synthesizes higher-level retrievable memories ([paper](https://arxiv.org/pdf/2304.03442)).
- **Voyager** (2023): procedural memory as library of verified executable code skills, embedding-indexed, automatic curriculum; **3.3× unique items, 15.3× faster** tech-tree progress vs baselines in Minecraft ([paper](https://arxiv.org/pdf/2603.29093)).
- **Reflexion** (NeurIPS 2023): failure triggers natural-language post-mortem stored in episodic buffer, prepended to next attempt; **91% vs 80%** pass@1 on HumanEval without weight change ([survey summary](https://arxiv.org/html/2603.07670v1)).
- MemInsight autonomous attribute annotation: +34% recall over RAG on LoCoMo ([curated list](https://github.com/Anandesh-Sharma/awesome-agentic-memory)).

### World models & latent replay
- DreamerV3 (Hafner et al., Nature 2025): RL policies trained from replay buffer of LATENT states; long-horizon control across domains ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC12003158/)). Dual-buffer replay management under fixed budget (ARROW); prioritized generative replay (ICLR 2025); offline "sleep"-phase skill consolidation between active periods; CLS-inspired episode→semantic conversion without identity drift ([ARROW](https://arxiv.org/html/2603.11395v3), [sleep skills](https://arxiv.org/html/2606.17493v1), [CLS pipeline](https://arxiv.org/html/2607.01988v1)).

### Taxonomies
- **CoALA** (Sumers et al. 2023): canonical four-way split — working / episodic / semantic / procedural ([arXiv 2309.02427](https://arxiv.org/abs/2309.02427)).
- **"Memory in the Age of AI Agents"** (Hu et al., Dec 2025): organizes by form (token/parametric/latent) × function (factual/experiential/working) × dynamics (formation/evolution/retrieval) ([arXiv 2512.13564](https://arxiv.org/abs/2512.13564)).

---

## Part C — Market outlook 2026–2027

### Size & growth
- AI-agents market: $7.6B (2025) → $182.9B by 2033, 49.6% CAGR ([Grand View](https://www.grandviewresearch.com/industry-analysis/ai-agents-market-report)); agentic AI specifically: $19.33B (2026) → $205.88B (2033) ([MarketsandMarkets](https://www.marketsandmarkets.com/Market-Reports/agentic-ai-market-208190735.html)); Gartner pegs 2026 agentic spend at **$201.9B (+141% YoY)**, overtaking chatbot spend by 2027.
- Memory/context layer = emerging subcategory without consensus TAM; Bessemer names memory "the new moat" ([Mnemoverse landscape](https://mnemoverse.com/docs/research/market-landscape)).

### Funding (latest rounds)
- **Mem0**: $24M total ($20M Series A led by Basis Set + YC/Peak XV, Oct 28 2025); API calls 35M Q1 2025 → 186M Q3 2025 (~30% MoM) ([TechCrunch](https://techcrunch.com/2025/10/28/mem0-raises-24m-from-yc-peak-xv-and-basis-set-to-build-the-memory-layer-for-ai-apps/)).
- **Letta**: $10M seed (Felicis, Sep 2024); no later round confirmed mid-2026.
- **Cognee**: €7.5M seed extension Feb 2026 (Pebblebed; ex-OpenAI founding engineer Pamela Vagata, ex-FAIR Keith Adams).
- **Supermemory**: $2.6–3M seed Oct 2025 (Susa/Browder/SF1.vc) ([TechCrunch](https://techcrunch.com/2025/10/06/a-19-year-old-nabs-backing-from-google-execs-for-his-ai-memory-startup-supermemory/)).
- **Zep**: smallest war chest (~$2.3M) but SOC 2 Type II + HIPAA; deprecated OSS Community Edition Apr 2025; Graphiti MCP Server v1.0 Nov 2025.

### Adoption drivers
- Support: 66% of support orgs run AI agents in 2026 (vs 39% 2025); Intercom Fin ~51% resolution @ ~$0.99/resolution; Klarna automated ~67% of chats then partially walked back ([stats roundup](https://www.digitalapplied.com/blog/ai-customer-support-statistics-2026-adoption-roi-data)).
- Sales: 41% of enterprise B2B teams had ≥1 AI SDR in production Q1 2026 (12% a year earlier).
- Coding agents = revenue engine: Cursor ~$2B ARR; Claude Code ~$2.5B ARR Feb 2026 → ~$8B May 2026, 54% share; memory-first coding agents top Terminal-Bench ([field study](https://github.com/ianhxu/agentic-engineering-field-study/blob/main/02-context-engineering.md)).
- One cited stat: **65% of agent failures trace to context drift, not model quality** ([Value Add VC](https://valueaddvc.com/blog/the-ai-memory-problem-how-startups-are-solving-for-persistent-context)).

### Analyst warnings
- **>40% of agentic-AI projects canceled by end-2027** — cost, unclear ROI, inadequate risk controls; first Hype Cycle puts agents at Peak of Inflated Expectations ("agent washing" widespread) ([Gartner via MarTech](https://martech.org/gartner-40-of-agentic-ai-projects-will-fail-making-humans-indispensable/)). Only ~8.6% of enterprises have agents truly in production though 79% report active deployments — pilot-to-production gap is where memory/governance sells.

### Compliance shaping design
- GDPR Art. 17 erasure architecturally hard: personal data spreads across embeddings/graph edges/caches/derived artifacts; embeddings treated as personal data (inversion attacks); deletion requires provenance tracking most systems lack ([OctaMem](https://octamem.com/blog/gdpr-right-to-erasure-ai-memory), [Atlan governance](https://atlan.com/know/ai-agent-memory-governance/)).
- EU AI Act: Aug 2 2026 — Annex III high-risk obligations + Art. 50 transparency (disclose AI; disclose when memory/personalization used) enforceable; fines up to €35M/7% turnover; Aug 2027 Annex I fully applies ([timeline](https://anomity.ai/blog/eu-ai-act-ai-agents-guide/)).
- ChatGPT cross-chat memory still unavailable in EU/EEA while Claude/Mem0-style vendors sell EU hosting — region-scoped memory is a differentiator.

### Interoperability
- **MCP won** the tool/memory-server layer (OpenAI, Google, Microsoft, AWS all support; spec rev 2026-07-28); memory vendors ship MCP servers as default integration. A2A v1.0 under Linux Foundation, 150+ orgs, in Azure AI Foundry + Bedrock AgentCore.
- Platform-native memory APIs compress startup whitespace from above (OpenAI dreaming Jun 2026; Anthropic file-based memory tool Sep 2025 + memory import tool Mar 2026). Portable "memory wallet" judged economically/technically infeasible for now ([Mnemoverse](https://mnemoverse.com/docs/research/market-landscape)).

### Documented complaints / gaps (the opportunity)
- **Benchmark integrity crisis**: Mem0 LoCoMo SOTA claims disputed by Zep; independent audits found unreproducible platform scores; LongMemEval itself flagged for methodological flaws ([Zep rebuttal](https://blog.getzep.com/lies-damn-lies-statistics-is-mem0-really-sota-in-agent-memory/), [locomo-audit](https://github.com/dial481/locomo-audit/blob/main/methodology/reproducibility.md)).
- **Poisoned/hallucinated recall**: persistent false-memory implantation demonstrated against ChatGPT enabling exfiltration ([Anvilogic/Tenable](https://www.anvilogic.com/threat-reports/chatgpt-memory-manipulation-flaw)).
- **Cross-user bleed precedent**: OpenAI Redis bug leaked other users' chats (2023, confirmed by Altman); wrapper app exposed hundreds of millions of chats Jan 2026 ([PCMag](https://www.pcmag.com/news/openai-confirms-leak-of-chatgpt-conversation-histories), [404 Media](https://www.404media.co/massive-ai-chat-app-leaked-millions-of-users-private-conversations/)).
- **Cost/staleness**: quadratic prefill compounds across multi-agent contexts; stale history dominates input spend; OpenAI "dreaming" exists because saved memories go stale ([cost analysis](https://leanlm.ai/blog/long-context-cost-management)).
- Governance gap: agents calling Neo4j-class MCP tools often fail to pass user identity downstream ("identity vacuum") — tenant isolation can't be assumed upstream ([Atlan](https://atlan.com/know/ai-agent/agent-context-layer-tools-compared/)).

---

## Part D — Production engineering patterns

### Tiered storage
- Object-storage-native tier is the shift: Turbopuffer serves 3.5T+ docs from S3/GCS at ~$70/TB-month vs ~$700 RAM-native; AWS S3 Vectors targets ~90% savings ([jxnl analysis](https://jxnl.co/writing/2025/09/11/turbopuffer-object-storage-first-vector-database-architecture/), [Zilliz](https://zilliz.com/blog/will-amazon-s3-vectors-kill-vector-databases-or-save-them)). Letta split: hot agent blocks Postgres/pgvector, archival TurboPuffer.
- Canonical three tiers: DRAM hot index fragments (µs) → NVMe warm → object-store cold raw traces; index fragments separated from vector payloads ([survey](https://arxiv.org/html/2601.01937v1)).

### Index tuning
- HNSW: 1–5 ms queries but full vectors in DRAM cap practical scale ~100–200M vectors. DiskANN/Vamana: SSD-resident + PQ RAM summary, billions of vectors, 5–15 ms; at scale DiskANN recall beats HNSW (0.9953 vs 0.9799 @1M) ([Couchbase DiskANN primer](https://www.couchbase.com/blog/diskann/), [CSCS eval](https://www.cscs.ch/fileadmin/user_upload/external/hpc-ai/20260422/08_wd_ranous.pdf)). Quantization ladder: int8 ≈4× smaller minimal loss; binary ≈32×, needs two-phase oversample-and-rescore ([Weaviate BQ](https://weaviate.io/blog/binary-quantization), [Qdrant](https://qdrant.tech/articles/binary-quantization/), [OpenSearch rescoring](https://docs.opensearch.org/2.17/search-plugins/knn/approximate-knn/)).

### Multi-tenant isolation
- Enforce tenancy BELOW app code: Postgres row-level security so a buggy WHERE clause can't leak; Pinecone namespaces + metadata filtering ([RLS guide](https://oneuptime.com/blog/post/2026-01-25-row-level-security-postgresql/view), [hardening guide](https://beyondscale.tech/blog/vector-database-hardening-pinecone-pgvector-guide)).
- Vectors are NOT privacy: Vec2Text inversion reconstructs ~92% exact match on short inputs given raw-vector access ([zero-leakage pipeline guide](https://dev.to/jaipalsingh/private-rag-deployment-building-zero-leakage-retrieval-pipelines-for-enterprise-2ibn)).

### Event sourcing & conflicts
- Append-only immutable events; state rebuilt by replay; projections serve reads; optimistic concurrency → audit trail, time-travel, crash recovery free ([Microsoft Learn pattern](https://learn.microsoft.com/en-us/azure/architecture/patterns/event-sourcing)).
- Bi-temporal edges (`valid_at`/`expired_at`/`invalid_at`; contradictions invalidate rather than delete): +18.5% accuracy on LongMemEval-type questions; context compression 115k→1.6k tokens ([Zep paper](https://arxiv.org/html/2501.13956v1)).
- Conflict policy default for semantic facts: **recency-wins-with-explicit-invalidation** (write new, mark old invalid, keep auditable); CRDTs only for commutative deltas; LWW common mesh default ([Hindsight consolidation analysis](https://hindsight.vectorize.io/blog/2026/05/21/agent-memory-consolidation)).

### Decay, TTL, compaction
- Four consolidation levers — importance (write-time gate), merge/entity-resolution, decay, eviction; most systems explicit about retrieval, silent about these — where production drift lives. Decay shapes: exponential (Ebbinghaus), linear, or step via event-driven invalidation (Zep's strength; Mem0/Letta ship none natively). Compaction: MemGPT summarizes at 90% fill; TencentDB batched scheduled extraction cut tokens −61.4%; Mem0 extract→consolidate yields +26% over OpenAI memory, −91% p95 latency ([Hindsight](https://hindsight.vectorize.io/blog/2026/05/21/agent-memory-consolidation)).
- Rule: **eviction is a compliance tool, not a performance tool**; TTL/LRU is a cost patch masking weak consolidation.

### PII redaction
- Layered regex + NER detection BEFORE chunking and embedding — store never holds unredacted vectors; typed placeholders (`[PERSON]`, `[DATE]`) mapped consistently per entity, never opaque `[REDACTED]` ([Proof of Tech](https://proofoftech.org/blog/pii-redaction-retrieval/)). Standard toolkit: Microsoft Presidio; gaps: domain-specific identifiers, secrets in code ([PlanTwin](https://arxiv.org/html/2603.18377v2)). OWASP LLM Top-10 2025: Prompt Injection #1, Sensitive Information Disclosure #2 (up from #6).

### Observability & evals
- Retrieval quality: hit-rate@k, recall@k, MRR, nDCG; sudden drops = stale index or embedding drift. Memory-specific signals: per-turn retrieval count, per-turn token usage (should stay FLAT as index grows), entity-resolution merge rate, fact-invalidation events, retrieval cache hit rate ([Hindsight](https://hindsight.vectorize.io/blog/2026/05/21/agent-memory-consolidation)).
- Eval harness: hold backbone constant, swap memory strategy (none vs summary vs retrieval vs full system); unified frameworks re-implementing 10 methods exist; synthetic contradiction injection ("migrated Postgres→MySQL March 14") regression-gated in CI ([A/B protocol](https://arxiv.org/html/2606.04536v1), [unified framework](https://arxiv.org/html/2604.01707v1)).

### Security failure modes
- Poisoned persistent memory durable: cross-session memory-poisoning attacks averaged **50.46% attack success / 41.05% reuse success**; self-reinforcing injections ("Zombie Agents") re-write themselves after eviction; SpAIware persisted injected content in ChatGPT memory; BadRAG corpus poisoning 98.2% success poisoning 0.04% of docs ([poisoning study](https://arxiv.org/html/2606.04329v1), [zombie agents](https://arxiv.org/html/2602.15654)).
- Defenses: MemLineage taint-tracks untrusted provenance into stored memories, enforced at retrieval; MemAudit post-hoc causal attribution + structural anomaly detection ([MemLineage](https://arxiv.org/html/2605.14421v1), [MemAudit](https://arxiv.org/html/2605.23723)).
- Cost control: fact-level storage (26k-token history → ~1.8k facts), importance gating at write time, flat token-per-turn budgets beat naive retention by >90% ([token optimization notes](https://github.com/mickeyyaya/evolve-loop/blob/main/knowledge-base/research/token-optimization-2026/part1-context-compression.md)).
