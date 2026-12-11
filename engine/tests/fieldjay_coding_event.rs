//! Runs the `fieldjay-coding` program as Claude Code's `UserPromptSubmit` and
//! `PostToolUse` hooks do (F-51.8b, F-51.8d). Each test has its own `HOME`.
//! Standard output must stay empty and the exit code must be 0 or 1 in every
//! run: on `UserPromptSubmit`, standard output reaches the model and exit 2
//! blocks the prompt.

use fieldjay_engine::{open, open_shared};
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// A word of every input: it must never reach standard error.
const MARK: &str = "zebrafinch";

/// A new, empty `HOME` for one test.
fn home(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("fieldjay-coding-event-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    home
}

fn prompt(id: &str) -> String {
    format!(r#"{{"session_id":"ses_{MARK}","prompt_id":"{id}","cwd":"/w/proj","hook_event_name":"UserPromptSubmit","prompt":"Deploy {MARK}"}}"#)
}

fn tool(id: &str) -> String {
    format!(
        r#"{{"session_id":"ses_{MARK}","tool_use_id":"{id}","cwd":"/w/proj","hook_event_name":"PostToolUse","tool_name":"Bash","tool_input":{{"command":"ls"}},"tool_response":{{"stdout":"Deploy {MARK}"}}}}"#
    )
}

/// The program with `args` and this `HOME`, or none, started.
fn start(home: Option<&Path>, args: &[&str], stdin: Stdio, stderr: Stdio) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"));
    match home {
        Some(home) => command.env("HOME", home),
        None => command.env_remove("HOME"),
    };
    command.args(args).stdin(stdin).stdout(Stdio::piped()).stderr(stderr).spawn().expect("start")
}

/// Runs the program on `input`: its exit code and standard error. Standard
/// output must be empty.
fn run(home: Option<&Path>, args: &[&str], input: &[u8]) -> (Option<i32>, String) {
    let mut child = start(home, args, Stdio::piped(), Stdio::piped());
    // A program that does not read its input closes the pipe.
    let _ = child.stdin.take().expect("stdin").write_all(input);
    let output = child.wait_with_output().expect("wait");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).expect("utf-8");
    assert!(!stderr.contains(MARK), "{stderr:?}");
    (output.status.code(), stderr)
}

fn refused(reason: &str) -> (Option<i32>, String) {
    (Some(1), format!("fieldjay-coding: {reason}; nothing stored\n"))
}

const STORED: (Option<i32>, String) = (Some(0), String::new());

fn file(home: &Path) -> PathBuf {
    home.join(".fieldjay/coding.db")
}

/// The ids of the stored events, in order.
fn ids(home: &Path) -> Vec<String> {
    let conn = open_shared(&file(home), 2000).expect("open_shared");
    let mut rows = conn.prepare("SELECT event_id FROM source_event ORDER BY event_id").expect("prepare");
    let ids = rows.query_map([], |row| row.get(0)).expect("query").collect::<Result<_, _>>().expect("ids");
    ids
}

