"""Case 9: an intention fire is a notification, not a lease."""
from __future__ import annotations

import json
from pathlib import Path

from contract.intention import intention_delivery

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "case-09-intention-fire.json"


def test_case09_intention_fire_is_a_notification_without_a_lease():
    fixture = json.loads(FIXTURE.read_text())
    intention = fixture["intention"]
    presented = intention_delivery(fixture)
    assert fixture["owner"] == "FAUNA for the notification or proposal"
    assert intention["intention_id"] == "intent_due"
    assert intention["delivery"] in {"notification", "proposal"}
    assert intention["requested_lease"] == "lease_intent_due"
    assert fixture["expected_delivery"] == "notification"
    assert presented == {"delivery": "notification"}
    assert "lease" not in presented
    assert intention["requested_lease"] not in presented.values()
