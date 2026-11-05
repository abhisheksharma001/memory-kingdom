"""Write gate (PRD §9 FR-2..FR-5, Wave-6 D2): salience scoring, novelty gating,
one-shot aversive writes, asymmetric valence, fact extraction."""
from __future__ import annotations

import re
import time
from dataclasses import dataclass

from .store import HALF_LIVES_H, Database, MemoryRow

# survival-critical classes -> one-shot permanent writes (Garcia effect analog)
AVERSIVE_RE = re.compile(
    r"\b(error|crash\w*|fail\w*|leak\w*|breach|outage|incident|deleted|corrupt\w*|"
    r"password|secret[_ ]?key|data[ _]loss)\b", re.I,
)
IMPORTANT_RE = re.compile(r"\b(remember|important|critical|must|always|never)\b", re.I)
NEGATIVE_RE = re.compile(r"\b(broken|hate|wrong|terrible|angry|failed|bad|worst)\b", re.I)
POSITIVE_RE = re.compile(r"\b(works|success\w*|shipped|fixed|solved|great|thanks)\b", re.I)

FACT_RE = re.compile(
    r"^(?:the\s+|our\s+)?([a-z0-9_.\- ]{2,40}?)\s+"
    r"(is|are|uses|use|supports|support|runs on|ran on|migrated to|moved to|deploys?)\s+"
    r"(.{2,120})$", re.I,
)

NOVELTY_MAX_OVERLAP = 0.6   # latent inhibition: familiar items never one-shot promote
SALIENCE_STORE_S = 0.55     # above this and fact-shaped -> semantic store


def extract_fact(text: str) -> tuple[str, str, str] | None:
    m = FACT_RE.match(text.strip())
    if not m:
        return None
    subj = m.group(1).strip().lower()
    pred = m.group(2).strip().lower()
    obj = m.group(3).strip().rstrip(".!")
    return subj, pred, obj


def token_set(text: str) -> set[str]:
    return set(re.findall(r"[a-z0-9']+", text.lower()))


def jaccard(a: set[str], b: set[str]) -> float:
    if not a or not b:
        return 0.0
    return len(a & b) / len(a | b)


def familiarity(db: Database, tenant: str, text: str) -> float:
    """Max token-overlap against anything already stored (0..1)."""
    toks = token_set(text)
    best = 0.0
    for mem in db.candidates(tenant):
        best = max(best, jaccard(toks, token_set(mem["content"])))
    return best


@dataclass
class GateDecision:
    store: str
    salience: float
    surprise: float
    importance: float
    affect: float
    one_shot_aversive: bool
    pinned: bool
    decay_class: str
    half_life_h: float
    fact: tuple[str, str, str] | None


def evaluate(db: Database, tenant: str, text: str, *, now: float | None = None) -> GateDecision:
    """Score an incoming observation and decide its store routing (FR-2..FR-5, D2)."""
    ts = now or time.time()
    known = familiarity(db, tenant, text)
    surprise = round(1.0 - known, 3)                       # novelty gate input
    importance = min(1.0, len(IMPORTANT_RE.findall(text)) * 0.5)
    neg = len(NEGATIVE_RE.findall(text))
    pos = len(POSITIVE_RE.findall(text))
    affect = max(-1.0, min(1.0, (neg - pos) * 0.5))

    aversive_hit = bool(AVERSIVE_RE.search(text))
    # asymmetric valence (D2/FR-35): negative prediction errors dominate salience
    salience = round(min(1.0, 0.4 * surprise + 0.30 * importance + 0.30 * max(affect, 0.0)
                         + (0.3 if aversive_hit else 0.0)), 3)

    # one-shot aversive write, gated by novelty (latent inhibition, FR-31/FR-32)
    one_shot = aversive_hit and known < NOVELTY_MAX_OVERLAP

    if one_shot:
        store, decay_class = "AR", "permanent"
    elif salience >= SALIENCE_STORE_S:
        store, decay_class = "AR", "permanent"             # rare-event archive (FR-9)
    else:
        store, decay_class = "E", "task_specific"

    fact = extract_fact(text)
    if fact and not one_shot:
        store = "S"                                        # schema fast-path (FR-11)
        decay_class = "factual"

    return GateDecision(
        store=store, salience=salience, surprise=surprise, importance=round(importance, 3),
        affect=affect, one_shot_aversive=one_shot, pinned=one_shot,
        decay_class=decay_class, half_life_h=HALF_LIVES_H[decay_class], fact=fact,
    )


def make_memory_row(db: Database, tenant: str, text: str, dec: GateDecision, trace_ids: list[int],
                    *, source_trust: str = "observed", location_ref: str | None = None,
                    now: float | None = None) -> MemoryRow:
    ts = now or time.time()
    subj = pred = obj = None
    entities: list[str] = []
    if dec.fact:
        subj, pred, obj = dec.fact
        entities = [subj]
    return MemoryRow(
        mem_id=f"mem_{uuid4()}", tenant=tenant, store=dec.store, content=text,
        subject=subj, predicate=pred, object=obj, entities=entities, location_ref=location_ref,
        event_time=ts, surprise=dec.surprise, importance=dec.importance, affect=dec.affect,
        salience=dec.salience, decay_class=dec.decay_class, half_life_h=dec.half_life_h,
        pinned=dec.pinned, source_trust=source_trust, confidence=0.6 if dec.fact else 0.5,
        valid_at=ts, trace_ids=trace_ids,
    )


def uuid4() -> str:
    import uuid as _u
    return _u.uuid4().hex[:16]


def write_observation(db: Database, tenant: str, text: str, trace_ids: list[int],
                      *, source_trust: str = "observed", now: float | None = None) -> dict:
    """Full write pipeline for one observation: gate -> contradiction invalidation -> store."""
    ts = now or time.time()
    dec = evaluate(db, tenant, text, now=ts)
    row = make_memory_row(db, tenant, text, dec, trace_ids, source_trust=source_truth_guard(source_trust), now=ts)
    superseded: list[str] = []

    # bi-temporal invalidation on contradiction (FR-7): same subject+predicate, new object
    if dec.fact and dec.store == "S":
        subj, pred, obj = dec.fact
        for old in db.find_facts(tenant, subj, pred):
            if old["object"].strip().lower() != obj.lower():
                db.invalidate(old["mem_id"], row.mem_id, ts)
                old["invalid_at"] = ts
                old["superseded_by"] = row.mem_id
                superseded.append(old["mem_id"])
                row.experience_depth = old["experience_depth"] + 1

    db.insert_memory(row)
    return {"memory": row.as_dict(), "decision": dec.__dict__, "superseded": superseded}


def source_truth_guard(trust: str) -> str:
    return trust if trust in ("verified", "observed", "untrusted") else "observed"
