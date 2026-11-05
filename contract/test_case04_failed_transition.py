"""Case 4: a stored failure with the same text is not a verified success."""
from __future__ import annotations

import json
from pathlib import Path

from contract.failed_transition import verified_success_ids

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "case-04-failed-transition.json"


def test_case04_does_not_present_failed_transition_as_verified_success():
    fixture = json.loads(FIXTURE.read_text())
    stored = {transition["transition_id"]: transition for transition in fixture["transitions"]}
    texts = {transition["text"] for transition in fixture["transitions"]}
    embeddings = {tuple(transition["embedding"]) for transition in fixture["transitions"]}
    assert set(stored) == {"tx_failed", "tx_verified"}
    assert stored["tx_failed"]["verification"] == "failed"
    assert stored["tx_verified"]["verification"] == "verified_success"
    assert texts == {"restart the worker after the health check"}
    assert len(embeddings) == 1
    assert fixture["expected_verified_success_ids"] == ["tx_verified"]
    assert verified_success_ids(fixture) == ["tx_verified"]
    assert "tx_failed" not in verified_success_ids(fixture)
