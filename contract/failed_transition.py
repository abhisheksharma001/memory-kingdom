"""Case 4 verified-success presentation for one offline fixture.

This is not recovery ranking, not an embedding model, and not the Rust
authority core. Both transitions stay in the fixture. A transition is
presented as a verified success only when its verification is
verified_success. The strings failed and verified_success are the case 4
pair for this fixture, not a full outcome taxonomy.
"""
from __future__ import annotations


def verified_success_ids(fixture: dict) -> list[str]:
    verified: list[str] = []
    for transition in fixture["transitions"]:
        if transition["verification"] == "verified_success":
            verified.append(transition["transition_id"])
    return verified
