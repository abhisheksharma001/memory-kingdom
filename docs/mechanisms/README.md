# Engine mechanism map

Status: proposed, 2026-11-09. Synthesis of the R-8, R-9, and R-10 dossiers in this folder. Each future PRD in [`../prd/index.md`](../prd/index.md) turns one row into requirements, and its owner decisions are made there.

**Every species has a verdict.** [`species-roster.md`](species-roster.md) lists each species or brain system named in the research, what it does best, and whether FAUNA uses it, plans it, keeps it off, or dropped it after a check. Identity and preferences (P12) has its R-10 dossier, [`identity.md`](identity.md) (proposed 2026-11-14; its proof test has not run).

**The rule we follow.** FAUNA copies the *logic* of a biological mechanism: what it computes and how it decides. It never simulates neurons (PRD §0). Biology proposes a rule. A test against a simpler baseline decides whether the rule stays. No timing constant or threshold is copied from an animal study; every number is fitted on FAUNA fixtures.

## Stage map

| Stage | Primary mechanism (where it was shown) | Secondary | FAUNA rule, short | Proof test, short | Dossier |
|---|---|---|---|---|---|
| **A. What to store** | Habituation with dishabituation: a harmless repeat fades, a shock resets it (sea slug to humans; 15-lab consensus review) | One-shot aversion that blames the novel cause first (taste aversion; chemotherapy patients) | Log every event. A repeat of the same event in the same scope adds a "seen N times" counter, not a new record. A verified bad outcome resets that scope's counters and writes a risk record at once. Familiar causes rank lower, never vanish. Repetition never raises confidence or trust. | One real incident in 480 heartbeats: at least 95% fewer duplicate records than storing everything, with the risk record and the novel cause inside one byte budget | [`write-gate-and-revision.md`](write-gate-and-revision.md) |
| **B. Revising facts** | Extinction is new learning bound to a context; the old memory stays (decades, many species). A mismatch is what opens a revision. | Track where each version came from; first-report confidence never changes | Only a sourced contradiction opens a revision; re-reading changes nothing. Same context: new version linked to the old. Other context: a sibling record, both valid where they apply. Unclear context: return both, flagged. **Rejected:** rewriting a memory when it is recalled (human evidence failed replication; breaks FR-7). | Changed fact across three contexts, against "last write wins": zero stale answers in context, zero lost warnings | [`write-gate-and-revision.md`](write-gate-and-revision.md) |
| **C. Keeping and consolidating** | Complementary learning systems: fast episodes, slow general knowledge, gated by "does it predict new cases?" (theory plus one mouse study) | Faster path for facts that fit a declared schema (one rat study, unreplicated; switchable) | An offline, repeatable job promotes a structured fact only when N trusted episodes from different sessions agree and it predicts the newest held-out episodes. Trust never rises. Episodes stay. v1 handles structured slots only. | 200 sessions: episode-level accuracy at half the tokens or less, fewer false generalisations than a majority vote, identical result on rerun | [`retention-and-forgetting.md`](retention-and-forgetting.md) |
| **D. Forgetting** | "How likely is this to be needed?": recency and frequency of real use, a power law with a rate per memory class (human memory statistics; fruit-fly forgetting pathways) | Freshness flag from scrub jays learning how fast *food spoils*; pruning rebuildable index entries under budget pressure, as in hibernation | Accessibility is computed at read time from verified uses and the caller's "now". Active, dormant, and erased are separate states; a dormant record still returns by id. "Stale, re-observe" is a flag, not decay and not invalidation. Budget pruning drops the least-needed derived entries, never pinned or well-linked ones, never source events. | The fresher record outranks the spoiled one in at least 85% of held-out pairs; every dormant record returns by id; erasure reaches dormant records | [`retention-and-forgetting.md`](retention-and-forgetting.md) |
| **E. Finding things cheaply** | Hippocampal index: small keys point to content stored elsewhere | "Do I know this?" quick check, then a real check; rare cues beat common ones (honestly the same idea as BM25 search ranking) | Reads return short keys under a byte budget; full text only by id. Previews show what makes a record different. No distinctive cue: "not covered". The top match must clearly lead or the answer is "not covered" or "ambiguous", never padding. | 500 records: at least 60% fewer memory tokens than returning the top 10 bodies, accuracy within 2 points, "not covered" recall at least 0.90 | [`retrieval-and-places.md`](retrieval-and-places.md) |
| **F. Places and routes** | Cognitive graph: places linked by verified actions, no coordinates (human VR studies) | A landmark is trusted as much as it has proved stable; a well-practised route becomes a habit (rat studies) | Edges come only from verified transitions; known edges can be chained, unseen ones never invented. A place match is "same", "ambiguous, re-observe", or "new version". A route verified N times is proposed in one step; any failure sends it back to search. Every answer is a proposal. | Local web app with cosmetic and structural changes: at least 30% fewer steps when nothing changed, no more wrong-place actions than no memory after a change | [`retrieval-and-places.md`](retrieval-and-places.md) |
| **G. Remembering to do things** | Spontaneous retrieval: the cue in front of you pulls the intention up (multiprocess framework) | Explicit "done" markers, because people redo finished tasks when the old cue returns | Word index, so cost grows with firings, not with how many reminders are held. The waiting list never goes into a prompt. A fired reminder stays due until a trusted acknowledgement. Finished or cancelled reminders never fire again. | Commission suite: zero repeat fires; flat cost per event from 10 to 10,000 reminders | [`prospective-memory.md`](prospective-memory.md) |
| **H. Erasure** | None. Brains do not delete verifiably. | Prior art: llm_wiki shows what goes wrong when only a reference is removed | Engineering and law (FR-25): rebuild shared records from the remaining sources, reach dormant records, and name backups on the receipt. | Contract case 10 plus "no text from the erased source survives in a shared record" | [`../prior-art/llm-wiki.md`](../prior-art/llm-wiki.md) row 7 |
| **I. Identity** | Recognition of former companions after gaps of up to 20.5 years (dolphins, one study); identity carried by the whistle apart from the caller's voice (dolphins, a separate study), and by several cues (sheep, fur seals, elephants); a second binding added without losing the first (chicks, ewes) | A changed marking on a known individual is flagged, then absorbed (paper wasps; analogy) | A random stable key per entity; names and other cues are aliases. Aliases are added, never replaced; the first is not privileged. A new or mismatched cue goes to a review queue and becomes an alias only through the confirmed write path (FR-3, FR-56). No automatic merge; a shared cue returns `ambiguous`. Silence never retires a key. **Rejected:** a first-label lock. | Synthetic 24-month fixture against one key per cue string: zero wrong merges, zero missed links, zero unconfirmed identity writes, zero cross-scope resolutions; if the same rules without the review queue do as well on recorded traces, ship them instead | [`identity.md`](identity.md) |

