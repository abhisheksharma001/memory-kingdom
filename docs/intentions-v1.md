# Intentions v1 — engine specification

Status: **proposed**. Slice F-46 is implemented (a create request is stored and read back by its pair); the rest is not. F-54 (tests only) and F-52 (malformed creates store nothing) are done, and their tickets are in [`steps.md`](steps.md) (2026-11-09); the rules F-52 added are marked *(F-52)* below. F-55 (stored duplicate and cap refusals) and F-56 (contraction pieces are common words) are done; their rules are marked *(F-55)* and *(F-56)*. F-57 (tests for five duplicate and cap gaps) and F-58 (an expired reminder no longer blocks its renewal; owner decision of 2026-11-10) are done; the rule F-58 added is marked *(F-58)*. F-47 (a later event of the same pair fires a dormant word reminder once, through a word index) is done. F-59 (the miss and lure sets, tests only) is done; the rates are in [`prd/P01-intentions.md`](prd/P01-intentions.md) §7. F-48 (the due list, the time cue, and `next_due_at`) is done. F-62 (a pair guard on the due list's trigger join, and four test gaps from the F-48 review) is done. F-60 (the dotted capital `İ` folds to `i` at create and at fire; memo O-031) is done. F-61 (text is composed to NFC before the split; memo O-031) is done. F-49 (ack, cancel, and re-arm under the trust rule, the commission suite, and the 7-day duplicate window) is done. F-50 (rebuild equals live) is done. F-63 (tests only: nine test gaps the reviews left open) is done. Written 2026-11-07 from Abhishek's answers in that day's grill. Updated 2026-11-09 with the token budget in §7 (PRD FR-63), and again the same day with the PRD set: short form [`prd/P01-intentions.md`](prd/P01-intentions.md), log order and recorded outcomes from [ADR-016](../DECISIONS.md#adr-016--log-order-and-recorded-policy-outcomes). Mechanism research for this feature is open as R-8. Decisions are recorded in [ADR-015](../DECISIONS.md#adr-015--intentions-v1). Requirements: PRD v3.1 FR-27..30 and Success 1. Consumer contract: [`light-harness-integration.md`](light-harness-integration.md) §4. Contract case 9: [`../fixtures/case-09-intention-fire.json`](../fixtures/case-09-intention-fire.json).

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
| Coding-agent surface | Session-start hook shows due reminders, plus a local tool. **Changed 2026-11-13 (R-7 answered, memo decision D-060):** the model's tool can create and list only; the owner acknowledges, cancels, re-arms, and adopts from a terminal | §11 |

Choices made by the planner from existing PRD rules, open to objection: the source log stays the truth and the intention table is rebuilt from it (PRD §6); the caller supplies "now" (no hidden clock); an intention has exactly one cue; acknowledgement follows the same trust rule as cancel (§8), because both make a reminder leave the due list.

## 2. Out of scope for v1

Push delivery and webhooks; semantic or embedding cues; any model call; recurring reminders; editing an intention (cancel and create a new one); sharing across audiences (PRD §6 keeps shared memory off by default); erasure of intentions (later case 10 work); content-hash de-duplication; the Unix-socket sidecar (D3, R-4); the coding-agent adapter (R-7).

## 3. Scope

Every source event carries `principal_id` and `audience`, set by the consumer adapter from its run context, never from model text (FR-21). In v1 the audience is the consumer: `light-harness` or `claude-code`. Both may share one principal (`prn_abhishek`).

An intention belongs to the principal and audience of the event that created it. It is listed only for that pair. It is cued only by events from that pair. A reminder set by the coding agent never fires from, or appears in, Light Harness, and the reverse.

An event-cued intention may also name a `task_scope`. It is then cued only by events whose `task_id` equals it. A `task_scope` is 1–256 bytes and is compared exactly, with no trimming or case change *(F-52, planner choice 2026-11-09 from the F-46 review: an empty one would match only events with an empty task)*.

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

**Word cue.** One to five words. Each word, once composed (below), is letters or digits only; it is stored folded (below), 1–64 characters after folding, with duplicates removed. None may be on FAUNA's fixed list of about 150 very common English words (decided 2026-11-09, §12); a request naming one is refused as malformed, and the error names the word. The list is English-only. **Correction 2026-11-09 (F-52 planning):** the list is the Snowball English stop list (3-clause BSD, snowballstem.org, read live 2026-11-09) without its 50 contractions, which no focal word can contain: 124 words, not about 150. The source, checksum, and licence are cited in F-52. **Addition 2026-11-10 *(F-56)*, the owner's answer to memo O-014:** the split below turns `it's` into `it` and `s`, and `don't` into `don` and `t`. The 25 pieces of the left-out contractions that are not already on the list (`m re s ve d ll isn t aren wasn weren hasn haven hadn doesn don didn won wouldn shan shouldn can couldn mustn let`) are refused too. They are FAUNA's own addition, not Snowball's, so the list is 149 words. `can`, `won`, and `let` are also ordinary words and are refused on purpose. An event's text is split at every character that is not a letter or digit, and each piece is folded. *(F-60, memo O-031)* To fold is to lowercase (Rust's `str::to_lowercase`) and then drop U+0307 COMBINING DOT ABOVE, so `İSTANBUL` folds to `istanbul`: in Rust's Unicode tables `İ` (U+0130) is the only letter or digit whose lowercase is not a single letter or digit. Cue words and event pieces are folded by one function. The common-word list is checked after folding, so `İT` is refused as `it`. Folding is lowercasing, not full Unicode case folding: `STRASSE` does not match `straße`. A small `i` typed with a separate combining dot (`i` then U+0307) is still split at the dot, and is refused as a cue word. *(F-61, memo O-031)* Before the split, an event's text is composed to Unicode NFC (Unicode Standard Annex #15, with the `unicode-normalization` crate), and so is each cue word before it is checked, so an accent typed as a separate mark (`e` then U+0301, as macOS file names hold it) matches the same letter typed as one character, and `I` then U+0307 matches `İ`. NFC, not NFKC: full-width letters, ligatures, and superscripts are left as they are. Nineteen precomposed Indic letters with a nukta (U+0958–095F, U+09DC, U+09DD, U+09DF, U+0A33, U+0A36, U+0A59–0A5B, U+0A5E, U+0B5C, U+0B5D) are split by NFC into a letter and a nukta, which is not a letter or digit, so a cue word holding one is refused and event text splits at the nukta. The intention is cued when **every** word appears among those pieces.

An event cues an intention only if all of these hold:

1. The event's `kind` does not start with `intention.` (a reminder's own text never cues it).
2. The event has the intention's `principal_id` and `audience`.
3. If the intention has a `task_scope`, the event's `task_id` equals it.
4. The event was appended after the intention's create request, or after its latest accepted re-arm request of the same principal and audience *(F-49)* (log order: `seq`, [P00](prd/P00-foundation.md) rule 2).
5. The intention is still dormant.
6. If the intention has `expires_at`, the event's `occurred_at` is before it. *(F-47, owner, memo O-028 Q2)* An `occurred_at` not in the form `YYYY-MM-DDTHH:MM:SSZ` cannot be shown to be before it, so such an event fires no intention that has `expires_at`; it still fires one without.

