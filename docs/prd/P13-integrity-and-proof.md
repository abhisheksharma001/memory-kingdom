---
id: P13
title: Integrity and proof
status: draft
depends_on: [P10]
blocks: []
serves: [Success-3, FR-6, FR-22, FR-23, FR-25, NFR-6, NFR-12]
mechanism: none
research: [R-6, R-12, R-13, R-14, R-15, R-16, R-17, R-18]
confidence: 0.65
updated: 2026-12-21
---

# P13 — Integrity and proof

Umbrella: [`../../PRD.md`](../../PRD.md) Success 3, FR-6, FR-22, FR-23, FR-25, NFR-6, NFR-12. Builds on [P00](P00-foundation.md), [P01](P01-intentions.md) and the coding-agent adapter in P10 (not written yet). The front matter lists P10 only, because P10 already depends on P00 and P01, and the check script would also need the `blocks` lines of P00 and P01 changed, which this PR does not touch. Owner decision D-17 adds the two direct arrows later. Index: [index.md](index.md). Working plan items it refines, and does not repeat: P-17 (schema stamp), P-19 (delete my data), P-20 (`doctor`) and P-21 (retention rule) in [`../plan-2026-12.md`](../plan-2026-12.md) section 3.

Status: **draft, docs only**. Nothing here is built. Every "today" line below was read from the code on `main` at `8bddd4e` on 2026-12-16. Facts that change over time (crate versions, advisories, standards) were read live on 2026-12-16 and carry their source.

## 1. Goal

When Fieldjay says it deleted something or that a part of it is healthy, a test and a check that can fail say so first (Success 3, NFR-12).

n8n analogy: today the delete command is a workflow whose last node prints "done" when the previous nodes returned without error. This PRD adds a final node that opens the output and looks.

| # | Feature | Priority | One line |
|---|---|---|---|
| 7 | Rule: no claim without a test | standing rule, applies from the day this PRD merges | Every public claim is backed by a canary-style or in-repo test that passed. |
| 1 | Self-scan after delete | first build | After `delete`, the program searches its own three files for the deleted text and exits 0 only if it finds none. |
| 2 | Linked deletion | second | Copies made from a deleted event are found, and (owner decision) blanked. |
| 3 | Expiry of recorded events | third; fold into P-21 | Old recorded events are deleted on request, never while a live reminder needs them. |
| 4 | `doctor` | fourth; refines P-20 | A read-only health check for the data file, hooks and the process holding the file. |
| 6 | Signed deletion receipt | fifth | A short signed text that says what was deleted and scanned, with no deleted text in it. |
| 5 | Blocking cue words | last; build only if users ask | A reminder that fires on `deploy` but not when `staging` is also present. |

Numbers are the owner's feature numbers; the table lists them in build priority. Step ids (IP-1, IP-2, ...) are in build order, section 9.

**Relation to P08 and P06 (owner decision D-1, section 10).** P08 "Erasure and receipts" and P06 "Forgetting and accessibility" overlap this PRD. Recommendation: P13 supplies P08's first slice. P08 later extends it and reuses its scan and receipt pieces for subject erasure (FR-25). P13's expiry rule becomes one store policy of P06 (FR-6). Until the owner decides, the P08 and P06 rows in [index.md](index.md) stay as they are.

## 2. Mechanism logic

There is no species mechanism, so `mechanism: none`, as in P00. The design rests on four engineering facts and one test method.