## Rules that cut across every stage

1. **Never overwrite.** Revisions add versions; forgetting changes access, not storage; only legal erasure deletes (stages B, D, H).
2. **Keep the fields apart.** Confidence, trust, salience, accessibility, freshness, and validity are separate fields. No one of them silently changes another (stages A, B, D).
3. **Repetition is not evidence.** Seeing something again never raises its confidence or trust (stage A).
4. **Pay per use, not per item held.** Lookups go through indexes; prompts get only what fired or matched, under a byte budget (stages E, G; PRD FR-63, FR-64).
5. **Hidden is not gone.** A dormant record still returns by id, and erasure must reach it (stage D).
6. **Every rule has a rival.** Each proof test runs FAUNA's rule against a simpler baseline and states what result would make us drop the rule.

## What the older research got wrong

The research waves were broad but not build-grade. The dossiers checked their claims and left 27 dated correction or qualification notes across five wave files instead of silently rewriting them. Examples: a dog-navigation claim cited a paper about dogs learning which floor they are on; a "~9× reliability gain" is about 6–9× less forgetting but only 1.7× more success; a famous 2010 "erase fear by recall" result failed a pre-registered replication; "deliberately imprecise" bee dances did not fit measured dances. Each dossier, not a wave, is now the source of truth for its stage.

## Evidence quality

Most dossier sources are cached index copies, marked as such with their dates. The planner re-checked one high-impact claim per dossier, three of them live: the 2012 commission-error rates (live), the misattributed dog paper (live), the 2010 replication failure (cached copies of both 2020 reports), and the ScrubJay-MEM ablation (live). The identity dossier (2026-11-14) is the exception: every source it uses was read live that day, in full text or abstract as its §6.1 marks.

## Open owner decisions, by PRD

These belong to the PRD for each stage, not to this map.

| PRD | Decision |
|---|---|
| Write gate | What counts as "the same event" for the habituation counter; the recovery interval per store |
| Facts and revision | Whether scoped sibling records are worth it, measured on real Light Harness and coding-agent traces first |
| Consolidation | Starting values for N, k, and p; who declares schemas |
| Forgetting | Decay rate and thresholds per class; what counts as a "use" |
| Retrieval | The pass bars (token saving, accuracy, "not covered" recall) |
| Places | Landmark-stability thresholds and the habit count N |
| Identity and preferences | The six choices in [`identity.md`](identity.md) §5; then which preference changes need confirmation |
| Adapters | R-7: coding-agent transport, file sharing, trust labels; keeping secrets in tool output out of the log; event size limit |