The first event that cues an intention fires it. The intention records that event's id. One event may fire several intentions. One intention fires once (FR-28). Firing happens inside the same transaction as the event's append.

An intention has exactly one cue. `expires_at` is allowed only with a word cue: a time-cued intention simply fires at its time.

**Expiry (decided 2026-11-09, §12 D).** A dormant word intention whose `expires_at` is at or before the caller's `now` is *expired without its cue*. Nothing is written when that happens; it is computed at read time, like a time cue. It appears once in the due list, flagged, until an accepted ack closes it, and it keeps its slot under the cap until then. It no longer blocks a new create of the same reminder *(F-58, §12 B)*. An event whose `occurred_at` is at or after `expires_at` never fires it (condition 6 above). *(F-47, owner, memo O-028 Q3)* "Late" in §12 D ("a cue dated at or after its expiry never revives it") is measured by the event's own `occurred_at`, not by when the event is appended. An event dated before `expires_at` fires the reminder even when it is appended after that time, and even when the due list has already shown the reminder as expired without its cue. If a renewal of the same reminder is also dormant, the same event fires both, and each needs its own ack. An accepted ack ends this: an acknowledged reminder never fires *(F-49)*.

## 6. Requests are source events

Each intention operation is a source event with a reserved kind. The request's own `event_id` gives repeat protection: a second delivery returns `AlreadyStored` and changes nothing (FR-1, case 11). A second delivery of a create that policy refused returns that refusal again and also changes nothing *(F-55)*. A second delivery of an ack, cancel, or re-arm returns its first answer (`AlreadyStored`, or the same refusal) only when it has the same kind, principal, audience, and `source_trust`; otherwise it is malformed *(F-49)*.

| Kind | Body | Typed payload (append-only, keyed by `event_id`) |
|---|---|---|
| `intention.create` | The reminder text, 1–4096 bytes | `intention_spec`: either `words` or `due_at`; optional `expires_at` (word cue only); optional `task_scope` (word cue only) |
| `intention.ack` | Free note | `intention_ref`: the target `intention_id` |
| `intention.cancel` | Reason | `intention_ref`: the target `intention_id` |
| `intention.rearm` | Reason | `intention_ref`: the target `intention_id` (added 2026-11-09) |
| `intention.adopt` | Free note | `intention_ref`: the target `intention_id` (added 2026-11-13, F-51.6a) |
| `intention.unadopt` | Free note | `intention_ref`: the target `intention_id` (added 2026-11-19, F-51.6a, owner decision 1 (b)) |

A malformed request (wrong word count, a common word, a bad time, both cues, neither cue, empty text, an empty or over-256-byte `task_scope`, an `event_id` already used by anything but this pair's own create, or, for an ack, cancel, re-arm, adopt, or unadopt, by anything but this pair's own request of the same kind and trust; an ack, cancel, re-arm, adopt, or unadopt body over 4096 bytes *(F-49; adopt and unadopt F-51.6a)*) is rejected and **nothing** is stored. A well-formed request that policy refuses **is** stored, so the attempt stays auditable, and it changes nothing else. Policy refusals: an untrusted cancel, acknowledge, re-arm, adopt, or unadopt (§8); a duplicate create; a create over the cap (both §12). Every intention request's outcome, accepted or refused with its reason, is recorded at ingest in `intention_outcome` (ADR-016).

**Stored refusals *(F-55, planner choices 2026-11-10, open to owner objection)*:**

- A refused create stores its source event and its `intention_spec` row, and no `intention` row. Its `intention_outcome` row holds `refused`, the reason `duplicate` or `over_cap`, and, for a duplicate, the existing `intention_id`. An accepted create's row holds `accepted`.
- A repeat of a refused create returns the recorded refusal again, not `AlreadyStored`, and writes nothing, so a caller that retries after a lost reply hears the first answer. A repeat of an accepted create still returns `AlreadyStored`.
- The duplicate check runs before the cap, so a request that is both names the existing intention.

*(F-51.6a)* An accepted `intention.adopt` or `intention.unadopt` changes no projection row. Whether a reminder is adopted is read from the log: `intention_adopted` is true when, of the accepted adopts and unadopts of the same principal and audience, labelled `verified` or `observed`, that name it, the latest by `seq` is an adopt. A refused adopt or unadopt never counts. An unadopt takes an adoption back (owner decision 1 (b), 2026-11-19); a later adopt gives it again.

The `intention_id` is the `event_id` of its create request.

**Who owns an event id (F-52, planner choices 2026-11-09 from the F-46 senior review, open to owner objection):**

