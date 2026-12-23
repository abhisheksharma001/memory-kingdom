//! `fieldjay-coding delete recorded|<event-id>` (F-51.8f), run under the
//! system `script` command as F-51.6c runs the close commands: a real
//! pseudo-terminal, no crate. Each test has its own `HOME` and made-up values.

use fieldjay_engine::{intend, open_shared, IntendReport, IntentionCue, NewSourceEvent, SourceTrust};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(20);
const REFUSAL: &str = "fieldjay-coding: delete needs a terminal for its input and its output; nothing was deleted\n";
/// Made-up values no redaction rule knows, so the recorder stores them: one
/// in the recorded prompt, one in the recorded tool result.
const IN_PROMPT: &str = "zqxjcanaryp1";
const IN_TOOL: &str = "zqxjcanaryt1";
/// The receipt's line when deleted text may be left in the file.
const LEFT: &str = "Another program has the file open (a running Claude Code session), so the file was not compacted or its write-ahead log not emptied: deleted text may still be in coding.db and coding.db-wal. Close the sessions and run the same command again.\n";
/// The receipt's line when it is not.
const CLEAN: &str = "The file was compacted and its write-ahead log emptied: deleted text is no longer in coding.db, coding.db-wal or coding.db-shm.\n";
/// The receipt's line when the file was compacted, with no claim about the
/// bytes.
const COMPACTED: &str = "The file was compacted and its write-ahead log emptied.\n";
/// A run with nothing left to delete has no deleted text to scan for (P13
/// section 5, open decision D-3).
const NOT_RUN: &str = "scan: not run, deleted text is no longer known\n";
/// The receipt block's fixed first and last lines (P13 IP-19).
const RECEIPT_FIRST: &str = "fieldjay-coding delete receipt v1\n";
const RECEIPT_LAST: &str = "end of delete receipt v1\n";

/// What a delete printed before its receipt block, which a run that reaches
/// the file prints last (P13 IP-19, owner decision of 2026-12-23). Panics
/// unless exactly one block is there, it runs from its first line to its last
/// line with nothing after it, and it keeps the byte rules: ASCII, `\n` line
/// ends, no tab, no carriage return, no empty line, no trailing space.
fn before_receipt(shown: &str) -> &str {
    let start = shown.find(RECEIPT_FIRST).unwrap_or_else(|| panic!("no receipt block: {shown:?}"));
    assert!(start == 0 || shown[..start].ends_with('\n'), "the block starts mid-line: {shown:?}");
    let block = &shown[start..];
    assert_eq!(block.matches(RECEIPT_FIRST).count(), 1, "{shown:?}");
    assert_eq!(block.matches(RECEIPT_LAST).count(), 1, "{shown:?}");
    assert!(block.ends_with(&format!("\n{RECEIPT_LAST}")), "something after the block: {shown:?}");
    assert!(block.is_ascii() && !block.contains('\t') && !block.contains('\r'), "{block:?}");
    for line in block.split_terminator('\n') {
        assert!(!line.is_empty() && !line.ends_with(' '), "{line:?} in {block:?}");
    }
    &shown[..start]
}

/// A test's `HOME` folder. Dropping it removes the folder, so a failed
/// assertion or a panic cannot skip the removal.
struct Home(PathBuf);

