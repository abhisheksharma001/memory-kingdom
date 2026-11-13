# Prior art: PageIndex — retrieval without vectors

Status: reference notes, written 2026-11-14. Not a design and not a dependency.

## Source

- Repository: [VectifyAI/PageIndex](https://github.com/VectifyAI/PageIndex). As of 2026-11-14, `gh api repos/VectifyAI/PageIndex` (live) reported about 40,408 stars, MIT licence, Python, last pushed 2026-11-13. README read live the same day.
- Its README lists a local SDK mode that uses the caller's own LLM API key, a cloud service, and a "Page Search API" (October 2026). Its claim of a 97% token cut is the vendor's own and is not checked here.

## What it is

It builds a table-of-contents tree for each long document. At question time an LLM reads the tree and chooses which branch to open, the way a person turns to the right chapter, and then answers from the original section. There is no vector database and no chunking.

## Lessons for FAUNA

| # | Behaviour | FAUNA disposition |
|---|---|---|
| 1 | Retrieval works from a tree of short section descriptions, each with an address. | **Already the shape of stage E** ([mechanisms README](../mechanisms/README.md)): reads return short keys under a byte budget; full text only by id (FR-63). A hierarchical key index is a candidate for the retrieval dossier, measured against flat keys. |
| 2 | An LLM call chooses the branch on every lookup. | **Rejected.** NFR-2 forbids a model call on the hot path, and the PRD's $0 spend ceiling applies. The agent that calls FAUNA is already an LLM, so it can choose which key to open by id at no extra cost. |
| 3 | Python package and hosted service. | **Rejected.** One Rust binary and SQLite; no separate Python service on the production path (TECH-PRD). |
| 4 | "Similarity is not relevance": answers trace to explicit sections. | **Agrees** with FAUNA's provenance rule and with FR-64 ("not covered" instead of weak matches). |
| 5 | No vector database. | **Agrees.** PRD: no mandatory vector database; vectors only after a measured retrieval need (FR-15; TECH-PRD D3). |
