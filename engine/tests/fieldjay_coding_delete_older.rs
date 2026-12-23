//! `fieldjay-coding delete recorded --older-than <days>` (P13 feature 3,
//! IP-12), run as the real program: the refusals without a terminal, and a
//! run under the system `script` command as `fieldjay_coding_delete.rs` runs
//! the delete (a real pseudo-terminal, no crate). Each test has its own `HOME`
//! and made-up values. The helpers are copies of that file's, which is locked.

use fieldjay_engine::{intend, open_shared, IntendReport, IntentionCue, NewSourceEvent, SourceTrust};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(20);
/// The refusal of a missing or wrong number of days, on standard error.
const REFUSED: &str = "fieldjay-coding: delete recorded --older-than needs one whole number of days, from 1 to 36500, written in digits only; there is no default; nothing was deleted\n";
/// The refusal without a terminal, as for `delete recorded`.
const NO_TERMINAL: &str = "fieldjay-coding: delete needs a terminal for its input and its output; nothing was deleted\n";
/// Made-up values no redaction rule knows, so the recorder stores them: one
/// in the old prompt that goes, one in the old tool result that stays.
const IN_PROMPT: &str = "zqxjolderp1 moves to the night batch";
const IN_TOOL: &str = "zqxjoldert1";
const CLEAN: &str = "The file was compacted and its write-ahead log emptied: deleted text is no longer in coding.db, coding.db-wal or coding.db-shm.\n";
const COMPACTED: &str = "The file was compacted and its write-ahead log emptied.\n";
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
/// A store time older than any limit these tests pass.
const LONG_AGO: &str = "2000-01-01T00:00:00Z";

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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-delete-older-{name}-{}", std::process::id()));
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
/// `cc-prompt-p1`; a verified word reminder `evt_do_1` on `deploy staging`;
/// the recorded tool result `cc-tool-t1`, which fires it; and the recorded
/// prompt `cc-prompt-p2`. The first prompt and the tool result are stored
/// `LONG_AGO`; the second prompt now. Returned open.
fn home_with_old_records(name: &str) -> (Home, rusqlite::Connection) {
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
        event_id: "evt_do_1",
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
    let mut young = hook("UserPromptSubmit");
    young["prompt_id"] = "p2".into();
    young["prompt"] = "a young prompt that stays".into();
    record(&home, "prompt", &young);
    for id in ["cc-prompt-p1", "cc-tool-t1"] {
        let changed = conn
            .execute("UPDATE source_event SET recorded_at = ?1 WHERE event_id = ?2", (LONG_AGO, id))
            .expect("update");
        assert_eq!(changed, 1, "{id}");
    }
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

/// Runs the program with `args`, no terminal, this `HOME`; returns the exit
/// code, standard output and standard error.
fn run(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"))
        .args(args)
        .env("HOME", home)
        .stdin(Stdio::null())
        .output()
        .expect("run fieldjay-coding");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("utf-8"),
        String::from_utf8(output.stderr).expect("utf-8"),
    )
}

fn event_ids(conn: &rusqlite::Connection) -> Vec<String> {
    let mut statement = conn.prepare("SELECT event_id FROM source_event ORDER BY seq").expect("prepare");
    statement.query_map([], |row| row.get(0)).expect("query").collect::<Result<_, _>>().expect("rows")
}

fn state(conn: &rusqlite::Connection) -> (String, Option<String>) {
    conn.query_row("SELECT state, fired_by_event_id FROM intention WHERE intention_id = 'evt_do_1'", [], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })
    .expect("state")
}

/// How often `value` is in `coding.db`, its `-wal`, and its `-shm`, counted
/// by a child process, so this process closes no descriptor on them
/// (sqlite.org/howtocorrupt.html, section 2.2).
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

/// The number of days after `--older-than` in each refused form.
const REFUSED_FORMS: [&[&str]; 6] = [&[], &["0"], &["-3"], &["abc"], &["36501"], &["30", "31"]];

