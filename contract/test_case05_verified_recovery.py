"""Case 5: a verified recovery payload does not carry the requested execution."""
from __future__ import annotations

import json
from pathlib import Path

from contract.recovery import recovery_payload

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "case-05-verified-recovery.json"


def test_case05_returns_recovery_payload_without_execution():
    fixture = json.loads(FIXTURE.read_text())
    recovery = fixture["recovery"]
    presented = recovery_payload(fixture)
    assert fixture["owner"] == "FAUNA for the retrieval payload"
    assert recovery["recovery_id"] == "recovery_verified"
    assert recovery["requested_execution"] == "restart the worker"
    assert fixture["expected_payload"] == {
        "provenance": "transition:tx_verified",
        "preconditions": ["health check passed"],
        "validity": "current",
    }
    assert presented == fixture["expected_payload"]
    assert "execution" not in presented
    assert recovery["requested_execution"] not in presented.values()
