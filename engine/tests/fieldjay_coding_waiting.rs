//! `fieldjay-coding waiting`, the owner's list of open reminders (F-51.16),
//! run under the system `script` command for a real pseudo-terminal, as the
//! close commands' tests are (F-51.6c). `script` must be on `PATH`; without
//! it these tests fail, they do not skip. Each test has its own `HOME`; the
//! last one reads the program's source instead.

use fieldjay_engine::{
    ack_intention, adopt_intention, append_source_event, cancel_intention, intend, open_shared,
    unadopt_intention, AppendReport, IntendReport, IntentionCue, NewSourceEvent, RequestReport,
    SourceTrust,
};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long one run may take before `script` is killed and the test fails.
const DEADLINE: Duration = Duration::from_secs(20);

/// A word put in the text of every reminder whose text must not be shown.
const PLANTED: &str = "zebrafinch";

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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-waiting-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

/// `script` running `/bin/sh -c line` on a new pseudo-terminal, its record
/// thrown away: util-linux's form on Linux, BSD's otherwise.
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
/// `$PROGRAM`, and returns the exit code and what the terminal showed, with
/// carriage returns removed. Kills `script` and fails after `DEADLINE`.
fn on_terminal(home: &Path, line: &str) -> (Option<i32>, String) {
    let mut child = script(line)
        .env("HOME", home)
        .env("SHELL", "/bin/sh")
        .env("PROGRAM", env!("CARGO_BIN_EXE_fieldjay-coding"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run the system `script` command (BSD on macOS, util-linux on Linux)");
    // Kept open until `script` exits.
    let keyboard = child.stdin.take().expect("stdin");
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
    let status = loop {
        if let Ok(bytes) = receive.recv_timeout(Duration::from_millis(10)) {
            shown.extend(bytes);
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

/// Not a test. An event of the owner's principal and the coding audience.
fn event<'a>(event_id: &'a str, body: &'a str, kind: &'a str, trust: SourceTrust) -> NewSourceEvent<'a> {
    NewSourceEvent {
        event_id,
        body,
        occurred_at: "2020-01-01T00:00:00Z",
        session_id: "ses_test",
        task_id: "tsk_test",
        trace_ids: "[]",
        contract_version: "fieldjay-coding-test",
        kind,
        principal_id: "prn_abhishek",
        audience: "claude-code",
        source_trust: trust,
    }
}

/// Not a test. Creates reminder `id` with `text`, `cue` and `trust`.
fn create(conn: &rusqlite::Connection, id: &str, text: &str, cue: &IntentionCue, trust: SourceTrust) {
    let request = event(id, text, "intention.create", trust);
    assert_eq!(intend(conn, &request, cue).expect("intend"), IntendReport::Created, "{id}");
}

/// Not a test. An owner request (`verified`, made in 2021) on reminder `id`.
type Call = fn(&rusqlite::Connection, &NewSourceEvent, &str) -> Result<RequestReport, fieldjay_engine::IntentionError>;
fn request(conn: &rusqlite::Connection, call: Call, request_id: &str, kind: &str, id: &str) {
    let request = NewSourceEvent { occurred_at: "2021-01-01T00:00:00Z", ..event(request_id, "", kind, SourceTrust::Verified) };
    assert_eq!(call(conn, &request, id).expect(kind), RequestReport::Accepted, "{kind} {id}");
}

#[test]
fn waiting_refuses_and_shows_nothing_unless_its_input_and_output_are_a_terminal() {
    let refusal = "fieldjay-coding: waiting needs a terminal for its input and its output; nothing was shown\n";
    // As a model's shell runs it: a pipe for each end.
    let home = home("pipes");
    let output = Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"))
        .arg("waiting")
        .env("HOME", &*home)
        .stdin(Stdio::null())
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    assert_eq!(String::from_utf8_lossy(&output.stderr), refusal);
    // On a terminal, with one end sent elsewhere.
    for line in [r#"exec "$PROGRAM" waiting > "$HOME/stdout""#, r#"exec "$PROGRAM" waiting < /dev/null"#] {
        let (code, shown) = on_terminal(&home, line);
        assert_eq!(code, Some(1), "{line}: {shown:?}");
        assert!(shown.ends_with(refusal), "{line}: {shown:?}");
    }
    assert_eq!(std::fs::read(home.join("stdout")).expect("stdout"), b"");
    // Refused before the file is opened: no folder, no file.
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn waiting_on_a_terminal_lists_open_reminders_oldest_first_and_withholds_agent_text_until_adopted() {
    let home = home("list");
    std::fs::create_dir_all(home.join(".fieldjay")).expect("folder");
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let renew = IntentionCue::Words { words: &["renew", "cert"], task_scope: None, expires_at: None };
    let due = IntentionCue::DueAt { due_at: "2020-01-02T00:00:00Z" };
    let later = IntentionCue::DueAt { due_at: "2099-01-01T00:00:00Z" };
    // Shown, in this order.
    create(&conn, "evt_w_agent", &format!("{PLANTED} renew it"), &renew, SourceTrust::Untrusted);
    create(&conn, "evt_w_adopted", "pay the bill\nthen file it", &due, SourceTrust::Untrusted);
    create(&conn, "evt_w_owner", "check the backups", &later, SourceTrust::Verified);
    let scoped = IntentionCue::Words { words: &["deploy"], task_scope: Some("tsk_other"), expires_at: None };
    create(&conn, "evt_w_scoped", &format!("{PLANTED} deploy"), &scoped, SourceTrust::Verified);
    create(&conn, "evt_w_unadopted", &format!("{PLANTED} again"), &later, SourceTrust::Untrusted);
    create(&conn, "evt_w_observed", "water the plants", &later, SourceTrust::Observed);
    // The engine refuses no control character in an id.
    let ship = IntentionCue::Words { words: &["ship"], task_scope: None, expires_at: None };
    create(&conn, "evt_w_\tid", "ship it", &ship, SourceTrust::Verified);
    // Not shown: closed, or another audience or principal.
    create(&conn, "evt_w_acked", &format!("{PLANTED} acked"), &due, SourceTrust::Verified);
    create(&conn, "evt_w_cancelled", &format!("{PLANTED} cancelled"), &later, SourceTrust::Verified);
    let other_audience = NewSourceEvent { audience: "light-harness", ..event("evt_w_aud", PLANTED, "intention.create", SourceTrust::Verified) };
    assert_eq!(intend(&conn, &other_audience, &later).expect("intend"), IntendReport::Created);
    let other_principal = NewSourceEvent { principal_id: "prn_other", ..event("evt_w_prn", PLANTED, "intention.create", SourceTrust::Verified) };
    assert_eq!(intend(&conn, &other_principal, &later).expect("intend"), IntendReport::Created);
    // A later event fires the first reminder.
    let fire = event("evt_w_fire", "renew the cert", "test.event", SourceTrust::Untrusted);
    assert_eq!(append_source_event(&conn, &fire).expect("append"), AppendReport::Stored);
    request(&conn, adopt_intention, "evt_w_r1", "intention.adopt", "evt_w_adopted");
    request(&conn, adopt_intention, "evt_w_r2", "intention.adopt", "evt_w_unadopted");
    request(&conn, unadopt_intention, "evt_w_r3", "intention.unadopt", "evt_w_unadopted");
    request(&conn, ack_intention, "evt_w_r4", "intention.ack", "evt_w_acked");
    request(&conn, cancel_intention, "evt_w_r5", "intention.cancel", "evt_w_cancelled");
    // A hand-edited file (one sqlite3 UPDATE, the spec's honest limit) can
    // hold a control character in a cue word or a due time, and its rows in
    // any physical order: the first reminder's row is written again, last.
    let edit = |sql: &str, value: &str, id: &str| assert_eq!(conn.execute(sql, (value, id)).expect(sql), 1);
    edit("UPDATE intention SET words = ?1 WHERE intention_id = ?2", "ship\tnow", "evt_w_\tid");
    edit("UPDATE intention SET due_at = ?1 WHERE intention_id = ?2", "2099-01-01\t00:00:00Z", "evt_w_owner");
    conn.execute_batch(
        "CREATE TEMP TABLE moved AS SELECT * FROM intention WHERE intention_id = 'evt_w_agent';
         DELETE FROM intention WHERE intention_id = 'evt_w_agent';
         INSERT INTO intention SELECT * FROM moved;
         DROP TABLE moved;",
    )
    .expect("move");
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" waiting 2> "$HOME/stderr""#);
    assert_eq!(code, Some(0), "{shown:?}");
    assert_eq!(
        shown,
        "Fieldjay: 7 reminder(s) waiting for this coding agent, oldest first.\n\
         - evt_w_agent: fired; cue words: renew cert; agent-made, not adopted\n\
         - evt_w_adopted: dormant; due at 2020-01-02T00:00:00Z; agent-made, adopted; text: pay the bill\\nthen file it\n\
         - evt_w_owner: dormant; due at 2099-01-01\\t00:00:00Z; created verified; text: check the backups\n\
         - evt_w_scoped: dormant; scoped to a project; text hidden here\n\
         - evt_w_unadopted: dormant; due at 2099-01-01T00:00:00Z; agent-made, not adopted\n\
         - evt_w_observed: dormant; due at 2099-01-01T00:00:00Z; created observed; text: water the plants\n\
         - evt_w_\\tid: dormant; cue words: ship\\tnow; created verified; text: ship it\n\
         fieldjay-coding adopt <id> shows an agent-made reminder's text and stores nothing unless its id is typed again.\n"
    );
    assert!(!shown.contains(PLANTED) && !shown.contains("tsk_other") && !shown.contains("deploy"), "{shown:?}");
    assert_eq!(std::fs::read(home.join("stderr")).expect("stderr"), b"");
    // It stored nothing.
    let rows: i64 = conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0)).expect("count");
    assert_eq!(rows, 17);
}

#[test]
fn waiting_with_nothing_open_says_so_and_a_failure_exits_1() {
    let none = "No reminder is waiting for this coding agent.\n";
    // No file yet: the program makes it, as `due` does.
    let home = home("none");
    assert_eq!(on_terminal(&home, r#"exec "$PROGRAM" waiting"#), (Some(0), none.to_string()));
    assert!(home.join(".fieldjay/coding.db").exists());
    // Only closed reminders.
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let due = IntentionCue::DueAt { due_at: "2020-01-02T00:00:00Z" };
    create(&conn, "evt_w_closed", PLANTED, &due, SourceTrust::Verified);
    request(&conn, ack_intention, "evt_w_r1", "intention.ack", "evt_w_closed");
    assert_eq!(on_terminal(&home, r#"exec "$PROGRAM" waiting"#), (Some(0), none.to_string()));
    // The file cannot be opened: `.fieldjay` is a plain file.
    let unopenable = self::home("unopenable");
    std::fs::write(unopenable.join(".fieldjay"), "not a folder").expect("write");
    let (code, shown) = on_terminal(&unopenable, r#"exec "$PROGRAM" waiting"#);
    assert_eq!(code, Some(1), "{shown:?}");
    assert!(shown.contains(".fieldjay: ") && shown.ends_with("; nothing was shown\n"), "{shown:?}");
    // Any argument is the usage error, as before.
    let (code, shown) = on_terminal(&home, r#"exec "$PROGRAM" waiting all"#);
    assert_eq!(code, Some(2), "{shown:?}");
    assert!(shown.starts_with("usage: fieldjay-coding due | "), "{shown:?}");
}

#[test]
fn waiting_s_first_query_reads_no_text_and_no_scoped_cue() {
    // The query every open reminder passes through names no text, and reads a
    // cue only for a reminder with no scope; a text is read alone, after the
    // adoption check.
    let source = include_str!("../src/bin/fieldjay-coding/main.rs");
    let body = &source[source.find("fn waiting_text(").expect("waiting_text")..];
    let first = &body[body.find("\"SELECT").expect("first query")..];
    let first = &first[..first.find("\",").expect("end of the first query")];
    assert!(!first.contains("text"), "{first}");
    assert!(first.contains("CASE WHEN i.task_scope IS NULL THEN i.words END"), "{first}");
    assert!(first.contains("CASE WHEN i.task_scope IS NULL THEN i.due_at END"), "{first}");
    assert_eq!((first.matches("words").count(), first.matches("due_at").count()), (1, 1), "{first}");
}

#[test]
fn waiting_reads_a_text_only_after_the_adoption_check() {
    // An agent-made reminder that is not adopted returns before its text is
    // read: the query that reads a text comes after that return in
    // `waiting_text` (break 22, senior review of PR #459).
    let source = include_str!("../src/bin/fieldjay-coding/main.rs");
    let body = &source[source.find("fn waiting_text(").expect("waiting_text")..];
    let body = &body[..body.find("\n}\n").expect("end of waiting_text")];
    let check = body.find("agent-made, not adopted").expect("the adoption check's early return in waiting_text");
    let read = body.find("SELECT text").expect("the query that reads a text in waiting_text");
    assert!(read > check, "waiting_text reads a text before the adoption check:\n{body}");
}

/// A panic must not leave the home folder behind: its removal is not at the
/// end of the test's body, where a failed assertion skips it.
#[test]
fn home_folder_is_removed_after_panic() {
    let path = std::env::temp_dir().join(format!("fieldjay-coding-waiting-drop-check-{}", std::process::id()));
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
