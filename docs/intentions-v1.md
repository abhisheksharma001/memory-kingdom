# Intentions v1 — engine specification

Status: **proposed**, not implemented. Written 2026-11-07 from Abhishek's answers in that day's grill. Updated 2026-11-09 with the token budget in §7 (PRD FR-63). Mechanism research for this feature is open as R-8. Decisions are recorded in [ADR-015](../DECISIONS.md#adr-015--intentions-v1). Requirements: PRD v3.1 FR-27..30 and Success 1. Consumer contract: [`light-harness-integration.md`](light-harness-integration.md) §4. Contract case 9: [`../fixtures/case-09-intention-fire.json`](../fixtures/case-09-intention-fire.json).

An intention is a reminder an agent leaves for its future self: "when the words *deploy* and *staging* show up, tell me to run the migration check", or "at 09:00 on Tuesday, tell me to call the vendor back". FAUNA stores it, notices when it is due, and hands it back. It never runs anything.

n8n analogy: an intention is a Wait node. FAUNA only *resumes the conversation* by sending a message. It never runs the next node.

## 1. Owner decisions (2026-11-07)

| Question | Answer | Effect here |
|---|---|---|
| First projection on top of the source log | Intention (IN) | This document |
| LLM use in v1 | None | Matching is word-based; no embeddings; ADR-006's semantic channel waits |
| First consumers | Light Harness **and** Abhishek's coding agent | Two audiences, isolated by default (§3) |
| Event cue | Focal words in the event text | §5 |
| Delivery | Keep a fired reminder until the consumer acknowledges it | §7 |
| Who may create or cancel | Anyone may create; cancel needs a trusted origin | §8 |
| Coding-agent surface | Session-start hook shows due reminders, plus a local tool | §11, blocked by R-7 |

Choices made by the planner from existing PRD rules, open to objection: the source log stays the truth and the intention table is rebuilt from it (PRD §6); the caller supplies "now" (no hidden clock); an intention has exactly one cue; acknowledgement follows the same trust rule as cancel (§8), because both make a reminder leave the due list.

## 2. Out of scope for v1

Push delivery and webhooks; semantic or embedding cues; any model call; recurring reminders; editing an intention (cancel and create a new one); sharing across audiences (PRD §6 keeps shared memory off by default); erasure of intentions (later case 10 work); content-hash de-duplication; the Unix-socket sidecar (D3, R-4); the coding-agent adapter (R-7).

## 3. Scope

Every source event carries `principal_id` and `audience`, set by the consumer adapter from its run context, never from model text (FR-21). In v1 the audience is the consumer: `light-harness` or `claude-code`. Both may share one principal (`prn_abhishek`).

An intention belongs to the principal and audience of the event that created it. It is listed only for that pair. It is cued only by events from that pair. A reminder set by the coding agent never fires from, or appears in, Light Harness, and the reverse.

An event-cued intention may also name a `task_scope`. It is then cued only by events whose `task_id` equals it.

## 4. Source log changes (slice F-45)

`source_event` gains four caller-supplied `TEXT NOT NULL` columns. The first insert of an `event_id` wins, as for every other column.

| Column | Meaning |
|---|---|
| `kind` | What the event is. Consumer kinds are free text (for example `lh.observation`). Kinds starting with `intention.` are reserved for §6. |
| `principal_id` | Whose memory this is. |
| `audience` | Which consumer may see it. |
| `source_trust` | `verified`, `observed`, or `untrusted`, as in the Light Harness Observation envelope. |

Files written before F-45 are development files. They are not migrated.

## 5. Cues

**Time cue.** `due_at` is a UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`. The intention is due when the caller's `now` is at or after `due_at`.

**Word cue.** One to five words. Each word is 1–64 letters or digits, stored lowercase, with duplicates removed. An event's text is split at every character that is not a letter or digit, and each piece is lowercased. The intention is cued when **every** word appears among those pieces.

An event cues an intention only if all of these hold:

1. The event's `kind` does not start with `intention.` (a reminder's own text never cues it).
2. The event has the intention's `principal_id` and `audience`.
3. If the intention has a `task_scope`, the event's `task_id` equals it.
4. The event was appended after the intention's create request (log order).
5. The intention is still dormant.
6. If the intention has `expires_at`, the event's `occurred_at` is before it.

The first event that cues an intention fires it. The intention records that event's id. One event may fire several intentions. One intention fires once (FR-28). Firing happens inside the same transaction as the event's append.

An intention has exactly one cue. `expires_at` is allowed only with a word cue: a time-cued intention simply fires at its time.

## 6. Requests are source events

Each intention operation is a source event with a reserved kind. The request's own `event_id` gives repeat protection: a second delivery returns `AlreadyStored` and changes nothing (FR-1, case 11).

| Kind | Body | Typed payload (append-only, keyed by `event_id`) |
|---|---|---|
| `intention.create` | The reminder text, 1–4096 bytes | `intention_spec`: either `words` or `due_at`; optional `expires_at` (word cue only); optional `task_scope` (word cue only) |
| `intention.ack` | Free note | `intention_ref`: the target `intention_id` |
| `intention.cancel` | Reason | `intention_ref`: the target `intention_id` |

A malformed request (wrong word count, a bad time, both cues, neither cue, empty text) is rejected and **nothing** is stored. A well-formed request that policy refuses (§8) **is** stored, so the attempt stays auditable, and it changes nothing else.

The `intention_id` is the `event_id` of its create request.

## 7. States and delivery

Stored states: `dormant`, `fired`, `acked`, `cancelled`.

`list_due_intentions(principal_id, audience, now)` returns every intention of that pair that is either:

- `fired` (word cue), or
- `dormant` with `due_at` at or before `now` (time cue),

and is not `acked` or `cancelled`. It keeps returning an intention on every call until an accepted ack. Firing still counts once.

Each returned item is a notification:

- `intention_id`
- the reminder text
- the cue: the words, or `due_at`
- `fired_by_event_id` (word cue only)
- the create request's `occurred_at` and `source_trust`, so the consumer can show "this reminder came from untrusted content"
- `principal_id`, `audience`, and `task_scope`

It carries no lease, approval, action, executor, or command field (FR-30, case 9). Reading the list writes nothing.

**Token budget (FR-63, added 2026-11-09).** Every reminder lands in an agent's context, so the due list is an index, not a dump:

- `list_due_intentions` takes `max_items` (default 5) and `preview_bytes` (default 200).
- Each item carries the reminder text cut to `preview_bytes`, at a character boundary, plus a `truncated` flag. The list also reports how many due items were left out.
- The full text comes from `get_intention(intention_id)` only when the agent asks.
- Order is oldest due first, then `intention_id`, so the same state always gives the same page.
- When nothing is due, the result is empty and the session-start hook prints nothing.
- With the defaults, the hook prints at most about 1,200 bytes of reminder text. That is roughly 300 tokens of English, an approximation that varies by tokenizer.

## 8. Trust rule

- **Create:** any `source_trust` is accepted and stored with the intention. A reminder can only notify.
- **Cancel and ack:** accepted only when the request's `source_trust` is `verified` or `observed`. An `untrusted` request is stored, returns `Refused`, and leaves the intention as it was. Text that the agent merely read cannot make a real reminder vanish.
- **Cancel:** allowed from `dormant` or `fired`.
- **Ack:** allowed from `fired`, or from `dormant` when the ack request's `occurred_at` is at or after `due_at`. An ack before the intention is due returns `Refused`.
- A request naming an intention of another principal or audience returns `Refused`. It does not reveal whether that intention exists.

FAUNA trusts the label the adapter supplies. Light Harness derives it from its envelopes. How the coding-agent adapter labels model-initiated calls is open (R-7).

## 9. Provenance and rebuild

The engine writes intention identity and provenance (`intention_id`, `principal_id`, `audience`, `task_scope`, `created_trust`, `fired_by_event_id`, state) from source events only. It never writes them from free text and never asks a model. This is the deterministic-merge lesson in [`prior-art/llm-wiki.md`](prior-art/llm-wiki.md) row 3.

`rebuild_intentions` empties the intention table and replays the source log in append order. The result SHALL equal the incrementally maintained table (NFR-6).

## 10. Slices

One PR each, in this order. Only F-44, F-45, and F-46 are filled tickets in [`steps.md`](steps.md). The others are planned here and are filled one at a time when their predecessor merges.

| Id | Slice | Acceptance (short) | Model | Confidence |
|---|---|---|---|---|
| F-44 | Store time is not refreshed by a repeat | A row whose `recorded_at` was set to `2000-01-01T00:00:00Z` keeps it after a repeat | sonnet | 0.90 |
| F-45 | Source events carry kind, principal, audience, trust | The first four values survive a repeat with different values | sonnet | 0.85 |
| F-46 | Create an intention and read it back | `intend` stores a dormant intention; a repeat changes nothing; six words store nothing | sonnet | 0.80 |
| F-47 | Word cue fires once | A later matching event of the same pair fires it once and records that event; earlier, other-audience, other-task, `intention.*`, or post-expiry events do not | sonnet | 0.80 |
| F-48 | Due list and time cue | `list_due_intentions` returns fired and time-due items until acked, within `max_items` and `preview_bytes`, and reports how many were left out; the item has no lease field; nothing due returns empty | sonnet | 0.80 |
| F-49 | Ack and cancel with the trust rule | An untrusted cancel or ack is stored and refused; a trusted one takes effect once | sonnet | 0.80 |
| F-50 | Rebuild equals the live table | After a scripted sequence, `rebuild_intentions` reproduces the same rows | sonnet | 0.85 |
| F-51 | Coding-agent adapter | Session-start hook prints due reminders; a local tool can create, list, ack, and cancel | strongest | below 0.7 — blocked by R-7 |

The Light Harness sidecar (D3) stays blocked by R-4. Intentions do not require it: F-44..F-50 are library code with offline tests.

## 11. Coding-agent surface (proposed, blocked by R-7)

- A session-start hook runs the adapter and prints that audience's due reminders into the session. No model is involved in showing them.
- The agent gets a local tool to create, list, acknowledge, and cancel reminders.
- Open under R-7: the transport (command-line tool or local MCP server), where the SQLite file lives and how two consumers share it, and how the adapter labels `source_trust` for calls the model makes.
