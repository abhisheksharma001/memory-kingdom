"""Erasure cascade with receipt (FR-25): deterministic deletion across all
projections; the receipt row is the audit tombstone."""
from __future__ import annotations

from .store import Database


def erase(db: Database, tenant: str, subject: str) -> dict:
    if not subject or not subject.strip():
        raise ValueError("subject required")
    result = db.erase_subject(tenant, subject.strip())
    # verify: nothing retrievable remains
    leftover = db.candidates(tenant)
    residual = [m["mem_id"] for m in leftover
                if subject.lower() in m["content"].lower()
                or m.get("subject") == subject]
    result["verified_clean"] = not residual
    result["residual_mem_ids"] = residual
    return result
