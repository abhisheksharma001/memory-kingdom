"""HTTP API (FR-21 lite). Run: uvicorn faunamem.server:app --factory"""
from __future__ import annotations

import os

from fastapi import FastAPI
from pydantic import BaseModel

from . import FaunaMem, Config

_DB_PATH = os.environ.get("FAUNAMEM_DB", "faunamem.db")
_core = FaunaMem(_DB_PATH, Config())

app = FastAPI(title="FAUNA MVP", version="0.1.0")


class EventIn(BaseModel):
    tenant: str
    text: str
    session: str = ""
    kind: str = "note"
    source_trust: str = "observed"


class IntentionIn(BaseModel):
    tenant: str
    text: str
    trigger_terms: list[str] | None = None
    deadline_ts: float | None = None


class SearchIn(BaseModel):
    tenant: str
    query: str
    store: str | None = None
    k: int | None = None


class EraseIn(BaseModel):
    tenant: str
    subject: str


@app.post("/events")
def post_event(body: EventIn) -> dict:
    return _core.observe(body.tenant, body.text, session=body.session, kind=body.kind,
                         source_trust=body.source_trust)


@app.post("/intentions")
def post_intention(body: IntentionIn) -> dict:
    return _core.intend(body.tenant, body.text, trigger_terms=body.trigger_terms,
                        deadline_ts=body.deadline_ts)


@app.post("/search")
def post_search(body: SearchIn) -> dict:
    return _core.search(body.tenant, body.query, store=body.store, k=body.k)


@app.post("/erase")
def post_erase(body: EraseIn) -> dict:
    return _core.erase(body.tenant, body.subject)


@app.get("/memories/{mem_id}")
def get_memory(mem_id: str) -> dict:
    mem = _core.get(mem_id)
    if mem is None:
        from fastapi import HTTPException
        raise HTTPException(status_code=404, detail="not found")
    return mem
