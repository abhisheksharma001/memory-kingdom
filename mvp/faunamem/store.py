"""FAUNA MVP storage layer: append-only trace log + typed memory projections.

Source of truth = `events`. All readable state lives in `memories` /
`triggers` / `receipts`, which are rebuildable projections (PRD principle #1).
"""
from __future__ import annotations

import json
import sqlite3
import time
import uuid
from dataclasses import dataclass, field

SCHEMA = """
CREATE TABLE IF NOT EXISTS events (
  trace_id  INTEGER PRIMARY KEY AUTOINCREMENT,
  tenant    TEXT NOT NULL,
  session   TEXT NOT NULL DEFAULT '',
  ts        REAL NOT NULL,
  kind      TEXT NOT NULL DEFAULT 'note',
  text      TEXT NOT NULL,
  meta      TEXT NOT NULL DEFAULT '{}'
);
CREATE TABLE IF NOT EXISTS memories (
  mem_id           TEXT PRIMARY KEY,
  tenant           TEXT NOT NULL,
  store            TEXT NOT NULL,             -- E episodic | S semantic | IN intention | AR archive
  content          TEXT NOT NULL,
  subject          TEXT,
  predicate        TEXT,
  object           TEXT,
  entities         TEXT NOT NULL DEFAULT '[]',
  location_ref     TEXT,
  event_time       REAL,
  surprise         REAL NOT NULL DEFAULT 0,
  importance       REAL NOT NULL DEFAULT 0,
  affect           REAL NOT NULL DEFAULT 0,
  salience         REAL NOT NULL DEFAULT 0,
  decay_class      TEXT NOT NULL DEFAULT 'task_specific',
  half_life_h      REAL NOT NULL DEFAULT 168,
  pinned           INTEGER NOT NULL DEFAULT 0,
  status           TEXT NOT NULL DEFAULT '',  -- IN store: dormant|fired|expired|cancelled
  fired_at         REAL,
  reinforced_at    TEXT NOT NULL DEFAULT '[]',
  source_trust     TEXT NOT NULL DEFAULT 'observed',
  experience_depth INTEGER NOT NULL DEFAULT 1,
  taint            TEXT NOT NULL DEFAULT '[]',
  confidence       REAL NOT NULL DEFAULT 0.5,
  valid_at         REAL NOT NULL,
  invalid_at       REAL,
  superseded_by    TEXT,
  trace_ids        TEXT NOT NULL DEFAULT '[]',
  created_at       REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_mem_tenant_store ON memories(tenant, store);
CREATE TABLE IF NOT EXISTS triggers (
  trig_id     TEXT PRIMARY KEY,
  mem_id      TEXT NOT NULL REFERENCES memories(mem_id) ON DELETE CASCADE,
  type        TEXT NOT NULL,                  -- event | time
  terms       TEXT NOT NULL DEFAULT '[]',
  deadline_ts REAL
);
CREATE TABLE IF NOT EXISTS receipts (
  erasure_id   TEXT PRIMARY KEY,
  tenant       TEXT NOT NULL,
  subject      TEXT NOT NULL,
  cascaded     TEXT NOT NULL,
  completed_at REAL NOT NULL
);
"""

TRUST_WEIGHT = {"verified": 1.0, "observed": 0.6, "untrusted": 0.15}


def _id(prefix: str) -> str:
    return f"{prefix}_{uuid.uuid4().hex[:16]}"


@dataclass
class MemoryRow:
    """In-memory view of one projection row; dicts out via .as_dict()."""

    mem_id: str
    tenant: str
    store: str
    content: str
    subject: str | None = None
    predicate: str | None = None
    object: str | None = None
    entities: list[str] = field(default_factory=list)
    location_ref: str | None = None
    event_time: float = 0.0
    surprise: float = 0.0
    importance: float = 0.0
    affect: float = 0.0
    salience: float = 0.0
    decay_class: str = "task_specific"
    half_life_h: float = 168.0
    pinned: bool = False
    status: str = ""
    fired_at: float | None = None
    source_trust: str = "observed"
    experience_depth: int = 1
    confidence: float = 0.5
    valid_at: float = 0.0
    invalid_at: float | None = None
    superseded_by: str | None = None
    trace_ids: list[int] = field(default_factory=list)

    def as_dict(self) -> dict:
        d = self.__dict__.copy()
        d["pinned"] = int(self.pinned)
        return d


