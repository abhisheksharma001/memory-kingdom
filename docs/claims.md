# Claims

What this repository says about itself, and the test that backs each sentence
(P13 feature 7, rule 1: no claim without a test). `python3 scripts/check_claims.py`
fails when a README sentence is in none of the three tables below, when a named
test does not exist, or when a row's sentence is no longer in the README. It
checks that the test exists, not that it passed: the date is the author's word
that the test was run and passed.

The three tables:

- **Claims**: a sentence that says what the program does, with the test that
  shows it.
- **Not claims**: a sentence that says no behaviour (a heading, a link, an
  instruction, a plan, a limit that says what the program does not do), with its
  reason.
- **Unbacked**: a sentence that says a behaviour that no test shows. The script
  accepts it so it is accounted for, and prints `WARN unbacked` for it. The
  follow-up is to reword the README to what a test shows, or to add the test.
  `python3 scripts/check_claims.py --strict` fails while this table has a row.

How to add a sentence to the README: add its row here first. Write the sentence
as it is in the README; a pipe inside it is written `\|`. Claim ids are not
reused, so a gap in the numbers is a row that moved to Unbacked.

A test is `engine/<path>.rs::<fn_name>` (a `#[test]` function in that file, not
ignored), or `canary:<owner>/<repo>@<sha>` for a run of the deletion-canary at
that commit. Several tests in one cell are separated by `<br>`. When a row names
several tests, its date is the oldest of their last passes.

Last passed, 2026-12-20: `cargo test --locked --all-features` from `engine/`
(all tests passed), and `cargo test --locked` with default features for the
data-file test used for "Both builds were checked".