- A create whose `event_id` is already stored returns `AlreadyStored` only when the stored event is an `intention.create` of the same principal and audience. Any other stored event (another pair's request, or a consumer event of any kind) makes the create malformed: `event_id: already used`, and nothing is stored. Before this rule, the caller heard success for a reminder that did not exist.
- An `event_id` is the caller's own key, not a reference to someone else's intention, so the rule "answer as if it does not exist" (§8, P01 §6) covers reads and ack, cancel, and re-arm, not a create's own id. A create cannot give the same answer for a taken id and a free one, because a free id is stored. Adapters therefore use unguessable event ids (ULID or UUID), so one pair cannot probe another's ids ([`light-harness-integration.md`](light-harness-integration.md) §4).
- `append_source_event` refuses kinds starting with `intention.`; intention requests enter only through the intention calls ([P00](prd/P00-foundation.md) rule 5). Otherwise a bare `intention.create` event could be stored with no cue, and a later create with that id would report `AlreadyStored` with no intention.

## 7. States and delivery

Stored states: `dormant`, `fired`, `acked`, `cancelled`.

`list_due_intentions(principal_id, audience, now)` returns every intention of that pair that is either:

- `fired` (word cue), or
- `dormant` with `due_at` at or before `now` (time cue), or
- `dormant` with `expires_at` at or before `now` (word cue that expired without its cue, flagged `expired_unfired`),

and is not `acked` or `cancelled`. It keeps returning an intention on every call until an accepted ack. Firing still counts once.

Each returned item is a notification:

- `intention_id`
- why it is due (`Fired`, `TimeDue`, or `ExpiredUnfired`), and the reminder text cut to `preview_bytes` with a `truncated` flag *(F-48)*
- the cue: the words, or `due_at`
- `fired_by_event_id` (word cue only) and that event's `source_trust`, read from the log (§12, refinement 4) *(F-48)*
- the create request's `occurred_at` and `source_trust`, so the consumer can show "this reminder came from untrusted content"
- `principal_id`, `audience`, and `task_scope`

It carries no lease, approval, action, executor, or command field (FR-30, case 9). Reading the list writes nothing.

**Token budget (FR-63, added 2026-11-09).** Every reminder lands in an agent's context, so the due list is an index, not a dump:

- `list_due_intentions` takes `max_items` (default 5) and `preview_bytes` (default 200).
- Each item carries the reminder text cut to `preview_bytes`, at a character boundary, plus a `truncated` flag. The list also reports how many due items were left out.
- The full text comes from `get_intention(principal_id, audience, intention_id)` only when the agent asks. Another pair's id returns nothing.
- Order is oldest due first, then `intention_id`, so the same state always gives the same page. *(F-51.10, owner decision D-060 item 5, issue #76)* Reminders whose create request was `verified` or `observed` come first, then the `untrusted` ones; an adopted reminder ranks with the trusted ones *(F-51.6a, owner decision 2)*; within each group the order above holds. There is no separate cap for `untrusted` reminders, so the cap of 200 still counts them (§12 B). In the coding audience every reminder is created `untrusted`, so this order changes nothing there until an adopted reminder ranks with the trusted ones (F-51.6a).
- The due time is `due_at` for a time reminder, `expires_at` for an expired word reminder, and the `occurred_at` of the event that fired a fired one; a fired reminder whose trigger is not in the log, or is stored under another pair, has no trigger time *(F-62)* and comes first within its trust group *(F-51.10)*, with no trigger trust *(F-48, planner)*.
- A `now` that is not a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ` returns `Invalid` (`now: must be a UTC time like 2026-11-10T09:00:00Z`) *(F-48, planner)*.
- The defaults are the public constants `DUE_DEFAULT_MAX_ITEMS` (5) and `DUE_DEFAULT_PREVIEW_BYTES` (200); the call takes both numbers as arguments *(F-48, planner)*.
- The item has no `expires_at`; an expired item says so with its reason, and `get_intention` gives the time *(F-48, planner)*.
- When nothing is due, the result is empty and the session-start hook prints nothing.
- With the defaults, the list hands over at most 1,000 bytes of reminder text (5 items of 200); the hook adds each item's id and reason. That is roughly 250 tokens of English *(F-48, corrected)*, an approximation that varies by tokenizer. The 1,000 bytes count the `preview` only. An item's `words` and `task_scope` reach the consumer too; they are bounded by the create limits (5 words of at most 64 letters or digits each, and a `task_scope` of at most 256 bytes), not by the page budget *(F-62, issue #75)*.

## 8. Trust rule

- **Create:** any `source_trust` is accepted and stored with the intention. A reminder can only notify.
- **Cancel, ack, and re-arm:** accepted only when the request's `source_trust` is `verified` or `observed`. An `untrusted` request is stored, returns `Refused`, and leaves the intention as it was. Text that the agent merely read cannot make a real reminder vanish.
- **Re-arm (added 2026-11-09):** allowed only from `fired`, with a `verified` or `observed` origin. It returns the intention to `dormant`. Only events appended after the re-arm request can fire it again, so an early fire from untrusted text can be undone without replaying old events.
- **Cancel:** allowed from `dormant` or `fired`.
- **Adopt *(F-51.6a)*:** allowed from `dormant` or `fired`, with a `verified` or `observed` origin, whoever made the reminder. It changes no state; it lets the reminder's full text be shown (§11).
- **Unadopt *(F-51.6a, owner decision 1 (b), 2026-11-19)*:** allowed from `dormant` or `fired`, with a `verified` or `observed` origin, adopted or not. It changes no state; the reminder's text is withheld again until a later adopt (§11).
- **Ack:** allowed from `fired`, or from `dormant` when the ack request's `occurred_at` is at or after `due_at` or, for an expired word intention, at or after `expires_at`. An ack before the intention is due returns `Refused`.
- A request naming an intention of another principal or audience returns `Refused`. It does not reveal whether that intention exists.
- *(F-49)* The trust check comes first, so an `untrusted` request is refused as `untrusted` whatever it names, a missing id included. A refused request stores its reason: `untrusted`, `not_found` (no such intention for this pair, including another pair's), `closed` (already acknowledged or cancelled), `not_due`, or `not_fired`. A repeat of this pair's request of the same kind and the same `source_trust` returns its first answer; an `event_id` held by anything else, the same request sent with another trust included, is malformed, so an `untrusted` replay of a trusted request's id learns nothing about what it named. A body over 4096 bytes is malformed; the body may be empty. An ack of a dormant intention uses the request's `occurred_at` only when it is in the form `YYYY-MM-DDTHH:MM:SSZ`. A re-arm clears `fired_by_event_id` and puts the words back in the index; the matcher then counts only events after the latest accepted re-arm of that intention, by its own principal and audience.

FAUNA trusts the label the adapter supplies. Light Harness derives it from its envelopes. *(R-7 answered 2026-11-13)* The coding-agent adapter labels every call the model makes `untrusted`, so under the rule above the model can create a reminder and can never acknowledge, cancel, or re-arm one. Only the owner's terminal command is labelled `verified`. The label table is in §11.

## 9. Provenance and rebuild

The engine writes intention identity and provenance (`intention_id`, `principal_id`, `audience`, `task_scope`, `created_trust`, `fired_by_event_id`, state) from source events only. It never writes them from free text and never asks a model. This is the deterministic-merge lesson in [`prior-art/llm-wiki.md`](prior-art/llm-wiki.md) row 3.

`rebuild_intentions` empties the intention table and replays the source log in `seq` order. It replays recorded outcomes and never re-applies the duplicate window, the cap, or the common-word list (ADR-016). The result SHALL equal the incrementally maintained table (NFR-6). *(F-50)* It empties `intention` and `intention_word` and only reads the log tables, so it writes no event and no outcome. Each create, ack, cancel, and re-arm replays its recorded outcome; an accepted adopt or unadopt must name an open intention of its pair and writes nothing *(F-51.6a)*; every other event runs the word match, and an `intention.` event never does. An accepted request must name an open intention of its own pair. The first row it cannot replay (no outcome, no spec, no target, or an unknown `intention.` kind) is named in the error and nothing is changed: the rebuild runs in one transaction. A file whose consumer events were stored before F-47, when an append fired nothing, is a development file: the rebuild fires those events, which never fired live. *(F-60)* The replay matches events with the fold of the build that runs it. A file whose events were appended under an older fold is a development file ([P00](prd/P00-foundation.md) §4) and is not migrated; for such a file the replay can fire a reminder the live run did not. *(F-61)* A reminder stored before F-61 whose cue words hold a letter that NFC changes keeps its old form, so no composed event matches it; for a nukta letter none ever can. This was accepted for files written before F-61 (the owner's decision 4 (a) in the F-61 ticket); A rebuild of such a file can also leave dormant a reminder the live run fired: before F-61 an event holding `cafe` and U+0301 fired a cue on `cafe`, and replay now composes it to `café`, so nothing fires. no file is migrated.

## 10. Slices

One PR each, in this order. F-44, F-45, F-46, F-54, F-52, F-55, F-56, F-57, F-58, F-47, F-59, F-48, F-62, F-60, F-49, F-50, F-61, and F-63 are done. Their tickets are in [`steps.md`](steps.md). The others are planned here and are filled one at a time when their predecessor merges. Build order from 2026-11-10, after F-56 merged: F-57, F-58, F-53 (P00), F-47, F-59, F-48, F-49, F-50.

| Id | Slice | Acceptance (short) | Model | Confidence |
|---|---|---|---|---|
| F-44 | Store time is not refreshed by a repeat | A row whose `recorded_at` was set to `2000-01-01T00:00:00Z` keeps it after a repeat | sonnet | 0.90 |
| F-45 | Source events carry kind, principal, audience, trust | The first four values survive a repeat with different values | sonnet | 0.85 |
| F-46 | Create an intention and read it back | `intend` stores a dormant intention; a repeat changes nothing; six words store nothing | sonnet | 0.80 |
| F-47 | Word cue fires once | A later matching event of the same pair fires it once and records the firing event's id (`fired_by_event_id`), and its trust is read from the log through that id; earlier, other-audience, other-task, `intention.*`, or post-expiry events do not; matching goes through a word index so per-event cost stays flat from 10 to 10,000 active reminders | sonnet | 0.80 |
| F-59 | Miss and lure sets (tests only; added 2026-11-10, memo O-028 Q1) | Refinement 5's inflected and paraphrased set and its lure set run against "all words" and "any one word", and both rules' miss and false-alarm rates are published; neither rate gates | sonnet | 0.80 |
| F-48 | Due list and time cue | `list_due_intentions` returns fired, time-due, and expired-unfired items until acked, within `max_items` and `preview_bytes`, and reports how many were left out; the item has no lease field; nothing due returns empty | sonnet | 0.80 |
| F-49 | Ack, cancel, and re-arm with the trust rule | An untrusted cancel, ack, or re-arm is stored and refused; a trusted one takes effect once; a re-armed reminder fires only on later events; the commission suite in §12 gives zero fires | sonnet | 0.80 |
| F-54 | Pin the eight create checks F-46 left untested (test-only, added 2026-11-09) | Each of eight validation rules has a test that fails when the rule is removed | sonnet | 0.92 |
| F-52 | Malformed creates store nothing (split 2026-11-09) | A common focal word, an empty or over-256-byte `task_scope`, or an `event_id` held by anything but this pair's own create is malformed and stores nothing; `append_source_event` refuses `intention.` kinds | sonnet | 0.88 |
| F-55 | Duplicate and cap refusals are stored with their outcome (split from F-52, 2026-11-09) | An identical active reminder is refused as a duplicate and names it; a create over the active cap is refused; both refusals are stored with an `intention_outcome` row, and an accepted create gets one too; a repeat of a refused create returns its refusal | sonnet | 0.90 |
| F-56 | Contraction pieces are common words (added 2026-11-10, memo O-014) | The 25 pieces that splitting Snowball's contractions leaves (`s`, `t`, `ll`, `don`, …) are refused like common words; every piece of the 50 contractions is on a list | sonnet | 0.95 |
| F-57 | Pin five duplicate and cap test gaps F-55 left (tests only; added 2026-11-10, memo O-016) | One half of the pair, a replay of a refused id by another pair, the states the scan and the count read, `expires_at`, and the stored side's normalisation each have a test that fails when its guard breaks | sonnet | 0.95 |
| F-58 | An expired reminder no longer blocks its renewal (added 2026-11-10, decision D-056) | A dormant reminder past its `expires_at` at the new request's `occurred_at` is not a duplicate but still counts toward the cap; an unexpired or fired one still blocks | sonnet | 0.88 |
| F-50 | Rebuild equals the live table | After a scripted sequence, `rebuild_intentions` reproduces the same rows | sonnet | 0.85 |
| F-51 | Coding-agent adapter (acceptance changed 2026-11-13, R-7 answered; split into the proposed steps F-51.0 to F-51.9 in §11) | Session-start hook prints due reminders; the model's tool can create and list, always labelled `untrusted`, and has no ack, cancel, or re-arm; ack, cancel, re-arm, adopt, and unadopt are accepted only from the owner's terminal command | per step, §11 | 0.75 after R-7; each step's ticket sets its own |
| F-51.1 | `open_shared`: a SQLite file that more than one process uses (P10; added 2026-11-13) | `open_shared(path, busy_ms)` returns a connection in WAL mode whose busy timeout is `busy_ms`, with foreign keys on; two connections in two threads lose no write, and a replay of their log equals the live rows; `open` is unchanged | sonnet | 0.88 |
| F-51.3 | The redactor (P10; added 2026-11-13) | `redact` returns text with none of the 35 listed formats (PEM private keys, 30 vendor formats looked up live, JWTs, Authorization headers, URL passwords, secret-named assignments), or no text when it cannot run (over 1 MiB; rules that do not compile); `<private>` blocks removed; unmatched text comes back byte for byte | opus | 0.80 |
| F-51.8a | The stored forms for the coding recorder (P10; added 2026-11-13) | The word set's split-and-fold equals the text's (property test, §11 condition 1); past the limit it drops unmatchable words first and never adds one; a prompt is cut to head, marker, and tail within the limit | sonnet | 0.88 |
| F-51.8b | The recorder for typed prompts and tool output (P10; added 2026-11-13) | One hook input stores at most one `untrusted` event: FAUNA's own calls skipped, text redacted, a prompt cut and a tool output turned into its word set within 8192 bytes; an empty body when redaction cannot run; nothing on stdout, never exit 2 | opus | 0.80 |
| F-51.8c | The owner installs the recorder's hooks (P10; added 2026-11-13; owner step) | `UserPromptSubmit` and `PostToolUse` entries added beside the owner's hooks, with a backup and a rollback; a live check stores redacted, `untrusted` rows and none for FAUNA's own command | owner | 0.80 |
| F-51.2 | A consumer event's body over 8192 bytes is refused, not cut (P10; added 2026-11-13) | `append_source_event` refuses a `body` over 8192 bytes as `Invalid` naming `body` and stores nothing; 8192 bytes is stored whole; the rebuild replays a stored body of any length; the intention calls keep 4096 | sonnet | 0.90 |
| F-51.10 | Trusted reminders first on the due page (issue #76; added 2026-11-13) | Items whose create was `verified` or `observed` come before `untrusted` ones on every page; within each group the old order holds; `left_out` and the byte budget are unchanged; no sub-cap | sonnet | 0.88 |
| F-51.4 | `fieldjay-coding due` (P10; added 2026-11-13) | Prints the coding audience's due page from `~/.fieldjay/coding.db` (folder 0700, file 0600); an unadopted agent-made reminder only as id, reason, cue, "agent-made, not adopted"; no `task_scope` and no close command; nothing due prints nothing; any error prints one stderr line and exits 2 | sonnet | 0.85 |
| F-51.6a | `adopt` and `unadopt` in the engine (P10; added 2026-11-13; unadopt added 2026-11-19, owner decision 1 (b)) | An `untrusted` adopt or unadopt is stored and refused; a trusted one is accepted from `dormant` or `fired` and changes no projection row; `intention_adopted` reads from the log whether the latest accepted adopt or unadopt is an adopt; the rebuild replays both; an adopted reminder ranks with the trusted ones | opus | 0.82 |
| F-51.6b | The owner's close commands (P10; added 2026-11-13; unadopt added 2026-11-19, memo D-064) | `fieldjay-coding ack|cancel|rearm|adopt|unadopt <id>` refuses unless input and output are terminals, shows the reminder (whether it is adopted, and its text with control characters escaped), needs the whole id typed again, and stores one `verified` request; no flag; `due` shows an adopted agent-made reminder's text and withholds it again after `unadopt` | opus | 0.80 |
| F-60 | Fold the dotted capital I (memo O-031 part A; added 2026-11-11) | `İSTANBUL` is stored and matched as `istanbul` and `İT` is refused as `it`; one function folds cue words and event pieces, checked over every letter and digit; no stored word changes | sonnet | 0.90 |
| F-61 | Compose to NFC before the split (memo O-031 part B; added 2026-11-11) | `cafe` + U+0301 matches `café` at create and at fire; NFC, not NFKC; 19 precomposed nukta letters are refused as cue words | sonnet | 0.85 |
| F-63 | Pin nine review test gaps (tests only; added 2026-11-12) | Refused due reads on a writable file, a 64-letter İ word, the repeat of every refusal kind, an old refused trusted ack and the 7-day window, untrusted requests on a dormant word reminder, re-arm and cancel with a request time not in UTC form, an empty-log rebuild, a rebuild that fails mid-replay or inside a caller's transaction, and accent-separated text through the rebuild each have a test that fails when its guard breaks | sonnet | 0.93 |

F-47 and F-50 also need F-53 (append sequence, P00). F-51 belongs to P10 in the PRD set. On 2026-11-13 the R-7 senior review split F-51 into steps F-51.0 to F-51.9, and the owner answered its questions (memo D-060). The F-51 row above and §11 were rewritten by the R-7 write-up (F-51.0). Two engine steps wait for nothing and have tickets in [`steps.md`](steps.md): F-51.1 (`open_shared`) is done, and F-51.2 (the 8192-byte body limit) is done (the owner chose every consumer's events on 2026-11-13). Both are built. Eleven more have tickets (2026-11-13). F-51.3 (the redactor) is done, F-51.8a (the stored forms) is done, and F-51.10 (trusted first on the due page) is done; none waits for another step. F-51.4 (`fieldjay-coding due`) is done (PR #259); F-51.6a (`adopt` and `unadopt` in the engine) is done (PR #312; the owner answered its three decisions on 2026-11-19: undo (b), rank (a), `observed` may adopt (a)); F-51.6b (the close commands, `unadopt` included) is done (PR #<F-51.6b>). F-51.5 (the session-start hook, installed by the owner and checked live per client), F-51.7 (the sandbox recipe and its check script), and F-51.9 (the model's create path) have tickets: F-51.5 is ready once F-51.4 is installed, and its canary stage can run now; F-51.7 is merged, live run pending; F-51.9 is ready once F-51.1, F-51.4, F-51.6a, F-51.6b, and F-51.8b merge, the owner decides after the F-51.7 trial whether the sandbox stays on, and the date is 2026-11-20 or later (the 7-day cooldown of its crates). F-51.8b (the recorder) is ready once F-51.4 and F-51.6b have merged and the owner has given the go on `serde_json`; F-51.8c is the owner's hook install after it.

The Light Harness sidecar (D3) stays blocked by R-4. Intentions do not require it: F-44..F-50 are library code with offline tests.

## 11. Coding-agent surface (proposed; R-7 answered 2026-11-13)

Only F-51.4 (`fieldjay-coding due`) is built; the rest of this section is not. This section replaces the three-line plan of 2026-11-07, which gave the agent a local tool to "create, list, acknowledge, and cancel". The answer to R-7 ([`research.md`](research.md)) and the owner's decisions of 2026-11-13 (memo decision D-060) changed it. Names of programs, commands, and files below are proposed.

**Surface.**

- A session-start command hook runs a FAUNA command-line program once. The program reads the coding audience's due reminders and prints them into the session. No model is involved in showing them. On any error it prints nothing into the session, writes one line on stderr, and exits 2, which Claude Code shows to the user only; a session-start hook cannot block, so the session goes on (fail open; F-51.4).
- Due items are printed at session start only. They are not printed again on every prompt.
- The model's tool can **create** and **list** reminders, and read one. It has no acknowledge, cancel, or re-arm. Every call the model makes is stored as `untrusted`, so §8 refuses a close from it even if one were sent. Its list and its read-in-full follow the same withholding as the hook (see *Agent-made reminder text* below): an unadopted agent-made reminder comes back as its id, its cue words, and "agent-made, not adopted", and its text only after `adopt`. F-51.4 and F-51.9 each name an FR-24 test that fails when that check is removed.
- The owner closes reminders from a terminal command: acknowledge, cancel, re-arm, adopt, and unadopt. The command is labelled `verified`. It is refused unless it runs on a real terminal (input and output are both a TTY) and the owner types the reminder's whole id again after seeing it (the engine has no short id; F-51.6b). No flag sets a trust label.
- The hook never prints a close command next to a due item. It prints the id and the fact "Only the owner closes a reminder, from a terminal outside this session." (F-51.4), so the command is not placed in the model's context.

n8n analogy: the model can add a Wait node and look at the list of waiting ones. Only you, at your own keyboard, can delete one or mark it done.

**What this costs the owner.** "Ack the dentist reminder" in chat no longer works; every close means switching to a terminal. The agent cannot clean up its own notes. A due item is shown at every session start until the owner closes it.

**Labels.** The binary or the hook that writes an event fixes its label. No argument, environment variable, or text can choose one.

| Origin | Label | Why |
|---|---|---|
| A call the model makes, through any tool | `untrusted` | The adapter cannot tell a real request from one written by injected text. |
| Tool output event | `untrusted` | Decided 2026-11-09 (§12 E). |
| Typed prompt | `untrusted`, **not final** | Claude Code's prompt hook also fires for scheduled tasks, `/loop`, a background subagent's report, and a message from another session, and its documented input has no field that says which (vendor hooks page, read live 2026-11-13). Lookup R-7a looks for such a field. If it finds one, typed prompts alone may become `observed`; that is the owner's decision then. |
| Scheduled task, `/loop`, subagent report, message from another session, a hook-written first message | `untrusted` | None is typed by the owner. |
| The owner's terminal command (ack, cancel, re-arm, adopt) | `verified` | The only channel the model does not drive in normal use. See the honest limit below. |

Reading the due list writes nothing, so it has no label. Each item shows its own `created_trust` and its trigger's trust (§7).

**Honest limit.** Without Claude Code's sandbox, a hijacked or over-eager model can run the owner's terminal command through its own shell. The terminal check and the retyped id are then a speed bump, not a boundary. *(Measured in F-51.6b, 2026-11-13 and 2026-11-25:)* an agent with no terminal stored a `verified` adopt and a `verified` unadopt, one shell line each, by running the command under `script` and feeding the id with a delay. Lower still, one `sqlite3` UPDATE on the coding file makes the hook print agent text, so until the sandbox is on, FR-24 at the hook and every `verified` or adopted row are unproven. The sandbox is the real control only when set up fully, and not on its own: a sandboxed command can write the working directory by default, the Edit and Write tools run outside the sandbox and follow permission rules instead, and in auto mode a classifier model, not the owner, can approve an unsandboxed retry; with no working sandbox, commands run unsandboxed unless `failIfUnavailable` is set (vendor sandboxing page, read live 2026-11-13). It needs strict mode (`allowUnsandboxedCommands: false`, `failIfUnavailable: true`), a `denyWrite` for the FAUNA folder, and Edit and Write deny rules for it. With those, the model's shell cannot write the FAUNA file. The owner trials the sandbox in a throwaway project first; no setting is changed yet (D-060). With the sandbox on, the model's shell also cannot create a reminder, so create would move to a local MCP server (F-51.9, not decided).

**Agent-made reminder text (FR-24).** A reminder the model made is text an agent wrote for a later agent, and it may have been written under injected text. FR-24 says a displayed trust flag is not enough. So the hook shows an agent-made (`untrusted`-created) reminder as its id, its cue words, and the words "agent-made, not adopted", and nothing else. The full text is shown only after the owner runs `adopt` for that id from a terminal. After `unadopt` for that id it is withheld again (F-51.6b). An adoption is an `intention.adopt` request with a recorded outcome, read from the log and never written into the projection (F-51.6a).

**Files.** One SQLite file per audience, in a FAUNA folder in the owner's home directory, outside iCloud. The Light Harness sidecar ([`light-harness-integration.md`](light-harness-integration.md) §8, still blocked by R-4) is the only writer of the Light Harness file. The coding adapter opens the coding file directly, with no sidecar and no socket. Both run the same Rust engine, so ADR-013's one runtime holds. A new engine call opens a shared file with write-ahead logging and an explicit busy timeout; the existing `open` stays as it is. Cost: subject erasure and backups must reach every audience file, so P08 must list them.

**What is stored from a session (decided 2026-11-13, D-060).**

- Redaction runs before anything is stored (PRD FR-23). Formats on the redaction rule list are not stored. When redaction cannot run, no body text is stored: the event keeps only a marker and its reason. Secrets in other forms may be stored, and personal data in a typed prompt (names, email addresses) is not redacted at all. FAUNA does not promise otherwise.
- An event body is at most 8192 bytes, counted after redaction. The engine refuses a longer one.
- **Tool output** is stored as a word set: the words of the redacted text, case-folded as in §5, de-duplicated, and sorted. FAUNA does not store raw tool output. **A typed prompt** is stored as redacted text.
- The recorder skips FAUNA's own tools and any shell command that runs the FAUNA program. Otherwise a reminder's text, echoed back in a tool result, would be an ordinary event and could fire that same reminder (§5 condition 1 covers only `intention.` events).
- Commands are never read out of prompt text.

**Flag on the word-set rule.** The review gave this rule a confidence of 0.55. The owner decided it, so it is written as decided, with two conditions:

1. Before F-51.8 builds on it, a property test must show that the stored word set cues exactly the reminders the redacted text would cue: the split-and-fold of the stored form equals the split-and-fold of the redacted text. *(F-51.8a, done)* The property test is in F-51.8a. Writing it found 12 inputs where the rule as worded is false, with the four marks it tried; a check over every combining mark found 21, all Greek (a Greek capital with tonos, varia, or oxia before U+0345, or a capital with prosgegrammeni before U+0300, U+0301, U+0340, or U+0341: the folded form composes into another word); such a word is stored as written, and the property then holds over generated texts and every letter and digit.
2. To revisit:
   - The rule exists because PRD §0 says "no session-transcript store". Typed prompts are still stored as text, which is close to one.
   - A word set cannot show a person why a reminder fired, beyond the words.
   - Sorting hides order, not content: a secret that is one unbroken run of letters and digits survives as one word. Redaction must run first, and the word set is not a secret control.
   - A word set over 8192 bytes has to drop words, so a cue can be missed. The ticket must say which words are dropped and how the event records it. *(F-51.8a, done; the trace is F-51.8b's)* Words no reminder can match (common words, contraction pieces, words over 64 characters) are dropped first, then the rest is kept in sorted order while it fits; the event's trace records `words`, `unmatchable_dropped`, and `dropped`.

**Proposed steps.** F-51 is split as below. The ids are proposed sub-numbers; the planner allocates the final ids, and each step still needs a full ticket in [`steps.md`](steps.md). P10 requires a senior review of every PR ([`prd/index.md`](prd/index.md)). "Owner's go" means a go beyond D-060.

| Step (proposed id) | What it does | Waits for | Model | Senior review | Owner's go |
|---|---|---|---|---|---|
| F-51.0 | Write the R-7 answer into the documents (this change) | D-060 (given) | Opus 5.5 | required; Grok second opinion not yet approved | given by D-060 for the content |
| F-51.1 | A second open call for a shared file: write-ahead logging set on every open (a no-op once the file is in WAL mode; see the F-51.1 ticket), explicit busy timeout; `open` untouched | nothing | Sonnet 5.5 | required | no |
| F-51.2 | The engine refuses an event body over 8192 bytes and stores nothing | nothing (the number is decided) | Sonnet 5.5 | required: it changes the shape of the log for every consumer | no |
| F-51.3 | The redactor: one pure function in the engine crate, called by the adapter | nothing: the go on `regex` was given 2026-11-13, and each format was looked up live that day (ticket F-51.3) | Opus 5.5 | required; Grok second opinion if approved | given 2026-11-13 |
| F-51.4 | The command-line program's `due` command: prints due items under the rules above (an unadopted agent-made reminder only as id, cue words, "agent-made, not adopted"; an FR-24 test fails when that check is removed), never a close command, fails open | F-51.0, F-51.1 | Sonnet 5.5 | required | no |
| F-51.5 | The owner installs the session-start hook and checks it live in every client the owner uses | F-51.4 (the canary stage waits for nothing) | Sonnet 5.5 assists; the owner applies | required, light (P10: every PR): the reviewer reads the recorded per-client results | given 2026-11-13 for this hook |
| F-51.6a | `adopt` and `unadopt` in the engine: `intention.adopt` and `intention.unadopt` request kinds (trust rule of §8, no projection change), `intention_adopted` read from the log (the latest accepted adopt or unadopt), both replayed by the rebuild; an adopted reminder ranks with trusted ones | F-51.10; owner decisions (undo; rank; may `observed` adopt), answered 2026-11-19: (b), (a), (a) | Opus 5.5 | required; Grok second opinion if approved | no (the decisions were answered 2026-11-19) |
| F-51.6b | The owner's close commands `ack`, `cancel`, `rearm`, `adopt`, `unadopt` (`unadopt` added 2026-11-19, memo D-064): `verified`, refused unless input and output are terminals, whole id typed again, text shown escaped; `due` shows adopted text and withholds it again after `unadopt` | F-51.0, F-51.4, F-51.6a | Opus 5.5 | required; Grok second opinion if approved | no |
| F-51.7 | Sandbox recipe (acceptance: strict mode (`allowUnsandboxedCommands: false`, `failIfUnavailable: true`), a `denyWrite` and a `denyRead` for the FAUNA folder, and Edit, Write, and Read deny rules for it) and a check script that expects a sandboxed write to the FAUNA file to fail; tested in a real session | F-51.4 | Opus 5.5 designs, Sonnet 5.5 writes the script | required: it is the boundary | **yes** (the owner turns the sandbox on after the trial) |
| R-7a | Lookup, no PR: find a hook field that tells a typed prompt apart | nothing | Sonnet 5.5 | not required: facts only | **yes** (a temporary logging hook in the owner's settings) |
| F-51.8 | The event recorder for prompts and tool output, in three parts: F-51.8a the stored forms (word set, cut) with the word-set property test; F-51.8b the recorder (skip FAUNA's own calls, redact, word set or cut, label); F-51.8c the owner's hooks | F-51.8a: nothing. F-51.8b: F-51.0, F-51.1, F-51.2, F-51.3, F-51.3b (owner, 2026-11-16), F-51.4, F-51.6b, F-51.8a, the owner's go on `serde_json`. F-51.8c: F-51.8b, F-51.5. R-7a changes only a later label step | 8a Sonnet 5.5; 8b Opus 5.5; 8c the owner applies | required; Grok second opinion if approved | 8b **yes** (`serde_json`); 8c given 2026-11-13 (hooks) |
| F-51.9 | The model's create, list, and get path: a shell command if the sandbox is off; a local MCP server with create, list, and get only if it is on. Either way, list and get return an unadopted agent-made reminder only as id, cue words, "agent-made, not adopted", and an FR-24 test fails when that check is removed | F-51.1, F-51.4, F-51.6a, F-51.6b, F-51.8b, and the owner's sandbox decision after the F-51.7 trial | Opus 5.5 (it fixes a trust label at the channel) | required | **yes** for MCP (given 2026-11-13; `rmcp` 3.10.0 and `tokio` 1.53.3 behind an off-by-default feature; 77 lock entries after F-51.8b; built on or after 2026-11-20, the 7-day cooldown) |

F-51.1, F-51.2, F-51.3, F-51.8a, F-51.10, and R-7a do not depend on each other. Then F-51.4; then F-51.5, F-51.6a, and F-51.7; then F-51.6b; then F-51.8b; then F-51.8c; then F-51.9 (F-51.6b replaces `fieldjay-coding.rs` whole, so it merges before F-51.8b and F-51.9, which re-apply their edits to its version). F-51.10 changes the due page's order (§7): trusted items first; it waits for no step here. F-51.6a, after it, ranks an adopted reminder with the trusted ones. A closer the owner answers inside the agent's own window is not part of F-51.

**Adopt (F-51.6a):** an `intention.adopt` request through the same path as ack, cancel, and re-arm, refused when `untrusted`, accepted from `dormant` or `fired`, changing no projection row; `intention_adopted` reads it from the log, so the rebuild cannot change it. An accepted `intention.unadopt` takes the adoption back until a later adopt (owner decision 1 (b), 2026-11-19). F-51.4 runs before it and treats every `untrusted`-created reminder as not adopted; F-51.6b makes `due` show adopted text. F-51.9's list and get read `intention_adopted` as `due` does: an agent-made reminder's text appears there only after the owner adopts it.

**Still the owner's to decide:** the Grok second opinion on F-51 if it is billed; the `serde_json` dependency (F-51.8b, not yet given); turning the sandbox on after the trial, and at user or managed level (F-51.7 decision 1); and the typed-prompt label after R-7a. Answered on 2026-11-19: F-51.6a's three decisions (undo: yes, with `intention.unadopt`; an adopted reminder ranks as trusted: yes; `observed` may adopt: yes), and `unadopt <id>` joins F-51.6b's commands. Given on 2026-11-13: the `regex` and MCP dependencies, and the hooks of R-7a, F-51.5, and F-51.8c (each is still applied by the owner, with its ticket's backup and rollback).

## 12. Mechanism check (R-8, 2026-11-09)

Evidence: [`mechanisms/prospective-memory.md`](mechanisms/prospective-memory.md). In plain terms, the brain has two ways to remember to do something. The cheap way: the cue in front of you pulls the intention up, and nothing is spent until then. The expensive way: you keep checking, and pay on every step. v1 uses the cheap way. The changes below keep it cheap and close the gaps the research found.

**Accepted refinements (inside ADR-015, no owner decision needed):**

1. **Word index.** F-47 keeps a lookup table from each focal word to the intentions waiting on it. Matching an event touches only the words in that event, so cost grows with firings, not with how many reminders are held. Test: per-event match time and tokens handed to the consumer stay flat as active reminders grow from 10 to 10,000.
2. **Never put the waiting list in the prompt.** Consumers inject only due items (FR-63), never the list of dormant ones. That list would be the expensive "keep checking" mode, paid in tokens every turn.
3. **Commission-error suite.** People often redo finished or cancelled intentions when the old cue returns. Software must not. Each case must produce zero fires:
   - replay the exact triggering event after acknowledgement;
   - the same after cancel;
   - a cue dated at or after the expiry of an unfired reminder, and any cue after its ack *(F-49)*;
   - rebuild from the log and compare *(F-50)*;
   - a cancel and a matching event in both orders give exactly one outcome, the one the log order implies.
4. **Fire record keeps the trigger's trust.** The intention stores `fired_by_event_id` and that event's `source_trust`, so a consumer can see "fired by untrusted text". *(F-47, owner, memo O-028 Q4)* The intention stores only `fired_by_event_id`. The trigger's `source_trust` is read from that event in the log, which never changes (P00 rule 1); no column is added. Erasing a trigger event (P08) would lose that trust, so P08 must decide what a fired reminder shows then.
5. **Known limit, measured.** Matching is literal after lowercasing, so "Invoices" does not match "invoice", and paraphrases never match. F-47 ships a fixed set of inflected and paraphrased events per test reminder and publishes the miss rate. It also ships a lure set (the word in another sense, after "don't", inside quoted text) and publishes the false-alarm rate. Neither rate is a pass/fail gate in v1. *(F-47, owner, memo O-028 Q1)* Both sets ship in F-59, a tests-only step right after F-47, not in F-47. *(F-59)* The rates are published in P01 §7.
6. **Time cues.** F-48 adds `next_due_at(principal_id, audience, after)`, the earliest pending `due_at` or `expires_at` strictly after `after`, so a host can set one timer instead of polling. The host passes as `after` the same time it passed as `now` to the due-list read this follows, reading its clock once; a time at or before it is already due and is on that page. A later `after` would skip a reminder due in between; an earlier one is safe *(owner, 2026-11-11, P01 §10 D3)*. If a caller passes a `now` earlier than before, nothing fires twice and no acknowledgement is undone. A time-due item may be hidden until the clock catches up again; callers should pass non-decreasing time.
7. **Consumer idempotency.** A consumer that acts on a reminder uses `intention_id` as the idempotency key for that action, so "act, crash, see it again" does not act twice. Reads stay write-free; FAUNA does not count presentations.

**Decided by Abhishek on 2026-11-09 (ADR-015 addendum):**

- **A. Early fire from untrusted text → trusted re-arm.** Any matching event may fire a reminder. The fire record keeps the trigger's trust (refinement 4). A `verified` or `observed` origin may re-arm a fired reminder (§8). No real cue is missed.
- **B. Duplicates and a cap → refuse duplicates and cap.** A create is a duplicate when another intention of the same principal and audience has the same cue (the same normalised word set with the same `task_scope`, or the same `due_at`) and the same text after trimming and lowercasing, and that intention is still active (`dormant` or `fired`) or was acknowledged or cancelled within the last 7 days of the new request's `occurred_at`. A duplicate is refused and names the existing `intention_id`. A create that would take the principal and audience above 200 active intentions is refused. Both numbers are adjustable configuration; the defaults are policy, not biology. *(F-55, planner 2026-11-10:)* the word set matches in any order; the text matches after Rust's `str::trim` and `to_lowercase`; `expires_at` is not part of the match; when several intentions match, the lowest `intention_id` is named. In v1 both numbers are constants in the engine. A setting comes when a consumer needs another number, and because outcomes are recorded (ADR-016), changing it later cannot rewrite history. *(F-49:)* the 7 days run from the `occurred_at` of the accepted ack or cancel of the same principal and audience; a reminder closed at or before the new request's `occurred_at` minus 7 days no longer blocks. When either time is not in the form `YYYY-MM-DDTHH:MM:SSZ`, or no such ack or cancel is in the log, it still blocks. A re-arm, or a refused ack or cancel, never starts the window. *(Owner, 2026-11-12, option (i), F-49 choice 14 (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks):)* an acknowledged or cancelled intention with no `fired_by_event_id` whose `expires_at` has passed does not block its renewal, as a dormant one does not (D-056). *(Decision D-056, owner 2026-11-10; built in F-58:)* a `dormant` intention whose `expires_at` is at or before the new request's `occurred_at` has expired without its cue (§5). It is left out of the duplicate match, so it no longer blocks its renewal, and it still counts toward the cap until acknowledged. *(F-58, planner:)* the request's `occurred_at` is used only when it is in the form `YYYY-MM-DDTHH:MM:SSZ`, and in any other form nothing is left out; a `fired` intention past its `expires_at` fired before it expired, so it still blocks.
- **C. Very common words → refuse.** A focal word on the fixed common-word list makes the request malformed (§5). The list source must be cited in F-52 and must carry a licence compatible with Apache-2.0.
- **D. Expired without its cue → surface once until acknowledged** (asked after P01 was drafted). The owner asked for the brain's own handling. People keep an unfinished commitment surfacing until they close it, and never-performed intentions are the hardest to switch off; evidence in the dossier's D6 addendum. So an expired, unfired word intention is shown once in the due list, flagged `expired_unfired`, until a trusted ack; a cue dated at or after its expiry never revives it, and after the ack no cue does (§5; decision D-057 Q3; F-49); it is never deleted. This satisfies the "expired" state in FR-27 without a write on read.
- **E. Coding-agent events → typed prompts and tool output** (direction for P10 and R-7). Both may cue word reminders. Tool output is text the agent merely read, so it is labelled `untrusted`; it may fire a reminder early, which a trusted re-arm undoes (A). Open under R-7: tool output can contain secrets, and PRD §0 rules out storing credentials, so the adapter must not log raw tool output unguarded; and a size limit per event. *(R-7 answered 2026-11-13, memo decision D-060)* Tool output is redacted and then stored as a word set, never raw; a typed prompt is stored as redacted text and is labelled `untrusted` until lookup R-7a; the limit is 8192 bytes per event. The model cannot make the trusted re-arm in A: in the coding audience the owner makes it from a terminal (§11). *(F-51.2)* The limit is 8192 bytes of `body` per event; the engine refuses a longer one and never cuts it.