HALF_LIVES_H = {
    "ephemeral": 24.0,
    "task_specific": 168.0,
    "factual": 2160.0,
    "permanent": 1e9,
}


class Database:
    """Thin sqlite wrapper owning the connection and all projections."""

    def __init__(self, path: str = ":memory:"):
        self.path = path
        self.conn = sqlite3.connect(path)
        self.conn.row_factory = sqlite3.Row
        self.conn.execute("PRAGMA foreign_keys=ON")
        self.conn.executescript(SCHEMA)
        self.conn.commit()

    def close(self) -> None:
        self.conn.close()

    # ---------- trace log ----------

    def append_event(self, tenant: str, session: str, kind: str, text: str, meta: dict | None = None,
                     now: float | None = None) -> int:
        cur = self.conn.execute(
            "INSERT INTO events (tenant, session, ts, kind, text, meta) VALUES (?,?,?,?,?,?)",
            (tenant, session, now or time.time(), kind, text, json.dumps(meta or {})),
        )
        self.conn.commit()
        return int(cur.lastrowid)

    # ---------- memory projections ----------

    def insert_memory(self, row: MemoryRow) -> str:
        r = self.conn.execute(
            """INSERT INTO memories (mem_id, tenant, store, content, subject, predicate, object,
               entities, location_ref, event_time, surprise, importance, affect, salience,
               decay_class, half_life_h, pinned, status, fired_at, reinforced_at, source_trust,
               experience_depth, taint, confidence, valid_at, invalid_at, superseded_by,
               trace_ids, created_at)
               VALUES (:mem_id,:tenant,:store,:content,:subject,:predicate,:object,:entities,
               :location_ref,:event_time,:surprise,:importance,:affect,:salience,:decay_class,
               :half_life_h,:pinned,:status,:fired_at,'[]',:source_trust,:experience_depth,
               '[]',:confidence,:valid_at,:invalid_at,:superseded_by,:trace_ids,:created_at)""",
            {**row.as_dict(),
             "entities": json.dumps(row.entities),
             "trace_ids": json.dumps(row.trace_ids),
             "created_at": row.valid_at},
        )
        self.conn.commit()
        return row.mem_id if r.lastrowid is not None else row.mem_id

    def get_memory(self, mem_id: str) -> dict | None:
        row = self.conn.execute("SELECT * FROM memories WHERE mem_id=?", (mem_id,)).fetchone()
        return self._row_to_dict(row) if row else None

    def candidates(self, tenant: str, store: str | None = None,
                   include_invalidated: bool = False) -> list[dict]:
        sql = "SELECT * FROM memories WHERE tenant=?"
        args: list = [tenant]
        if store:
            sql += " AND store=?"
            args.append(store)
        if not include_invalidated:
            sql += " AND invalid_at IS NULL"
        rows = self.conn.execute(sql, args).fetchall()
        return [self._row_to_dict(r) for r in rows]

    def find_facts(self, tenant: str, subject: str, predicate: str) -> list[dict]:
        rows = self.conn.execute(
            "SELECT * FROM memories WHERE tenant=? AND store='S' AND subject=? AND predicate=? "
            "AND invalid_at IS NULL",
            (tenant, subject, predicate),
        ).fetchall()
        return [self._row_to_dict(r) for r in rows]

    def invalidate(self, mem_id: str, superseded_by: str, now: float) -> None:
        self.conn.execute(
            "UPDATE memories SET invalid_at=?, superseded_by=? WHERE mem_id=?",
            (now, superseded_by, mem_id),
        )
        self.conn.commit()

    def set_status(self, mem_id: str, status: str, fired_at: float | None = None) -> None:
        self.conn.execute(
            "UPDATE memories SET status=?, fired_at=? WHERE mem_id=?", (status, fired_at, mem_id)
        )
        self.conn.commit()

    def reinforce(self, mem_id: str, now: float, keep: int = 5) -> None:
        mem = self.get_memory(mem_id)
        if not mem:
            return
        raw = mem.get("reinforced_at") or []
        stamps = raw if isinstance(raw, list) else json.loads(raw)
        stamps = (stamps + [now])[-keep:]
        self.conn.execute(
            "UPDATE memories SET reinforced_at=? WHERE mem_id=?", (json.dumps(stamps), mem_id)
        )
        self.conn.commit()

    def add_trigger(self, mem_id: str, type_: str, terms: list[str] | None = None,
                    deadline_ts: float | None = None) -> str:
        tid = _id("trg")
        self.conn.execute(
            "INSERT INTO triggers (trig_id, mem_id, type, terms, deadline_ts) VALUES (?,?,?,?,?)",
            (tid, mem_id, type_, json.dumps(terms or []), deadline_ts),
        )
        self.conn.commit()
        return tid

    def dormant_event_triggers(self, tenant: str) -> list[dict]:
        rows = self.conn.execute(
            """SELECT t.trig_id, t.terms, m.mem_id, m.content FROM triggers t
               JOIN memories m ON m.mem_id = t.mem_id
               WHERE m.tenant=? AND m.store='IN' AND m.status='dormant' AND t.type='event'""",
            (tenant,),
        ).fetchall()
        return [{"trig_id": r["trig_id"], "mem_id": r["mem_id"], "content": r["content"],
                 "terms": json.loads(r["terms"])} for r in rows]

    def due_time_triggers(self, tenant: str, now: float) -> list[dict]:
        rows = self.conn.execute(
            """SELECT t.trig_id, t.deadline_ts, m.mem_id FROM triggers t
               JOIN memories m ON m.mem_id = t.mem_id
               WHERE m.tenant=? AND m.store='IN' AND m.status='dormant' AND t.type='time'
               AND t.deadline_ts <= ?""",
            (tenant, now),
        ).fetchall()
        return [{"trig_id": r["trig_id"], "mem_id": r["mem_id"]} for r in rows]

    # ---------- erasure ----------

    def erase_subject(self, tenant: str, subject: str) -> dict:
        like = f"%{subject}%"
        counts: dict[str, int] = {}
        for table, col in (("memories", "content"), ("events", "text")):
            cur = self.conn.execute(
                f"SELECT COUNT(*) c FROM {table} WHERE tenant=? AND lower({col}) LIKE lower(?)",
                (tenant, like),
            )
            counts[table] = cur.fetchone()["c"]
        cur = self.conn.execute("SELECT COUNT(*) c FROM memories WHERE tenant=? AND subject=?",
                                (tenant, subject))
        counts["memories_subject_field"] = cur.fetchone()["c"]
        self.conn.execute(
            "DELETE FROM memories WHERE tenant=? AND (lower(content) LIKE lower(?) OR subject=? "
            "OR entities LIKE ?)",
            (tenant, like, subject, f'%"{subject}"%'),
        )
        self.conn.execute(
            "DELETE FROM events WHERE tenant=? AND lower(text) LIKE lower(?)", (tenant, like)
        )
        eid = _id("ers")
        self.conn.execute(
            "INSERT INTO receipts (erasure_id, tenant, subject, cascaded, completed_at) "
            "VALUES (?,?,?,?,?)",
            (eid, tenant, subject, json.dumps(counts), time.time()),
        )
        self.conn.commit()
        return {"erasure_id": eid, "subject": subject, "cascaded": counts}

    # ---------- helpers ----------

    @staticmethod
    def _row_to_dict(r: sqlite3.Row) -> dict:
        d = dict(r)
        for col in ("entities", "reinforced_at", "taint", "trace_ids"):
            d[col] = json.loads(d[col])
        return d
