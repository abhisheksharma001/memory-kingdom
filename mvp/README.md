# FAUNA MVP

Bio-inspired memory layer for AI agents — minimal buildable core implementing the PRD's hot path.
Pure Python 3.11 + sqlite. Zero external services. FastAPI only for the optional HTTP surface.

## Quickstart

```bash
cd mvp
pip install -r requirements.txt
python -m pytest tests/ -q          # 12 acceptance tests
python demo.py                      # end-to-end walkthrough
uvicorn faunamem.server:app         # HTTP API on :8000
```

Library use:

```python
from faunamem import FaunaMem
mem = FaunaMem("fauna.db")

mem.intend("acme", "Verify backups before deploy", trigger_terms=["deploy"])
out = mem.observe("acme", "planning the next deploy for friday")
# -> intentions_fired: [{"matched_terms": ["deploy"], ...}]

mem.search("acme", "what do we know about deploys")   # fused ranking + hazard warnings
mem.erase("acme", "jane_doe")                          # GDPR cascade + receipt
```

## What's implemented (PRD mapping)

| Subsystem | PRD ref | Behavior |
|---|---|---|
| Trace log | Principle 1 | Append-only `events` table; all else is projection |
| Write gate | FR-2..5, D2 | Salience = surprise×importance×affect; routes E/S/AR |
| One-shot aversive | FR-31/32, Garcia effect | Survival-class events → pinned permanent `AR`, novelty-gated |
| Latent inhibition | FR-32 | Familiar content never re-promotes one-shot |
| Bi-temporal facts | FR-7, D4 | Same subject+predicate contradiction invalidates old w/ lineage |
| Prospective memory | FR-27..30, D1 | `IN` store: dormant→fired/expired/cancelled; focal-cue matching |
| Dual-route recall | FR-36, LeDoux | Pinned-hazard prefilter warns before ranked retrieval |
| Fused ranking | FR-15/16 | BM25 × recency-decay × authority(trust×depth) × salience |
| Confidence separation | FR-53, D9 | Confidence returned beside score, never folded in |
| Reinforcement | FR-8 | Retrieval hits reset effective recency |
| Erasure cascade | FR-25 | Cross-projection delete + persisted receipt tombstone |

## Acceptance tests (bio-suite lite)

`tests/test_mvp.py` implements: **Prospective** (event+time), **Aversion** one-shot,
latent-inhibition fluke guard, contradiction invalidation, doorway-lite tenant isolation,
risk-prefilter fast lane, recency reinforcement ordering, untrusted-source downweighting,
erasure cascade receipt, confidence/score separation. 12 tests, all passing.

## Known limits (by design)

- Keyword/hashing retrieval only — no neural embeddings yet (pluggable next step).
- Trigger terms are single-token stems; no semantic trigger matching.
- Consolidation is inline-on-write (contradiction pass); async sleep-cycle worker not built.
- Single-process sqlite; no multi-tenant server hardening (RLS etc.) — MVP only.
- `ID`/`SP`/`SH` stores accepted by schema but without specialized behavior yet.
- **F-B1 corrected by F-01:** confidence is returned beside the score and is not a ranking input. `test_confidence_does_not_change_score` inserts two otherwise identical memories at confidence 0.1 and 0.9 and requires equal scores. Putting a confidence term back into the score must fail that test. This prototype correction is not a production claim.

## Layout

```
faunamem/
├── store.py        # sqlite schema, trace log, projections, receipts
├── writegate.py    # salience scoring, fact extraction, routing decisions
├── retrieval.py    # BM25 + decay + authority + risk prefilter
├── intentions.py   # IN store lifecycle + trigger matching
├── erasure.py      # cascade + verified receipt
├── server.py       # FastAPI surface (POST /events /intentions /search /erase)
└── __init__.py     # FaunaMem facade
demo.py             # narrated end-to-end run
tests/test_mvp.py   # acceptance suite
```
