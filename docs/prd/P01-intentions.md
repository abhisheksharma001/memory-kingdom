---
id: P01
title: Intentions
status: draft
depends_on: [P00]
blocks: [P10]
serves: [Success-1, FR-27, FR-28, FR-29, FR-30, FR-63]
mechanism: ../mechanisms/prospective-memory.md
research: [R-7, R-8]
confidence: 0.80
updated: 2026-11-13
---

# P01 — Intentions (reminders)

Umbrella: [`../../PRD.md`](../../PRD.md) Success 1, FR-27..30, FR-63. Decisions: [ADR-015 and its 2026-11-09 addendum](../../DECISIONS.md#adr-015--intentions-v1). Full specification: [`../intentions-v1.md`](../intentions-v1.md); this PRD is its short form and does not repeat its detail. Builds on [P00](P00-foundation.md).

## 1. Goal

An agent can leave a reminder for its future self, cued by words in a later event or by a time, and FAUNA hands it back as one notification that stays visible until a trusted acknowledgement, and never as an action (Success 1).

## 2. Mechanism logic

From [`../mechanisms/prospective-memory.md`](../mechanisms/prospective-memory.md):

- **Spontaneous retrieval.** The cue in front of you pulls the intention up, and nothing is spent until then. FAUNA copies the logic: a word index matched in code, so cost grows with firings, not with how many reminders are held. Putting the waiting list into a prompt every turn would be the costly "keep checking" mode, paid in tokens.
- **Explicit deactivation.** People redo finished or cancelled intentions when the old cue returns (commission errors). Fading is not enough, so FAUNA uses explicit states that the matcher checks, and the software target is zero repeats.
- **Unfinished commitments keep surfacing.** People tend to resume interrupted tasks, and an unfulfilled goal keeps intruding until it is closed with a plan. A reminder whose chance passed is therefore shown once as "expired without its cue" until it is acknowledged, never dropped silently and never revived by a late cue (one dated at or after its expiry, or any cue after the ack; spec §5; a cue dated before the expiry still fires it until a trusted ack, decision D-057 Q3) (dossier D6 addendum; medium confidence, our reading).
- **Known blind spot.** The brain also catches cues that are not literally present (paraphrases), at a monitoring cost. v1 does not. It measures the miss rate instead.

No number from a human or animal study is used. The 7-day window and the cap of 200 are owner policy.

## 3. Rules

1. **Requests are source events** with the reserved kinds `intention.create`, `intention.ack`, `intention.cancel`, and `intention.rearm`. The `intention_id` is the create request's `event_id`. A repeated request returns `AlreadyStored` and changes nothing (spec §6); a repeated create that policy refused returns that refusal again (F-55). A repeated ack, cancel, or re-arm returns its first answer (`AlreadyStored`, or the same refusal) only when it is this pair's request of the same kind and the same `source_trust`; an `event_id` held by anything else makes it malformed *(F-49)*. A create returns `AlreadyStored` only when its `event_id` already holds the same pair's `intention.create`; an id held by anything else is malformed. Only the intention calls may write `intention.` kinds (F-52).
2. **One cue per intention.** Either 1–5 focal words, all of which must appear as whole words, lowercased, none on the common-word list; or a `due_at` time. `expires_at` and `task_scope` apply to word cues only (spec §5).
3. **What can cue a word intention:** a later event (by `seq`, P00 rule 2) of the same principal and audience, not of an `intention.` kind, of the same task when `task_scope` is set, while the intention is dormant and before its `expires_at` (spec §5).
4. **Fire once.** The first cueing event fires the intention inside the same transaction as that event's append. The fire record keeps that event's id and its trust (spec §12, refinement 4).
5. **Due until acknowledged.** The due list returns fired intentions and time-cued intentions whose `due_at` is at or before the caller's `now`, on every call, until an accepted ack. Reading writes nothing (spec §7).
6. **Trust.** Anyone may create. Ack, cancel, and re-arm need a `verified` or `observed` origin; an `untrusted` one is stored and refused. Re-arm works only from `fired`, and only events after the re-arm can fire the intention again. A request about another pair's intention is refused without revealing whether it exists (spec §8). A refused request is stored with its reason (`untrusted`, `not_found`, `closed`, `not_due`, or `not_fired`); a repeat of a request with the same trust returns its first answer, and one with another trust is malformed *(F-49)*.
7. **Create-time guards.** A common focal word makes the request malformed, and so does an empty or over-256-byte `task_scope` (F-52); the list also holds 25 contraction pieces such as `s` and `t` (F-56). A duplicate of an intention that is active or finished within 7 days is refused and names the existing one. A create above 200 active intentions per principal and audience is refused. The duplicate check runs first, and both refusals are stored (F-55 and F-49). The 7 days run from the `occurred_at` of the accepted ack or cancel of the same principal and audience; one closed at or before the new request's `occurred_at` minus 7 days no longer blocks, and when either time is not in the form `YYYY-MM-DDTHH:MM:SSZ` it still blocks. An acknowledged or cancelled reminder with no `fired_by_event_id` whose `expires_at` has passed does not block, as for a dormant one *(owner, 2026-11-12, option (i) (narrowed to reminders with no `fired_by_event_id`; one that has a `fired_by_event_id` still blocks))*. A dormant reminder already past its `expires_at` at the new request's `occurred_at` is not a duplicate, but it still counts toward the cap (decision D-056; F-58) (spec §12 B and C).
8. **Outcomes are recorded.** Every intention request gets an outcome row (accepted or refused, with the reason) at ingest. Rebuild replays these and never re-applies the window, the cap, or the word list (P00 rule 8).
9. **The waiting list never enters a prompt.** Consumers inject only due items, under the budget (FR-63).
10. **Expiry.** A dormant word intention past its `expires_at` (by the caller's `now`) is expired without its cue. It appears once in the due list, flagged `expired_unfired`, until an accepted ack, and keeps its slot under the cap until then. It no longer blocks a new create of the same reminder (decision D-056; F-58). Nothing is written when it expires; an event dated at or after its `expires_at` never fires it, and after an accepted ack no event does (decision D-057 Q3; F-49) (spec §5, decision D1).

## 4. Data

| Table | Kind | Written from |
|---|---|---|
| `intention_spec` | append-only, keyed by `event_id` | the create request's cue (F-46) |
| `intention_ref` | append-only, keyed by `event_id` | the target of an ack, cancel, or re-arm (F-49) |
| `intention_outcome` | append-only, keyed by `event_id` | the engine's decision on each request (F-55, then F-49) |
| `intention` | projection | create, fire, ack, cancel, and re-arm (F-46..F-49) |
| `intention_word` | projection index: word to `intention_id` | dormant word intentions (F-47) |

Stored states: `dormant`, `fired`, `acked`, `cancelled`. Column lists are in the tickets and spec §6 and §9.

## 5. API

Rust library calls. The adapters in P10 wrap them for Light Harness ([`../light-harness-integration.md`](../light-harness-integration.md) §4) and the coding agent.

- `intend(conn, event, cue) -> Created | AlreadyStored | Refused(Duplicate { existing } | OverCap)`, or `Invalid` or `CommonWord` with nothing stored. A repeat of a refused create returns the same `Refused` (F-55).
- `get_intention(conn, principal_id, audience, intention_id) -> Option<IntentionRecord>`: the full text. Another pair's id gives `None`.
- `list_due_intentions(conn, principal_id, audience, now, max_items, preview_bytes) -> DuePage { items, left_out }`. Defaults: 5 items, 200 bytes each. Order: oldest due first, then `intention_id`. The due time is `due_at`, the `expires_at` of an expired word reminder, or the `occurred_at` of the event that fired it; a fired reminder whose trigger is not in the log, or is stored under another pair, comes first *(F-62)*. A `now` that is not a real UTC time returns `Invalid`. The defaults are the constants `DUE_DEFAULT_MAX_ITEMS` and `DUE_DEFAULT_PREVIEW_BYTES`. *(F-48, planner)*
- `next_due_at(conn, principal_id, audience, after) -> Option<time>`: the earliest pending `due_at` or `expires_at` strictly after `after`, so a host can set one timer instead of polling. The host passes as `after` the same time it passed as `now` to the due-list read this follows, reading its clock once; a time at or before it is on that page. A later `after` would skip a reminder due in between; an earlier one is safe. A bad `after` returns `Invalid`. *(owner, 2026-11-11, D3)*
- `ack_intention`, `cancel_intention`, `rearm_intention(conn, event, intention_id) -> RequestReport`: `Accepted`, `AlreadyStored`, or `Refused(RequestRefusal)` with `Untrusted`, `NotFound`, `Closed`, `NotDue`, or `NotFired`; a wrong kind, a body over 4096 bytes, or a taken `event_id` (a repeat with another trust included) is `Invalid` with nothing stored. Neither carries a lease, approval, action, executor, or command *(F-49)*.
- `rebuild_intentions(conn) -> Result<(), RebuildError>`: empties `intention` and `intention_word` and replays the log in `seq` order in one transaction, applying each recorded outcome and running the word match for every other event; `Unreplayable { event_id, reason }` names the first row it cannot replay, and nothing is changed *(F-50)*.
- Word matching runs inside `append_source_event` (F-47).

A due item carries the id, why it is due (`fired`, `time_due`, or `expired_unfired`), the preview and `truncated` flag, the cue, `fired_by_event_id` and that event's trust, the create request's `occurred_at` and trust, and the pair and `task_scope`. It has no lease, approval, action, executor, or command field (FR-30, contract case 9). It has no `expires_at`. *(F-48, planner)*

## 6. Acceptance (EARS)

- WHEN a later event of the same pair contains every focal word of a dormant intention THEN FAUNA SHALL fire it once AND record that event's id and trust AND the due list SHALL return it on every call until an accepted ack.
- WHEN the caller's `now` is at or after a time intention's `due_at` THEN the due list SHALL return it; WHEN a later call passes an earlier `now` THEN no ack SHALL be undone and nothing SHALL fire twice.
- WHEN any case of the commission suite runs THEN FAUNA SHALL produce zero fires: the triggering event replayed after an ack; the same after a cancel; a cue dated at or after the expiry of an unfired reminder, and any cue after its ack; a rebuild compared with the live table; a cancel and a matching event in both orders, each giving the single outcome its log order implies; the same create sent again after the completion of a reminder that still has a `fired_by_event_id` (it fired and was not re-armed), or of a time reminder that came due, refused as a duplicate (a word reminder with no `fired_by_event_id` that expired and was then acknowledged or cancelled is not a completion, F-49 choice 14).
- WHEN the caller's `now` is at or after a dormant word intention's `expires_at` THEN the due list SHALL return it flagged `expired_unfired` until an accepted ack AND an event whose `occurred_at` is at or after `expires_at` SHALL NOT fire it.
- WHEN an `untrusted` request acks, cancels, or re-arms THEN it SHALL be stored AND return `Refused` AND leave the intention unchanged.
- WHEN a read, ack, cancel, or re-arm names another pair's intention THEN the result SHALL be the same as for an id that does not exist.
- WHEN a create's own `event_id` is already held by anything but the same pair's `intention.create` THEN `intend` SHALL return `Invalid` naming `event_id` AND store nothing. (Amended 2026-11-09: a create cannot answer a taken id like a free one, because a free id is stored; adapters use unguessable ids instead, spec §6.)
- WHEN more items are due than `max_items` THEN the page SHALL hold `max_items` items, each preview at most `preview_bytes` and cut at a character boundary, AND `left_out` SHALL count the rest; WHEN nothing is due THEN the page SHALL be empty.
- WHEN the active intentions of one pair grow from 10 to 10,000 THEN the rows the matcher reads per event SHALL stay flat.
- WHEN `rebuild_intentions` runs after a scripted sequence THEN it SHALL reproduce the live rows.

## 7. Proof test and falsifier

Each rule runs against a simpler rival, as [`../mechanisms/README.md`](../mechanisms/README.md) rule 6 requires.

| FAUNA rule | Rival baseline | Measure | Pass |
|---|---|---|---|
| Word index | Scan every active intention on each event | Rows read per event at 10, 100, 1,000, and 10,000 active | Index flat; scan grows with holdings |
| Due list under a budget | Put every active reminder in the prompt each turn | Bytes handed to the agent at 10, 100, and 1,000 active | At most `max_items` × `preview_bytes` of reminder text, whatever the count |
| Explicit states | Fire on every match | The commission suite | Zero fires in every case |
| All focal words must appear | Any one focal word fires | Miss rate on an inflected and paraphrased set; false-alarm rate on a lure set | Both rates published for both rules |

Exact-cue fixtures must deliver 100%; the umbrella gate asks at least 95% for events and 99% for times (PRD §9 gate 3). Matching is deterministic, so anything below 100% on exact cues is a bug.

**Published (F-59, PR #68).** Exact cues: 5 of 5 fired under both rules. Miss set, 9 events a reader would expect to fire: "all words" fired on 0 (miss rate 9/9) and "any one word" on 2 (7/9). Lure set, 9 events that should not fire: "all words" fired on 6 (false-alarm rate 6/9) and "any one word" on 9 (9/9). The falsifier below is not met: "any one word" misses less but raises more false alarms, so the all-words rule stays. That outcome is built in, because "any one word" fires on every event "all words" fires on; the sets measure the size of the gap, not its direction. Each lure that "all words" fires holds all the reminder's words, used in another sense, after "don't", or inside quotes, which literal matching cannot tell apart. Two of the nine misses are memo O-031's Unicode cases (`İ`, and an accent written as a separate mark). The sets are the tests `exact_cues_fire_under_both_rules`, `miss_set_rates_for_both_rules`, and `lure_set_rates_for_both_rules` in `engine/src/lib.rs`.

**Published (F-48, PR #70).** Due list under a budget: with 10, 100, and 200 reminders due (200 is the most one pair may hold), the list hands a consumer 1,000 bytes of reminder text each time (5 items of at most 200 bytes), where putting every reminder in would hand over 3,000, 30,000, and 60,000 bytes (300-byte reminders). The count left out is reported. The test is `due_list_bytes_stay_within_the_budget_as_holdings_grow` in `engine/src/lib.rs`; the "1,000 active" in the table above is above the cap of 200, so the test stops there. The 1,000 bytes count the `preview` only. An item's `words` and `task_scope` reach the consumer too; they are bounded by the create limits (5 words of at most 64 letters or digits each, and a `task_scope` of at most 256 bytes), not by the page budget *(F-62, issue #75)*.

**Published (F-49, PR #96).** Explicit states against the commission suite: replaying the trigger after an ack, the same after a cancel, a cue after an unfired expiry (also one dated before the expiry and delivered after the ack), a cancel and a cue in both orders, and the same create sent again within 7 days of the completion of a reminder that still has a `fired_by_event_id` (it fired and was not re-armed), or of a time reminder that came due, all gave zero fires; the duplicate was refused and named. The rebuild case is F-50. The tests are the five `commission_` tests in `engine/src/lib.rs`.

**Published (F-50, PR #112).** The rebuild case of the commission suite: after a scripted sequence (a fire then an ack, a fire then a cancel, a fire, a re-arm, and a later fire, a dormant reminder, a refused untrusted cancel, a refused duplicate, a refused create over the cap, an expired unfired reminder, a reminder cancelled while dormant, a cue dated before its reminder's create, three pairs on the same words, and a create text and three request bodies, an ack's, a refused cancel's, and a refused re-arm's, that hold a dormant reminder's words), `rebuild_intentions` gave every column of every `intention` and `intention_word` row the live run kept, and zero fires the live run did not make. The tests are the four `rebuild_` tests in `engine/src/lib.rs`.

**Updated (F-60, PR #85).** The miss set's dotted capital `İ` case (memo O-031) now fires under both rules: "all words" fires on 1 of the 9 (miss rate 8/9) and "any one word" on 3 (6/9). The exact and lure sets are unchanged. The case's expected values changed in the PR's own `test-change` commit. The one O-031 case left is the accent typed as a separate mark (F-61).

**Updated (F-61, PR #122).** The miss set's decomposed accent case (memo O-031) now fires under both rules: "all words" fires on 2 of the 9 (miss rate 7/9) and "any one word" on 4 (5/9). The exact and lure sets are unchanged. Both O-031 cases are now fixed; the misses left are inflections and paraphrases, which literal matching does not cover by design.

**Falsifier.** If "any one word" shows no more false alarms than "all words" on the lure set and fewer misses, the all-words rule is dropped. If real consumer events, once P10 feeds them, show misses or false alarms that users notice, ADR-015's revisit trigger fires, and a semantic channel (ADR-006) is considered; that needs a money approval first.

Wall-clock time is reported but does not gate, because it is noisy in tests. Rows read is exact.

## 8. Out of scope

Push delivery and webhooks; semantic or embedding cues and any model call; recurring reminders; editing (cancel and create again); sharing across audiences; erasure of intentions (P08); counting how often an item was shown; Unicode normalisation beyond NFC and folding (F-60, F-61): no NFKC, so full-width letters stay as they are, and no full case folding, so `straße` does not match `STRASSE`; the coding-agent adapter and its hook (P10, F-51, R-7); the Light Harness sidecar (P10, R-4).

## 9. Slices

In build order, except F-60 and F-61 (memo O-031, added 2026-11-11): they sit after F-50 in the table; F-60 and F-61 are done. F-46, F-54, F-52, F-55, F-56, F-57, F-58, F-47, F-59, F-48, F-62, F-60, F-49, F-50, F-61, and F-63 are done; each later one is filled when the one before it merges. On 2026-11-09 the test-only F-54 was added (memo O-008), and the planned F-52 was split along P00 rule 7: malformed creates (F-52) and stored refusals (F-55). On 2026-11-10 F-56 was added from memo O-014, where the owner chose to refuse the contraction pieces. Later that day, after F-56 merged, F-57 was added from memo O-016 (test gaps the F-55 senior review found) and F-58 from memo O-019 (the owner's decision D-056 on expired reminders). F-53 (P00) is built after F-58 and before F-47. Also on 2026-11-10 the owner moved the miss and lure sets out of F-47 into F-59, a tests-only step right after it (memo O-028 Q1). On 2026-11-11, after F-48 merged, F-62 was added before F-49 for the F-48 senior review's findings (issues #71 to #75; the owner said "do it" for #72), and both tickets were filled. On 2026-11-12, after F-61 merged, F-63 was added: tests only, for nine test gaps the F-49, F-50, F-60, F-61, and F-62 reviews left open (issues #81, #86, #97, #100, #101, #107, #118, #119, #128); #98 (a production change) and #87 (a locked-test edit) wait for steps of their own, and #99 is already covered by F-50's scripted test.

| Id | Slice | Needs | State | Model | Senior review |
|---|---|---|---|---|---|
| F-46 | Create an intention and read it back, scoped to its pair | F-45 | done, PR #53 (`c282988`), ticket in [`../steps.md`](../steps.md#f-46--create-an-intention-and-read-it-back) | Sonnet 5.5, high effort | Opus 5.5: the first read with a scope rule, and the ticket's confidence is 0.80 |
| F-54 | Pin the eight create checks F-46 left untested (tests only) | F-46 | done, ticket in [`../steps.md`](../steps.md#f-54--pin-the-eight-create-checks-f-46-left-untested) | Sonnet 5.5, high effort | not required: no production line changes, and each test is proved by its own break |
| F-52 | Malformed creates store nothing: common words, `task_scope`, a taken `event_id`, reserved kinds | F-54 | done, ticket in [`../steps.md`](../steps.md#f-52--malformed-creates-store-nothing) | Sonnet 5.5, high effort | Opus 5.5: it changes what the write path accepts, and it brings in the common-word list under a licence |
| F-55 | Duplicate and cap refusals are stored with their outcome; the `intention_outcome` table | F-52 | done, ticket in [`../steps.md`](../steps.md#f-55--duplicate-and-cap-refusals-are-stored-with-their-outcome) | Sonnet 5.5, high effort | Opus 5.5: a new table, and refusals that must be stored |
| F-56 | Contraction pieces are common words | F-55 | done, ticket in [`../steps.md`](../steps.md#f-56--contraction-pieces-are-common-words) | Sonnet 5.5, high effort | not required: 25 more refused words through the existing path, and a test checks the list against all 50 Snowball contractions |
| F-57 | Pin five duplicate and cap test gaps F-55 left (tests only) | F-56 | done, ticket in [`../steps.md`](../steps.md#f-57--pin-five-duplicate-and-cap-test-gaps-f-55-left) | Sonnet 5.5, high effort | not required: no production line changes, and each test is proved by its own break |
| F-58 | An expired reminder no longer blocks its renewal | F-57 | done, ticket in [`../steps.md`](../steps.md#f-58--an-expired-reminder-no-longer-blocks-its-renewal) | Sonnet 5.5, high effort | Opus 5.5: it changes what the write path accepts |
| F-47 | Word cue, word index, fire once | F-56, F-53 | done, PR #66 (`4dbabeb`), ticket in [`../steps.md`](../steps.md#f-47--a-later-event-of-the-same-pair-fires-a-dormant-word-reminder-once) | Sonnet 5.5, high effort | Opus 5.5: a new table, every consumer append in one transaction, and the word lookup keeps pairs apart |
| F-59 | Miss and lure sets: publish the miss and false-alarm rates of "all words" and "any one word" (tests only) | F-47 | done, PR #68, ticket in [`../steps.md`](../steps.md#f-59--miss-and-lure-sets-for-the-word-matcher-tests-only) | Sonnet 5.5, high effort | the sets are a yardstick: Opus 5.5 reviewed them in the ticket; on the build PR, Grok 4.7 with the owner's go if it is billed, so the model that writes the rule does not alone write the test that judges it, else Opus 5.5 in a fresh session |
| F-48 | Due list under a budget, time cue, `next_due_at` | F-59 | done, PR #70, ticket in [`../steps.md`](../steps.md#f-48--the-due-list-the-time-cue-and-next_due_at) | Sonnet 5.5, high effort | Opus 5.5 in a fresh session: the first call that hands reminder text to a consumer, and it must keep pairs apart and write nothing (the planner raised it from "not required") |
| F-62 | Close the F-48 review: a pair guard on the due list's trigger join (#72), and tests for #71, #73, #74, plus the budget wording (#75) | F-48 | done, PR #80, ticket in [`../steps.md`](../steps.md#f-62--close-the-f-48-review-a-pair-guard-on-the-trigger-join-and-four-test-gaps) | Sonnet 5.5, high effort | Opus 5.5 in a fresh session: the guard decides whose trigger a due item may read |
| F-49 | Ack, cancel, and re-arm under the trust rule; commission suite; the 7-day half of the duplicate rule, which needs the acked and cancelled states | F-62, F-60 | done, PR #96, ticket in [`../steps.md`](../steps.md#f-49--ack-cancel-and-re-arm-under-the-trust-rule-the-commission-suite-and-the-7-day-duplicate-window) | Opus 5.5: it is the trust rule | Opus 5.5 in a fresh session, then Grok 4.7 with the owner's go if billed: the commission suite is this PRD's main proof |
| F-50 | Rebuild equals live | F-49, F-53 | done, PR #112, ticket in [`../steps.md`](../steps.md#f-50--rebuild-equals-live-replay-the-log-into-the-intention-projections) | Sonnet 5.5, high effort | required, done: fresh Opus 5.5 review of PR #112, approve with changes, 0 blocking (owner decision 1 = yes, 2026-11-12) |
| F-60 | Fold the dotted capital `İ` to `i`, at create and at fire, with no new dependency (memo O-031 part A; its `test-change` flips F-59's `İ` case) | F-48, F-59 | done, PR #85, ticket in [`../steps.md`](../steps.md#f-60--fold-the-dotted-capital-i-to-i-at-create-and-at-fire-memo-o-031-part-a) | Sonnet 5.5, high effort | Opus 5.5 in a fresh session: the `test-change` edits the miss set, which is a yardstick, and the write path accepts words it refused |
| F-61 | Compose text to NFC before the split, at create and at fire (memo O-031 part B; its `test-change` flips F-59's decomposed accent case) | F-60, the owner's go for the `unicode-normalization` dependency | done, PR #122, ticket in [`../steps.md`](../steps.md#f-61--compose-text-to-nfc-before-the-split-at-create-and-at-fire-memo-o-031-part-b) | Sonnet 5.5, high effort | Opus 5.5 in a fresh session: a new dependency, the stored form of 1,090 letters changes, and the miss set is a yardstick |
| F-63 | Pin nine test gaps the reviews left open (tests only; issues #81, #86, #97, #100, #101, #107, #118, #119, #128) | F-61 | done, PR #131, ticket in [`../steps.md`](../steps.md#f-63--pin-nine-test-gaps-the-reviews-left-open-tests-only) | Sonnet 5.5, high effort | not required: no production line changes, and each test is proved by its own break |

Who builds and who reviews, and why: [`index.md`](index.md#who-builds-and-who-reviews). F-51 (the coding-agent adapter) moved to P10. Short acceptance for each slice is in spec §10.

## 10. Open decisions

| Id | Decision | Answer |
|---|---|---|
| D1 | What happens to a word intention whose `expires_at` passes before it fires. | Decided 2026-11-09: shown once as expired without its cue until a trusted ack, following how people handle unfinished commitments (rule 10). |
| D2 | Which coding-agent text becomes events that can fire word reminders. | Decided 2026-11-09: typed prompts and tool output; tool output is `untrusted`. Built in P10. Open under R-7: keeping secrets in tool output out of the log (PRD §0 rules out credential storage), and a size limit per event. **Answered 2026-11-13 (R-7, memo decision D-060):** redaction runs before anything is stored; tool output is stored as a sorted, de-duplicated, case-folded word set, never raw, and a typed prompt as redacted text; an event body is at most 8192 bytes after redaction. A typed prompt is labelled `untrusted` until lookup R-7a. The model's calls are `untrusted`, so in the coding audience only the owner's terminal command can ack, cancel, or re-arm (a speed bump until the sandbox is set up; spec §11). Detail and the flag on the word-set rule: spec §11. |
| — | The common-word list: its source and an Apache-2.0-compatible licence, cited in F-52. | Looked up 2026-11-09 by the planner: the Snowball English stop list without its 50 contractions, 124 words, 3-clause BSD (ASF Category A). Source, checksum, and notice rule are in the F-52 ticket. On 2026-11-10 the owner added the 25 contraction pieces as FAUNA's own words (memo O-014; F-56), 149 in all. |
| D3 | What `next_due_at` returns once a pending time has passed. As first planned (§5, F-48 ticket choice 3) it took no clock, so it kept returning that past time until the reminder leaves `dormant`; until F-49's ack exists, a host timer set from it fires at once every time and cannot learn the next future time. The other form takes `now` (or `after`) and returns the earliest time after it, which changes §5 and spec §12 refinement 6. | Decided 2026-11-11 by the owner: `next_due_at(conn, principal_id, audience, after)` returns the earliest pending time strictly after `after` (the second form). §5 and spec §12 refinement 6 now say so; the F-48 ticket was rewritten for it (memo O-033). |
| D4 | A late cue can fire a word reminder the due list already showed as expired: the list judges expiry by the caller's `now`, but F-47 fires by the event's `occurred_at`, so an event delivered late with `occurred_at` before `expires_at` turns `ExpiredUnfired` into `Fired`. That conflicts with §2's "never revived by a late cue". | Decided 2026-11-12 by the owner ("go with the recommended fixes"; F-49 ticket choice 1): firing keeps the event's own `occurred_at` (decision D-057 Q3, spec §5), so 'late' in §2 means dated at or after the expiry; a trusted ack ends the reminder, and after it no cue of any date fires it. Built in F-49, PR #96. Found 2026-11-11 by the F-48 ticket review (memo O-032). |
| D5 | A page of 5 holds the oldest due items first, so an `untrusted` create with a very old `due_at`, or a flood up to the 200 cap, can fill every slot and push trusted reminders into `left_out`. `left_out` counts them, so nothing is hidden silently, but a consumer that reads one page may not see them. Options: order trusted first, reserve slots for trusted items, page by cursor, or rely on `left_out`. Also open: a combined call returning the page and `next_due_at` from one clock value. | Decided 2026-11-13 by the owner (memo decision D-060 item 5): trusted items come first on the page, and `untrusted`-created reminders get no separate cap. In the coding audience every reminder is created `untrusted`, so this changes nothing there until `adopt` (not designed; F-51.6) lets an adopted reminder count as trusted. Not built: the engine still orders oldest first, and the step that changes the order is not planned yet, so issue #76 stays open. The combined call is still open. Found 2026-11-11 by the F-48 senior review. F-48 shipped with the oldest-first order of §7. |
| D6 | The `DUE_SQL` join to the trigger event has no principal/audience check. Not reachable today, because F-47 fires only from same-pair events; it becomes reachable if P08 erasure lets another pair reuse an `event_id`. The one-line guard departs from the F-48 ticket's copy-exactly code. | Decided 2026-11-11 by the owner ("do it"): the join compares the trigger's principal and audience with the reminder's; a trigger of another pair counts as missing. Built in F-62, PR #80 (issue #72). |

Test gaps and wording from the F-48 senior review (approve with changes, no security major, PR #70) are tracked as issues, not slices: #71 (the read-only test asserts the exact `Invalid` errors and a `max_items = 0` case), #73 (an exhaustive `DueReason` match), #74 (a scoped waiting reminder in the nothing-due test), #75 (the 1,000-byte budget covers `preview` only; `words` and `task_scope` are bounded by create-time limits). All four are closed by F-62.