- **The deletion-canary method** (the public repo `abhisheksharma001/deletion-canary`, commit `c91b2e1`, read 2026-12-16). Plant two kinds of marker text: DEL (will be deleted) and KEEP (stays). Add a NONE marker that is never written. Delete. Then search every byte of every file, WAL and shm included. A run counts only if NONE is never found and KEEP is found before the delete. Its own README lists its limits: the tool-output channel stores a sorted lower-cased word set, so a search must use the stored body, not the original text; reminder text deletion is untested; free disk blocks, backups and transcripts are not scanned; only the prompt channel was tested; a reader that stays connected was not tested. Measured there on 2026-12-14: a normal delete is clean; with another connection holding a read, the text stayed in `coding.db` (2 copies) and the tool exited 1.
- **SQLite stores a long value in pieces.** A value too big for a page spills onto overflow pages. The first four bytes of each overflow page are the number of the next page, and the content follows (SQLite file format, https://www.sqlite.org/fileformat2.html, read live 2026-12-16). So a body longer than about one page is not one run of bytes in the file. A search for the whole body can miss it. The scan therefore searches short windows, not whole bodies.
- **Freed pages are not wiped by themselves.** The file format says SQLite avoids reading or writing freelist leaf pages to reduce disk I/O (same page, read live 2026-12-16), so without `secure_delete` a freed page keeps its old bytes. Today the program sets `PRAGMA secure_delete = ON` (`engine/src/delete.rs:122`) so deleted rows are zeroed, then runs `VACUUM` and `PRAGMA wal_checkpoint(TRUNCATE)` (`delete.rs:223-230`). Both can fail while another connection holds a read. Whether they worked is then a fact about bytes, which only a scan shows.
  **Correction (2026-12-21, from R-13 in [`../research.md`](../research.md)):** "so deleted rows are zeroed" is too strong, and "both can fail" is wrong for `VACUUM`. `secure_delete` zeroes the deleted cell and the pages freed, but stale copies of deleted rows can stay in the unused gap of b-tree leaf pages: in SQLite 3.54.1, `rebuildPage` (used when a page is rebalanced) clears nothing below its new content start. R-13 measured deleted text left in `coding.db` after a delete and a completed checkpoint with no `VACUUM`, in two runs (30 and 260 windows), and the senior review of IP-3 reproduced it separately (with Python's `sqlite3` module on SQLite 3.54.0). `VACUUM` removed it in every run, so `VACUUM` is load-bearing. Under a reader in WAL mode, `VACUUM` succeeds (it writes the rebuilt file into the log; `engine/src/delete.rs:593` pins this) and only the checkpoint fails, so the deleted text stays in the old pages of `coding.db` or in old log frames.
- **A hash of erased text is personal data.** R-12 ([`../research.md`](../research.md), line 253) records that a fingerprint of a short erased text can be guessed back, and that an unkeyed one counts as erasure residue (EDPB Guidelines 02/2025, as R-12 cites). So nothing in this PRD stores a hash of deleted text, and no receipt carries one. Hashes made for the scan live in memory for the length of one run and are treated like the text itself.

## 3. Rules

These hold for the whole PRD.

1. **No claim without a test (feature 7).** A sentence in the README, the repository description, a receipt, a post or a doc that says a thing works needs one of: a deletion-canary run, or a test in this repo. The test is named next to the claim. A claim with no passing test is removed or reworded, not left to be fixed later.
2. **No deleted text outside the program's memory.** Text and windows made from it are held in memory only. They are never written to a file, a log, the terminal, a temp file or a process argument (the process table shows arguments to every user on the machine). Residual risk that stays: memory, swap and crash dumps. The README and receipt say so.
3. **Output shows counts and file names only.** Never the bytes found, never context around them, never the deleted event ids.
4. **Every new check can fail, and shows it can.** A check has a positive control (it must find something that is there) and a negative control (it must not find something that is not).
5. **Exit 0 means "verified", or says why not.** Exit codes stay 0 and 1.
6. **Steps are one PR each, failing test first.** A step that deletes, signs, holds a key, or changes the shape of stored data gets a senior review (index rule). So does any step under confidence 0.85. Under 0.7 it is not built until its research flag is answered.
7. **A new crate needs the owner's go and the 7-day cooldown** (`../steps.md`, line 9836).
8. **Locked tests change only in a `test-change` commit** with a senior review (working standard, rule 14). The delete test pins the printed clean line (`engine/tests/fieldjay_coding_delete.rs:21`).

### Feature 1: Self-scan after delete

**Goal.** After `delete`, the program itself looks for the deleted text in `coding.db`, `coding.db-wal` and `coding.db-shm`, and its exit code depends on what it finds.

**Today.**
- `delete_recorded_events` (`engine/src/delete.rs:116-174`) takes `BEGIN IMMEDIATE` (:123), deletes the `intention_fire` rows and the events (:142-153), and replays the log (:158). It never reads the deleted text again.
- `scrub_file` (:223-230) runs `VACUUM`, then the checkpoint, and `clean()` (:203-205) is true when both completed: `vacuum_failed.is_none() && wal_emptied`.
- The terminal line is chosen from `clean()` (`engine/src/bin/fieldjay-coding/main.rs:555-562`, the clean line at :557), and the exit code is `Ok(scrub.clean())` (:634). No byte is read.
- So the README sentence "prints whether the text is gone from `coding.db`, `coding.db-wal` and `coding.db-shm`" (`README.md:46`) is stronger than the code: the program reports that compaction finished. The check of bytes happens only in tests (`hits()` at `engine/tests/fieldjay_coding_delete.rs:177`) and in the separate canary repo.
- A rerun with nothing left to delete (`main.rs:587-592`) only scrubs and prints the same clean line. It has no idea what an earlier failed run left behind.
- The tool-output body is a sorted, lower-cased word set (`engine/src/recorder.rs:60-132`), and the prompt body is the redacted, cut text. The scan must use these stored forms.
- **Since IP-5 (2026-12-21)** the bullets above describe the code before it: `delete_and_index` (`engine/src/delete.rs`) reads the deleted text into memory inside the transaction, and `fieldjay-coding delete` scans the three files and exits on the scan. The rerun with nothing left to delete is unchanged until IP-6.
- **Since IP-6 (2026-12-23)** `scrub_file_retrying` (`engine/src/delete.rs`) tries the scrub up to three times in all (`SCRUB_TRIES`, 250 ms apart) while another connection holds the file, keeping the windows in memory, and the scan runs once after the last try. A full disk or any other failure is not tried again, and a try after a `VACUUM` that completed runs only the checkpoint. The rerun with nothing left to delete prints the compaction line (or the scrub's failure line), then `scan: not run, deleted text is no longer known`, never the clean line, and exits 0 only when compaction completed (D-3, decided by the owner on 2026-12-23).

**How it works (proposed; updated 2026-12-21 from R-13, [`../research.md`](../research.md)).** The numbers below were measured on scratch files with fake text; IP-4 builds to them and does not need to look further.
1. Inside the same `BEGIN IMMEDIATE` transaction, before the `DELETE`, read the stored `body` of the events about to go, and their `trace_ids`, `session_id` and `task_id`. All of it is held in memory only (rule 2), until the scan ends.
2. Cut each stored text into 16-byte windows at a stride of 8 bytes, starting at byte 0, plus one more window that ends at the text's last byte. Leave out a window with fewer than 6 different byte values (it is counted as low-variety, not scanned). A text shorter than 16 bytes is "too short to scan": it is counted and reported, not scanned. This is the only minimum length, and it applies to metadata values too: a `session_id`, `task_id` or `trace_ids` value under 16 bytes (a short id or folder) is counted as too short and not scanned, like a body.
3. Index every window by a rolling hash (polynomial hash modulo 2^61 − 1, with a base drawn at random once per run from SQLite's `randomblob`, so no new crate). Keep the windows themselves in memory too, as (text number, offset) into the texts read in step 1, and confirm every hash hit byte for byte against the window, so a hash collision can never count as a find. Memory budget: about 16 bytes per window (hash, text number, offset) plus the deleted texts; R-13's untuned harness peaked at about 734 MB for 5 million windows (a whole 50 MB file), so IP-4 measures its own figure and states it.
4. After the `DELETE`, still inside the transaction, read every TEXT and BLOB value of every table, and `sqlite_master.sql`, roll the same hash over each value, and drop every deleted window found there (confirmed byte for byte). Do not build a set of every kept window. The drop applies to body windows and metadata windows alike: kept rows usually share the session id, the folder and the shape of the trace (R-13's subset run dropped 56 of 80 `session_id`, 60 of 60 `task_id` and 190 of 233 `trace_ids` windows), so without it nearly every partial delete would exit 1. The drop set is read inside the transaction; a row written after the commit and before the scan (a hook of a running session reusing the session id) can therefore cause a false "not clean". This is a known limitation, not handled: it fails safe (a false "not clean", never a false "clean"), `delete` is meant to run with no Claude Code session open (F-51.8f), and re-reading kept values after the commit would widen the drop set with rows the delete never saw. Count the dropped windows; a window that legitimately stays in the file cannot prove a leak, and the count is printed, so the claim is exactly as wide as it is.
5. After `VACUUM` and the checkpoint, read `coding.db`, `coding.db-wal` and `coding.db-shm` in chunks that overlap by 15 bytes (window − 1), slide the hash, and count confirmed finds. Count, never copy. File reads must not drop SQLite's locks: a `close()` of any descriptor on these files while a SQLite connection is open in the same process cancels that process's POSIX locks (sqlite.org/howtocorrupt.html, §2.2), and closing the last connection checkpoints and deletes `-wal` and `-shm` (sqlite.org/wal.html). So open the three files while the connection is still open, read them, and close those descriptors only after the connection has been dropped; or read them from a child process.
6. Run two controls in the same pass. Positive: the 16-byte header text `SQLite format 3\0` (exactly one window) is found in `coding.db`, and a window of a kept body, if one exists, is found. Negative: a 16-byte window of random bytes that was never written is not found. The runtime positive control works only on `coding.db`: after a clean run `-wal` is 0 bytes and `-shm` holds no text, so reading those two files is proven only by IP-4's planted-window test.
7. Print per file: size, windows found. Print: windows made, low-variety, dropped, too-short texts, control results. Print metadata finds (`trace_ids`, `session_id`, `task_id` windows) on their own "row leftovers" line, never mixed into the deleted-text count. Exit 0 only when compaction completed, zero body windows and zero metadata windows were found, and both controls held. A metadata find also exits 1: a leftover session id or trace of a deleted row is still residue of that row. Otherwise exit 1 and say which part failed. A scan with no window to search for still exits 0 when those parts held, without the clean line (step 8).
8. The text of the clean line stays as it is (the pinned test). A scan line is added under it. The clean line is not printed when the scan did not run or did not pass. Nor is it printed when the scan had nothing of the deleted text to search for (owner decision D-093, 2026-12-21): when every deleted body is under 16 bytes, low-variety or dropped because a kept row holds it, no window of a body is live, so a pass would not have looked for the deleted text. Live `trace_ids`, `session_id` or `task_id` windows do not change this: they are still searched, and a find still exits 1, but they alone never earn the clean line. The command then prints that the scan had nothing of the deleted text to search for, and exits 0 if compaction completed and the controls held. The scan library still passes such a verdict (IP-4's test pins it); the rule lives in the delete command. The rerun path with nothing left to delete (`engine/src/bin/fieldjay-coding/main.rs:587-592`) has no deleted texts to make windows from, so it prints "not run" for the scan and no clean line (built in IP-6).
9. `VACUUM` is load-bearing. `secure_delete` zeroes a deleted cell and freed pages, but R-13 measured deleted text left in the unused gap of leaf pages after a delete with no `VACUUM` (section 2 correction). A failed `VACUUM` therefore stays a failure even if the scan finds nothing.

**What "safe" means here.**

| Where the text or windows are | Safe? |
|---|---|
| In memory during one run | yes, with the residual risk of swap and crash dumps |
| Overwritten (best effort) before the run ends | yes, limited: the compiler and the allocator may keep copies; owner decision D-4 |
| In a file, temp file, log or the receipt | no |
| In a command line (`grep -a needle`, `strings`) | no: any user on the machine can read the process table. Tests may do this with fake text; the program must not. |
| Printed to the terminal | no: scrollback, shell history and `script` logs keep it |
| As an unkeyed hash on disk | no (R-12) |

[RESEARCH R-13] the algorithm, window length, stride, the minimum text length, and whether metadata windows are worth it. [RESEARCH R-13] also decides what the overflow-page behaviour does to windows on a scratch copy with bodies of 1, 4, 8 and 8192 bytes. **Answered 2026-12-20 in [`../research.md`](../research.md) R-13** (steps 1 to 9 above): overflow splits cost about two windows per page edge and never hid a body, because every spilled body keeps a piece of at least about 455 bytes on its first page when its `event_id` is short.

### Feature 2: Linked deletion

**Goal.** A copy made from a deleted event is found and, if the owner allows it, blanked, so deleting the source also deletes what was derived from it.

**Today.** There is no link at all from a reminder to a recorded event. The table below lists every place where text or cue words live, and what `delete recorded` does to each.

| Location | Holds | After `delete recorded` today |
|---|---|---|
| `source_event.body`, `trace_ids`, `session_id`, `task_id` of kinds `coding.prompt` and `coding.tool_output` (`engine/src/lib.rs:206-220`; kinds at `delete.rs:15`) | recorded text and metadata | deleted |
| `intention_fire` (`lib.rs:269-273`) | a fire: event id and intention id | deleted with its event |
| `intention.state`, `fired_by_event_id` | pointer to the firing event | reset by the replay (`delete.rs:158`); an acked reminder stays acked (test at `delete.rs:435-442`) |
| `source_event.body` of `intention.create` | the reminder text | kept |
| `intention.text` (`lib.rs:240`) | projection copy of that body | kept |
| `intention_spec.words`, `intention.words`, `intention_word.word`, `intention_words_given.words` (`lib.rs:221-268`) | cue words, at most 5 words | kept |
| bodies of `intention.ack`, `.cancel`, `.rearm`, `.adopt`, `.unadopt` | the owner's free note | kept |
| body of `fact.record`; `fact.subject`, `fact.value`, `fact_spec.subject`, `fact_cue.word` (added 2026-12-23 by IP-7) | the fact's value, subject and subject words | kept; delete does not rebuild the fact tables. In the coding audience no command writes a fact (`fieldjay-file` refuses that file), but the tables are in every file and the library can write them |
| `intention.task_scope`, `intention_spec.task_scope` (added by IP-7) | a copy of a task id (session metadata); the MCP `create` stores none | kept |
| `source_event.event_id`, `occurred_at`, `recorded_at`, `contract_version`, `kind`, `principal_id`, `audience`, `source_trust` (added by IP-7) | ids, times and labels | deleted with the row for recorded events of the principal and audience the delete names, kept for every other row |
| `intention_outcome`, `intention_ref`; the other columns of the reminder and fact tables; `sqlite_sequence` (added by IP-7) | ids, times, fixed words, a counter; no written text | kept, or worked out again by the replay |

Why no link exists: the MCP `create` stores `session_id: ""`, `task_id: ""`, `trace_ids: ""` and `expires_at: None` (`engine/src/bin/fieldjay-coding/mcp.rs:163-164`, :172-174). The model's create call carries no recorded-event id, and no recorded event is named anywhere in the create. In the coding audience every reminder is created `untrusted` (`mcp.rs:42`): there is no path where the owner writes reminder text. Adoption (`intention.adopt`) changes how the reminder is shown, not who wrote it (`../intentions-v1.md` section 11).

So the first slice cannot follow a link. It finds copies by content: windows from feature 1 are compared with the reminder or fact text. This is the same set as the "dropped because also kept" count of step 4 above, now named per reminder.

**How it works (proposed).**
1. After the delete, list each kept reminder whose text holds at least one window of the deleted text. Print the id, the state, and whether it was created `untrusted` and whether it is adopted. Never print its text. List each kept fact whose subject or value holds one too, by id and state, never its subject or value (owner decision, 2026-12-23). **Built by IP-8** (`engine/src/delete.rs` `kept_copies`, `engine/src/scan.rs` `holds_body_window`): a reminder counts by every text of its own rows (create body, `intention.text`, cue words in all four places, the two `task_scope` copies, and the bodies of the requests that name it), a fact by its subject, value and subject words; only windows of a deleted body count, not session, folder or trace windows; only reminders and facts of the principal and audience the delete names are listed, and a request note counts only when the request is of the reminder's own pair. Windows start every 8 bytes, so only a verbatim copy of 23 bytes or more of the stored text (a tool result is stored as its word set) is sure to hold one; a copy of 16 to 22 bytes off the grid, a reworded copy or a low-variety one can be missed, and the line printed when none is found says so. The list changes neither the exit code nor the clean line.
2. A registry test lists every table with a text column in `sqlite_master`, and for each says: holds derived text yes or no, which column links it to its source, and what delete does to it. A new table without an entry fails the test. This makes "a future derived copy must carry a link and a cascade test" a rule the build enforces. **Built by IP-7** (`engine/src/registry.rs`, test-only). The build enforces that a new table or text column is registered with a delete behaviour, and that a table holding written text names a link (`source_event`, the source itself, aside); a second test runs a real delete on a scratch file and fails when a column does not do what its entry says. A new entry needs a value in that file, but it is one file and one delete of every recorded event, not a proof for every case.
3. Optional, later, behind owner decisions: blank the text of reminders found in step 1, in the same transaction, to a fixed marker, in both the create body and the `intention.text` projection. Keep the id and the cue words. A rebuild then agrees, because the replay re-reads the create body (`lib.rs:2129`, :2296).
4. Optional, later, behind P-17 and R-17: store a real link (a new append-only table `derived_from(derived_id, source_event_id)`), filled when the adapter can supply the source id.

**Policy by who wrote the text.**

| Reminder | Default in step 1 | In step 3 (if allowed) |
|---|---|---|
| Model-written (created `untrusted`), not adopted | listed | the owner is asked per reminder; default no |
| Model-written, adopted | listed | the owner is asked per reminder; default no |
| Owner-written (created `verified` or `observed`) | listed | never changed automatically |

Today the last row cannot occur in the coding audience. It is written down so the rule exists before the path does.

Step 3 changes a row of the log. P00 rule 1 says nothing updates a row except legal erasure (P08) and the owner's delete of recorded prompts and tool results. Step 3 needs a third exception, "owner-confirmed redaction of a linked reminder". That is an owner decision (D-6). It also depends on P-17, because it changes what a stored row means.

### Feature 3: Expiry of recorded events

**Goal.** Recorded events do not pile up forever, and an event a live reminder still needs is never taken.

**Today.**
- `delete recorded` removes all, `delete <event-id>` removes one. There is no age rule (`main.rs:527-548`).
- The owner decided on 2026-12-04 (Q2 of F-51.13, `../steps.md`, line 22048-22082) that recorded events are kept and that a rule waits for 30 days of `growth` numbers. Plan item P-21 holds that (`../plan-2026-12.md`, line 201), waiting on P-14 (built: `growth`, F-51.13) and 30 days.
- A figure of "36 MB an hour" for growth was given to the author of this PRD. **It is not in any repo document or in the project memo (searched on 2026-12-16): unverified.** The only bound in the code is 8192 bytes per body (`lib.rs:401`); 36 MB an hour would be about 4,400 events an hour at that cap, so it is possible only if most events are near it. The way to find the real number is to run `fieldjay-coding growth` twice, an hour apart (R-18).
- Model-made word reminders never expire: `expires_at: None` (`mcp.rs:163`). They hold one of the 200 cap slots until they are closed (P01 rules 7 and 10).
- Deleting an event that fired a reminder still `fired` (open, not yet acked) puts that reminder back to `dormant` (`delete.rs:158`, rule 4 in its doc comment). It then disappears from the due list. An old event is therefore not always safe to delete.
- **Since IP-12 (2026-12-23)** the first bullet above describes the code before it: `fieldjay-coding delete recorded --older-than <days>` deletes the coding pair's recorded events stored (`recorded_at`) more than `<days>` days ago, against one clock read through SQLite before the confirmation, so the count shown and the delete use the same limit. It keeps every event that has a fire row of a reminder still `fired`, so that reminder stays due, and prints how many it kept. `<days>` is one whole number from 1 to 36500 in digits, with no default (D-9); anything else is refused before the file is opened. The rest is feature 1's path (`engine/src/delete.rs` `delete_older_and_index`).

**How it works (proposed).**
1. `delete recorded --older-than <days>` uses the same path as feature 1 and feature 6: delete, replay, compact, scan, receipt. "Older" is `recorded_at`, with the clock read once through SQLite. The number of days is typed; there is no default.
2. Events that fired a reminder still in `fired` state are skipped, and their count is printed. Events that fired a reminder already acked or cancelled can go (the delete test pins that the closed state stays).
3. "Dormant reminders go quiet": a dormant word reminder needs no old events at all, because the matcher runs only when a new event is appended and rebuild replays recorded fires (P01 rule 4, F-64). What keeps a model reminder from going quiet is `expires_at: None`. Option (not for this PRD to decide alone): the MCP `create` sets a default `expires_at`. Then P01 rule 10 applies: after the date it never fires, and it is shown once as `expired_unfired` until the owner acks it.
4. Fold into P-21: this PRD does not add a second retention item. IP-11 to IP-14 are the tickets under P-21. P06 later makes the rule a store policy (FR-6).

### Feature 4: `doctor`

**Goal.** One read-only command that says whether the install is healthy, and names what is wrong.

**Today.** `doctor` is not built. The design already exists in [`../launch/service-design.md`](../launch/service-design.md) section 4.6 (line 264) and slice row 5 (line 643): print ok or not ok for the program, the data file and its permissions, the three hooks, the MCP server, the file's layout number and local timings. Plan item P-20 builds that. **This PRD adds checks to it and does not rebuild it.** The layout number waits on P-17 (no stamp exists: `lib.rs:203-276` uses `CREATE TABLE IF NOT EXISTS` only).

**Added checks (proposed).**
1. Database integrity: `PRAGMA quick_check`, and `integrity_check` when asked.
2. Leftover `coding.db-wal` and `coding.db-shm` files, and their sizes. These are looked at before the database is opened, because a read-only open can make empty ones (measured in F-51.13, `../steps.md`).
3. Permissions: the `.fieldjay` folder in the owner's home folder 0700, the data file 0600, the key file (feature 6) 0600.
4. Hook setup: reads the owner's Claude Code settings file, read-only, and says which of the three hooks (session start `due`, prompt `event prompt`, tool `event tool`) and the MCP server are present.
5. Who holds the file open: names the program with the file open (R-14). It cannot say whether that program is mid-read.
6. The last delete: whether the newest receipt printed by `delete` was clean. Only if the owner saved it (feature 6); otherwise it says "not known".

It writes nothing, sends nothing over the network, and prints no body, id or reminder text. The known failure it should explain: `delete` exits 1 when another connection holds a read (`engine/tests/fieldjay_coding_delete.rs:277-314`).

### Feature 5: Blocking cue words

**Goal.** A reminder keyed to `deploy` does not fire when the text also holds `staging`.

**Today.** The matcher fires when every focal word appears as a whole word ([`../intentions-v1.md`](../intentions-v1.md) section 5: split, fold, compose to NFC, common-word refusal). A word that should stop a fire cannot be expressed. P01 section 7 publishes the cost: on the lure set of 9, "all words" false-alarms on 6 (F-59). **This is not the same as plan item P-39's "blocked cue words"**: P-39 lets the owner refuse some words as cue words. Feature 5 is a word that cancels one reminder's fire.

**How it works (proposed, if users ask).** The create may carry 1 to 3 block words. Common words are refused as block words, as they are for cue words. The matcher fires only when all focal words appear and no block word appears. Because a rebuild replays recorded fires and matches no text (F-64), a suppressed match needs no stored row for the rebuild to agree. Whether to store one so `explain` can say "did not fire because of `staging`" is a ticket question.

**Why last.** It changes the stored shape of a create (a new column or table, so P-17 first), the matcher (so P-40, text-rule versions, first), and who can silence what. A model-written reminder could hold block words that make it never fire; that only quiets the model's own reminder, so it is stricter-only in P-39's sense, but it is still a new way for the owner to miss one. Build only on a trigger: two owners ask for it, or the owner's 14-day use report (PRD gate 2, `../../PRD.md`, line 121) shows false alarms of this kind.

### Feature 6: Signed deletion receipt

**Goal.** After `delete`, the terminal prints a short text and its signature, so the owner can later check that the text was not changed and that this install signed it.

**Today.** The program prints a plain-text receipt on the terminal and stores nothing. The owner chose that on 2026-12-06 (memo D-088, as `log.md` records for F-51.8f). The README says so: "It does not store a signed or tamper-evident receipt" (`README.md:53`). FR-25 asks for a tamper-evident receipt for legal erasure; that belongs to P08. FR-23 asks that any receipt text state the limit that a secret in a form not on the redaction list may persist.

**Since IP-19 (2026-12-23)** every delete that reaches the file prints, last, a fixed-format receipt block (`../../engine/src/receipt.rs`), unsigned and stored nowhere: from `fieldjay-coding delete receipt v1` to `end of delete receipt v1`, `\n` after every line, printable ASCII only, no empty line and no trailing space, so the block is fixed bytes that a later signature could cover; which bytes IP-20 signs, and where its signature line goes, is open (section 9, IP-20 row). It holds the item 1 fields, with the key line `key: unsigned` (no key exists), the time as `time (run start)` (the run's one clock read, before anything is deleted), and the file layout number is the file's own `PRAGMA user_version` next to `SCHEMA_VERSION` (P-17's stamp exists since F-66). The rerun with nothing left prints one too, with the scan "not run" and the result "not verified". When the scan cannot read the files, the block still counts the windows made (review round 1); only the files and the controls are "not scanned" and "not run". A wrong answer prints no block, and neither does an error that ends the run with one standard-error line and exit 1: before the delete (nothing was deleted), or in the scrub after the delete committed, for example a checkpoint that returns an error rather than "busy" (the rows are then deleted and no block is printed). The sentence quoted above is now "The receipt block is not signed, and the command does not store it" in the README's limits. Owner decision of 2026-12-23: the block comes last, so seven locked assertions were loosened in a `test-change` commit to check the old output exactly up to the block.

**How it works (proposed).**
1. The receipt is a fixed-format text, printed after the scan (feature 1). Content: format version; a random id (SQLite `randomblob`); the time (one clock read through SQLite); counts of events deleted per kind; per file the size and windows found; windows made, dropped and too-short counts; the control results; compaction result; the program version and the file layout number (P-17); the FR-23 limit line; the "cannot reach" lines already printed (`main.rs:552`); the public key id.
2. It never contains deleted text, a deleted event id, or any hash of deleted text.
3. The signed bytes are the text above the signature line, with a fixed domain tag first, `\n` line ends and no trailing spaces, so a verifier needs no parser.
4. Signature scheme, from live research on 2026-12-16 (section 9): **Ed25519 through `ed25519-dalek` 3.0.0**, with `curve25519-dalek` at 5.1.0 or later in the lock file.
5. The private key is a file next to the data file, in the `.fieldjay` folder, mode 0600, made on first use, outside `coding.db`. It is not in the database, so deleting data does not delete it and a database backup does not carry it. The macOS Keychain is a later option (R-15).
6. `fieldjay-coding verify-receipt <file>` checks a saved receipt offline with the public key printed in it, and says whether that key is the one this install holds.
7. The owner saves the receipt if he wants it. The program stores no receipt (D-088). A chain of receipts needs a stored last hash, so it is left out of v1.

**What a signature proves, in plain words.** Someone who holds the key signed this text and the text has not changed since. It does not prove the deletion happened. A program running as the same user, such as a model with a shell, can read the key file and sign anything until the sandbox is on (P10's "honest limit", `../intentions-v1.md` section 11). So the receipt is tamper evidence against accidents and edits, not proof to a third party.

### Feature 7: Rule: no claim without a test

**Goal.** What the project says about itself matches what a test has shown.

**Today (found 2026-12-16).**
- `README.md:46` says the command "prints whether the text is gone" from the three files and "exits 0 only if it is". The code reports whether compaction finished (feature 1, Today).
- The repository description, read live on 2026-12-16 with `gh`, says it "keeps commitments across sessions, revises stale facts with history, and deletes recorded text, then checks the bytes are gone". The program does not check bytes (only the canary repo and tests do). "Revises stale facts with history" is not built: it is P04, which is not written.
- The README does link the canary repo and says it "covers the prompt channel only" (`README.md:55`). That sentence is honest and stays.

**How it works (proposed).**
1. IP-1 rewords the two sentences to what is built, now. No code is touched. The owner approves the wording because the repository is public.
2. IP-2 adds a claims table (claim, where it is made, the test that backs it, date last passed) and a small script, in the style of `scripts/check_prd.py`, that fails when a claim has no named test or the named test does not exist.
3. Each feature's last step adds its row, and only then may the README claim it.

## 4. Data

No step in the first three features adds a table or column. This PRD changes stored data only where marked.

| Item | Kind | Written by | Notes |
|---|---|---|---|
| The scan's windows and hashes | memory only | feature 1 | never stored (rule 2) |
| `PRAGMA user_version` stamp | file layout | P-17 | waits on P-17; not this PRD |
| Reminder text, blanked to a fixed marker | update of a log row | feature 2, step 3 | only with the owner's decision D-6 and a P00 rule 1 amendment |
| `derived_from(derived_id, source_event_id)` | append-only table | feature 2, step 4 | optional; needs P-17 and R-17; shape change, senior review |
| Receipt key file in the `.fieldjay` folder | file, 0600 | feature 6 | holds one private key; not in `coding.db` |
| Block words | new column or table on a create | feature 5 | last; needs P-17 and P-40 |

## 5. API

Proposed command lines and output. Existing commands keep their names and their exit codes.

- `fieldjay-coding delete recorded|<event-id>` (unchanged inputs, terminal only, argument typed again). After the existing text it prints a block like this; counts are examples:

  ```
  scan: coding.db 1445888 bytes, windows found 0
  scan: coding.db-wal 0 bytes, windows found 0
  scan: coding.db-shm 32768 bytes, windows found 0
  scan: windows made 913, dropped (also in kept text) 4, texts too short to scan 2
  scan: controls ok
  Kept reminder rem_1 holds its own copy of a piece of the deleted text: dormant, created untrusted, not adopted.
  Kept fact fct_1 holds its own copy of a piece of the deleted text: replaced.
  ```

  Exit 0 only when compaction completed, nothing was found and the controls held. A scan that did not run prints `scan: not run, deleted text is no longer known` and does not print the clean line.
- `fieldjay-coding delete recorded --older-than <days>` (feature 3; built by IP-12). It prints, for example, `Deleted 3 recorded prompt(s) and 5 recorded tool result(s) stored more than 30 day(s) ago; kept 1 older one(s) that fired a reminder that is still open.` and then the block above.
- `fieldjay-coding doctor` (P-20, with the added checks), read-only, one line per check, `ok` or `not ok` and a reason.
- `fieldjay-coding verify-receipt <file>` (feature 6), offline.
- Library: a scan function that takes windows and file paths and returns counts and control results; it returns no bytes.

## 6. Acceptance (EARS)

**Feature 1**
- WHEN `delete` finishes deleting recorded events THEN the system SHALL scan `coding.db`, `coding.db-wal` and `coding.db-shm` for windows of the deleted stored text, AND print per file its size and the number of windows found, AND exit 0 only if compaction completed AND zero windows were found AND both controls held.
- WHEN any window is found THEN the system SHALL exit 1, name the file and the count, AND print no matching bytes and no context.
- WHEN a control fails (the header or a kept window is not found, or the random window is found) THEN the system SHALL exit 1 and say the scan is not valid.
- WHEN a stored text is shorter than the minimum window THEN the system SHALL count it as not scanned AND print that count.
- WHEN another connection holds a read so that `VACUUM` or the checkpoint cannot finish THEN the system SHALL retry a bounded number of times with the windows still in memory, AND if it still fails exit 1 AND say the text may remain.
- WHEN `delete` is run again and has nothing to delete THEN the system SHALL print that nothing was scanned AND SHALL NOT print the clean line.
- WHEN the scan runs THEN the system SHALL NOT write deleted text or any window to a file, a log, the terminal, or a command line.

**Feature 2**
- WHEN `delete` finishes THEN the system SHALL list each kept reminder that holds a window of the deleted text, by id, state, who made it and whether it is adopted, AND print none of its text.
- WHEN `delete` finishes THEN the system SHALL list each kept fact whose subject or value holds a window of the deleted text, by id and state, AND print none of its subject or value (owner decision, 2026-12-23).
- WHEN a table with a text column exists that the registry does not list THEN the registry test SHALL fail.
- WHEN the owner confirms a listed reminder by typing its whole id (only after D-6) THEN the system SHALL replace its text with a fixed marker in the create body and the projection in the same transaction AND keep its id and cue words AND `rebuild_intentions` SHALL give the same rows.
- WHEN a reminder was created `verified` or `observed` THEN the system SHALL NOT change it without the same confirmation.

**Feature 3**
- WHEN the owner runs `delete recorded --older-than N` THEN the system SHALL delete the recorded events stored more than N days ago, EXCEPT events that fired a reminder still `fired`, AND print how many it kept for that reason, AND then scan as in feature 1.
- WHEN no `--older-than` number is given THEN the system SHALL refuse; there is no default.
- WHEN a model-made reminder has a default `expires_at` (only after D-10) and the date passes THEN it SHALL NOT fire AND SHALL show once as `expired_unfired` until the owner acks it.

**Feature 4**
- WHEN `doctor` runs THEN it SHALL check `quick_check`, leftover `-wal` and `-shm` files, the permissions, the three hooks, the MCP server and the layout number, AND print `ok` or `not ok` with a reason per check, AND write nothing and open no network connection.
- WHEN another program has the data file open THEN `doctor` SHALL name it (R-14).

**Feature 5 (only if built)**
- WHEN a text holds every focal word of a reminder AND any of its block words THEN the system SHALL NOT fire it.
- WHEN a create names a common word as a block word THEN the system SHALL refuse it and store nothing.
- WHEN `rebuild_intentions` runs THEN it SHALL give the rows the live run kept.

**Feature 6**
- WHEN `delete` completes THEN it SHALL print the receipt text and its Ed25519 signature AND the receipt SHALL contain no deleted text, no deleted event id and no hash of deleted text.
- WHEN a saved receipt is changed by one byte THEN `verify-receipt` SHALL fail.
- WHEN the key file is made THEN its mode SHALL be 0600 AND `doctor` SHALL report any other mode.
- WHEN the receipt is printed THEN it SHALL state the FR-23 limit and the list of what the delete cannot reach.

**Feature 7**
- WHEN a public sentence says a behaviour works THEN the claims table SHALL name a passing test for it, AND the claims script SHALL fail if the named test does not exist.

## 7. Proof test and falsifier

Each rule runs against a simpler rival, as [`../mechanisms/README.md`](../mechanisms/README.md) rule 6 asks.

| FAUNA rule | Rival baseline | Measure | Pass |
|---|---|---|---|
| Self-scan of stored windows | Print "clean" when `VACUUM` and the checkpoint returned (today) | Run the canary scenarios of the canary repo, plus a reader holding a read | Today's rule says clean in the reader case; the scan says not clean. A build that skips the scan fails the canary test. |
| Windows, not whole bodies | Search for the whole stored body | A body of 8192 bytes split over overflow pages, on a scratch copy | The whole-body search finds nothing in a file that still holds the text; the windows find it (R-13) |
| Positive and negative controls | No controls | A scanner that is made blind, and one made to match everything | Both are reported as "scan not valid" |
| Drop windows also in kept text | Count them as leaks | A kept reminder that quotes the deleted text | It is listed and counted as dropped, and the exit code is not 1 for it |
| Content match for linked copies | Do nothing (today) | A reminder and a fact made from a deleted prompt's words | The delete names each, by id and state, without its text; the do-nothing rival does not |
| Registry test | Trust the next author to remember | Add a table with a text column and no entry | The registry test fails |
| Expiry exempts open fires | Delete everything older than N | An old event that fired an open reminder | The reminder stays on the due list |
| Signed receipt | The plain text receipt (today) | Change one byte, swap the key | `verify-receipt` fails in both; the plain text does not |
| No deleted text in the receipt | Print the first line of what was deleted | Search the receipt for the canary strings | None found (the canary test) |
| Claims table | Reviewer memory | A README sentence with no test row | The script fails |

**Falsifier.** If a canary run finds deleted text in the three files while the self-scan said clean, the scan is withdrawn and the README claim with it. If the scan reports windows found on more than a few runs where the canary finds none, the dropped-window or minimum-length rules are too loose and the numbers go back to R-13.

The canary scenarios, as run on 2026-12-14 and listed in the canary README, cover the prompt channel only. Before any public claim: the same scenarios for the tool-output channel (stored as a word set), for `delete <event-id>`, for a body of 8192 bytes, and for a reader that stays connected. Reminder text stays untested until feature 2 step 3 is built.

## 8. Out of scope

Per feature, what it does not do.

- **Feature 1.** It does not scan free disk blocks outside the three files, backups or snapshots, Claude Code's own session transcripts, the copy already sent to the model provider, the swap file, or memory dumps. It does not store a copy of the deleted text or a hash of it. It does not prove the text is not in a form the scan cannot match (for example text written to the file in a changed form). It does not cover texts shorter than the minimum window. It does not scan cue words. It does not make a rerun verifiable: a rerun cannot know what was deleted.
- **Feature 2.** It does not delete cue words. It does not follow links that do not exist. It does not change a log row in the first slice. It does not touch owner-written text on its own. It does not reach subject erasure (P08).
- **Feature 3.** It does not delete on a timer, in the background, or at hook time. It does not set a default age. It does not decide the final retention rule (P-21 after 30 days of numbers). It does not close any reminder.
- **Feature 4.** It does not repair anything, delete the leftover files, or send anything. It does not say whether a program is mid-read. It does not rebuild P-20.
- **Feature 5.** It does not read meaning: a negation such as "don't" or a quoted word is still not understood (P01 section 7, lure set). It does not take block words from the model's text.
- **Feature 6.** It does not prove the deletion to a third party. It does not store receipts or chain them. It does not give legal erasure receipts (P08, FR-25). It does not move the key off the machine. It does not use a signature scheme built for future attacks on today's signature maths (see the reasons in section 9).
- **Feature 7.** It does not stop a claim being wrong later, only unbacked.
- **Whole PRD.** No semantic matching, no model call, no network, no new service. P08's whole scope and P06's whole scope stay with those PRDs.

## 9. Slices

Build order, which is not the feature order. IP-n are step labels in this PRD; they are given F-ids when filed in `../steps.md`. Each step is one PR with a failing test first. Model is who builds. Research is none, lookup, latest or deep. A step with confidence under 0.7 waits for the research it names.

| Id | Feat. | One line (test first) | Depends on | Size | Model | Research | Senior review | Conf. |
|---|---|---|---|---|---|---|---|---|
| IP-1 | 7 | Reword the README sentence at `README.md:46` and the repository description to what is built. Test: none (docs); the owner approves the wording. **Status: README part done in this PR; repo description pending owner wording.** | nothing | XS | Sonnet 5.5 | none | not required: docs only, owner approves the wording | 0.9 |
| IP-2 | 7 | Claims table and check script. Test: a README sentence with no test row fails the script. **Status: done in this PR** (`../claims.md`, `../../scripts/check_claims.py`, `../../scripts/test_check_claims.py`); 7 README sentences that state a behaviour no test shows are listed as Unbacked, follow-up IP-2b (README wording, owner approves). | IP-1 | S | Sonnet 5.5 | none | not required: no engine change | 0.85 |
| IP-2b | 7 | Reword the README sentences in the claims table's Unbacked list so each says only what a test shows; empty Unbacked. Test: `check_claims.py --strict` exits 0. **Status: done in this PR** (`../../README.md`, `../claims.md`). | IP-2 | XS | Sonnet 5.5 | none | not required: docs only; owner approves the public wording | 0.85 |
| IP-3 | 1 | Answer R-13 on a scratch copy: window length, stride, minimum length, overflow splits, controls; write the answer in `../research.md`. Test: the scratch run's table. **Status: done in this PR** (`../research.md`, R-13: window 16, stride 8, at least 6 different bytes, under 16 bytes too short, metadata windows yes and they exit 1, rolling hash in std; confidence 0.75 for the window settings, 0.7 for metadata and method; feature 1 updated to match on 2026-12-21) | nothing | S | Opus 5.5 | deep (measure) | required: it sets the yardstick | 0.6 |
| IP-4 | 1 | Scan function and its two controls, not wired. Test: a planted window in `db`, `-wal` and `-shm` is found, across a chunk edge; a blind scanner and a match-all scanner are rejected. **Status: done in this PR** (`../../engine/src/scan.rs`; std only, no new crate, not wired into `delete`; memory measured on 2026-12-21: 5.24 million windows from 40 MiB of fake text took about 28 bytes per window of resident memory (16 for the index entry, 8 for the held text, 2 to 4 for a lookup bit table; the 8 for held text holds for long texts, and a short metadata text costs more per window because each held text is its own allocation), 191 MB peak for the whole test run including a 40 MiB scratch haystack, against 734 MB for R-13's untuned harness; the whole run, building the index and scanning 40 MiB, used 5 s of CPU in a release build) | IP-3 | M | Sonnet 5.5 | none | required: a new yardstick | 0.75 |
| IP-5 | 1 | Wire the scan into `delete`: windows from the stored bodies inside the transaction, dropped if also kept, memory only, counts printed, exit code depends on the scan. The clean line stays as pinned. Test: the reader case, which printed clean before the scan, now says not clean. **Status: done in this PR** (`../../engine/src/delete.rs` `delete_and_index`, `../../engine/src/bin/fieldjay-coding/main.rs` `delete_on`; no new crate). Learned: no reader case printed the clean line while deleted text stayed. With the reader held through the run the checkpoint fails and the old line already said "not clean"; with the reader gone at any point before the checkpoint, or reading with `immutable=1`, the text was gone (eight timings tried, at the command and in the library). So the test is the reader case now showing the scan's own count for `coding.db`, plus a case where compaction completes and only the scan says "not clean": the stored body planted past the first 32 KiB of `coding.db-shm`, which neither `VACUUM` nor the checkpoint touches for a short log. The three file handles live in a struct after the connection, so the connection always closes first. First commit: a `test-change` that renames the no-`VACUUM` delete test to what it shows for its layout. Found, not fixed: the existing reminder line prints the id of the deleted event that fired it (`was fired by <id>`), which rule 3 forbids; a locked test pins that line | IP-4 | M | Opus 5.5 | none | required: deletion | 0.7 |
| IP-6 | 1 | Bounded retry with windows in memory, and an honest rerun ("not run", no clean line). First commit is a `test-change` of the rerun test at `fieldjay_coding_delete.rs:277-314`. Test: rerun after a reader prints no clean line. **Status: done in this PR** (`../../engine/src/delete.rs` `scrub_file_retrying`, `../../engine/src/bin/fieldjay-coding/main.rs` `delete_with_pause`; no new crate). Three tries in all, 250 ms apart; a test passes its own pause, so it ends a reader between tries with no timed wait. Learned: each try's checkpoint already waits up to the connection's busy timeout (2 s) for readers, so a run now takes about 7 s with a reader held throughout instead of about 2 s, and up to about 13.5 s if a writer holds the write lock (each try then waits 2 s for `VACUUM` and 2 s for the checkpoint; measured in review round 1), and the locked reader test went from about 7 s to about 15 s; a second `VACUUM` under a held reader adds another copy of the whole file to the log, so a try after a completed `VACUUM` runs only the checkpoint (a test measures the log). The `test-change` also changes `delete_of_one_event_id_deletes_only_that_recorded_event`, whose unknown-id runs take the same path. D-3 was open when this was built; the owner accepted its recommendation on 2026-12-23 (section 10), which keeps the rerun's exit code as it was, and kept three tries | IP-5 | S | Opus 5.5 | none | required: a locked test changes, and deletion | 0.7 |
| IP-7 | 2 | Registry test over `sqlite_master`: every text table lists its link and its delete behaviour. Test: an unregistered table fails. **Status: done in this PR** (`../../engine/src/registry.rs`, built for tests only; no new crate, no behaviour or stored-data change). Every table in `sqlite_master` is in scope, with no exception, and every column `PRAGMA table_xinfo` gives whose type is not INTEGER or REAL affinity. A fresh file, an extra table, an extra or generated column, and a dropped table or column are each tested. Learned: the fact tables were missing from feature 2's table (added there); IP-8 was written for reminders only; the owner decided on 2026-12-23 that it lists kept facts too; the replay rewrites `intention_word`, so a reminder a deleted event fired gets its cue rows back. A test also holds each column's stated delete behaviour against a real `delete_recorded_events` on a scratch file with a value in every listed column; it covers that one file, not every case | nothing | S | Sonnet 5.5 | none | required: it states what delete must do to each table | 0.8 |
| IP-8 | 2 | `delete` lists kept reminders and facts that hold a window of the deleted text (facts added by owner decision, 2026-12-23). Test: a reminder and a fact made from a deleted prompt's words are named, their text is not printed. **Status: done in this PR** (`../../engine/src/delete.rs` `kept_copies` and `KeptCopy`, `../../engine/src/scan.rs` `holds_body_window`, `../../engine/src/bin/fieldjay-coding/main.rs` `kept_copy_lines`; no new crate, no stored-data change). The lines come after the scan lines: per reminder its id, state, created trust and whether it is adopted; per fact its id and `current` or `replaced` (from `replaced_by`); or one line saying none holds a copy of 23 bytes or more of the deleted text as stored, which is the size a copy must reach to be sure to hold a window (review round 1). Exit code and clean line unchanged: a kept copy is information, not residue the delete was asked to remove. Learned: the attribution must come before the drop of kept windows, because `drop_kept` removes a window at the first kept value that holds it, so naming copies from the drop would name only the first of two that share a window (a test breaks that way); a new read, `holds_body_window`, drops nothing. Another pair's request can name a reminder (refused, but stored with its reference), and a refused create or such a request can hold the text: both are dropped and counted, not named. Facts are tested through the library on a scratch file, because no command writes a fact into `coding.db` | IP-5, IP-7 | M | Opus 5.5 | none | required: deletion | 0.7 |
| IP-9 | 2 | Owner-confirmed blanking of listed reminders, same transaction, rebuild agrees. Needs D-6 and a P00 rule 1 amendment | IP-8, D-6, P-17 | L | Opus 5.5 | none | required: stored data shape, deletion | 0.5 (blocked) |
| IP-10 | 2 | Stored link `derived_from`, filled when the adapter can supply the source id. Test: deleting the source finds the linked copy with no content match | IP-9, P-17, R-17 | M | Opus 5.5 | lookup (R-17) | required: stored data shape | 0.4 (blocked) |
| IP-11 | 3 | Record the real growth number: run `growth` twice an hour apart and write it under R-18. Test: none; the numbers | P-14 (built) | XS | owner or Sonnet 5.5 | lookup | not required: no code | 0.9 |
| IP-12 | 3 | `delete recorded --older-than <days>`, skipping events that fired an open reminder. Test: the old event that fired an open reminder is kept; the reminder stays due. **Status: done in this PR** (`../../engine/src/delete.rs` `older_counts`, `delete_older_and_index`; `../../engine/src/bin/fieldjay-coding/main.rs` `delete_older_on`; no new crate, no stored-data change). The count, the read of the deleted text and the delete now share one selection for all three forms. Choices: the clock is read once, before the confirmation, and the same limit is used for the count shown and the delete (not inside the transaction: that would be a second read, and the count could then differ from the deletion); an event is kept when it has a fire row of any reminder still `fired`, the first trigger of a reminder re-armed and fired again included (the safe side); the owner types the number of days again, the one argument that decides how much goes. Learned: the reminder line of the other forms prints `was fired by <id>`, a deleted event's id (found in IP-5, pinned by a locked test); the new form names no trigger (`was acked with a trigger, now acked with no trigger`). A limit far back makes SQLite's date arithmetic return NULL (4294967295 days) or a negative year (2,000,000 days), measured on SQLite 3.54.0, and a NULL limit must never mean "no limit": hence the bound of 36500 days and the library's refusal of any limit that is not a UTC time. A new integration test file, `../../engine/tests/fieldjay_coding_delete_older.rs`, runs the program itself: the refusals (exit 1, no file made, nothing deleted) and a terminal run | IP-5 | M | Opus 5.5 | none | required: deletion | 0.7 |
| IP-13 | 3 | The MCP `create` sets a default `expires_at` for model-made word reminders. Test: after the date it does not fire and shows once as expired. Waits on D-10 and on the cap and noise risk in section 10 | IP-11, D-10 | S | Opus 5.5 | none | required: it changes what the write path stores | 0.55 (blocked) |
| IP-14 | 3 | The retention rule P-21 decides, with the numbers from 30 days of `growth`. Not a second item: it is P-21's own ticket | P-21, IP-12 | S | Opus 5.5 | none | required: deletion | 0.5 (blocked) |
| IP-15 | 4 | `doctor` checks: `quick_check`, leftover `-wal` and `-shm` (looked at before opening), permissions. Test: a stray `-wal` and a 0644 file are reported | P-20, P-17 | S | Sonnet 5.5 | none | required: confidence under 0.85 | 0.8 |
| IP-16 | 4 | Answer R-14: name the program with the file open on macOS and Linux with no new crate. Test: a held-open scratch file is named | nothing | S | Opus 5.5 | lookup (measure) | not required: no code merged | 0.5 |
| IP-17 | 4 | `doctor` names the holder and reads the last receipt if saved. Test: a reader the test holds open is named | IP-15, IP-16, D-11 | S | Sonnet 5.5 | none | required: confidence under 0.85 | 0.65 (blocked) |
| IP-18 | 6 | Answer R-15: key custody and the exact signed format. Test: the scratch signing run and a forged-key run | nothing | S | Opus 5.5 | latest | required: secrets | 0.6 |
| IP-19 | 6 | Receipt writer, unsigned: fixed text, the fields in feature 6, item 1. Test: the receipt holds none of the canary strings. **Status: done in this PR** (`../../engine/src/receipt.rs` `Receipt` and `render`, `../../engine/src/bin/fieldjay-coding/main.rs` `run_start` and `receipt_block`, `../../engine/tests/fieldjay_coding_receipt.rs`; no new crate, no stored-data change). `Receipt` holds only numbers, enums, 16 random bytes, a numeric time and the not-reached constant, so no field can carry deleted text, an id or a hash. The id (`randomblob(16)`) and the time are one statement at the start of the run; for `--older-than` the same statement also reads the age limit, one clock read (SQLite gives every `'now'` in one `sqlite3_step()` the same value, sqlite.org/lang_datefunc.html, read live 2026-12-23). The one-event form names no id. Learned: seven locked assertions pinned the end of the output or, on the nothing-left path, all of it, so no place for the block left them unchanged; the owner chose last (2026-12-23) and a `test-change` commit loosened exactly those seven to "the old output, then one well-formed block". The block repeats the not-reached lines, which are also printed just above it. The canary check for hashes is a rule on text, not on SQLite: no run of 16 or more hex digits but the block's own id, which a 64-bit or longer hash printed in hex or as a long decimal would break; a shorter printed hash would not | IP-5 | M | Opus 5.5 | none | required: stored-data shape and deletion | 0.7 |
| IP-20 | 6 | Sign with `ed25519-dalek`, the 0600 key file, `verify-receipt`. Needs the owner's go for the crates and the 7-day cooldown. Test: one changed byte fails. Open, to settle in IP-18 or here (found in the IP-19 review): where the signature line goes. After the block's end line it is output after the block, which the test helper `before_receipt` (in `../../engine/tests/fieldjay_coding_delete.rs`, `../../engine/tests/fieldjay_coding_delete_older.rs` and the `main.rs` tests) refuses, so it needs a `test-change`; inside the block, before the end line, the signed bytes are no longer the block IP-19 prints and the format version must change | IP-19, IP-18, D-13 | M | Opus 5.5 | none | required: secrets and a new dependency | 0.65 (blocked until IP-18) |
| IP-21 | 5 | Blocking cue words. Not ticketed. Build only if the trigger in feature 5 occurs | P-17, P-40, D-12 | M | Opus 5.5 | none | required: matcher and stored shape | 0.4 (blocked) |

Each feature's final step also adds its row to the claims table of IP-2.

### Research flags

New ids start after the highest existing (R-12; none of R-13 or later exists on any branch or open PR, checked 2026-12-16). R-6 and R-12 are inherited and not repeated: R-6 (retention and erasure policy, confidence 0.30) gates P08's policy; R-12's finding that a fingerprint of erased text is personal data shapes rule 2.

| Id | Question | Where to look | Confidence | Status |
|---|---|---|---|---|
| R-13 | What window length, stride and minimum text length make the scan catch real leftovers (including text split over overflow pages) without false alarms? Does a metadata window (`trace_ids`, `session_id`, `task_id`) add value? Which search method: `regex::bytes` (already a dependency), a rolling hash in std, or Aho-Corasick (a transitive dependency; a direct one needs the owner's go)? | A scratch copy of a data file with bodies of 1, 4, 8 and 8192 bytes; the canary repo's scan; SQLite file format | 0.75 for window, stride, variety and too-short; 0.7 for metadata windows and search method (2026-12-21) | answered in research.md (IP-3) |
| R-14 | How can `doctor` name the program that holds the file open on macOS and Linux with no new crate (`lsof` lock flags, `/proc`)? Can it ever show a read in progress? | `lsof` and `/proc` on a scratch file with a held read; the SQLite lock documentation | 0.5 | open; IP-16 |
| R-15 | Where should the receipt key live (a 0600 file or the macOS Keychain), can a model with a shell read it, and what is the exact signed byte format? | Platform documentation, a scratch test as the same user; Ed25519 specification (RFC 8032) | 0.6 | open; IP-18 |
| R-16 | Ed25519 or ML-DSA for the receipt? | Live: crates.io API, the crates' own advisories (OSV), NIST FIPS 204. Answer below | 0.8 for "Ed25519 now", as of 2026-12-16 | answered for now; re-check at triggers |
| R-17 | Does Claude Code give the MCP server a session id or the source event of a call, so a create could store a link? And should a linked reminder be blanked or cancelled? | Claude Code and MCP documentation read live; a scratch MCP run | 0.4 | open; IP-10 |
| R-18 | What is the real growth rate of `coding.db` per hour of use? (The figure "36 MB an hour" is unverified.) | `fieldjay-coding growth` run twice, then 30 days of P-14 numbers | 0.3 on the figure | open; IP-11, IP-14 |

**R-16 answer, as of 2026-12-16 (all read live; versions and dates from the crates.io API at about 07:51 IST).**

| | `ed25519-dalek` | `ml-dsa` (RustCrypto, FIPS 204) |
|---|---|---|
| Newest stable | 3.0.0, 2026-07-06 (previous stable 2.2.0, 2025-07-09) | 0.1.3, 2026-12-09 (0.1.2: 2026-10-31; 0.1.0: 2026-05-17) |
| Licence, MSRV | BSD-3-Clause, Rust 1.85 | Apache-2.0 or MIT, Rust 1.87 on the release (1.91 on `master`) |
| Downloads | about 323 million total, 110 million recent | about 9.0 million total, 6.3 million recent |
| Standard | RFC 8032 Ed25519: 32-byte public key, 64-byte signature (from memory, not re-fetched today) | NIST FIPS 204, final, published 2024-08-13 (https://csrc.nist.gov/pubs/fips/204/final, live): ML-DSA-65 has a 1952-byte public key, 4032-byte private key and 3309-byte signature |
| Audit | No independent audit of the current line found. The 2019 Quarkslab audit looked at `curve25519-dalek` 1.2.1 in depth and `ed25519-dalek` 1.0.0-pre.1 only at a high level (https://blog.quarkslab.com/resources/2019-08-26-audit-dalek-libraries/19-06-594-REP.pdf, cached index read 2026-11-26) | Its README says it has "never been independently audited" and "USE AT YOUR OWN RISK" (RustCrypto signatures repo, read live 2026-12-16) |
| Advisories | RUSTSEC-2022-0093 (double public key oracle, fixed by the 2.0 API); RUSTSEC-2024-0344 (`curve25519-dalek` scalar timing, fixed 4.1.3); **RUSTSEC-2026-0620** (2026-11-29, AVX-512 backend scalar multiplication bug, `curve25519-dalek` 1.1.0 to 5.0.0, fixed in **5.1.0**; OSV, live) | RUSTSEC-2025-0144 (timing leak in decomposition), GHSA-5x2r-hc65-25f9 (repeated hint indices accepted), GHSA-h37v-hp6w-2pp8 (off-by-two in `UseHint`); all fixed before 0.1.0, in the release candidates (OSV, GitHub advisories, live) |
| Churn | `ed25519-dalek` 3.0.0 needs `curve25519-dalek` `^5.0.0`, so the lock file must resolve to 5.1.0 or later | 0.1.3 (2026-12-09) is about a week old, at the edge of the repo's 7-day cooldown; 0.1.2 (2026-10-31) clearly passes. Its CHANGELOG for 0.1.2 and 0.1.3 lists constant-time fixes. `master` was changing on 2026-12-15 |

**Recommendation: Ed25519 through `ed25519-dalek` 3.0.0 now**, with `curve25519-dalek` 5.1.0 or later. Reasons: it is the mature, widely used one; a receipt is checked on the same machine and lives for years, not for the length of a future attack on today's signature maths; ML-DSA in Rust is pre-1.0, unaudited by its own README, recently patched for timing problems, and its signatures are about fifty times larger (3309 bytes against 64), which makes a receipt hard to read or paste. Revisit when: `ml-dsa` reaches 1.0 or gets an independent audit; a third party who must verify receipts requires it; or receipts leave the machine. Say so in the README when the receipt ships: a newer standard built to stay safe against future attacks on today's signature maths exists, and this one does not use it yet. It adds new crates (`ed25519-dalek` brings `curve25519-dalek` 5, `sha2` 0.11 and others), so the owner's go and the 7-day cooldown apply (rule 7).

## 10. Open decisions

Owner decisions, each with a recommendation. Nothing here is decided. (2026-12-23: except D-3, which the owner decided; its row says so.)

| Id | Decision | Recommendation |
|---|---|---|
| D-1 | Does P13 supply P08's first slice, or does P08 later absorb P13? | P13 supplies it. P08 later extends it, and reuses the scan and the receipt for subject erasure (FR-25). P06 takes expiry as a store policy (FR-6). The P08 and P06 rows stay untouched until the owner answers, because the check script compares each row with its file. |
| D-2 | Exit code when some stored texts were too short to scan. | Exit 0 and print the count of texts not covered, because the check is exact about what it covers. Exit 1 here would make a delete of small events always fail. |
| D-3 | Exit code of a rerun that has nothing to delete and so cannot scan. | Exit 0 only if compaction completed, print "not run, deleted text is no longer known", and never print the clean line. The file was rebuilt by `VACUUM`, which is strong evidence but not a check. **Decided by the owner, 2026-12-23:** as recommended: exit 0 only if compaction completed, print `scan: not run, deleted text is no longer known`, never the clean line (built in IP-6). |
| D-4 | Overwrite windows in memory with a plain std overwrite, or add the `zeroize` crate. | Plain overwrite, no new crate, and state the limit. Revisit if the scan ever holds text longer than one run. |
| D-5 | Run the scan on `delete <event-id>` too. | Yes, same code. |
| D-6 | Allow blanking a kept reminder's text, which changes a log row (a third exception to P00 rule 1), and how. | Not in the first slice. List only (IP-8). Later, ask per reminder with the whole id retyped, default no, and amend P00 rule 1 in its own PR. Never blank owner-written text automatically. |
| D-7 | Store a real link table now. | No. Content match first. Add the link only after P-17 and R-17. |
| D-8 | Is a model-written adopted reminder protected from blanking? | Ask per reminder, default no. Adoption changes how it is shown, not who wrote it. |
| D-9 | A default age for `--older-than`. | None. The owner types the number. Decide the rule with P-21 after 30 days of numbers. |
| D-10 | A default `expires_at` for model-made word reminders. | Not yet. After the date a reminder shows once as expired until the owner acks it (P01 rule 10), so a default turns old reminders into owner work: with the cap at 200, up to 200 acks, and one `ack` command at a time. Decide once `growth` and the real reminder counts show it matters. |
| D-11 | May `doctor` start `lsof` (fixed arguments, no shell, read-only) or read `/proc`. | Yes, read-only, skipped if absent. It sends nothing. |
| D-12 | Build blocking cue words. | Not now. Build on the trigger in feature 5. |
| D-13 | Signature scheme and dependency go. | Ed25519 through `ed25519-dalek` 3.0.0 with `curve25519-dalek` 5.1.0 or later, after the 7-day cooldown and the owner's go. |
| D-14 | Where the key lives. | A 0600 file in the `.fieldjay` folder next to the data file, not in `coding.db`. Keychain later (R-15). |
| D-15 | Store receipts and a chain of them, which reverses part of D-088 (receipt on the terminal only). | No. Print and sign only; the owner saves one if he wants it. A chain needs a stored last hash and is left for P08. |
| D-16 | Does "delete my data" (P-19) keep the key file? | Yes, so a later receipt still verifies. The uninstall says what it leaves behind (PRD gate 3). |
| D-17 | Add the direct dependencies P13 on P00 and on P01 to the index and to the `blocks` lines of P00 and P01. | Yes, in a follow-up docs PR once D-1 is answered. P13 uses P00 rule 1 and the schema stamp, and P01's states, so the arrows are true; they are left out of this draft only to keep the PR to three files. |

### Risks, by feature

- **Feature 1.** False comfort from a weak scan: a window length that is too long misses short fragments; too short matches text that was kept. Mitigation: controls, the dropped count, R-13. The dropped-window rule makes the claim narrower, never wider. A crash between the delete and the scan leaves a deleted file that was not scanned; the rerun says "not run". Memory, swap and crash dumps hold the windows during the run. The scan could be slow on a large file: it reads each file once.
- **Feature 2.** A content match can name a reminder that only shares ordinary words (a false listing is harmless; it prints no text). A reminder made from a deleted prompt but with different wording is not found; that is why a stored link (IP-10) exists. Blanking a log row weakens P00 rule 1.
- **Feature 3.** Deleting an event that fired an open reminder silently revives it as `dormant` and removes it from the due list: hence the exemption. Expired reminders keep their cap slot and keep showing until acked (P01 rule 10), so a default expiry can create work for the owner and can fill the cap of 200 with expired items.
- **Feature 4.** A read-only open can create empty `-wal` and `-shm` files (F-51.13), so leftovers are looked at first. A long `quick_check` holds a read, so a `delete` started at the same moment can fail. `lsof` is not on every machine and sees only the user's own processes.
- **Feature 5.** A block word can hide a reminder the owner wanted. It adds a stored column and a matcher branch to maintain.
- **Feature 6.** The key can be read by any program running as the owner (rule 3 of the honest limit). A signature is easy to misread as proof of deletion. A new crate brings an advisory history (RUSTSEC-2026-0620 shows one was fixed on 2026-11-29): the lock file must pin `curve25519-dalek` at 5.1.0 or later and `cargo audit` must run in the build.
- **Feature 7.** Rewording the README and the repository description is an outside-visible change: the owner approves the wording.

Findings made while writing this PRD, not fixed here: the README and repository description overstate the check (feature 7, Today); the usage line at `main.rs:135` omits `delete`, `growth`, `waiting` and `mcp` (already plan P-9); `docs/prd/log.md` had no entry after 2026-12-06 although many steps merged since; `../../PRD.md` section 4.0 still says erasure comes last in the build order (line 133), while the delete command now exists.
