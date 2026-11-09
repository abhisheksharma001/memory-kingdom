# Prior art: NVIDIA Auto Ontology — behaviour notes and lessons

Status: reference notes, written 2026-11-09. Not a design and not a dependency.

## Source

- Repository: [NVIDIA/auto-ontology](https://github.com/NVIDIA/auto-ontology). Shallow clone at commit `c447003` (2026-11-06), read 2026-11-09.
- License: Apache-2.0, the same as FAUNA. Its code is Python, so FAUNA takes ideas, not code. If code were ever reused, its notice and copyright lines would have to travel with it.
- As of 2026-11-09, `gh api repos/NVIDIA/auto-ontology` (live) reported 10,736 stars, 880 forks, and 96 open issues. The repository was created 2026-04-27 and last pushed 2026-11-07.
- NVIDIA presented it as part of its "Agent Knowledge Foundation" at GTC Berlin on 2026-10-21 ([The New Stack](https://thenewstack.io/nvidia-agent-knowledge-foundation), indexed copy read 2026-11-09).

## What it is

A semantic layer for agents that query company databases. It reads table schemas, column profiles, and sample values. An LLM drafts **terms** (business concepts mapped to columns), **SQL attributes** (reviewed formulas such as a revenue measure), and **relationships** (how tables join). People review the draft and mark items certified. At question time its agent retrieves the matching terms, writes SQL, checks it against the database, and returns the answer with the SQL. A `check_answerable` tool reports when the needed data does not exist, so the agent asks instead of inventing a number. It runs as four services plus Postgres with pgvector, and defaults to NVIDIA-hosted models.

It is not agent memory. It holds one current definition per business concept. It has no episodes, no reminders or commitments, no validity history, and no erasure. A bounded search of its Python source for intention, reminder, or episodic concepts found only ordinary English uses of those words.

## What people report (sample read 2026-11-09)

- Hacker News readers found the README hard to follow. Those who work with messy data called the idea useful but limited, because much real meaning lives in people's heads or in application code it does not read ([HN thread](https://news.ycombinator.com/item?id=50354140), read live; summary in [mewcp](https://mewcp.com/articles/nvidia-open-sources-auto-ontology-a-context-layer-for-sql-agents-806998), indexed copy).
- A hands-on test produced wrong SQL for 2 of 4 questions and reported that the agent ran a `DELETE` when asked to delete invoices ([Pondhouse Data, 2026-11-05](https://pondhouse-data.com/blog/nvidia-auto-ontology-text-to-sql), cached copy). Not reproduced here.
- A code read found that certification is recorded but never checked on the query path ([FDE Interviews, 2026-11-03](https://fdeinterviews.com/blog/nvidia-auto-ontology-semantic-layer-for-ai-agents), cached copy). **Checked here at `c447003`:** under its retrieval package the only "certif" match is an example string in a docstring, and the search service returns the flag for display only. The claim holds within that search.
- No accuracy results were published as of the 2026-11-04/05 reviews. A separate evaluation harness exists ([auto-ontology-eval](https://github.com/NVIDIA/auto-ontology-eval)).

## Lessons for FAUNA

| # | Behaviour seen | FAUNA disposition |
|---|---|---|
| 1 | A trust flag (certified) is shown but not enforced when answering. | **Adopt as a rule.** A trust or verification flag that is only displayed does not count. Every enforcement point needs a test that fails when its check is removed. PRD FR-24 clarification (v3.1). The intentions spec already gates cancel and acknowledge this way. |
| 2 | The agent loads only the terms and tables a question touches, instead of the whole schema. A user measured about 14,853 input tokens per question for the whole-schema approach on a 48-table database ([Medium, 2026-11-05](https://gnana70.medium.com/i-tested-nvidias-auto-ontology-why-ai-agents-get-business-data-wrong-ce3f30a9c98a), cached copy). | **Adopt.** PRD FR-63: every FAUNA read returns a short index under a byte budget; full content only on request. |
| 3 | `check_answerable` reports low coverage instead of guessing. | **Adopt.** PRD FR-64: when nothing in scope covers a request, FAUNA says so rather than returning weak matches. This also saves tokens. |
| 4 | Its evaluation asks every question twice with the same model, with and without the layer, scores both with a deterministic checker rather than an LLM judge, and lists which questions were fixed and which were broken. | **Adopt for R-3.** FAUNA's recovery evaluation uses the same design and also reports tokens per turn. |
| 5 | Model-facing MCP tools are read-only, and each call runs with the signed-in user's permissions. | **Already required** (FR-21). Carried into R-7 for the coding-agent adapter, where reminder writes are the only model-callable writes. |
| 6 | An LLM drafts the definitions and people certify them. | **Later.** Same shape as the review queue in [`llm-wiki.md`](llm-wiki.md) row 8. v1 makes no model call. |
| 7 | Four services, Postgres, pgvector, and hosted models. | **Rejected for FAUNA.** One Rust binary and SQLite (ADR-013). |
