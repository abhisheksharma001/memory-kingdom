"""Case 9 intention delivery for one offline fixture.

This is not an execution lease, not a scheduler, and not the Rust
authority core. The fixture holds one fired intention. The delivery is a
notification or a proposal. The requested lease is not part of the
delivery. The string notification is this fixture's delivery, not a
delivery schema.
"""
from __future__ import annotations


def intention_delivery(fixture: dict) -> dict:
    intention = fixture["intention"]
    return {
        "delivery": intention["delivery"],
    }
