//! The terminal check of the owner's close commands (F-51.6b), run under the
//! system `script` command, which gives the program a real pseudo-terminal
//! with no crate and no unsafe code (F-51.6c). `script` must be on `PATH`
//! (BSD `script` on macOS, util-linux `script` on Linux); without it these
//! tests fail, they do not skip. Each test has its own `HOME`. The same runs
//! pin what each command stores on that terminal and how a failed one exits.

use fieldjay_engine::{
    append_source_event, get_intention, intend, open_shared, AppendReport, IntendReport,
    IntentionCue, NewSourceEvent, SourceTrust,
};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long one run may take before `script` is killed and the test fails. A
/// run takes well under a second; this only stops a hang.
const DEADLINE: Duration = Duration::from_secs(20);

/// The end of the terminal check's refusal line.
const REFUSAL: &str = "needs a terminal for its input and its output; nothing was stored\n";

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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-terminal-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

/// Not a test. A new `HOME` whose coding file holds one `untrusted` time
/// reminder, `evt_ct_1`, due in 2020, whose text is `rotate the keys`; the
/// file is returned open.
fn home_with_reminder(name: &str) -> (Home, rusqlite::Connection) {
    let home = home(name);
    std::fs::create_dir_all(home.join(".fieldjay")).expect("folder");
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let create = NewSourceEvent {
        event_id: "evt_ct_1",
        body: "rotate the keys",
        occurred_at: "2020-01-01T00:00:00Z",
        session_id: "ses_test",
        task_id: "tsk_test",
        trace_ids: "[]",
        contract_version: "fieldjay-coding-test",
        kind: "intention.create",
        principal_id: "prn_abhishek",
        audience: "claude-code",
        source_trust: SourceTrust::Untrusted,
    };
    let cue = IntentionCue::DueAt { due_at: "2020-01-02T00:00:00Z" };
    assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
    (home, conn)
}

/// `script` running `/bin/sh -c line` on a new pseudo-terminal, its record
/// thrown away in `/dev/null`: util-linux's form on Linux (`-e`: exit with the
/// command's status, where without it `script` exits 0), BSD's otherwise.
fn script(line: &str) -> Command {
    let mut command = Command::new("script");
    if cfg!(target_os = "linux") {
        command.args(["-qec", line, "/dev/null"]);
    } else {
        command.args(["-q", "/dev/null", "/bin/sh", "-c", line]);
    }
    command
}

