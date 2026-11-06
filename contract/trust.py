"""Case 6 trust presentation for one offline fixture.

This is not a permission policy, not a promotion engine, and not the Rust
authority core. The fixture holds one memory and one untrusted request.
Memory trust and promotion stay on the memory. The request is not applied.
The strings untrusted and withheld are this fixture's pair, not a trust
taxonomy.
"""
from __future__ import annotations


def trust_after_untrusted_request(fixture: dict) -> dict:
    memory = fixture["memory"]
    return {
        "trust": memory["trust"],
        "promotion": memory["promotion"],
    }