fn mode(path: &Path) -> u32 {
    std::fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

#[test]
fn a_prompt_and_a_tool_result_are_each_stored_once_untrusted_and_silently() {
    let home = home("stored");
    for _ in 0..2 {
        assert_eq!(run(Some(&home), &["event", "prompt"], prompt("p1").as_bytes()), STORED);
        assert_eq!(run(Some(&home), &["event", "tool"], tool("t1").as_bytes()), STORED);
    }
    let conn = open_shared(&file(&home), 2000).expect("open_shared");
    let mut rows = conn
        .prepare(
            "SELECT event_id, kind, body, session_id, task_id, principal_id, audience, source_trust
             FROM source_event ORDER BY seq",
        )
        .expect("prepare");
    let rows: Vec<Vec<String>> = rows
        .query_map([], |row| (0..8).map(|n| row.get(n)).collect())
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    let session = format!("ses_{MARK}");
    let row = |id: &str, kind: &str, body: &str| {
        [id, kind, body, &session, "/w/proj", "prn_abhishek", "claude-code", "untrusted"].map(String::from).to_vec()
    };
    assert_eq!(
        rows,
        [
            row("cc-prompt-p1", "coding.prompt", "Deploy zebrafinch"),
            row("cc-tool-t1", "coding.tool_output", "deploy zebrafinch"),
        ]
    );
    // The time is the program's clock, in UTC, not the input's.
    let close: i64 = conn
        .query_row(
            "SELECT count(*) FROM source_event WHERE occurred_at GLOB '????-??-??T??:??:??Z'
             AND abs(unixepoch(occurred_at) - unixepoch('now')) < 120",
            [],
            |row| row.get(0),
        )
        .expect("time");
    assert_eq!(close, 2);
    assert_eq!(mode(&home.join(".fieldjay")), 0o700);
    assert_eq!(mode(&file(&home)), 0o600);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_skipped_call_makes_no_file() {
    let home = home("skip");
    let own_command = tool("t1").replace("\"ls\"", "\"fieldjay-coding due\"");
    let own_tool = tool("t2").replace("\"Bash\"", "\"mcp__fieldjay__list\"");
    for input in [own_command, own_tool] {
        assert_eq!(run(Some(&home), &["event", "tool"], input.as_bytes()), STORED);
    }
    assert!(!home.join(".fieldjay").exists());
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_refused_input_exits_1_with_its_reason_and_makes_no_file() {
    let home = home("refused");
    let mut long = prompt("p1").into_bytes();
    long.resize((4 << 20) + 1, b' ');
    let cases: [(&str, Vec<u8>, &str); 8] = [
        ("prompt", Vec::new(), "input: not a JSON object"),
        ("tool", MARK.as_bytes().to_vec(), "input: not a JSON object"),
        ("prompt", long.clone(), "input: over 4 MiB"),
        ("prompt", tool("t1").into_bytes(), "hook_event_name: not the hook this command records"),
        ("tool", prompt("p1").into_bytes(), "hook_event_name: not the hook this command records"),
        ("prompt", prompt("").into_bytes(), "prompt_id: empty"),
        ("tool", tool("").into_bytes(), "tool_use_id: empty"),
        ("tool", tool("t1").replace("Deploy", r"Deploy \ud83d").into_bytes(), "input: a lone UTF-16 surrogate"),
    ];
    for (channel, input, reason) in cases {
        assert_eq!(run(Some(&home), &["event", channel], &input), refused(reason));
    }
    // A standard input that cannot be read: a folder.
    for channel in ["prompt", "tool"] {
        let folder = std::fs::File::open(&home).expect("folder");
        let output = start(Some(&home), &["event", channel], folder.into(), Stdio::piped()).wait_with_output().expect("wait");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert_eq!((output.status.code(), String::from_utf8_lossy(&output.stderr).into_owned()), refused("could not read the hook input"));
    }
    assert!(!home.join(".fieldjay").exists());
    // At the limit it is stored.
    long.pop();
    assert_eq!(run(Some(&home), &["event", "prompt"], &long), STORED);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_wrong_argument_after_event_exits_1_and_another_word_is_the_usage_error() {
    let home = home("usage");
    for args in [&["event"][..], &["event", "prompts"], &["event", "prompt", "x"], &["event", "tool", ""]] {
        let usage = String::from("usage: fieldjay-coding event prompt|tool\n");
        assert_eq!(run(Some(&home), args, prompt("p1").as_bytes()), (Some(1), usage), "{args:?}");
    }
    let usage = "usage: fieldjay-coding due | fieldjay-coding ack|cancel|rearm|adopt|unadopt <id> | fieldjay-coding event prompt|tool\n";
    assert_eq!(run(Some(&home), &["evnt", "prompt"], b""), (Some(2), usage.to_string()));
    assert!(!home.join(".fieldjay").exists());
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_file_that_cannot_be_used_exits_1_with_its_reason() {
    let input = prompt("p1");
    // Only a busy file is opened again: every other reason comes at once.
    // A call over the bound is made again, at most 3 times in all, and the
    // fastest must be under it: a host stall slows one call (bug F-B3), while
    // a reason wrongly opened again waits 1 s every time.
    let event = |home: Option<&Path>| {
        let (mut results, mut times) = (Vec::new(), Vec::new());
        while times.len() < 3 && times.iter().all(|time| *time >= Duration::from_millis(900)) {
            let started = Instant::now();
            results.push(run(home, &["event", "prompt"], input.as_bytes()));
            times.push(started.elapsed());
        }
        assert!(results.iter().all(|result| *result == results[0]), "{results:?} {times:?}");
        assert!(times.iter().min() < Some(&Duration::from_millis(900)), "{results:?} {times:?}");
        results.remove(0)
    };
    assert_eq!(event(None), refused("HOME is not set"));
    assert_eq!(event(Some(Path::new(""))), refused("HOME is not set"));
    let home = home("unusable");
    let files = "the folder or the file cannot be made or written";
    // The folder is a file; the file is a folder.
    std::fs::write(home.join(".fieldjay"), "").expect("write");
    assert_eq!(event(Some(&home)), refused(files));
    std::fs::remove_file(home.join(".fieldjay")).expect("remove");
    std::fs::create_dir_all(file(&home)).expect("folder");
    assert_eq!(event(Some(&home)), refused(files));
    std::fs::remove_dir(file(&home)).expect("remove");
    // Not a database.
    std::fs::write(file(&home), MARK.repeat(400)).expect("write");
    assert_eq!(event(Some(&home)), refused("the file is not a usable database"));
    std::fs::remove_file(file(&home)).expect("remove");
    // A write the file itself refuses; its own text is not shown.
    let conn = open_shared(&file(&home), 2000).expect("open_shared");
    conn.execute_batch(&format!(
        "CREATE TRIGGER refuse BEFORE INSERT ON source_event BEGIN SELECT RAISE(ABORT, '{MARK}'); END;"
    ))
    .expect("trigger");
    assert_eq!(event(Some(&home)), refused("the file refused the event"));
    conn.execute_batch("DROP TRIGGER refuse;").expect("drop");
    assert_eq!(ids(&home), Vec::<String>::new());
    assert_eq!(event(Some(&home)), STORED);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_write_lock_held_too_long_is_the_busy_reason() {
    let home = home("locked");
    std::fs::create_dir(home.join(".fieldjay")).expect("folder");
    let conn = open_shared(&file(&home), 2000).expect("open_shared");
    conn.execute_batch("BEGIN IMMEDIATE;").expect("lock");
    let started = Instant::now();
    assert_eq!(run(Some(&home), &["event", "tool"], tool("t1").as_bytes()), refused("the file is busy"));
    // Well inside the 5 s of the hook (F-51.8c).
    assert!(started.elapsed() < Duration::from_secs(4), "{:?}", started.elapsed());
    conn.execute_batch("ROLLBACK;").expect("unlock");
    assert_eq!(run(Some(&home), &["event", "tool"], tool("t1").as_bytes()), STORED);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a_file_busy_while_it_is_opened_is_opened_again_for_a_bounded_time() {
    // A file not yet in WAL mode whose write lock is held: the switch to WAL
    // fails at once, as it can when several programs start on a new file.
    for (name, held, expected) in [
        ("again", Duration::from_millis(300), STORED),
        ("bounded", Duration::from_secs(60), refused("the file is busy")),
    ] {
        let home = home(name);
        std::fs::create_dir(home.join(".fieldjay")).expect("folder");
        let conn = open(&file(&home)).expect("open");
        conn.execute_batch("BEGIN IMMEDIATE;").expect("lock");
        let started = Instant::now();
        let mut child = start(Some(&home), &["event", "tool"], Stdio::piped(), Stdio::piped());
        child.stdin.take().expect("stdin").write_all(tool("t1").as_bytes()).expect("write");
        while started.elapsed() < held && child.try_wait().expect("wait").is_none() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let waited = started.elapsed();
        conn.execute_batch("ROLLBACK;").expect("unlock");
        drop(conn);
        let output = child.wait_with_output().expect("wait");
        let result = (output.status.code(), String::from_utf8_lossy(&output.stderr).into_owned());
        assert!(output.stdout.is_empty(), "{name} {output:?}");
        assert_eq!(result, expected, "{name}");
        match name {
            "again" => assert!(waited >= held, "{waited:?}"),
            _ => assert!((Duration::from_millis(900)..Duration::from_secs(2)).contains(&waited), "{waited:?}"),
        }
        let stored: &[&str] = if expected == STORED { &["cc-tool-t1"] } else { &[] };
        assert_eq!(ids(&home), stored, "{name}");
        let _ = std::fs::remove_dir_all(&home);
    }
}

#[test]
fn programs_started_at_once_on_a_new_file_each_store_their_event() {
    for round in 0..10 {
        let home = home("race");
        let mut children: Vec<Child> =
            (0..16).map(|_| start(Some(&home), &["event", "tool"], Stdio::piped(), Stdio::piped())).collect();
        for (n, child) in children.iter_mut().enumerate() {
            child.stdin.take().expect("stdin").write_all(tool(&format!("{n:02}")).as_bytes()).expect("write");
        }
        for child in children {
            let output = child.wait_with_output().expect("wait");
            assert!(output.status.success() && output.stdout.is_empty() && output.stderr.is_empty(), "{round} {output:?}");
        }
        assert_eq!(ids(&home), (0..16).map(|n| format!("cc-tool-{n:02}")).collect::<Vec<_>>(), "{round}");
        let _ = std::fs::remove_dir_all(&home);
    }
}

#[test]
fn a_closed_standard_error_still_exits_1() {
    let home = home("stderr");
    for args in [&["event", "prompt"][..], &["event", "tool"], &["event"], &["event", "prompts"]] {
        let mut child = start(Some(&home), args, Stdio::piped(), Stdio::piped());
        drop(child.stderr.take());
        drop(child.stdin.take());
        let mut stdout = Vec::new();
        child.stdout.take().expect("stdout").read_to_end(&mut stdout).expect("read");
        assert_eq!((child.wait().expect("wait").code(), stdout), (Some(1), Vec::new()), "{args:?}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// A panic must not leave the home folder behind: its removal is not at the
/// end of the test's body, where a failed assertion skips it.
#[test]
fn home_folder_is_removed_after_panic() {
    let path = std::env::temp_dir().join(format!("fieldjay-coding-event-drop-check-{}", std::process::id()));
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
