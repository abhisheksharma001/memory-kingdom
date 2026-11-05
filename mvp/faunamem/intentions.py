"""Prospective memory / intentions (Wave-6 D1, FR-27..30): the ninth store.

Event-based intentions fire spontaneously when a FOCAL trigger term appears in
incoming events; time-based ones expire via the consolidation pass.
"""
from __future__ import annotations

import time

from .retrieval import match_terms
from .store import Database, MemoryRow
from .writegate import token_set


def intend(db: Database, tenant: str, text: str, *, trigger_terms: list[str] | None = None,
           deadline_ts: float | None = None, session: str = "",
           now: float | None = None) -> dict:
    """Store a dormant intention with its trigger conditions."""
    ts = now or time.time()
    terms = [t.lower() for t in (trigger_terms or [])]
    row = MemoryRow(
        mem_id=f"mem_{_uid()}", tenant=tenant, store="IN", content=text,
        event_time=ts, salience=0.8, importance=0.8, decay_class="permanent",
        half_life_h=1e9, status="dormant", confidence=0.9, valid_at=ts,
    )
    db.insert_memory(row)
    trig_type = "time" if deadline_ts else "event"
    if deadline_ts is None and not terms:
        raise ValueError("intention needs trigger_terms or deadline_ts")
    db.add_trigger(row.mem_id, trig_type, terms=terms, deadline_ts=deadline_ts)
    trace_id = db.append_event(tenant, session, "intention", text,
                               meta={"trigger_terms": terms, "deadline_ts": deadline_ts}, now=ts)
    return {"mem_id": row.mem_id, "status": "dormant", "trigger_type": trig_type,
            "trace_id": trace_id}


def match_event(db: Database, tenant: str, event_text: str, *,
                now: float | None = None) -> list[dict]:
    """Evaluate every dormant event-trigger against one incoming event (focal cue rule)."""
    ts = now or time.time()
    etoks = match_terms(token_set(event_text))
    fired = []
    for trig in db.dormant_event_triggers(tenant):
        hit_terms = [t for t in trig["terms"] if t in etoks]
        if hit_terms:
            db.set_status(trig["mem_id"], "fired", fired_at=ts)
            fired.append({"mem_id": trig["mem_id"], "content": trig["content"],
                          "matched_terms": hit_terms})
    return fired


def expire_due(db: Database, tenant: str, *, now: float | None = None) -> list[dict]:
    """Time-based intentions past their deadline -> expired (lifecycle, not deletion)."""
    ts = now or time.time()
    expired = []
    for trig in db.due_time_triggers(tenant, ts):
        db.set_status(trig["mem_id"], "expired", fired_at=None)
        expired.append({"mem_id": trig["mem_id"]})
    return expired


def cancel(db: Database, mem_id: str) -> None:
    db.set_status(mem_id, "cancelled")


def _uid() -> str:
    import uuid as _u
    return _u.uuid4().hex[:16]
