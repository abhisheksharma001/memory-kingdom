"""Bio-faithful acceptance tests (PRD wave-6 suites, MVP-lite versions)."""
import time

import pytest

from faunamem import FaunaMem
from faunamem import erasure
from faunamem.store import Database, MemoryRow

DAY = 86400.0


@pytest.fixture()
def fm():
    core = FaunaMem(":memory:")
    yield core
    core.close()


def test_prospective_event_intention_fires(fm):
    """Prospective Test (D1): dormant intention fires on focal cue."""
    r = fm.intend("acme", "Run migration check before shipping", trigger_terms=["ship"])
    assert r["status"] == "dormant"
    out = fm.observe("acme", "ok we are ready to ship the api today")
    assert any(f["matched_terms"] == ["ship"] for f in out["intentions_fired"])
    mem = fm.get(r["mem_id"])
    assert mem["status"] == "fired"
    assert mem["fired_at"] is not None


def test_prospective_time_intention_expires(fm):
    """Time-based intentions expire via lifecycle pass — never silently vanish."""
    r = fm.intend("acme", "Rotate the API keys", deadline_ts=time.time() - 60)
    out = fm.observe("acme", "standup notes: nothing happened")
    assert out["intentions_fired"] == []
    expired = fm.expire_due_intentions("acme")
    assert any(e["mem_id"] == r["mem_id"] for e in expired)
    assert fm.get(r["mem_id"])["status"] == "expired"


def test_aversion_one_shot_permanent(fm):
    """Aversion Test (D2): high-stakes negative event -> one-shot AR write, pinned."""
    out = fm.observe("acme", "CRITICAL incident: password leak detected in auth service")
    assert out["stored"]["one_shot_aversive"] is True
    assert out["stored"]["store"] == "AR"
    mem = fm.get(out["stored"]["mem_id"])
    assert mem["pinned"] == 1 and mem["decay_class"] == "permanent"


def test_latent_inhibition_blocks_fluke_one_shot(fm):
    """FR-32: familiar stimuli never re-promote one-shot — flukes can't poison policy."""
    text = "minor warning: job failed once in staging"
    first = fm.observe("acme", text)
    second = fm.observe("acme", text)
    assert first["stored"]["one_shot_aversive"] is True   # novel -> allowed
    assert second["stored"]["one_shot_aversive"] is False  # familiar -> gated


def test_contradiction_invalidates_not_deletes(fm):
    """FR-7 bi-temporal: new fact supersedes; old stays auditable with lineage."""
    fm.observe("acme", "The cache is Redis")
    out2 = fm.observe("acme", "The cache is Memcached")
    assert len(out2["superseded"]) == 1
    old = fm.get(out2["superseded"][0])
    assert old["invalid_at"] is not None
    assert old["superseded_by"] == out2["stored"]["mem_id"]
    hits = fm.search("acme", "what is the cache")["results"]
    contents = [h["content"] for h in hits]
    assert "The cache is Redis" not in contents
    assert "The cache is Memcached" in contents


def test_risk_prefilter_fast_lane(fm):
    """D3 low-road: pinned hazard warns on related queries before full retrieval."""
    fm.observe("acme", "deploy script deleted production data yesterday")
    out = fm.search("acme", "how do we deploy safely this week")
    assert out["warnings"], "expected pinned-hazard warning"


def test_recency_reinforcement_orders_results(fm):
    """FR-8: decay + reinforcement decide ordering at equal relevance."""
    now = time.time()
    fm.observe("acme", "alpha service uses postgres", now=now - 200 * DAY)
    fm.observe("acme", "beta service uses mysql", now=now)
    hits = fm.search("acme", "which service uses a database")["results"]
    assert hits, "expected hits"
    assert "beta" in hits[0]["content"]


def test_confidence_does_not_change_score(fm):
    """FR-53: memories that differ only in confidence receive equal retrieval scores."""
    now = 1_700_000_000.0
    shared = dict(
        tenant="acme",
        store="S",
        content="billing service uses stripe",
        event_time=now,
        salience=0.4,
        source_trust="observed",
        experience_depth=1,
        decay_class="factual",
        half_life_h=2160.0,
        valid_at=now,
    )
    fm.db.insert_memory(MemoryRow(mem_id="mem_conf_low", confidence=0.1, **shared))
    fm.db.insert_memory(MemoryRow(mem_id="mem_conf_high", confidence=0.9, **shared))
    hits = fm.search("acme", "billing service stripe", k=2, now=now)["results"]
    by_id = {h["mem_id"]: h for h in hits}
    assert set(by_id) == {"mem_conf_low", "mem_conf_high"}
    assert by_id["mem_conf_low"]["score"] == by_id["mem_conf_high"]["score"]
    assert by_id["mem_conf_low"]["confidence"] == 0.1
    assert by_id["mem_conf_high"]["confidence"] == 0.9


def test_erasure_cascade_with_receipt(fm):
    """FR-25: deterministic cascade + receipt; nothing retrievable remains."""
    fm.observe("acme", "jane_doe reported the outage")
    fm.observe("acme", "jane_doe prefers async updates")
    fm.intend("acme", "Send jane_doe the report", trigger_terms=["report"])
    receipt = erasure.erase(fm.db, "acme", "jane_doe")
    assert receipt["verified_clean"] is True
    assert receipt["cascaded"]["memories"] >= 2
    assert receipt["cascaded"]["events"] >= 2
    leftovers = [m for m in fm.db.candidates("acme") if "jane_doe" in m["content"]]
    assert leftovers == []
    # receipt itself persisted as tombstone audit record
    rows = fm.db.conn.execute("SELECT * FROM receipts").fetchall()
    assert len(rows) == 1


def test_untrusted_source_downweighted(fm):
    """FR-16/38-40: authority term — untrusted provenance ranks below observed."""
    fm.observe("acme", "the exporter uses prometheus", source_trust="untrusted")
    fm.observe("acme", "the exporter uses grafana agent", source_trust="observed")
    hits = fm.search("acme", "what does the exporter use")["results"]
    assert hits[0]["content"].endswith("grafana agent")


def test_doorway_boundary_is_explicit_session_scoping():
    """FR-44 lite: sessions are explicit boundary units; tenants never bleed."""
    import tempfile, os
    with tempfile.TemporaryDirectory() as td:
        core = FaunaMem(os.path.join(td, "t.db"))
        core.observe("tenant1", "secret sauce is chili oil")
        leaked = core.search("tenant2", "secret sauce")["results"]
        assert leaked == []
        core.close()


def test_direct_db_erasure_guard():
    """Erasure requires a subject."""
    db = Database(":memory:")
    with pytest.raises(ValueError):
        erasure.erase(db, "acme", "  ")
