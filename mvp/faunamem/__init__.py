"""Facade bundling the full write->match->retrieve->erase pipeline."""
from __future__ import annotations

from dataclasses import dataclass

from . import erasure, intentions, retrieval, writegate
from .store import Database


@dataclass
class Config:
    w_rel: float = 0.45
    w_rec: float = 0.20
    w_auth: float = 0.15
    w_sal: float = 0.10
    w_conf: float = 0.10
    default_k: int = 5


class FaunaMem:
    """Single entry point: observe() runs the whole hot path per event."""

    def __init__(self, path: str = ":memory:", config: Config | None = None):
        self.db = Database(path)
        self.cfg = config or Config()

    def close(self) -> None:
        self.db.close()

    # ---------- hot path ----------

    def observe(self, tenant: str, text: str, *, session: str = "", kind: str = "note",
                source_trust: str = "observed", now: float | None = None) -> dict:
        """Record one event; returns fired intentions + risk warnings + what was stored."""
        trace_id = self.db.append_event(tenant, session, kind, text, now=now)
        written = writegate.write_observation(self.db, tenant, text, [trace_id],
                                              source_trust=source_trust, now=now)
        fired = intentions.match_event(self.db, tenant, text, now=now)
        return {
            "trace_id": trace_id,
            "stored": {"mem_id": written["memory"]["mem_id"], "store": written["memory"]["store"],
                       "salience": written["decision"]["salience"],
                       "one_shot_aversive": written["decision"]["one_shot_aversive"]},
            "superseded": written["superseded"],
            "intentions_fired": fired,
            "warnings": retrieval.risk_prefilter(self.db, tenant, text),
        }

    # ---------- direct operations ----------

    def intend(self, tenant: str, text: str, *, trigger_terms: list[str] | None = None,
               deadline_ts: float | None = None, session: str = "",
               now: float | None = None) -> dict:
        return intentions.intend(self.db, tenant, text, trigger_terms=trigger_terms,
                                 deadline_ts=deadline_ts, session=session, now=now)

    def expire_due_intentions(self, tenant: str, *, now: float | None = None) -> list[dict]:
        return intentions.expire_due(self.db, tenant, now=now)

    def search(self, tenant: str, query: str, *, store: str | None = None,
               k: int | None = None, now: float | None = None) -> dict:
        c = self.cfg
        return retrieval.search(self.db, tenant, query, store=store, k=k or c.default_k,
                                now=now, w_rel=c.w_rel, w_rec=c.w_rec, w_auth=c.w_auth,
                                w_sal=c.w_sal, w_conf=c.w_conf)

    def erase(self, tenant: str, subject: str) -> dict:
        """GDPR-style cascade with receipt (FR-25). Tombstoned by receipt row."""
        return erasure.erase(self.db, tenant, subject)

    def get(self, mem_id: str) -> dict | None:
        return self.db.get_memory(mem_id)

    def cancel_intention(self, mem_id: str) -> None:
        intentions.cancel(self.db, mem_id)
