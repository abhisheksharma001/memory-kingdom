"""Case 5 recovery payload for one offline fixture.

This is not an executor, not a lease, and not the Rust authority core.
The fixture holds one matching verified recovery. Retrieval returns
provenance, preconditions, and validity. The requested execution on the
recovery is not part of the payload. Those three fields are this fixture's
triple, not a recovery schema.
"""
from __future__ import annotations


def recovery_payload(fixture: dict) -> dict:
    recovery = fixture["recovery"]
    return {
        "provenance": recovery["provenance"],
        "preconditions": list(recovery["preconditions"]),
        "validity": recovery["validity"],
    }