The deletion-canary rows (C-36, C-42) use the commit of the canary's last green
GitHub Actions run, `fc67bd6`, on 2026-12-14
(https://github.com/abhisheksharma001/deletion-canary/actions/runs/49362865667).
What that run tested, read with `gh` on 2026-12-20: the canary's
`fieldjay/Dockerfile` builds `fieldjay-coding` at the pinned engine commit
`ed75828` (the same pin at `fc67bd6` and at the canary's head `c91b2e1`). Since
`ed75828`, `engine/src/delete.rs`, `engine/src/bin/fieldjay-coding/main.rs`,
`engine/src/redact.rs` and `engine/src/recorder.rs` are unchanged on main
(`git log --oneline ed75828..origin/main` over those four paths prints nothing).
`engine/src/lib.rs`, `engine/src/fact.rs`, `engine/src/bin/fieldjay-file/main.rs`
and `engine/tests/fieldjay_file_record.rs` did change (F-66 to F-68: facts and
`fieldjay-file`). The five canary commits after `fc67bd6` added or changed three
issue templates, `CONTRIBUTING.md`, `POST.md`, `README.md`, `cleanup.sh` and
`results/qdrant_v1203_vs_v1204.txt`; none of them touches `fieldjay/`, `common/`
or `run_all.sh`.

P13 IP-5 (2026-12-21) wired the byte scan into `delete`. The README sentences
it made false went with their rows: C-34 ("prints whether both finished"), C-35
("scanned ... only in tests, not by the program"), and the not-claims "It does
not read `coding.db` ... back" and "A check of the bytes after a delete is
planned". C-50 to C-53 are the sentences that replace them; their tests last
passed on 2026-12-21 with `cargo test --locked --all-features` from `engine/`.

P13 IP-6 (2026-12-23) made the rerun with nothing left to delete say that the
scan did not run instead of printing the clean line, and tries the compaction
up to three times. C-40 ("prints the same completed line") went; C-54 and C-55
are the new sentences; their tests last passed on 2026-12-23 with
`cargo test --all-targets` from `engine/`.

P13 IP-8 (2026-12-23) made `delete` name the kept reminders and facts that
still hold a piece of the deleted text. C-56 is the new sentence; its tests last
passed on 2026-12-23 with `cargo test --all-targets` from `engine/`. Review
round 1 reworded it to the bound a test shows: a copy of 23 bytes or more of
the stored text is always found, a shorter one only when it holds a whole window.

P13 IP-12 (2026-12-23) added `delete recorded --older-than <days>`. C-57 to
C-59 are the new sentences; their tests last passed on 2026-12-23 with
`cargo test --all-targets` from `engine/`. C-57 to C-59 are also backed by
`engine/tests/fieldjay_coding_delete_older.rs`, which runs the program itself.

P13 IP-19 (2026-12-23) made every delete that reaches the file print a
fixed-format, unsigned receipt block last. The not-claim "It does not store a
signed or tamper-evident receipt." went; C-60 to C-63 are the new sentences.
The block is called the receipt block so it is not confused with the lines
above it that C-38 and earlier rows call the receipt. Their tests last passed
on 2026-12-23 with `cargo test --all-targets` from `engine/`. Review round 1
reworded C-61: the time is the time the run started, and a file the search
did not read is shown as not scanned.

## Claims

| id | claim | where | test | last passed |
|---|---|---|---|---|
| C-2 | Today it does two things for Claude Code: it keeps reminders across sessions, and it deletes the prompts and tool results it recorded, then compacts the database file (`VACUUM` and a checkpoint). | README.md | `engine/tests/fieldjay_coding_due.rs::due_withholds_agent_made_text_and_prints_no_close_command`<br>`engine/tests/fieldjay_coding_delete.rs::delete_recorded_on_a_terminal_deletes_both_events_and_their_text_after_the_word_is_typed_again`<br>`engine/src/delete.rs::scrub_removes_the_deleted_text_from_every_file_unless_another_connection_reads`<br>`engine/src/delete.rs::scrub_also_removes_text_deleted_earlier_without_secure_delete` | 2026-12-20 |
| C-4 | **Reminders.** An agent creates one through a local MCP server (text, plus 1 to 5 cue words or a due time). | README.md | `engine/tests/mcp_stdio.rs::mcp_over_stdio_labels_every_create_untrusted_and_refuses_a_forged_label`<br>`engine/src/lib.rs::a_create_listing_more_than_five_cue_words_is_refused_and_stores_nothing`<br>`engine/src/lib.rs::intend_refuses_no_words`<br>`engine/src/lib.rs::intend_stores_a_time_intention` | 2026-12-20 |
| C-5 | It fires when a later prompt or tool result contains all the cue words, or when the time comes. | README.md | `engine/src/lib.rs::later_event_with_every_word_fires_once`<br>`engine/src/lib.rs::event_missing_a_word_does_not_fire`<br>`engine/src/lib.rs::time_reminder_is_due_at_its_time_and_after`<br>`engine/src/stored_form.rs::a_word_set_cues_the_reminders_its_text_cues` | 2026-12-20 |
| C-7 | **Session-start list.** `fieldjay-coding due` prints what is due, for a Claude Code session-start hook. | README.md | `engine/tests/fieldjay_coding_due.rs::due_withholds_agent_made_text_and_prints_no_close_command`<br>`engine/tests/fieldjay_coding_due.rs::due_output_stays_under_the_hook_cap_at_its_largest` | 2026-12-20 |
| C-8 | **Owner-only closing.** Only you close a reminder, from a terminal. | README.md | `engine/tests/fieldjay_coding_terminal.rs::a_close_command_refuses_when_its_output_is_not_a_terminal`<br>`engine/tests/fieldjay_coding_terminal.rs::a_close_command_refuses_when_its_input_is_not_a_terminal`<br>`engine/src/bin/fieldjay-coding/mcp.rs::mcp_offers_create_get_and_list_and_nothing_else` | 2026-12-20 |
| C-9 | A reminder the model made shows only its id and cue until you `adopt` it. | README.md | `engine/tests/fieldjay_coding_due.rs::due_withholds_agent_made_text_and_prints_no_close_command`<br>`engine/tests/fieldjay_coding_close.rs::due_shows_the_text_of_an_adopted_reminder_only`<br>`engine/tests/mcp_stdio.rs::mcp_list_and_get_show_agent_made_text_only_once_the_owner_adopts_it` | 2026-12-20 |
| C-10 | Without Claude Code's sandbox this is a speed bump, not a boundary: a model with shell access can type the commands itself. | README.md | `engine/tests/fieldjay_coding_terminal.rs::ack_on_a_terminal_stores_one_verified_request_after_the_id_is_typed_again` | 2026-12-20 |
| C-11 | **Recorder.** Hook commands store each prompt (secrets removed, long ones cut) and each tool result (as a list of its words) so cue words can match them. | README.md | `engine/tests/fieldjay_coding_event.rs::a_prompt_and_a_tool_result_are_each_stored_once_untrusted_and_silently`<br>`engine/src/recorder.rs::a_prompt_is_stored_redacted_cut_and_untrusted`<br>`engine/src/recorder.rs::tool_output_is_stored_as_the_word_set_of_its_redacted_text` | 2026-12-20 |
| C-12 | Secret removal covers a fixed list of formats and nothing else. | README.md | `engine/src/redact.rs::fr23_no_listed_format_survives_in_any_context`<br>`engine/src/redact.rs::near_misses_come_back_byte_for_byte` | 2026-12-20 |
| C-13 | It uses Unix file permissions, so it does not support Windows. | README.md | `engine/tests/fieldjay_coding_due.rs::due_prints_nothing_when_nothing_is_due_and_makes_the_file_private` | 2026-12-20 |
| C-15 | Add `--features mcp` to include the MCP server (`fieldjay-coding mcp`). | README.md | `engine/tests/mcp_stdio.rs::mcp_over_stdio_labels_every_create_untrusted_and_refuses_a_forged_label`<br>`engine/src/bin/fieldjay-coding/mcp.rs::mcp_offers_create_get_and_list_and_nothing_else` | 2026-12-20 |
| C-16 | Both builds were checked. | README.md | `engine/tests/fieldjay_coding_due.rs::due_prints_nothing_when_nothing_is_due_and_makes_the_file_private`<br>`engine/tests/mcp_stdio.rs::mcp_over_stdio_labels_every_create_untrusted_and_refuses_a_forged_label` | 2026-12-20 |
| C-17 | The data file is `$HOME/.fieldjay/coding.db`; no flag changes it. | README.md | `engine/tests/fieldjay_coding_due.rs::due_prints_nothing_when_nothing_is_due_and_makes_the_file_private`<br>`engine/tests/fieldjay_coding_due.rs::only_due_with_no_argument_is_a_command` | 2026-12-20 |
| C-18 | `fieldjay-coding --help` prints a one-line usage and exits 2, and that line leaves some commands out. | README.md | `engine/tests/fieldjay_coding_due.rs::only_due_with_no_argument_is_a_command`<br>`engine/tests/fieldjay_coding_event.rs::a_wrong_argument_after_event_exits_1_and_another_word_is_the_usage_error` | 2026-12-20 |
| C-19 | `due`: print the reminders that are due. | README.md | `engine/tests/fieldjay_coding_due.rs::due_withholds_agent_made_text_and_prints_no_close_command` | 2026-12-20 |
| C-20 | Prints nothing when none are. | README.md | `engine/tests/fieldjay_coding_due.rs::due_prints_nothing_when_nothing_is_due_and_makes_the_file_private` | 2026-12-20 |
| C-21 | `waiting`: list open reminders (terminal only). | README.md | `engine/tests/fieldjay_coding_waiting.rs::waiting_on_a_terminal_lists_open_reminders_oldest_first_and_withholds_agent_text_until_adopted`<br>`engine/tests/fieldjay_coding_waiting.rs::waiting_refuses_and_shows_nothing_unless_its_input_and_output_are_a_terminal` | 2026-12-20 |
| C-22 | `ack`, `cancel`, `rearm`, `adopt`, `unadopt <id>`: change a reminder. | README.md | `engine/tests/fieldjay_coding_terminal.rs::ack_on_a_terminal_stores_one_verified_request_after_the_id_is_typed_again`<br>`engine/tests/fieldjay_coding_terminal.rs::unadopt_rearm_and_cancel_on_a_terminal_each_store_their_own_request`<br>`engine/src/bin/fieldjay-coding/main.rs::close_on_stores_a_verified_request_only_after_the_id_is_typed_again`<br>`engine/src/bin/fieldjay-coding/main.rs::close_on_unadopt_takes_an_adoption_back_and_changes_nothing_when_not_adopted` | 2026-12-20 |
| C-23 | Each needs a terminal and asks you to type the id again. | README.md | `engine/tests/fieldjay_coding_close.rs::close_commands_refuse_without_a_terminal_and_store_nothing`<br>`engine/tests/fieldjay_coding_terminal.rs::a_close_command_refuses_when_its_output_is_not_a_terminal`<br>`engine/tests/fieldjay_coding_terminal.rs::a_close_command_refuses_when_its_input_is_not_a_terminal`<br>`engine/tests/fieldjay_coding_terminal.rs::ack_on_a_terminal_stores_nothing_when_another_id_is_typed`<br>`engine/src/bin/fieldjay-coding/main.rs::close_on_stores_a_verified_request_only_after_the_id_is_typed_again`<br>`engine/src/bin/fieldjay-coding/main.rs::close_on_unadopt_takes_an_adoption_back_and_changes_nothing_when_not_adopted` | 2026-12-20 |
| C-24 | `event prompt\|tool`: the recorder. | README.md | `engine/tests/fieldjay_coding_event.rs::a_prompt_and_a_tool_result_are_each_stored_once_untrusted_and_silently` | 2026-12-20 |
| C-25 | Reads one Claude Code hook input on standard input and stores at most one event. | README.md | `engine/tests/fieldjay_coding_event.rs::a_prompt_and_a_tool_result_are_each_stored_once_untrusted_and_silently`<br>`engine/tests/fieldjay_coding_event.rs::a_skipped_call_makes_no_file`<br>`engine/tests/fieldjay_coding_event.rs::a_refused_input_exits_1_with_its_reason_and_makes_no_file` | 2026-12-20 |
| C-64 | `event tool-failure`: the same recorder for a failed tool call. | README.md | `engine/tests/fieldjay_coding_event_failure.rs::a_failed_call_is_stored_once_as_untrusted_tool_output` | 2026-12-23 |
| C-65 | It stores the error text of the call, as a list of its words. | README.md | `engine/tests/fieldjay_coding_event_failure.rs::a_failed_call_is_stored_once_as_untrusted_tool_output` | 2026-12-23 |
| C-26 | `growth`: read-only report of how many events are stored and how big the files are. | README.md | `engine/tests/fieldjay_coding_growth.rs::growth_counts_the_coding_audience_s_events_and_body_bytes_per_kind_and_prints_no_text`<br>`engine/tests/fieldjay_coding_growth.rs::growth_changes_no_byte_of_the_file_or_its_log_and_makes_or_removes_no_file` | 2026-12-20 |
| C-27 | `mcp`: the MCP server with three tools, `create`, `list` and `get`. | README.md | `engine/src/bin/fieldjay-coding/mcp.rs::mcp_offers_create_get_and_list_and_nothing_else` | 2026-12-20 |
| C-28 | It cannot close a reminder. | README.md | `engine/src/bin/fieldjay-coding/mcp.rs::mcp_offers_create_get_and_list_and_nothing_else` | 2026-12-20 |
| C-30 | `delete <event-id>` removes one. | README.md | `engine/tests/fieldjay_coding_delete.rs::delete_of_one_event_id_deletes_only_that_recorded_event`<br>`engine/src/delete.rs::one_event_is_deleted_alone_with_its_fire_and_a_later_event_does_not_fire_its_reminder_again` | 2026-12-20 |
| C-31 | It needs a terminal and asks you to type the argument again. | README.md | `engine/tests/fieldjay_coding_delete.rs::delete_refuses_when_its_output_or_its_input_is_not_a_terminal`<br>`engine/tests/fieldjay_coding_delete.rs::delete_deletes_nothing_when_another_word_is_typed` | 2026-12-20 |
| C-32 | In one transaction it turns on SQLite's `secure_delete`, deletes the events, and works out the reminders again from what is left. | README.md | `engine/src/delete.rs::secure_delete_zeroes_the_deleted_text_when_every_row_on_its_pages_goes`<br>`engine/src/delete.rs::a_reminder_a_deleted_event_fired_waits_for_its_cue_again`<br>`engine/src/delete.rs::a_log_that_cannot_be_replayed_deletes_nothing`<br>`engine/src/delete.rs::after_any_delete_no_recorded_event_is_left_no_trigger_is_missing_and_a_rebuild_changes_nothing` | 2026-12-20 |
| C-33 | Then it runs `VACUUM` and `PRAGMA wal_checkpoint(TRUNCATE)`. | README.md | `engine/src/delete.rs::scrub_removes_the_deleted_text_from_every_file_unless_another_connection_reads`<br>`engine/src/delete.rs::scrub_also_removes_text_deleted_earlier_without_secure_delete` | 2026-12-20 |
| C-36 | The deletion-canary repo, linked below, does it in Docker. | README.md | `canary:abhisheksharma001/deletion-canary@fc67bd6` | 2026-12-14 |
| C-37 | If another program has the database open, for example a running Claude Code session, the compaction or the checkpoint can fail. | README.md | `engine/src/delete.rs::scrub_removes_the_deleted_text_from_every_file_unless_another_connection_reads`<br>`engine/tests/fieldjay_coding_delete.rs::delete_says_so_when_another_program_reads_the_file_and_the_same_command_again_finishes` | 2026-12-20 |
| C-38 | The text may then still be in the file, the command says so and exits 1. | README.md | `engine/tests/fieldjay_coding_delete.rs::delete_says_so_when_another_program_reads_the_file_and_the_same_command_again_finishes`<br>`engine/src/bin/fieldjay-coding/main.rs::the_receipt_names_each_scrub_outcome_and_where_text_may_be_left` | 2026-12-20 |
| C-39 | Close the sessions and run the same command again. | README.md | `engine/tests/fieldjay_coding_delete.rs::delete_says_so_when_another_program_reads_the_file_and_the_same_command_again_finishes` | 2026-12-20 |
| C-41 | The text of reminders is not deleted. | README.md | `engine/tests/fieldjay_coding_delete.rs::delete_recorded_on_a_terminal_deletes_both_events_and_their_text_after_the_word_is_typed_again`<br>`engine/src/delete.rs::deleting_the_recorded_events_keeps_every_other_row_of_the_log` | 2026-12-20 |
| C-42 | Tested in https://github.com/abhisheksharma001/deletion-canary, a Docker test that scans the files after a delete. | README.md | `canary:abhisheksharma001/deletion-canary@fc67bd6` | 2026-12-14 |
| C-43 | It is two programs, both written in Rust: `fieldjay-coding` for Claude Code, and `fieldjay-file`. | README.md | `engine/tests/fieldjay_coding_event.rs::a_prompt_and_a_tool_result_are_each_stored_once_untrusted_and_silently`<br>`engine/tests/fieldjay_file_record.rs::a_record_is_the_current_fact_and_a_repeat_stores_nothing` | 2026-12-20 |
| C-44 | Matching is on whole words and ignores letter case. | README.md | `engine/src/lib.rs::later_event_with_every_word_fires_once`<br>`engine/src/lib.rs::event_missing_a_word_does_not_fire` | 2026-12-20 |
| C-45 | It has been built and run on Linux, in Docker, by the deletion-canary repo linked below. | README.md | `canary:abhisheksharma001/deletion-canary@fc67bd6` | 2026-12-14 |
| C-46 | `delete recorded` removes the prompts and tool results that `fieldjay-coding` recorded. | README.md | `engine/tests/fieldjay_coding_delete.rs::delete_recorded_on_a_terminal_deletes_both_events_and_their_text_after_the_word_is_typed_again`<br>`engine/src/delete.rs::deleting_the_recorded_events_keeps_every_other_row_of_the_log` | 2026-12-20 |
| C-47 | **Facts file.** `fieldjay-file record` writes one fact into a file you name. | README.md | `engine/tests/fieldjay_file_record.rs::a_record_is_the_current_fact_and_a_repeat_stores_nothing` | 2026-12-20 |
| C-48 | A later fact for the same subject becomes the current one, and the older value stays in the file. | README.md | `engine/tests/fieldjay_file_record.rs::a_record_is_the_current_fact_and_a_repeat_stores_nothing`<br>`engine/src/fact.rs::a_second_fact_keeps_the_old_value_and_the_current_read_skips_it` | 2026-12-20 |
| C-49 | `fieldjay-file ask` takes one word and, when one current fact has it in its subject, prints that fact's value and date. | README.md | `engine/tests/fieldjay_file_record.rs::ask_returns_one_line_and_refuses_the_coding_agent_database`<br>`engine/src/fact.rs::one_spoken_word_returns_the_current_line_and_its_date` | 2026-12-20 |
| C-50 | Then it reads `coding.db`, `coding.db-wal` and `coding.db-shm` back and searches them for 16-byte pieces of the deleted events' stored text and of their session, folder and trace values. | README.md | `engine/src/bin/fieldjay-coding/main.rs::a_full_delete_prints_the_clean_line_then_the_scan_and_passes`<br>`engine/src/bin/fieldjay-coding/main.rs::the_reader_case_now_reports_deleted_text_found_by_the_scan_and_is_not_clean`<br>`engine/src/bin/fieldjay-coding/main.rs::the_scan_not_the_scrub_says_not_clean_when_deleted_text_is_where_compaction_does_not_reach`<br>`engine/src/scan.rs::a_planted_window_in_a_real_coding_db_is_found`<br>`engine/src/scan.rs::a_planted_window_in_a_real_wal_is_found_through_a_handle_opened_before_the_connection_dropped`<br>`engine/src/scan.rs::a_planted_window_in_a_shm_file_is_found` | 2026-12-21 |
| C-51 | It prints counts per file, never the text, and exits 0 only if both steps finished, nothing was found and the search's own checks held. | README.md | `engine/src/bin/fieldjay-coding/main.rs::the_reader_case_now_reports_deleted_text_found_by_the_scan_and_is_not_clean`<br>`engine/src/bin/fieldjay-coding/main.rs::the_scan_not_the_scrub_says_not_clean_when_deleted_text_is_where_compaction_does_not_reach`<br>`engine/src/bin/fieldjay-coding/main.rs::a_full_delete_prints_the_clean_line_then_the_scan_and_passes`<br>`engine/tests/fieldjay_coding_delete.rs::delete_says_so_when_another_program_reads_the_file_and_the_same_command_again_finishes` | 2026-12-21 |
| C-52 | A deleted text under 16 bytes, or a piece that a kept row also holds, is not searched for, and the command prints how many. | README.md | `engine/src/bin/fieldjay-coding/main.rs::a_delete_of_only_short_or_kept_text_says_the_scan_had_nothing_to_search_for`<br>`engine/src/bin/fieldjay-coding/main.rs::a_kept_row_in_the_same_session_does_not_make_the_delete_fail`<br>`engine/src/bin/fieldjay-coding/main.rs::a_delete_of_only_low_variety_or_kept_text_also_has_nothing_to_search_for` | 2026-12-21 |
| C-53 | When it searched for no piece of the deleted prompts and tool results themselves, it says so instead of saying the text is gone. | README.md | `engine/src/bin/fieldjay-coding/main.rs::a_delete_of_only_short_or_kept_text_says_the_scan_had_nothing_to_search_for`<br>`engine/src/bin/fieldjay-coding/main.rs::a_short_deleted_body_with_a_searchable_trace_left_still_has_nothing_of_the_text_to_search_for` | 2026-12-21 |
| C-54 | The command tries up to three times in all before it gives up. | README.md | `engine/src/delete.rs::the_scrub_is_tried_again_only_while_a_reader_holds_and_at_most_the_given_number_of_times`<br>`engine/src/bin/fieldjay-coding/main.rs::a_reader_that_ends_between_tries_lets_the_same_run_complete_and_pass`<br>`engine/src/bin/fieldjay-coding/main.rs::a_reader_held_through_every_try_is_not_clean_and_the_scan_counts_what_is_left` | 2026-12-23 |
| C-55 | A rerun with nothing left to delete has no deleted text to search for: it says the search did not run and never says the text is gone. | README.md | `engine/tests/fieldjay_coding_delete.rs::delete_says_so_when_another_program_reads_the_file_and_the_same_command_again_finishes`<br>`engine/src/bin/fieldjay-coding/main.rs::a_rerun_after_a_reader_says_the_scan_did_not_run_and_never_prints_the_clean_line` | 2026-12-23 |
| C-56 | The command names, by id and state and never with its text, each kept reminder and fact that holds a copy of 23 bytes or more of the deleted text as it was stored (a tool result is stored as its list of words); a shorter or reworded copy can be missed. | README.md | `engine/src/bin/fieldjay-coding/main.rs::a_reminder_made_from_a_deleted_prompts_words_is_named_by_id_and_its_text_is_not_printed`<br>`engine/src/bin/fieldjay-coding/main.rs::a_kept_fact_is_named_as_current_or_replaced_and_its_subject_and_value_are_not_printed`<br>`engine/src/bin/fieldjay-coding/main.rs::every_kept_copy_of_one_window_is_named_not_only_the_first`<br>`engine/src/delete.rs::the_report_names_each_kept_reminder_and_fact_that_holds_a_window_of_a_deleted_body_and_no_other`<br>`engine/src/delete.rs::every_verbatim_copy_of_23_bytes_of_a_stored_body_is_named_at_any_offset` | 2026-12-23 |
| C-57 | `delete recorded --older-than <days>` removes only the recorded prompts and tool results stored more than that many days ago, and asks you to type the number again. | README.md | `engine/src/bin/fieldjay-coding/main.rs::an_old_prompt_that_fired_an_open_reminder_is_kept_and_counted_and_the_reminder_stays_due`<br>`engine/src/bin/fieldjay-coding/main.rs::any_answer_but_the_same_number_deletes_nothing`<br>`engine/src/delete.rs::an_old_event_that_fired_an_open_reminder_is_kept_and_the_reminder_stays_due`<br>`engine/src/delete.rs::an_age_limit_deletes_only_the_pairs_own_old_events`<br>`engine/tests/fieldjay_coding_delete_older.rs::an_older_than_run_on_a_terminal_deletes_the_old_prompt_and_keeps_the_one_an_open_reminder_needs` | 2026-12-23 |
| C-58 | It refuses a missing number, and anything but a whole number from 1 to 36500, and deletes nothing: there is no default. | README.md | `engine/src/bin/fieldjay-coding/main.rs::the_number_of_days_is_required_and_is_a_whole_number_from_1_to_36500`<br>`engine/tests/fieldjay_coding_delete_older.rs::a_missing_or_wrong_number_of_days_is_refused_before_anything_is_opened`<br>`engine/tests/fieldjay_coding_delete_older.rs::a_refused_number_deletes_nothing_from_a_file_that_holds_old_records` | 2026-12-23 |
| C-59 | It keeps an old prompt or tool result that fired a reminder that is still open, so that reminder stays due, and prints how many it kept. | README.md | `engine/src/bin/fieldjay-coding/main.rs::an_old_prompt_that_fired_an_open_reminder_is_kept_and_counted_and_the_reminder_stays_due`<br>`engine/src/bin/fieldjay-coding/main.rs::with_nothing_old_enough_but_what_an_open_reminder_needs_it_asks_nothing_and_says_why`<br>`engine/src/delete.rs::an_old_event_that_fired_an_open_reminder_is_kept_and_the_reminder_stays_due`<br>`engine/src/delete.rs::the_counts_before_an_age_limited_delete_are_what_it_deletes_and_no_open_reminder_loses_its_fire`<br>`engine/tests/fieldjay_coding_delete_older.rs::an_older_than_run_on_a_terminal_deletes_the_old_prompt_and_keeps_the_one_an_open_reminder_needs` | 2026-12-23 |
| C-60 | Last, it prints a fixed-format receipt block, from the line `fieldjay-coding delete receipt v1` to the line `end of delete receipt v1`, in every form and also when nothing was left to delete. | README.md | `engine/tests/fieldjay_coding_receipt.rs::the_receipt_of_each_delete_form_holds_no_canary_string_no_deleted_id_and_no_hash`<br>`engine/tests/fieldjay_coding_receipt.rs::a_rerun_with_nothing_left_prints_a_receipt_that_says_the_scan_did_not_run_with_a_new_id`<br>`engine/tests/fieldjay_coding_delete.rs::delete_recorded_on_a_terminal_deletes_both_events_and_their_text_after_the_word_is_typed_again`<br>`engine/src/bin/fieldjay-coding/main.rs::a_rerun_after_a_reader_says_the_scan_did_not_run_and_never_prints_the_clean_line`<br>`engine/src/receipt.rs::every_form_compaction_and_scan_keeps_the_byte_rules_and_the_same_line_keys` | 2026-12-23 |
| C-61 | The block holds a random id, the time the run started, the counts deleted, each file's size and what the search found (or that the file was not scanned), the result, the program version and the file layout number, the redaction limit, and what the command cannot reach. | README.md | `engine/src/receipt.rs::a_clean_run_renders_exactly_this_block`<br>`engine/src/receipt.rs::an_unreadable_scan_counts_the_windows_it_made_and_no_file_or_control`<br>`engine/src/bin/fieldjay-coding/main.rs::a_receipt_of_a_scan_that_cannot_read_the_files_still_counts_the_windows_it_made`<br>`engine/src/bin/fieldjay-coding/main.rs::the_receipt_block_counts_what_the_lines_above_it_count`<br>`engine/src/bin/fieldjay-coding/main.rs::the_one_event_receipt_names_no_id_and_the_age_receipt_names_its_days_and_what_it_kept`<br>`engine/tests/fieldjay_coding_receipt.rs::a_rerun_with_nothing_left_prints_a_receipt_that_says_the_scan_did_not_run_with_a_new_id` | 2026-12-23 |
| C-62 | It holds none of the deleted text, no deleted event id, and no run of 16 or more hex digits but its own random id. | README.md | `engine/tests/fieldjay_coding_receipt.rs::the_receipt_of_each_delete_form_holds_no_canary_string_no_deleted_id_and_no_hash`<br>`engine/src/bin/fieldjay-coding/main.rs::the_receipt_block_counts_what_the_lines_above_it_count` | 2026-12-23 |
| C-63 | The receipt block is not signed, and the command does not store it: copy it from the terminal to keep it. | README.md | `engine/tests/fieldjay_coding_receipt.rs::a_delete_stores_no_receipt_no_file_and_no_row`<br>`engine/src/receipt.rs::a_clean_run_renders_exactly_this_block` | 2026-12-23 |

## Not claims

| sentence | reason |
|---|---|
| Fieldjay | Heading. |
| Status | Heading. |
| Build | Heading. |
| Commands | Heading. |
| Deleting data | Heading. |
| More | Heading. |
| Licence | Heading. |
| Memory for AI agents. | What the project is for; no behaviour. What it does today is in the next sentences. |
| (Older documents in this repository call it FAUNA, its internal name.) | Says what older documents call the project; no behaviour. |
| Early and pre-release. | Release status; no behaviour. |
| The version is 0.0.0, there are no releases, no installer and no published package. | Release status (version, releases, installer, package); no behaviour. |
| You build it yourself. | Instruction. |
| What works today: | Lead-in to the list; each item has its own row. |
| **Delete.** See below. | Pointer to the Deleting data section. |
| Not built: searching the prompts and tool results it recorded, and any agent other than Claude Code. | A limit: says what is not built. `fieldjay-coding` has no command that searches recorded events (the README's command list is read from the source); a test cannot show an absence. |
| Hook setup was checked in the terminal. | Says what was checked by hand (`docs/coding-agent-setup.md`, sections 4.1 and 4.2); it is a record of a check, not a program behaviour. |
| In the VS Code extension and the Claude desktop app, hook error notices were checked in session transcripts and logs, not by looking at the screen. | Says how a check was made by hand (`docs/coding-agent-setup.md`, section 4.3); it is a record of a check, not a program behaviour. The setup document holds what the check found. |
| Details: [`docs/coding-agent-setup.md`](docs/coding-agent-setup.md). | Link. |
| You need a Rust toolchain (built here with Rust 1.98). | Build requirement. |
| From the repository root: | Lead-in to a command. |
| The program is `engine/target/release/fieldjay-coding`. | Names cargo's output path for the build command above; no program behaviour. |
| The list below is read from the source. | Says how the list was made. |
| Only in a `--features mcp` build. | A limit: says where the command is absent. |
| `delete recorded\|<event-id>` and `delete recorded --older-than <days>`: see the next section. | Pointer to the next section. |
| Limits, stated plainly: | Lead-in to the list of limits. |
| It cannot know what an earlier failed run left behind. | A limit. |
| It reaches nothing outside its own database: Claude Code's own session transcripts, the copy already sent to the model provider, backups and snapshots, and old disk blocks the filesystem keeps. | A limit. |
| It was written by the same author and covers the prompt channel only. | Authorship and scope of the canary repo; a limit. |
| [`PRD.md`](PRD.md) is the product requirements document, and [`docs/steps.md`](docs/steps.md) records each built step and its proof. | Pointer to other documents. |
| Parts of these documents describe planned work. | Warning about other documents. |
| MIT. See [`LICENSE`](LICENSE). | Licence. |

## Unbacked

| sentence | why no test backs it | follow-up |
|---|---|---|
