//! Runs `fieldjay-coding growth`, the owner's read-only growth report
//! (F-51.13). Each test has its own `HOME`.

use fieldjay_engine::{
    append_source_event, intend, open_shared, AppendReport, IntendReport, IntentionCue,
    NewSourceEvent, SourceTrust,
};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A word put in every text field of the scripted file; it never reaches the
/// output.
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

/// A new, empty `HOME` for one test.
fn home(name: &str) -> Home {
    let home = std::env::temp_dir().join(format!("fieldjay-coding-growth-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

/// Runs `fieldjay-coding` with `args`, this `HOME` (or none), and `input` on
/// stdin.
fn run(home: Option<&Path>, args: &[&str], input: &str) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"));
    command.args(args).env_remove("HOME").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(home) = home {
        command.env("HOME", home);
    }
    let mut child = command.spawn().expect("run fieldjay-coding");
    child.stdin.take().expect("stdin").write_all(input.as_bytes()).expect("write stdin");
    child.wait_with_output().expect("wait")
}

/// Runs `fieldjay-coding growth` with this `HOME`, or with none.
fn growth(home: Option<&Path>) -> Output {
    run(home, &["growth"], "")
}

/// Records the typed prompt `text` with the program's own recorder, as the
/// prompt hook does, sets its store time to `at` by hand, and returns the
/// principal the program stored it under. No program has the file open
/// after it.
fn record_prompt(home: &Path, id: &str, text: &str, at: &str) -> String {
    let input = serde_json::json!({
        "session_id": "ses_zebrafinch", "prompt_id": id, "cwd": "/work/zebrafinch",
        "hook_event_name": "UserPromptSubmit", "prompt": text,
    });
    let output = run(Some(home), &["event", "prompt"], &input.to_string());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let event_id = format!("cc-prompt-{id}");
    conn.execute("UPDATE source_event SET recorded_at = ?1 WHERE event_id = ?2", [at, event_id.as_str()])
        .expect("store time");
    conn.query_row("SELECT principal_id FROM source_event WHERE event_id = ?1", [event_id], |row| row.get(0))
        .expect("principal")
}

/// Every file in `dir`, sorted: its name, its bytes, and its mode.
fn files(dir: &Path) -> Vec<(String, Vec<u8>, u32)> {
    let mut files: Vec<(String, Vec<u8>, u32)> = std::fs::read_dir(dir)
        .expect("read_dir")
        .map(|entry| {
            let entry = entry.expect("entry");
            let mode = entry.metadata().expect("metadata").permissions().mode() & 0o777;
            (entry.file_name().to_string_lossy().into_owned(), std::fs::read(entry.path()).expect("read"), mode)
        })
        .collect();
    files.sort();
    files
}

fn bytes(path: &Path) -> u64 {
    std::fs::metadata(path).expect("metadata").len()
}

/// Appends one event and sets its store time by hand.
#[allow(clippy::too_many_arguments)]
fn add(conn: &rusqlite::Connection, event_id: &str, body: &str, kind: &str, trace: &str, principal: &str, audience: &str, at: &str) {
    let event = NewSourceEvent {
        event_id,
        body,
        occurred_at: "2026-12-01T00:00:00Z",
        session_id: "ses_zebrafinch",
        task_id: "/work/zebrafinch",
        trace_ids: trace,
        contract_version: "fieldjay-coding-0.1",
        kind,
        principal_id: principal,
        audience,
        source_trust: SourceTrust::Untrusted,
    };
    assert_eq!(append_source_event(conn, &event).expect("append"), AppendReport::Stored);
    conn.execute("UPDATE source_event SET recorded_at = ?1 WHERE event_id = ?2", [at, event_id])
        .expect("store time");
}

/// The coding file under `home`, left open, its new rows still in
/// `coding.db-wal`. For the program's principal and the coding audience: a
/// prompt the program recorded, a reminder, a second prompt (with a two-byte
/// letter), three tool results (one withheld, one with a trace that is a JSON
/// array), and a hand-written event whose kind holds an escape sequence and
/// whose trace is not JSON. The three store times the report prints (oldest,
/// newest, newest tool result) each end in an escape sequence too. Then events
/// of another audience and of another principal, older and newer, withheld.
/// Every text field holds `PLANTED`.
fn scripted(home: &Path) -> rusqlite::Connection {
    let me = record_prompt(home, "zebrafinch-2", "run the tests", "2026-12-03T09:00:00Z");
    let me = me.as_str();
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let create = NewSourceEvent {
        event_id: "evt_gr_zebrafinch",
        body: "feed the zebrafinch",
        occurred_at: "2026-11-30T00:00:00Z",
        session_id: "ses_zebrafinch",
        task_id: "/work/zebrafinch",
        trace_ids: "[\"zebrafinch\"]",
        contract_version: "fieldjay-coding-0.1",
        kind: "intention.create",
        principal_id: me,
        audience: "claude-code",
        source_trust: SourceTrust::Untrusted,
    };
    let cue = IntentionCue::Words { words: &["zebrafinch"], task_scope: None, expires_at: None };
    assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
    conn.execute("UPDATE source_event SET recorded_at = '2026-11-30T07:00:00Z\x1b[2J' WHERE event_id = 'evt_gr_zebrafinch'", [])
        .expect("store time");
    let coding = "claude-code";
    add(&conn, "cc-prompt-zebrafinch-1", "fix the café zebrafinch", "coding.prompt", r#"{"hook":"UserPromptSubmit","note":"zebrafinch"}"#, me, coding, "2026-12-01T09:00:00Z");
    add(&conn, "cc-tool-zebrafinch-1", "build ok zebrafinch", "coding.tool_output", r#"{"hook":"PostToolUse","tool":"Bash"}"#, me, coding, "2026-12-02T10:00:00Z");
    add(&conn, "cc-tool-zebrafinch-2", "", "coding.tool_output", r#"{"hook":"PostToolUse","withheld":"zebrafinch"}"#, me, coding, "2026-12-04T11:00:00Z\x1b[2J");
    add(&conn, "cc-tool-zebrafinch-3", "tests passed", "coding.tool_output", r#"["withheld","zebrafinch"]"#, me, coding, "2026-12-03T12:00:00Z");
    add(&conn, "evt_gr_note_zebrafinch", "zebrafinch", "test.note\x1b[2J", "not json zebrafinch", me, coding, "2026-12-05T08:00:00Z\x1b[2J");
    add(&conn, "cc-tool-other-audience", "other audience zebrafinch", "coding.tool_output", r#"{"withheld":"zebrafinch"}"#, me, "light-harness", "2026-12-09T00:00:00Z");
    add(&conn, "cc-prompt-other-audience", "older zebrafinch", "coding.prompt", "{}", me, "light-harness", "2026-11-01T00:00:00Z");
    add(&conn, "cc-tool-other-principal", "other principal zebrafinch", "coding.tool_output", r#"{"withheld":"zebrafinch"}"#, "prn_other", coding, "2026-12-31T00:00:00Z");
    conn
}

/// What the report prints for the scripted file, with these file sizes.
fn scripted_report(db: u64, wal: u64) -> String {
    // The program prints the escape character escaped, as `escape_debug` does, in
    // a kind and in the three store times.
    let escape = '\x1b'.escape_debug();
    format!(
        "coding.db: {db} bytes\n\
         coding.db-wal: {wal} bytes\n\
         events of this coding agent: 7, 97 body bytes\n\
         - coding.prompt: 2 event(s), 37 body bytes\n\
         - coding.tool_output: 3 event(s), 31 body bytes\n\
         - intention.create: 1 event(s), 19 body bytes\n\
         - test.note{escape}[2J: 1 event(s), 10 body bytes\n\
         oldest event stored: 2026-11-30T07:00:00Z{escape}[2J\n\
         newest event stored: 2026-12-05T08:00:00Z{escape}[2J\n\
         newest tool result stored: 2026-12-04T11:00:00Z{escape}[2J\n\
         bodies the recorder withheld: 1\n"
    )
}

#[test]
fn growth_counts_the_coding_audience_s_events_and_body_bytes_per_kind_and_prints_no_text() {
    let home = home("counts");
    // A session has the file open: the rows are in `coding.db-wal`.
    let conn = scripted(&home);
    let dir = home.join(".fieldjay");
    let (db, wal) = (bytes(&dir.join("coding.db")), bytes(&dir.join("coding.db-wal")));
    assert!(wal > 0);
    let output = growth(Some(&home));
    let stdout = String::from_utf8(output.stdout).expect("utf-8");
    assert_eq!((output.status.code(), stdout.as_str()), (Some(0), scripted_report(db, wal).as_str()));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    // No body, cue word, reminder text, trace, `cwd`, session or id.
    assert!(!stdout.contains(PLANTED), "{stdout}");
    for id in ["cc-", "evt_", "ses_", "/work", "hook", "Bash"] {
        assert!(!stdout.contains(id), "{id}: {stdout}");
    }
    drop(conn);
}

#[test]
fn growth_changes_no_byte_of_the_file_or_its_log_and_makes_or_removes_no_file() {
    // The scripted file is copied while it is open, so the copy is a file no
    // program has open whose rows are still in its write-ahead log, as after
    // a crash. A read-write open would move them into `coding.db` and remove
    // the log when it closed.
    let source = home("source");
    let conn = scripted(&source);
    let home = home("unchanged");
    let dir = home.join(".fieldjay");
    std::fs::create_dir(&dir).expect("folder");
    for name in ["coding.db", "coding.db-wal", "coding.db-shm"] {
        std::fs::copy(source.join(".fieldjay").join(name), dir.join(name)).expect("copy");
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o644)).expect("chmod");
    }
    drop(conn);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let before = files(&dir);
    let output = growth(Some(&home));
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = String::from_utf8(output.stdout).expect("utf-8");
    assert_eq!(stdout, scripted_report(bytes(&dir.join("coding.db")), bytes(&dir.join("coding.db-wal"))));
    let after = files(&dir);
    // The same three files with the same modes, and the same bytes in
    // `coding.db` and `coding.db-wal`. `coding.db-shm` is SQLite's index of
    // the log; a reader writes into it.
    let names = |files: &[(String, Vec<u8>, u32)]| files.iter().map(|(name, _, mode)| (name.clone(), *mode)).collect::<Vec<_>>();
    assert_eq!(names(&after), [("coding.db".to_string(), 0o644), ("coding.db-shm".to_string(), 0o644), ("coding.db-wal".to_string(), 0o644)]);
    assert_eq!(names(&before), names(&after));
    assert_eq!((&after[0].1, &after[2].1), (&before[0].1, &before[2].1));
    assert_eq!(std::fs::metadata(&dir).expect("metadata").permissions().mode() & 0o777, 0o755);
}

#[test]
fn growth_with_no_file_says_so_and_makes_nothing_and_exits_1_when_it_cannot_look() {
    let home = home("missing");
    let line = "No coding file at ~/.fieldjay/coding.db: nothing is recorded yet.\n";
    // No folder.
    let output = growth(Some(&home));
    assert_eq!((output.status.code(), String::from_utf8_lossy(&output.stdout).as_ref()), (Some(0), line));
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(!home.join(".fieldjay").exists());
    // An empty folder keeps its mode and stays empty.
    std::fs::create_dir(home.join(".fieldjay")).expect("folder");
    std::fs::set_permissions(home.join(".fieldjay"), std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let output = growth(Some(&home));
    assert_eq!((output.status.code(), String::from_utf8_lossy(&output.stdout).as_ref()), (Some(0), line));
    assert!(files(&home.join(".fieldjay")).is_empty());
    assert_eq!(std::fs::metadata(home.join(".fieldjay")).expect("metadata").permissions().mode() & 0o777, 0o755);
    // A folder that cannot be searched: the size cannot be read, so one line
    // on stderr and exit 1, not "no coding file".
    std::fs::set_permissions(home.join(".fieldjay"), std::fs::Permissions::from_mode(0o000)).expect("chmod");
    let output = growth(Some(&home));
    std::fs::set_permissions(home.join(".fieldjay"), std::fs::Permissions::from_mode(0o755)).expect("chmod");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("fieldjay-coding growth: ") && stderr.ends_with("coding.db: Permission denied (os error 13)\n"), "{stderr}");
    // No `HOME`: one line on stderr, exit 1.
    let output = growth(None);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(String::from_utf8_lossy(&output.stderr), "fieldjay-coding growth: HOME is not set\n");
}

#[test]
fn growth_on_a_file_no_program_has_open_leaves_an_empty_log_and_its_index_until_the_next_write() {
    // A disclosed cost (sqlite.org wal.html section 5, measured): a read-only
    // open of a WAL file with no `-wal` and `-shm` makes both when the folder
    // can be written, and leaves them; a program that writes the file removes
    // them when it closes and no other program has it open.
    let home = home("closed");
    let dir = home.join(".fieldjay");
    record_prompt(&home, "1", "hello", "2026-12-01T09:00:00Z");
    let before = files(&dir);
    assert_eq!(before.len(), 1);
    let output = growth(Some(&home));
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "coding.db: {} bytes\ncoding.db-wal: 0 bytes\nevents of this coding agent: 1, 5 body bytes\n- coding.prompt: 1 event(s), 5 body bytes\noldest event stored: 2026-12-01T09:00:00Z\nnewest event stored: 2026-12-01T09:00:00Z\nnewest tool result stored: none\nbodies the recorder withheld: 0\n",
            before[0].1.len()
        )
    );
    let after = files(&dir);
    assert_eq!(after[0], before[0]);
    assert_eq!(
        after.iter().map(|(name, bytes, mode)| (name.as_str(), !bytes.is_empty(), *mode)).collect::<Vec<_>>(),
        [("coding.db", true, 0o600), ("coding.db-shm", true, 0o600), ("coding.db-wal", false, 0o600)]
    );
    // The recorder's next run writes the file and closes it last.
    let input = r#"{"session_id":"s","prompt_id":"2","cwd":"/w","hook_event_name":"UserPromptSubmit","prompt":"again"}"#;
    assert_eq!(run(Some(&home), &["event", "prompt"], input).status.code(), Some(0));
    assert_eq!(files(&dir).len(), 1);
}

/// A panic must not leave the home folder behind: its removal is not at the
/// end of the test's body, where a failed assertion skips it.
#[test]
fn home_folder_is_removed_after_panic() {
    let path = std::env::temp_dir().join(format!("fieldjay-coding-growth-drop-check-{}", std::process::id()));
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