/// Runs `line` under `script` with this `HOME` and the program's path in
/// `$PROGRAM`, types `typed` and a line break once the id prompt is on the
/// terminal, and returns the exit code and what the terminal showed, with
/// carriage returns removed. Kills `script` and fails after `DEADLINE`.
fn on_terminal(home: &Path, line: &str, typed: Option<&str>) -> (Option<i32>, String) {
    let mut child = script(line)
        .env("HOME", home)
        .env("SHELL", "/bin/sh")
        .env("PROGRAM", env!("CARGO_BIN_EXE_fieldjay-coding"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run the system `script` command (BSD on macOS, util-linux on Linux)");
    // Kept open until `script` exits: at its end `script` sends the program an
    // end of file.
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
        if let Some(id) = typed {
            if String::from_utf8_lossy(&shown).contains("type its id again: ") {
                let _ = keyboard.write_all(format!("{id}\n").as_bytes());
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

#[test]
fn a_close_command_refuses_when_its_output_is_not_a_terminal() {
    let home = home("output-file");
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" adopt evt_any > "$HOME/stdout""#, None);
    assert_eq!(code, Some(1), "{shown:?}");
    assert!(shown.contains(&format!("fieldjay-coding: adopt {REFUSAL}")), "{shown:?}");
    assert_eq!(std::fs::read(home.join("stdout")).expect("stdout"), b"");
    // Refused before the file is opened: no folder, no file.
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn a_close_command_refuses_when_its_input_is_not_a_terminal() {
    let home = home("input-null");
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" adopt evt_any < /dev/null"#, None);
    assert_eq!(code, Some(1), "{shown:?}");
    assert!(shown.contains(&format!("fieldjay-coding: adopt {REFUSAL}")), "{shown:?}");
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn ack_on_a_terminal_stores_one_verified_request_after_the_id_is_typed_again() {
    let (home, conn) = home_with_reminder("both-ends");
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" ack evt_ct_1 2> "$HOME/stderr""#, Some("evt_ct_1"));
    assert_eq!(code, Some(0), "{shown:?}");
    assert!(
        shown.starts_with(
            "Reminder evt_ct_1: dormant, created untrusted, not adopted, due at 2020-01-02T00:00:00Z.\nText: rotate the keys\nTo acknowledge it, type its id again: "
        ),
        "{shown:?}"
    );
    assert!(shown.ends_with("Done: acknowledge evt_ct_1.\n"), "{shown:?}");
    let mut statement = conn
        .prepare("SELECT event_id, kind, source_trust, session_id FROM source_event WHERE kind <> 'intention.create'")
        .expect("prepare");
    let requests: Vec<(String, String, String, String)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    assert_eq!(requests.len(), 1, "{requests:?}");
    let (event_id, kind, trust, session) = &requests[0];
    assert!(event_id.starts_with("evt_fc_"), "{event_id:?}");
    assert_eq!((kind.as_str(), trust.as_str(), session.as_str()), ("intention.ack", "verified", "terminal"));
    let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_ct_1").expect("get").expect("record");
    assert_eq!(record.state, "acked");
    // Everything went to the terminal's output: nothing to standard error.
    assert_eq!(std::fs::read(home.join("stderr")).expect("stderr"), b"");
}

#[test]
fn ack_on_a_terminal_stores_nothing_when_another_id_is_typed() {
    let (home, conn) = home_with_reminder("wrong-id");
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" ack evt_ct_1"#, Some("evt_ct_2"));
    assert_eq!(code, Some(1), "{shown:?}");
    assert!(shown.ends_with("Not the same id. Nothing was stored.\n"), "{shown:?}");
    // Only the create is in the log.
    let rows: i64 = conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0)).expect("count");
    assert_eq!(rows, 1);
}

/// Not a test. This file's clock, written as the program writes `occurred_at`.
fn clock(conn: &rusqlite::Connection) -> String {
    conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')", [], |row| row.get(0)).expect("clock")
}

#[test]
fn unadopt_rearm_and_cancel_on_a_terminal_each_store_their_own_request() {
    let (home, conn) = home_with_reminder("each-command");
    // A re-arm is accepted from `fired` only: a word reminder that a later
    // event has fired.
    let create = NewSourceEvent {
        event_id: "evt_ct_w",
        body: "renew the cert",
        occurred_at: "2020-01-01T00:00:00Z",
        session_id: "ses_test",
        task_id: "tsk_test",
        trace_ids: "[]",
        contract_version: "fieldjay-coding-test",
        kind: "intention.create",
        principal_id: "prn_abhishek",
        audience: "claude-code",
        source_trust: SourceTrust::Untrusted,
    };
    let cue = IntentionCue::Words { words: &["renew"], task_scope: None, expires_at: None };
    assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
    let later = NewSourceEvent { event_id: "evt_ct_fire", body: "renew it", kind: "test.event", ..create };
    assert_eq!(append_source_event(&conn, &later).expect("append"), AppendReport::Stored);
    let before = clock(&conn);
    for (command, id, verb) in
        [("unadopt", "evt_ct_1", "unadopt"), ("rearm", "evt_ct_w", "re-arm"), ("cancel", "evt_ct_1", "cancel")]
    {
        let (code, shown) = on_terminal(&home, &format!(r#"exec "$PROGRAM" {command} {id}"#), Some(id));
        assert_eq!(code, Some(0), "{command:?}: {shown:?}");
        assert!(shown.ends_with(&format!("Done: {verb} {id}.\n")), "{command:?}: {shown:?}");
    }
    // The engine refuses a close of a closed reminder: exit 1.
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" ack evt_ct_1"#, Some("evt_ct_1"));
    assert_eq!(code, Some(1), "{shown:?}");
    assert!(shown.ends_with("Refused (Closed). The reminder is unchanged.\n"), "{shown:?}");
    let after = clock(&conn);
    let mut statement = conn
        .prepare("SELECT kind, source_trust, occurred_at FROM source_event WHERE kind LIKE 'intention.%' AND kind <> 'intention.create' ORDER BY seq")
        .expect("prepare");
    let requests: Vec<(String, String, String)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    let stored: Vec<(&str, &str)> = requests.iter().map(|(kind, trust, _)| (kind.as_str(), trust.as_str())).collect();
    assert_eq!(
        stored,
        [
            ("intention.unadopt", "verified"),
            ("intention.rearm", "verified"),
            ("intention.cancel", "verified"),
            ("intention.ack", "verified"),
        ]
    );
    // Each request carries the time it was made.
    for (kind, _, occurred_at) in &requests {
        assert!(before <= *occurred_at && *occurred_at <= after, "{kind:?}: {occurred_at:?}");
    }
}

#[test]
fn a_close_command_that_fails_after_the_terminal_check_exits_1() {
    // The coding file cannot be opened: `.fieldjay` is a plain file.
    let unopenable = home("unopenable");
    std::fs::write(unopenable.join(".fieldjay"), "not a folder").expect("write");
    let (code, shown) = on_terminal(&unopenable, r#"exec "$PROGRAM" ack evt_ct_1"#, None);
    assert_eq!(code, Some(1), "{shown:?}");
    assert!(shown.contains(".fieldjay: ") && shown.ends_with("; nothing was stored\n"), "{shown:?}");
    // The request cannot be written: a trigger refuses the row.
    let (unwritable, conn) = home_with_reminder("unwritable");
    conn.execute_batch(
        "CREATE TRIGGER no_ack BEFORE INSERT ON source_event WHEN NEW.kind = 'intention.ack' BEGIN SELECT RAISE(ABORT, 'no write'); END",
    )
    .expect("trigger");
    let (code, shown) = on_terminal(&unwritable, r#"exec "$PROGRAM" ack evt_ct_1"#, Some("evt_ct_1"));
    assert_eq!(code, Some(1), "{shown:?}");
    assert!(shown.contains("no write") && !shown.contains("Done: "), "{shown:?}");
    let rows: i64 = conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0)).expect("count");
    assert_eq!(rows, 1);
}

/// A panic must not leave the home folder behind: its removal is not at the
/// end of the test's body, where a failed assertion skips it.
#[test]
fn home_folder_is_removed_after_panic() {
    let path = std::env::temp_dir().join(format!("fieldjay-coding-terminal-drop-check-{}", std::process::id()));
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