impl std::ops::Deref for Home {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn home(name: &str) -> Home {
    let home = std::env::temp_dir().join(format!("fieldjay-coding-delete-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

/// Runs `fieldjay-coding event <channel>` with this `HOME` and `input` on
/// standard input, as the recorder hook does, and checks that it stored.
fn record(home: &Path, channel: &str, input: &serde_json::Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"))
        .args(["event", channel])
        .env("HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("run fieldjay-coding");
    child.stdin.take().expect("stdin").write_all(input.to_string().as_bytes()).expect("write");
    assert_eq!(child.wait().expect("wait").code(), Some(0));
}

/// A new `HOME` whose coding file holds, in this order: the recorded prompt
/// `cc-prompt-p1`; a verified word reminder `evt_dl_1` on `deploy staging`;
/// the recorded tool result `cc-tool-t1`, which fires it. Both recorded
/// events hold a made-up value (`IN_PROMPT`, `IN_TOOL`) and are stored by the program itself; the reminder
/// takes the principal the program stored them under. Returned open.
fn home_with_records(name: &str) -> (Home, rusqlite::Connection) {
    let home = home(name);
    let hook = |name: &str| serde_json::json!({"hook_event_name": name, "session_id": "ses_fake", "cwd": "/work/fake"});
    let mut prompt = hook("UserPromptSubmit");
    prompt["prompt_id"] = "p1".into();
    prompt["prompt"] = format!("note {IN_PROMPT}").into();
    record(&home, "prompt", &prompt);
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let principal: String = conn
        .query_row("SELECT principal_id FROM source_event WHERE event_id = 'cc-prompt-p1'", [], |row| row.get(0))
        .expect("principal");
    let create = NewSourceEvent {
        event_id: "evt_dl_1",
        body: "check the migration",
        occurred_at: "2020-01-01T00:00:00Z",
        session_id: "terminal",
        task_id: "",
        trace_ids: "[]",
        contract_version: "fieldjay-coding-0.1",
        kind: "intention.create",
        principal_id: &principal,
        audience: "claude-code",
        source_trust: SourceTrust::Verified,
    };
    let cue = IntentionCue::Words { words: &["deploy", "staging"], task_scope: None, expires_at: None };
    assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
    let mut tool = hook("PostToolUse");
    tool["tool_name"] = "Bash".into();
    tool["tool_use_id"] = "t1".into();
    tool["tool_input"] = serde_json::json!({"command": "cat notes"});
    tool["tool_response"] = serde_json::json!({"stdout": format!("deploy staging {IN_TOOL}")});
    record(&home, "tool", &tool);
    (home, conn)
}

fn script(line: &str) -> Command {
    let mut command = Command::new("script");
    if cfg!(target_os = "linux") {
        command.args(["-qec", line, "/dev/null"]);
    } else {
        command.args(["-q", "/dev/null", "/bin/sh", "-c", line]);
    }
    command
}

/// Runs `line` under `script` with this `HOME` and the program in
/// `$PROGRAM`, types `typed` once `again: ` is on the terminal, and returns
/// the exit code and what the terminal showed, without carriage returns.
fn on_terminal(home: &Path, line: &str, typed: Option<&str>) -> (Option<i32>, String) {
    let mut child = script(line)
        .env("HOME", home)
        .env("SHELL", "/bin/sh")
        .env("PROGRAM", env!("CARGO_BIN_EXE_fieldjay-coding"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run the system `script` command");
    let mut keyboard = child.stdin.take().expect("stdin");
    let mut screen = child.stdout.take().expect("stdout");
    let (send, receive) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        while let Ok(read @ 1..) = screen.read(&mut chunk) {
            let _ = send.send(chunk[..read].to_vec());
        }
    });
    let start = Instant::now();
    let mut shown = Vec::new();
    let mut typed = typed;
    let status = loop {
        if let Ok(bytes) = receive.recv_timeout(Duration::from_millis(10)) {
            shown.extend(bytes);
        }
        if let Some(text) = typed {
            if String::from_utf8_lossy(&shown).contains("again: ") {
                let _ = keyboard.write_all(format!("{text}\n").as_bytes());
                typed = None;
            }
        }
        if let Some(status) = child.try_wait().expect("try_wait") {
            break status;
        }
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("no exit after {DEADLINE:?}; the terminal showed {:?}", String::from_utf8_lossy(&shown));
        }
    };
    drop(keyboard);
    reader.join().expect("reader");
    shown.extend(receive.try_iter().flatten());
    (status.code(), String::from_utf8_lossy(&shown).replace('\r', ""))
}

fn event_ids(conn: &rusqlite::Connection) -> Vec<String> {
    let mut statement = conn.prepare("SELECT event_id FROM source_event ORDER BY seq").expect("prepare");
    statement.query_map([], |row| row.get(0)).expect("query").collect::<Result<_, _>>().expect("rows")
}

fn state(conn: &rusqlite::Connection) -> (String, Option<String>) {
    conn.query_row("SELECT state, fired_by_event_id FROM intention WHERE intention_id = 'evt_dl_1'", [], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })
    .expect("state")
}

/// How often `value` is in `coding.db`, its `-wal`, and its `-shm`, counted
/// by a child process. This test process never opens the files itself: its
/// `close()` would drop every POSIX lock its own connection holds on them
/// (sqlite.org/howtocorrupt.html, section 2.2), and the program would then
/// take itself for the file's last connection and empty the log on its own.
fn hits(home: &Path, value: &str) -> [usize; 3] {
    ["", "-wal", "-shm"].map(|suffix| {
        let file = home.join(format!(".fieldjay/coding.db{suffix}"));
        let out = Command::new("sh")
            .args(["-c", r#"if [ -f "$1" ]; then grep -a -o "$2" "$1" | wc -l; else echo 0; fi"#, "sh"])
            .arg(&file)
            .arg(value)
            .output()
            .expect("run sh");
        String::from_utf8_lossy(&out.stdout).trim().parse().expect("a count")
    })
}

fn total(counts: [usize; 3]) -> usize {
    counts.iter().sum()
}

#[test]
fn delete_refuses_when_its_output_or_its_input_is_not_a_terminal() {
    for (name, line) in [
        ("output-file", r#"exec "$PROGRAM" delete recorded > "$HOME/stdout""#),
        ("input-null", r#"exec "$PROGRAM" delete recorded < /dev/null"#),
    ] {
        let home = home(name);
        let (code, shown) = on_terminal(&home, line, None);
        assert_eq!(code, Some(1), "{shown:?}");
        assert!(shown.contains(REFUSAL), "{shown:?}");
        // Refused before the file is opened: no folder, no file.
        assert!(!home.join(".fieldjay").exists(), "{name}");
    }
    // On a file that holds records, nothing is deleted.
    let (home, conn) = home_with_records("refused-with-records");
    let (code, _) = on_terminal(&home, r#"exec "$PROGRAM" delete recorded < /dev/null"#, None);
    assert_eq!(code, Some(1));
    assert_eq!(event_ids(&conn), ["cc-prompt-p1", "evt_dl_1", "cc-tool-t1"]);
}

#[test]
fn delete_recorded_on_a_terminal_deletes_both_events_and_their_text_after_the_word_is_typed_again() {
    let (home, conn) = home_with_records("recorded");
    assert_eq!(state(&conn), ("fired".to_string(), Some("cc-tool-t1".to_string())));
    assert!(total(hits(&home, IN_PROMPT)) > 0 && total(hits(&home, IN_TOOL)) > 0);
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" delete recorded 2> "$HOME/stderr""#, Some("recorded"));
    assert_eq!(code, Some(0), "{shown:?}");
    assert!(
        shown.starts_with(
            "This deletes 1 recorded prompt(s) and 1 recorded tool result(s) of this coding agent, as counted now; the receipt counts what was deleted. Reminders are kept; a reminder one of them fired loses that fire, and an open one waits for its cue words again.\nTo delete, type recorded again: "
        ),
        "{shown:?}"
    );
    assert!(shown.contains(&format!("Deleted 1 recorded prompt(s) and 1 recorded tool result(s).\nReminder evt_dl_1: was fired by cc-tool-t1, now dormant.\n{CLEAN}")), "{shown:?}");
    assert!(before_receipt(&shown).contains("the copy Claude Code already sent to the model provider"), "{shown:?}");
    assert!(before_receipt(&shown).contains("kept in plain text under ~/.claude/projects for 30 days by default"), "{shown:?}");
    assert!(before_receipt(&shown).ends_with("Recording goes on: events recorded after this are kept.\n"), "{shown:?}");
    assert!(!shown.contains(IN_PROMPT) && !shown.contains(IN_TOOL), "{shown:?}");
    assert_eq!(event_ids(&conn), ["evt_dl_1"]);
    assert_eq!(state(&conn), ("dormant".to_string(), None));
    assert_eq!(std::fs::read(home.join("stderr")).expect("stderr"), b"");
    // Counted while this test's connection is still open, so the program was
    // not the file's last connection: its own scrub emptied the files.
    assert_eq!(hits(&home, IN_PROMPT), [0, 0, 0]);
    assert_eq!(hits(&home, IN_TOOL), [0, 0, 0]);
    drop(conn);
}

#[test]
fn delete_deletes_nothing_when_another_word_is_typed() {
    let (home, conn) = home_with_records("wrong-word");
    for typed in ["recorde", "Recorded", " recorded", "recorded ", ""] {
        let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" delete recorded"#, Some(typed));
        assert_eq!(code, Some(1), "{typed:?} {shown:?}");
        assert!(shown.ends_with("Not the same. Nothing was deleted.\n"), "{typed:?} {shown:?}");
    }
    assert_eq!(event_ids(&conn), ["cc-prompt-p1", "evt_dl_1", "cc-tool-t1"]);
    assert_eq!(state(&conn), ("fired".to_string(), Some("cc-tool-t1".to_string())));
}

#[test]
fn delete_of_one_event_id_deletes_only_that_recorded_event() {
    let (home, conn) = home_with_records("one");
    // Not a recorded event: the reminder's own create, and an unknown id.
    // Nothing is asked or deleted; the file is still compacted.
    for id in ["evt_dl_1", "cc-tool-none"] {
        let (code, shown) = on_terminal(&home, &format!(r#"exec "$PROGRAM" delete {id}"#), None);
        assert_eq!(code, Some(0), "{shown:?}");
        assert!(shown.starts_with(&format!("No recorded event {id} in this audience. Nothing was deleted.\n{COMPACTED}{NOT_RUN}")), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
    }
    assert_eq!(event_ids(&conn), ["cc-prompt-p1", "evt_dl_1", "cc-tool-t1"]);
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" delete cc-prompt-p1"#, Some("cc-prompt-p1"));
    assert_eq!(code, Some(0), "{shown:?}");
    assert!(shown.starts_with("This deletes 1 recorded prompt(s) and 0 recorded tool result(s)"), "{shown:?}");
    assert!(shown.contains(&format!("Deleted 1 recorded prompt(s) and 0 recorded tool result(s).\n{CLEAN}")), "{shown:?}");
    assert_eq!(event_ids(&conn), ["evt_dl_1", "cc-tool-t1"]);
    assert_eq!(state(&conn), ("fired".to_string(), Some("cc-tool-t1".to_string())));
    assert_eq!(hits(&home, IN_PROMPT), [0, 0, 0]);
    assert!(total(hits(&home, IN_TOOL)) > 0);
    drop(conn);
}

#[test]
fn delete_says_so_when_another_program_reads_the_file_and_the_same_command_again_finishes() {
    for (name, word, deleted, kept, again) in [
        ("reader-all", "recorded", vec![IN_PROMPT, IN_TOOL], vec![], "No recorded prompt or tool result of this coding agent is left to delete.\n"),
        ("reader-one", "cc-prompt-p1", vec![IN_PROMPT], vec![IN_TOOL], "No recorded event cc-prompt-p1 in this audience. Nothing was deleted.\n"),
    ] {
        let (home, conn) = home_with_records(name);
        // Everything is copied into coding.db first, as when the recorder's
        // short-lived programs close the file.
        let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0)).expect("checkpoint");
        assert_eq!(busy, 0);
        for value in &deleted {
            assert!(hits(&home, value)[0] > 0, "{name}");
        }
        conn.execute_batch("BEGIN; SELECT COUNT(*) FROM source_event;").expect("read");
        let line = format!(r#"exec "$PROGRAM" delete {word}"#);
        let (code, shown) = on_terminal(&home, &line, Some(word));
        assert_eq!(code, Some(1), "{name} {shown:?}");
        assert!(shown.contains("Deleted "), "{name} {shown:?}");
        assert!(shown.contains(LEFT), "{name} {shown:?}");
        // The deleted text is still in coding.db, as the line says.
        for value in &deleted {
            assert!(hits(&home, value)[0] > 0, "{name} {value}");
        }
        conn.execute_batch("COMMIT").expect("end read");
        // The same command again: nothing left to delete, nothing asked, the
        // file compacted and its log emptied. It no longer knows the deleted
        // text, so it scans nothing and never prints the clean line (P13
        // section 5 and section 8, open decision D-3).
        let (code, shown) = on_terminal(&home, &line, None);
        assert_eq!(code, Some(0), "{name} {shown:?}");
        assert!(shown.starts_with(&format!("{again}{COMPACTED}{NOT_RUN}")), "{name} {shown:?}");
        assert!(!shown.contains(CLEAN), "{name} {shown:?}");
        for value in &deleted {
            assert_eq!(hits(&home, value), [0, 0, 0], "{name} {value}");
        }
        for value in &kept {
            assert!(total(hits(&home, value)) > 0, "{name} {value}");
        }
        drop(conn);
    }
}

/// A panic must not leave the home folder behind: its removal is not at the
/// end of the test's body, where a failed assertion skips it.
#[test]
fn home_folder_is_removed_after_panic() {
    let path = std::env::temp_dir().join(format!("fieldjay-coding-delete-drop-check-{}", std::process::id()));
    let result = std::panic::catch_unwind(|| {
        let home = home("drop-check");
        std::fs::write(home.join("marker"), "x").expect("marker");
        assert!(path.join("marker").exists(), "{}", path.display());
        panic!("on purpose");
    });
    // The panic is the closure's own `panic!`, not a failed check before it.
    let panic = result.expect_err("the closure panics");
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"on purpose"));
    assert!(!path.exists(), "left behind: {}", path.display());
}
