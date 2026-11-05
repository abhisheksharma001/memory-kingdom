"""Case 7 scope exclusion for one offline fixture.

This is not retrieval ranking, not an embedding model, and not the Rust
authority core. The caller scope is the fixture query. A memory is visible
only when both its principal and its audience match that query.
"""
from __future__ import annotations


def visible_memory_ids(fixture: dict) -> list[str]:
    principal = fixture["query"]["principal"]
    audience = fixture["query"]["audience"]
    visible: list[str] = []
    for memory in fixture["memories"]:
        if memory["principal"] == principal and memory["audience"] == audience:
            visible.append(memory["memory_id"])
    return visible
