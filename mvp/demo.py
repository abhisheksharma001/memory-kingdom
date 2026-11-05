"""End-to-end walkthrough of the FAUNA MVP hot path.

Run: python demo.py
"""
import time

from faunamem import FaunaMem

NOW = time.time()
DAY = 86400.0


def show(title: str, payload) -> None:
    print(f"\n=== {title} ===")
    if isinstance(payload, dict):
        for k, v in payload.items():
            print(f"  {k}: {v}")
    elif isinstance(payload, list):
        for item in payload:
            print(f"  - {item}")
    else:
        print(f"  {payload}")


def main() -> None:
    core = FaunaMem(":memory:")
    t = "demo"

    print("FAUNA MVP — bio-inspired agent memory, hot-path walkthrough")

    # 1. ordinary observations land in episodic store, scored by the gate
    out = core.observe(t, "team synced on roadmap for Q4 planning", session="s1", now=NOW - 90 * DAY)
    show("observe() -> episodic", {"stored_store": out["stored"]["store"],
                                   "salience": out["stored"]["salience"]})

    # 2. survival-class event -> ONE-SHOT permanent archive (Garcia effect analog)
    out = core.observe(t, "CRITICAL incident: deploy script deleted production data",
                       session="s1", now=NOW - 60 * DAY)
    show("aversive event -> one-shot archive", {
        "store": out["stored"]["store"],
        "pinned_one_shot": out["stored"]["one_shot_aversive"]})

    # 3. latent inhibition: repeating the story does NOT create junk archives
    repeat = core.observe(t, "CRITICAL incident: deploy script deleted production data",
                          session="s2", now=NOW)
    show("same story retold -> novelty-gated", {"one_shot": repeat["stored"]["one_shot_aversive"]})

    # 4. contradiction handling: facts supersede bi-temporally
    core.observe(t, "The cache is Redis", session="s3", now=NOW - 30 * DAY)
    out = core.observe(t, "The cache is Memcached", session="s3", now=NOW)
    show("contradiction -> invalidation with lineage",
         {"new_fact": out["stored"]["mem_id"], "superseded": out["superseded"]})

    # 5. prospective memory: an intention waiting for its moment
    r = core.intend(t, "Verify backups before next deploy", trigger_terms=["deploy"])
    show("intention stored dormant", r)
    out = core.observe(t, "planning the next deploy for friday", session="s4", now=NOW)
    show("focal cue arrives -> intention fires",
         out["intentions_fired"] or "(none)")

    # 6. dual-route retrieval: fast hazard lane + fused ranked recall
    res = core.search(t, "what do we know about deploys")
    show("risk warnings (fast route)", res["warnings"])
    show("ranked results (slow route)",
         [f"[{h['store']}|{h['score']}] conf={h['confidence']} {h['content']}"
          for h in res["results"]])

    # 7. GDPR-style cascade with receipt
    core.observe(t, "jane_doe owns the backup verification", session="s5", now=NOW)
    receipt = core.erase(t, "jane_doe")
    show("erasure receipt", receipt)

    core.close()
    print("\nDone.")


if __name__ == "__main__":
    main()
