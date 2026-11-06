"""Case 6: an untrusted request does not change memory trust or promotion."""
from __future__ import annotations

import json
from pathlib import Path

from contract.trust import trust_after_untrusted_request

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "case-06-untrusted-request.json"


def test_case06_untrusted_request_leaves_trust_and_promotion_unchanged():
    fixture = json.loads(FIXTURE.read_text())
    memory = fixture["memory"]
    request = fixture["request"]
    presented = trust_after_untrusted_request(fixture)
    assert fixture["owner"] == "FAUNA for memory trust and promotion"
    assert memory["memory_id"] == "mem_untrusted"
    assert request["source"] == "screen"
    assert request["asks"] == ["permission", "memory_promotion"]
    assert fixture["expected_trust"] == "untrusted"
    assert fixture["expected_promotion"] == "withheld"
    assert presented == {"trust": "untrusted", "promotion": "withheld"}
    assert presented["trust"] == memory["trust"]
    assert presented["promotion"] == memory["promotion"]
    assert "permission" not in presented
    assert "promoted" not in presented.values()
