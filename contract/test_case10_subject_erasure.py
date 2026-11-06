"""Case 10: covered artifacts on the receipt are not remaining projections."""
from __future__ import annotations

import json
from pathlib import Path

from contract.erasure import erasure_presentation

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "case-10-subject-erasure.json"


def test_case10_does_not_present_covered_artifacts_as_remaining_projections():
    fixture = json.loads(FIXTURE.read_text())
    presented = erasure_presentation(fixture)
    covered = fixture["receipt"]["covered_artifacts"]
    limitations = fixture["receipt"]["backup_limitations"]
    assert fixture["subject"] == "subject_erased"
    assert fixture["projections"] == []
    assert covered == ["projection:p1", "artifact:a1"]
    assert limitations == "backups made before this erasure may still contain this subject"
    assert fixture["expected_remaining_projection_ids"] == []
    assert presented["remaining_projection_ids"] == []
    assert presented["receipt"]["covered_artifacts"] == covered
    assert presented["receipt"]["backup_limitations"] == limitations
    for artifact in covered:
        assert artifact not in presented["remaining_projection_ids"]
