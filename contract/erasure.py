"""Case 10 erasure presentation for one offline fixture.

This is not an erasure cascade, not a tamper-evident receipt, and not the
Rust authority core. The fixture is the state after one subject is erased.
Retrieval presents ids from projections only. Covered artifacts named on
the receipt are not remaining projections. The fields covered_artifacts and
backup_limitations are this fixture's pair, not the FR-25 receipt schema.
"""
from __future__ import annotations


def erasure_presentation(fixture: dict) -> dict:
    receipt = fixture["receipt"]
    remaining: list[str] = []
    for projection in fixture["projections"]:
        remaining.append(projection["projection_id"])
    return {
        "remaining_projection_ids": remaining,
        "receipt": {
            "covered_artifacts": list(receipt["covered_artifacts"]),
            "backup_limitations": receipt["backup_limitations"],
        },
    }
