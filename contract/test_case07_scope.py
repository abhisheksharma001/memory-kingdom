"""Case 7: same text and embedding still stay out of another scope."""
from __future__ import annotations

import json
from pathlib import Path

from contract.scope import visible_memory_ids

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "case-07-scope.json"


def test_case07_excludes_other_principal_and_audience():
    fixture = json.loads(FIXTURE.read_text())
    texts = {memory["text"] for memory in fixture["memories"]}
    embeddings = {tuple(memory["embedding"]) for memory in fixture["memories"]}
    ids = {memory["memory_id"] for memory in fixture["memories"]}
    assert texts == {"billing service uses stripe"}
    assert len(embeddings) == 1
    assert ids == {"mem_in", "mem_other_principal", "mem_other_audience"}
    assert fixture["expected_memory_ids"] == ["mem_in"]
    assert visible_memory_ids(fixture) == ["mem_in"]