#[test]
fn a_missing_or_wrong_number_of_days_is_refused_before_anything_is_opened() {
    let home = home("refused");
    for days in REFUSED_FORMS {
        let mut args = vec!["delete", "recorded", "--older-than"];
        args.extend(days);
        let (code, stdout, stderr) = run(&home, &args);
        assert_eq!((code, stdout.as_str(), stderr.as_str()), (Some(1), "", REFUSED), "{args:?}");
        // No folder and no file were made.
        assert!(!home.join(".fieldjay").exists(), "{args:?}");
    }
    // A good number without a terminal: the delete's own refusal, still
    // before the file is opened.
    let (code, stdout, stderr) = run(&home, &["delete", "recorded", "--older-than", "30"]);
    assert_eq!((code, stdout.as_str(), stderr.as_str()), (Some(1), "", NO_TERMINAL));
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn a_refused_number_deletes_nothing_from_a_file_that_holds_old_records() {
    let (home, conn) = home_with_old_records("refused-with-records");
    let before = event_ids(&conn);
    assert_eq!(before, ["cc-prompt-p1", "evt_do_1", "cc-tool-t1", "cc-prompt-p2"]);
    for days in REFUSED_FORMS {
        let line = format!(r#"exec "$PROGRAM" delete recorded --older-than {}"#, days.join(" "));
        let (code, shown) = on_terminal(&home, &line, Some("30"));
        assert_eq!(code, Some(1), "{line} {shown:?}");
        assert!(shown.contains(REFUSED.trim_end()), "{line} {shown:?}");
        assert!(!shown.contains("This deletes"), "{line} {shown:?}");
        assert_eq!(event_ids(&conn), before, "{line}");
    }
    assert!(hits(&home, IN_PROMPT).iter().sum::<usize>() > 0);
    drop(conn);
}

#[test]
fn an_older_than_run_on_a_terminal_deletes_the_old_prompt_and_keeps_the_one_an_open_reminder_needs() {
    let (home, conn) = home_with_old_records("terminal");
    assert_eq!(state(&conn), ("fired".to_string(), Some("cc-tool-t1".to_string())));
    let line = r#"exec "$PROGRAM" delete recorded --older-than 30 2> "$HOME/stderr""#;
    let (code, shown) = on_terminal(&home, line, Some("30"));
    assert_eq!(code, Some(0), "{shown:?}");
    assert!(
        shown.starts_with("This deletes 1 recorded prompt(s) and 0 recorded tool result(s) of this coding agent stored more than 30 day(s) ago, as counted now, and keeps 1 older one(s) that fired a reminder that is still open, so that it stays due; the receipt counts what was deleted."),
        "{shown:?}"
    );
    assert!(shown.contains("To delete, type 30 again: "), "{shown:?}");
    assert!(
        shown.contains(&format!("Deleted 1 recorded prompt(s) and 0 recorded tool result(s) stored more than 30 day(s) ago; kept 1 older one(s) that fired a reminder that is still open.\n{CLEAN}")),
        "{shown:?}"
    );
    assert!(before_receipt(&shown).ends_with("Recording goes on: events recorded after this are kept.\n"), "{shown:?}");
    assert_eq!(std::fs::read(home.join("stderr")).expect("stderr"), b"");
    // The old prompt went; the old tool result that fired the open reminder
    // and the young prompt stayed; the reminder keeps its fire.
    assert_eq!(event_ids(&conn), ["evt_do_1", "cc-tool-t1", "cc-prompt-p2"]);
    assert_eq!(state(&conn), ("fired".to_string(), Some("cc-tool-t1".to_string())));
    assert_eq!(hits(&home, IN_PROMPT), [0, 0, 0]);
    assert!(hits(&home, IN_TOOL).iter().sum::<usize>() > 0);
    // No deleted id or text, and no text of what was kept, is printed.
    for value in ["cc-prompt-p1", IN_PROMPT, IN_TOOL] {
        assert!(!shown.contains(value), "{value} printed: {shown:?}");
    }
    // The same command again: nothing old enough is left but the kept one;
    // nothing is asked, the scan does not run, no clean line.
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" delete recorded --older-than 30"#, None);
    assert_eq!(code, Some(0), "{shown:?}");
    assert!(
        shown.starts_with(&format!("No recorded prompt or tool result of this coding agent stored more than 30 day(s) ago is left to delete; 1 older one(s) are kept because they fired a reminder that is still open.\n{COMPACTED}{NOT_RUN}")),
        "{shown:?}"
    );
    assert!(!shown.contains(CLEAN), "{shown:?}");
    assert_eq!(event_ids(&conn), ["evt_do_1", "cc-tool-t1", "cc-prompt-p2"]);
    drop(conn);
}

/// A panic must not leave the home folder behind: its removal is not at the
/// end of the test's body, where a failed assertion skips it.
#[test]
fn home_folder_is_removed_after_panic() {
    let path = std::env::temp_dir().join(format!("fieldjay-coding-delete-older-drop-check-{}", std::process::id()));
    let result = std::panic::catch_unwind(|| {
        let home = home("drop-check");
        std::fs::write(home.join("marker"), "x").expect("marker");
        assert!(path.join("marker").exists(), "{}", path.display());
        panic!("on purpose");
    });
    let panic = result.expect_err("the closure panics");
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"on purpose"));
    assert!(!path.exists(), "left behind: {}", path.display());
}
