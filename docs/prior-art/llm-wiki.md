# Prior art: llm_wiki — clean-room behaviour notes

Status: reference notes, written 2026-11-07. These notes describe what llm_wiki does, in our own words, with links to the exact lines. They are not a design and not a dependency. No llm_wiki code, prompt, or test is copied into FAUNA ([ADR-014](../../DECISIONS.md#adr-014--clean-room-use-of-gpl-prior-art)).

## Source

- Repository: [nashsu/llm_wiki](https://github.com/nashsu/llm_wiki), commit [`e08cfce`](https://github.com/nashsu/llm_wiki/tree/e08cfce65aad8b76b13546a081c1a8d4422b70c3) (release v0.6.13, published 2026-10-22).
- Read on 2026-11-07 from a local clone kept outside this repository (~/Projects/reference/llm_wiki on Abhishek's Mac).
- License: GNU GPL v3.0 (its LICENSE file: "Copyright (C) 2024-2026 Yong Su"). FAUNA is Apache-2.0 (ADR-007), so code cannot move across.
- As of 2026-11-07, `gh api repos/nashsu/llm_wiki` (live) reported 21,437 stars, 2,435 forks, and 299 open issues. Popularity is not an evaluation result.

Links below use the base `https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/`.

## What it is

A desktop application (Tauri v2: Rust backend, React and TypeScript frontend) that implements Andrej Karpathy's "LLM Wiki" pattern. Raw source documents stay unchanged. An LLM reads each source and writes or updates interlinked markdown pages (entities, concepts, summaries). A schema file and a purpose file tell the LLM how to maintain the wiki. The human curates sources and asks questions; the LLM does the bookkeeping.

It is a document-to-knowledge compiler for a person. It is not an agent memory lifecycle layer. A bounded search of its src/lib folder at that commit found no intention or reminder concept and no principal, tenant, or audience scoping. Every ingest calls an LLM at least twice (analysis, then generation).

## Clean-room rule

- **Allowed:** read llm_wiki locally; describe its behaviour in our own words with links; design FAUNA features from these notes.
- **Not allowed:** copy, paste, translate, or closely paraphrase its source code, prompts, or tests into FAUNA; vendor or link its code; open llm_wiki source in the same session that writes the matching FAUNA code. The builder works from these notes and FAUNA's own specs.
- Calling a running llm_wiki over its local API would not be linking. FAUNA does not plan to do it.
- This is a working rule, not legal advice. Get qualified advice before a commercial release that relies on this lineage.

## Observed behaviour

| # | Behaviour | Evidence | FAUNA disposition |
|---|---|---|---|
| 1 | Three layers: immutable raw sources, LLM-owned wiki pages, schema and purpose rules. | [README.md#L69-L80](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/README.md#L69-L80) | **Confirms.** Same shape as PRD §6: the source log is truth and projections are derived. Nothing new to build. |
| 2 | Every generated page lists the raw files it came from in a `sources` frontmatter list. | [README.md#L132](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/README.md#L132) | **Confirms.** FAUNA already requires source trace IDs on every derived memory. |
| 3 | When a page is regenerated, the `sources`, `tags`, and `related` lists are unioned by plain code, never by the LLM. `type`, `title`, and `created` are forced back to their first values. | [src/lib/page-merge.ts#L31](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/page-merge.ts#L31), [#L45](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/page-merge.ts#L45) | **Adopt now.** FAUNA projection provenance and identity fields are written by deterministic code only. Applies to the IN projection in [`../intentions-v1.md`](../intentions-v1.md). |
| 4 | Page bodies are revised by an LLM rewrite. A merge shorter than 70% of the longer input is rejected; the fallback keeps the new body and writes a timestamped backup of the old page in a .llm-wiki/page-history folder. | [src/lib/page-merge.ts#L54](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/page-merge.ts#L54), [src/lib/ingest.ts#L3489-L3497](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/ingest.ts#L3489-L3497) | **Reject as a revision model.** An overwrite loses lineage. FAUNA FR-7 and FR-14 write a new linked version and keep the old one. |
| 5 | Contradictions are noted in page prose, tracked on a query page, and raised as review items. Pages carry no validity or supersession fields. | [src/lib/templates.ts#L63-L67](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/templates.ts#L63-L67), [src/lib/ingest.ts#L2341](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/ingest.ts#L2341) | **Adapt later.** Raising a contradiction for review is useful. FAUNA also records validity and supersession (FR-7). |
| 6 | Each source's content is hashed with SHA-256. An unchanged source is skipped on re-ingest, and the cache records which pages it wrote. | [src/lib/ingest-cache.ts#L7-L29](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/ingest-cache.ts#L7-L29) | **Adapt later.** A content digest beside `event_id` could stop identical content re-sent under a new id from creating duplicate projections (FR-1). Not in IN v1. |
| 7 | Deleting a source removes pages whose only source it was. Pages with other sources keep their whole body and only lose that source's name from `sources`. Dead links and index lines are stripped. Embeddings are removed only for deleted pages. | [src/lib/source-lifecycle.ts#L546-L551](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/source-lifecycle.ts#L546-L551), [#L618](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/source-lifecycle.ts#L618), [src/lib/source-delete-decision.ts#L33](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/source-delete-decision.ts#L33) | **Reject as erasure; keep as a test idea.** Text derived from the deleted source survives in shared pages, and page-history backups keep old text. FAUNA erasure (FR-25, case 10) must rebuild shared projections from the remaining sources and name every backup copy on the receipt. Proposed acceptance line in PRD §7.5. |
| 8 | Ingest proposes review items of four types (contradiction, duplicate, missing page, suggestion). The allowed actions are fixed ("Create Page" or "Skip"). A sweep later auto-resolves items by rules, then by an LLM. | [src/lib/ingest.ts#L2612-L2615](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/ingest.ts#L2612-L2615), [src/lib/sweep-reviews.ts#L6-L7](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/sweep-reviews.ts#L6-L7) | **Adapt later.** A control-plane review queue with a fixed action set fits FR-22. No LLM auto-resolve while v1 allows no model calls. |
| 9 | Lint has a deterministic part (orphan page, broken link, page with no outgoing links) and an LLM part (contradiction, stale claim). | [src/lib/lint-structural-core.ts#L10](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/lint-structural-core.ts#L10), [src/lib/lint.ts#L278-L279](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/lint.ts#L278-L279) | **Adapt later.** Deterministic consolidation checks over FAUNA projections (a projection whose sources are all gone, a dangling reference). The LLM part waits. |
| 10 | Likely-duplicate entity pages are grouped by an LLM; the user confirms; the merge rewrites every link. | [src/lib/dedup.ts#L1-L27](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/dedup.ts#L1-L27) | **Later, ID store.** FR-5 already says: record an unresolved conflict rather than merge silently. |
| 11 | Retrieval: token search, optional vectors (LanceDB), then graph expansion weighted direct link 3.0, shared source 4.0, common neighbours 1.5, same type 1.0, then a token budget. The README claims recall rose from 58.2% to 71.4% with vectors; no dataset or harness is disclosed. | [src/lib/graph-relevance.ts#L34-L36](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src/lib/graph-relevance.ts#L34-L36), [README.md#L199-L232](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/README.md#L199-L232) | **Defer.** The recall claim is unverified. FAUNA retrieval channels wait for R-3; graph storage stays deferred (ADR-010). "Shared source" as a ranking signal is a cheap R-3 candidate. |
| 12 | A local HTTP API on 127.0.0.1 port 19828 compares its token in constant time and can optionally allow unauthenticated reads. A bundled MCP server wraps that API. | [src-tauri/src/api_server.rs#L593](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src-tauri/src/api_server.rs#L593), [#L665](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/src-tauri/src/api_server.rs#L665) | **Reference only.** The Light Harness sidecar may not use TCP (NFR-15). The coding-agent adapter transport is open under R-7. |
| 13 | The store is plain markdown that opens as an Obsidian vault, so a person can read and browse it. | [README.md#L79](https://github.com/nashsu/llm_wiki/blob/e08cfce65aad8b76b13546a081c1a8d4422b70c3/README.md#L79) | **Adapt later.** A read-only markdown export of projections would help operator inspection (FR-22). Not a storage format. |

## Is it "the best memory"?

For its job, compiling a person's documents into a maintained wiki, it is the best-known open implementation of the pattern by popularity. It does not address FAUNA's frozen goal:

- **Commitments (Success 1):** no intention or reminder concept was found.
- **Revising stale knowledge (Success 2):** revisions overwrite page bodies; there is no validity history (rows 4 and 5).
- **Verifiable erasure (Success 3):** deleting a source leaves derived text in shared pages and in backups (row 7).
- **Scope isolation (case 7):** no principal or audience scoping was found.
- **No hot-path model call (NFR-2) and the $0 ceiling:** every ingest needs an LLM.

The repository discloses no benchmark against other memory systems. Its one recall number has no published dataset or harness.

## What FAUNA takes, and when

- **Now (PRD v3.1):** row 3 as the deterministic provenance rule for the IN projection; row 7 as a lesson written into the erasure requirement; rows 1 and 2 as confirmation of the existing model; the clean-room rule (ADR-014).
- **Later, each behind its own ticket and gate:** rows 5, 6, 8, 9, 10, 13; row 11's shared-source signal inside R-3.
- **Rejected:** LLM overwrite as the revision model (row 4); an LLM call on every write.
