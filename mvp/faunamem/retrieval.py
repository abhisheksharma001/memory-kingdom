"""Hybrid-lite retrieval (FR-15/16, D3): BM25 relevance + recency decay +
authority weighting; separate confidence; dual-route risk prefilter."""
from __future__ import annotations

import json
import math
import re
import time

from .store import TRUST_WEIGHT, Database

STOP = set("a an the is are was were of to in on at for with and or it this that be as by from".split())


def _stem(t: str) -> str:
    return t[:-1] if t.endswith("s") and len(t) > 3 else t


def tokenize(text: str) -> list[str]:
    return [_stem(t) for t in re.findall(r"[a-z0-9']+", text.lower())
            if t not in STOP and len(t) > 1]


def match_terms(tokens: set[str]) -> set[str]:
    """Light stemming variants so 'deploys' hits stored 'deploy'."""
    out = set(tokens)
    for t in tokens:
        if t.endswith("s") and len(t) > 3:
            out.add(t[:-1])
        elif len(t) > 2:
            out.add(t + "s")
    return out


class BM25:
    """Standard Okapi BM25 over candidate docs {id: tokens}."""

    def __init__(self, docs: dict[str, list[str]]):
        self.ids = list(docs)
        self.tf = {i: {} for i in self.ids}
        self.dl = {i: len(docs[i]) for i in self.ids}
        df: dict[str, int] = {}
        for i in self.ids:
            for term in set(docs[i]):
                self.tf[i][term] = self.tf[i].get(term, 0) + 1
                df[term] = df.get(term, 0) + 1
        self.N = len(self.ids) or 1
        self.df = df
        self.avgdl = sum(self.dl.values()) / self.N or 1.0

    def scores(self, query_tokens: list[str], k1: float = 1.5, b: float = 0.75) -> dict[str, float]:
        out: dict[str, float] = {}
        for i in self.ids:
            s = 0.0
            for term in query_tokens:
                f = self.tf[i].get(term)
                if not f:
                    continue
                n = self.df[term]
                idf = math.log(1 + (self.N - n + 0.5) / (n + 0.5))
                denom = f + k1 * (1 - b + b * self.dl[i] / self.avgdl)
                s += idf * f * (k1 + 1) / denom
            out[i] = s
        return out


def recency_factor(mem: dict, now: float) -> float:
    """Exponential decay keyed to last reinforcement (FR-8)."""
    stamps = mem.get("reinforced_at") or []
    last_ref = max(stamps) if stamps else max(mem["event_time"], mem["valid_at"])
    age_h = max(0.0, (now - last_ref) / 3600.0)
    return math.exp(-math.log(2.0) * age_h / mem["half_life_h"])


def authority(mem: dict) -> float:
    """Matriarch term (FR-16): trust x experience depth, capped."""
    base = TRUST_WEIGHT.get(mem.get("source_trust", "observed"), 0.6)
    return min(1.0, base * (1.0 + 0.15 * (mem.get("experience_depth", 1) - 1)))


def search(db: Database, tenant: str, query: str, *, store: str | None = None, k: int = 5,
           now: float | None = None,
           w_rel: float = 0.45, w_rec: float = 0.20, w_auth: float = 0.15,
           w_sal: float = 0.10, w_conf: float = 0.10) -> dict:
    """Fused retrieval. Confidence returned SEPARATELY from score content (D9/FR-53)."""
    ts = now or time.time()
    cands = db.candidates(tenant, store=store)
    if not cands:
        return {"results": [], "warnings": []}

    bm = BM25({m["mem_id"]: tokenize(m["content"]) for m in cands})
    raw = bm.scores(tokenize(query))
    top = max(raw.values()) or 1.0

    scored: list[dict] = []
    for m in cands:
        rel = raw[m["mem_id"]] / top
        if rel <= 0.0:
            continue
        score = round(w_rel * rel + w_rec * recency_factor(m, ts)
                      + w_auth * authority(m) + w_sal * m["salience"]
                      + w_conf * m["confidence"], 4)
        scored.append({
            "mem_id": m["mem_id"], "store": m["store"], "content": m["content"],
            "score": score, "relevance": round(rel, 4),
            "confidence": m["confidence"],          # NOT folded into score
            "source_trust": m["source_trust"],
            "experience_depth": m["experience_depth"],
            "valid_at": m["valid_at"],
        })

    # reconsolidation hook lite: hits reinforce effective recency (FR-8/P9)
    for hit in sorted(scored, key=lambda h: -h["score"])[:k]:
        db.reinforce(hit["mem_id"], ts)

    results = sorted(scored, key=lambda h: -h["score"])[:k]
    return {"results": results, "warnings": risk_prefilter(db, tenant, query)}


def risk_prefilter(db: Database, tenant: str, query: str) -> list[dict]:
    """Fast lane (D3/LeDoux low-road): pinned aversive traces matching query terms."""
    qtok = match_terms(set(tokenize(query)))
    warnings = []
    for m in db.candidates(tenant):
        if not (m["store"] == "AR" and m["pinned"]):
            continue
        if qtok & match_terms(set(tokenize(m["content"]))):
            warnings.append({
                "mem_id": m["mem_id"], "content": m["content"],
                "note": "pinned hazard trace matches query context",
            })
    return warnings[:3]
