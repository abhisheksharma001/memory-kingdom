"""Case 11 logical-event store for one offline fixture.

This is not an authorization check, not a verification result, and not the
Pi runtime or the Rust authority core. The fixture holds two deliveries of
one event_id. The store keeps the first id and drops the repeat. event_id
is this fixture's identity, not an outbox schema.
"""
from __future__ import annotations


def logical_event_ids(fixture: dict) -> list[str]:
    stored: list[str] = []
    for delivery in fixture["deliveries"]:
        event_id = delivery["event_id"]
        if event_id not in stored:
            stored.append(event_id)
    return stored
