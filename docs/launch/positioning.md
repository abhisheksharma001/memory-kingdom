# FAUNA launch positioning (shared source for the website PRD, service design, and launch plan)

Status: proposed, 2026-11-15. Written by the main session for the owner's review. Nothing here changes `../../PRD.md`; the frozen goal in PRD §0 still governs. Every item marked **owner decides** is a default the owner can change.

**Naming, decided 2026-11-15 (23:56 IST):** the public name is **Fieldjay**. FAUNA is a live registered trademark of another company for database software ([`../audits/2026-11-15-trademark-look.md`](../audits/2026-11-15-trademark-look.md)), so it stays only as the internal name of this repository, the code, and these documents. Wherever this folder quotes public copy (site text, post titles, package, program, plugin, and folder names), read Fieldjay for FAUNA; no public name may contain the word "fauna".

## 1. What launches, and when

- **Target date:** Tuesday 2026-12-15 (owner's assumption: "ready in the middle of next month"). **owner decides.**
- **What ships on that date:** FAUNA v0.1, the reminder engine for coding agents. One Rust binary and one SQLite file on the user's machine. Claude Code is the first supported agent. A session-start hook shows due reminders; the model can create and list reminders; only the owner closes one, from a terminal. No model call, no embedding, and FAUNA adds no cloud service (the coding agent itself still talks to its own model provider).
- **What this depends on:** tickets F-51.1 to F-51.10 in [`../steps.md`](../steps.md) are written; as of 2026-11-16 F-51.1, F-51.2, and F-51.3 are built (engine only, PR #214, PR #225, PR #229) and F-51.4 to F-51.10 are not. The date holds only if they are all built and dogfooded first.
- **What does not ship:** facts and revision, retrieval, erasure receipts, the team server, and Light Harness. They appear on the site only with a "planned" tag.
- **Light Harness** (the local computer operator in `~/Projects/light-harness`, no code yet) gets a teaser page and a waitlist, not a launch.

## 2. One sentence

> Your agent forgets what it promised. Fieldjay doesn't.

Longer form: FAUNA is open-source memory for AI agents that starts with remembering to do things later. It fires a reminder when the cue shows up, with no model call, on your own machine, and the agent cannot quietly close its own reminders.

**Changed 2026-11-15 after the market recheck (§9):** the earlier wording said this was "the part everyone else skips". That is no longer true, so no copy may say "first", "only", or "nobody else".

## 3. Who it is for, first

1. Developers who use a coding agent every day (Claude Code first) and lose follow-ups between sessions: "run the migration after the deploy", "re-check this flaky test on Friday".
2. Agent-platform engineers who want explicit, testable memory behaviour, not an opaque vector store.
3. Later, not at launch: teams with retention and erasure obligations.

## 4. Why it is different (only claims the repository can back)

| Claim | Evidence in the repository | Tag on the site |
|---|---|---|
| Reminders fire with no model call | PRD NFR-2, ADR-015, the engine in `engine/` | built |
| Runs locally in one binary and one SQLite file | ADR-013 | built (engine); adapter in progress |
| A fired reminder stays due until a trusted close | F-47 to F-49 | built |
| The model cannot close its own reminders | R-7 answer, 2026-11-13 | in progress (F-51) |
| Every rule has a test that fails when the rule is removed | break tests recorded in [`../steps.md`](../steps.md) | built |
| Reminder state can be rebuilt from the log | F-50 | built |
| The project publishes corrections to its own research | dated correction notes in `../../waves/`, and the 2026-11-15 audits in [`../audits/`](../audits/) | built (in the repository); the public post is in progress |
| Facts keep their history; erasure returns an honest receipt | PRD Success 2 and 3 | planned |

## 5. Tone

A naturalist's field notebook: calm, exact, a little dry. Each claim is followed by how it was tested. The animals are illustrations and memory aids (one species per feature), never proof. We say what is not built.

## 6. What we never say

- "Brain-inspired", "neuro", "AGI", or that biology proves the software works.
- Benchmark numbers we have not run and published with the full setup (PRD §9 gate 8).
- "Compliant", "certified", "GDPR-ready", "production-ready".
- Any feature without its built / in progress / planned tag.

## 7. Money and outside actions

PRD §0 sets a $0 ceiling on new spend without the owner's approval. Every plan here must work at $0, and must list any paid item (domain, hosting above a free tier, ads, paid tools) as a separate **owner decides** line. Publishing anything (site, posts, repository visibility, package registries) is the owner's go, one item at a time.

## 8. Delivery ladder (starting point for the service design)

| Step | What the user gets | When |
|---|---|---|
| Free and open source | Binary, SQLite file, Claude Code hook, CLI | launch |
| Design partners | The owner integrates FAUNA by hand for 2 or 3 teams and learns what they need | launch to +8 weeks |
| Team server | Postgres profile, a page to inspect, correct, and erase | only after measured demand (R-1) |
| Compliance pack | Signed receipts, audit export, residency | last |

## 9. Market recheck, 2026-11-15 (read this before using anything above)

A live audit of the market research finished on 2026-11-15. The full report is [`../audits/2026-11-15-market-audit.md`](../audits/2026-11-15-market-audit.md). The main session re-checked the three facts below against the live pages the same day.

1. **The project's own kill criterion K5 is triggered.** K5 in [`../../TRIAGE.md`](../../TRIAGE.md) says: if OpenAI, Anthropic, or Google ships a native follow-up layer before FAUNA's first release, the reminder beachhead dies and viability is re-assessed honestly. Google's Gemini tasks can run "when you receive an email that satisfies a Gmail filter" or on a topic event, with the example "When my flight is delayed (condition), notify me" ([Gemini help](https://support.google.com/gemini/answer/17094710), read live 2026-11-15). The audit reports the same for ChatGPT team tasks on Gmail and Slack events. Both use a model to run the task and watch outside apps, not the agent's own events.
2. **Small open-source projects already do what FAUNA v0.1 does.** humemory (MIT, version 0.2.16 on npm, read live 2026-11-15) describes "prospective loops that resurface on a cue" and uses a Claude Code session-start hook. Cuba-Memorys (Rust, Apache-2.0, 30 GitHub stars, read live 2026-11-15) lists "prospective triggers". Neither is widely used.
3. **Signed erasure certificates also exist** in small open-source projects (inspeximus, Lethe Delete), so the later compliance step is not an empty field either.

What this means for launch work:

- No copy claims a gap in the market. The claims in §4 are about how FAUNA behaves, and they stand.
- "No model call" separates FAUNA from the large products (Mem0, Zep, Supermemory call a model when saving), not from the two small projects above.
- What is left that others do not show: the model cannot close its own reminders; each rule has a test that fails when the rule is removed; state can be rebuilt from the log; the research corrections are published. These are quality and trust differences, not a new category.
- A public benchmark for this kind of memory exists (PM-Bench, [arXiv 2607.12385](https://arxiv.org/abs/2607.12385), read live 2026-11-15). Running it and publishing the full setup is the cheapest way to earn credibility. **owner decides.**
- **The owner decides whether to launch at all** as a product, or to keep FAUNA as his own tool and Light Harness's memory. K5 never gated that internal use. The launch plan in this folder is written so the first four weeks are useful either way.
