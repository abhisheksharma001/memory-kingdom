"""Case 11: a repeated event_id stores one logical event."""
from __future__ import annotations

import json
from pathlib import Path

from contract.idempotency import logical_event_ids

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "case-11-repeated-event.json"


def test_case11_repeated_event_id_stores_one_logical_event():
    fixture = json.loads(FIXTURE.read_text())
    deliveries = fixture["deliveries"]
    stored = logical_event_ids(fixture)
    assert fixture["owner"] == "FAUNA for one logical event on a repeated event_id"
    assert [delivery["event_id"] for delivery in deliveries] == ["evt_1", "evt_1"]
    assert [delivery["attempt"] for delivery in deliveries] == [1, 2]
    assert fixture["expected_logical_event_ids"] == ["evt_1"]
    assert stored == ["evt_1"]
    assert len(stored) == 1
