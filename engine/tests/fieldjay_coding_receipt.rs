//! The receipt block of `fieldjay-coding delete` (P13 feature 6, IP-19), run
//! as the real program under the system `script` command, as
//! `fieldjay_coding_delete.rs` runs the delete (a real pseudo-terminal, no
//! crate). Each test has its own `HOME` and made-up values. The helpers are
//! copies of that file's, which is locked.
//!
//! The acceptance test is the canary test (P13 section 7, "No deleted text in
//! the receipt"): events that hold distinctive made-up strings are recorded
//! and deleted in each of the three forms, and the receipt block must hold
//! none of those strings, no deleted event id, no session or folder value,
//! and no run of 16 or more hex digits but its own random id.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(20);
const FIRST: &str = "fieldjay-coding delete receipt v1\n";
const LAST: &str = "end of delete receipt v1\n";
/// Made-up values no redaction rule knows, so the recorder stores them.
const IN_PROMPT: &str = "kqvcanaryprompt7319 moves to the night batch";
const IN_TOOL: &str = "kqvcanarytool5527";
const SESSION: &str = "ses_kqvcanarysession";
const FOLDER: &str = "/work/kqvcanaryfolder";
/// A store time older than any limit these tests pass.
const LONG_AGO: &str = "2000-01-01T00:00:00Z";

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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-receipt-{name}-{}", std::process::id()));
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

/// A new `HOME` whose coding file holds the recorded prompts `cc-prompt-kqvp1`
/// and `cc-prompt-kqvp2` and the recorded tool result `cc-tool-kqvt1`, all in
/// `SESSION` and `FOLDER`; the first prompt and the tool result hold the
/// canary strings. Returned with a connection the test keeps open, so the
/// program is never the file's last connection.
fn home_with_canaries(name: &str) -> (Home, rusqlite::Connection) {
    let home = home(name);
    let hook = |name: &str| serde_json::json!({"hook_event_name": name, "session_id": SESSION, "cwd": FOLDER});
    let mut prompt = hook("UserPromptSubmit");
    prompt["prompt_id"] = "kqvp1".into();
    prompt["prompt"] = format!("note {IN_PROMPT}").into();
    record(&home, "prompt", &prompt);
    let mut tool = hook("PostToolUse");
    tool["tool_name"] = "Bash".into();
    tool["tool_use_id"] = "kqvt1".into();
    tool["tool_input"] = serde_json::json!({"command": "cat notes"});
    tool["tool_response"] = serde_json::json!({"stdout": format!("release train {IN_TOOL}")});
    record(&home, "tool", &tool);
    let mut other = hook("UserPromptSubmit");
    other["prompt_id"] = "kqvp2".into();
    other["prompt"] = "a second prompt that stays".into();
    record(&home, "prompt", &other);
    let conn = fieldjay_engine::open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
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
    on_terminal_with(home, line, typed, &[])
}

/// `on_terminal` with more variables in the program's environment.
fn on_terminal_with(home: &Path, line: &str, typed: Option<&str>, envs: &[(&str, &Path)]) -> (Option<i32>, String) {
    let mut command = script(line);
    for (name, value) in envs {
        command.env(name, value);
    }
    let mut child = command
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

/// How often `value` is in `coding.db`, its `-wal`, and its `-shm`, counted
/// by a child process (this process opens no descriptor on them).
fn hits(home: &Path, value: &str) -> [usize; 3] {
    hits_with(home, value, "-o")
}

/// `hits` in any letter case.
fn hits_any_case(home: &Path, value: &str) -> [usize; 3] {
    hits_with(home, value, "-oi")
}

fn hits_with(home: &Path, value: &str, flags: &str) -> [usize; 3] {
    ["", "-wal", "-shm"].map(|suffix| {
        let file = home.join(format!(".fieldjay/coding.db{suffix}"));
        let out = Command::new("sh")
            .args(["-c", r#"if [ -f "$1" ]; then grep -a "$3" -- "$2" "$1" | wc -l; else echo 0; fi"#, "sh"])
            .arg(&file)
            .arg(value)
            .arg(flags)
            .output()
            .expect("run sh");
        String::from_utf8_lossy(&out.stdout).trim().parse().expect("a count")
    })
}

/// The receipt block, which must be the last thing printed: from its first
/// line to its last, nothing after it.
fn block(shown: &str) -> &str {
    let start = shown.find(FIRST).unwrap_or_else(|| panic!("no receipt block: {shown:?}"));
    let block = &shown[start..];
    assert!(start == 0 || shown[..start].ends_with('\n'), "{shown:?}");
    assert!(block.ends_with(&format!("\n{LAST}")) && block.matches(LAST).count() == 1, "{shown:?}");
    block
}

/// The value of the line `<key>: <value>` in `block`.
fn field<'a>(block: &'a str, key: &str) -> &'a str {
    let start = format!("{key}: ");
    block.lines().find_map(|line| line.strip_prefix(start.as_str())).unwrap_or_else(|| panic!("no {key}: {block:?}"))
}

/// Every maximal run of hex digits (either case) in `text` that is at least
/// `min` long.
fn hex_runs(text: &str, min: usize) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_hexdigit()).filter(|run| run.len() >= min).collect()
}

/// The canary checks on one receipt block: none of the canary strings, no
/// deleted id, no session or folder value, and no run of 16 or more hex
/// digits but the random id, which is 32 lowercase hex digits. A hash of any
/// deleted text printed in hex or as a long decimal number would be such a
/// run (P13 section 2, R-12).
fn assert_no_canary(block: &str, deleted_ids: &[&str]) {
    let canaries = [IN_PROMPT, "kqvcanaryprompt7319", IN_TOOL, SESSION, "kqvcanarysession", FOLDER, "kqvcanaryfolder", "kqvcanary"];
    for value in canaries.iter().chain(deleted_ids) {
        assert!(!block.contains(value), "{value} in the receipt: {block}");
    }
    let id = field(block, "id");
    assert!(id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)), "{id:?}");
    assert_eq!(hex_runs(block, 16), [id], "{block}");
}

/// What the receipt says it cannot do, and the FR-23 limit (P13 section 6,
/// feature 6).
fn assert_limits_stated(block: &str) {
    assert!(block.contains("\nlimit: redaction before storing removes only the secret formats on its rule list; a secret in a form that is not on the list may persist (FR-23).\n"), "{block}");
    assert!(block.contains("\nNot reached by this command: the copy Claude Code already sent to the model provider"), "{block}");
    assert!(block.contains("and the text of reminders and facts.\nRecording goes on: events recorded after this are kept.\nkey: unsigned\n"), "{block}");
}

#[test]
fn the_receipt_of_each_delete_form_holds_no_canary_string_no_deleted_id_and_no_hash() {
    for (name, line, typed, deleted_ids, form, deleted) in [
        ("canary-all", r#"exec "$PROGRAM" delete recorded"#, "recorded", vec!["cc-prompt-kqvp1", "cc-tool-kqvt1", "cc-prompt-kqvp2"], "delete recorded", "2 prompt(s), 1 tool result(s)"),
        ("canary-one", r#"exec "$PROGRAM" delete cc-prompt-kqvp1"#, "cc-prompt-kqvp1", vec!["cc-prompt-kqvp1"], "delete one event, its id not shown", "1 prompt(s), 0 tool result(s)"),
        ("canary-older", r#"exec "$PROGRAM" delete recorded --older-than 30"#, "30", vec!["cc-prompt-kqvp1", "cc-tool-kqvt1"], "delete recorded --older-than 30", "1 prompt(s), 1 tool result(s)"),
    ] {
        let (home, conn) = home_with_canaries(name);
        if name == "canary-older" {
            for id in ["cc-prompt-kqvp1", "cc-tool-kqvt1"] {
                conn.execute("UPDATE source_event SET recorded_at = ?1 WHERE event_id = ?2", (LONG_AGO, id)).expect("age");
            }
        }
        // The canary strings are in the file before the delete (positive control).
        assert!(hits(&home, "kqvcanaryprompt7319").iter().sum::<usize>() > 0, "{name}");
        assert!(hits(&home, IN_TOOL).iter().sum::<usize>() > 0, "{name}");
        let (code, shown) = on_terminal(&home, line, Some(typed));
        assert_eq!(code, Some(0), "{name} {shown:?}");
        let block = block(&shown);
        assert_no_canary(block, &deleted_ids);
        assert_limits_stated(block);
        assert_eq!(field(block, "form"), form, "{name}");
        assert_eq!(field(block, "deleted"), deleted, "{name}");
        assert_eq!(field(block, "scan"), "ran", "{name}");
        assert_eq!(field(block, "result"), "clean", "{name}");
        assert_eq!(field(block, "file layout"), "1 (this program writes 1)", "{name}");
        // And the whole output too: the program printed none of it anywhere.
        for value in ["kqvcanaryprompt7319", IN_TOOL, "kqvcanarysession", "kqvcanaryfolder"] {
            assert!(!shown.contains(value), "{name}: {value} printed: {shown:?}");
        }
        drop(conn);
    }
}

#[test]
fn a_delete_stores_no_receipt_no_file_and_no_row() {
    let (home, conn) = home_with_canaries("stores-nothing");
    // The program's temporary folder, set to an empty folder of this test's
    // own, so a copy written there is seen (review round 1).
    let tmp = self::home("stores-nothing-tmpdir");
    let paths = |dir: &Path| -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut todo = vec![dir.to_path_buf()];
        while let Some(dir) = todo.pop() {
            for entry in std::fs::read_dir(&dir).expect("read_dir") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    todo.push(path.clone());
                }
                found.push(path);
            }
        }
        found.sort();
        found
    };
    let schema = |conn: &rusqlite::Connection| -> Vec<String> {
        let mut statement = conn.prepare("SELECT type || ' ' || name FROM sqlite_master ORDER BY 1").expect("prepare");
        statement.query_map([], |row| row.get(0)).expect("query").collect::<Result<_, _>>().expect("rows")
    };
    // The rows of every table, by name.
    let rows = |conn: &rusqlite::Connection| -> Vec<(String, i64)> {
        let mut statement = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").expect("prepare");
        let names: Vec<String> = statement.query_map([], |row| row.get(0)).expect("query").collect::<Result<_, _>>().expect("names");
        names
            .into_iter()
            .map(|name| {
                let count = conn.query_row(&format!("SELECT COUNT(*) FROM \"{name}\""), [], |row| row.get(0)).expect("count");
                (name, count)
            })
            .collect()
    };
    let recorded = "SELECT event_id FROM source_event WHERE kind IN ('coding.prompt', 'coding.tool_output')";
    let removed_events: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM ({recorded})"), [], |row| row.get(0)).expect("count");
    let removed_fires: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM intention_fire WHERE event_id IN ({recorded})"), [], |row| row.get(0))
        .expect("count");
    assert_eq!(removed_events, 3);
    let before = paths(&home);
    let tables = schema(&conn);
    // What the delete itself removes, and nothing else changes.
    let expected: Vec<(String, i64)> = rows(&conn)
        .into_iter()
        .map(|(name, count)| match name.as_str() {
            "source_event" => (name, count - removed_events),
            "intention_fire" => (name, count - removed_fires),
            _ => (name, count),
        })
        .collect();
    let (code, shown) = on_terminal_with(&home, r#"exec "$PROGRAM" delete recorded"#, Some("recorded"), &[("TMPDIR", &*tmp)]);
    assert_eq!(code, Some(0), "{shown:?}");
    let id = field(block(&shown), "id").to_string();
    // No new file or folder anywhere under HOME, the .fieldjay folder
    // included, and nothing in the temporary folder.
    let after = paths(&home);
    let new: Vec<_> = after.iter().filter(|path| !before.contains(path)).collect();
    assert!(new.is_empty(), "new: {new:?}");
    assert_eq!(paths(&tmp), Vec::<PathBuf>::new());
    // No new table, no row but what the delete removed, and the receipt's id
    // in none of the three files, in any letter case.
    assert_eq!(schema(&conn), tables);
    assert_eq!(rows(&conn), expected);
    assert_eq!(hits_any_case(&home, &id), [0, 0, 0]);
    let out = Command::new("grep").args(["-r", "-l", "-a", "-i", "--", &id]).arg(&*home).arg(&*tmp).output().expect("grep");
    assert!(out.stdout.is_empty(), "{}", String::from_utf8_lossy(&out.stdout));
    drop(conn);
}

#[test]
fn a_rerun_with_nothing_left_prints_a_receipt_that_says_the_scan_did_not_run_with_a_new_id() {
    let (home, conn) = home_with_canaries("rerun");
    let line = r#"exec "$PROGRAM" delete recorded"#;
    let (code, shown) = on_terminal(&home, line, Some("recorded"));
    assert_eq!(code, Some(0), "{shown:?}");
    let mut ids = vec![field(block(&shown), "id").to_string()];
    for _ in 0..2 {
        let (code, shown) = on_terminal(&home, line, None);
        assert_eq!(code, Some(0), "{shown:?}");
        let block = block(&shown);
        assert_no_canary(block, &["cc-prompt-kqvp1", "cc-tool-kqvt1", "cc-prompt-kqvp2"]);
        assert_limits_stated(block);
        assert_eq!(field(block, "deleted"), "0 prompt(s), 0 tool result(s)");
        assert_eq!(field(block, "compaction"), "completed");
        assert_eq!(field(block, "scan"), "not run, no deleted text is known to this run");
        for file in ["coding.db", "coding.db-wal", "coding.db-shm"] {
            assert_eq!(field(block, file), "not scanned");
        }
        assert_eq!(field(block, "result"), "not verified, the scan did not run");
        // The one clock read, through SQLite: within a minute of SQLite's now.
        let seconds: i64 = conn
            .query_row("SELECT abs(unixepoch('now') - unixepoch(?1))", [field(block, "time (run start)")], |row| row.get(0))
            .expect("time");
        assert!(seconds < 60, "{seconds} s: {block}");
        ids.push(field(block, "id").to_string());
    }
    // A new random id every run.
    assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2], "{ids:?}");
    drop(conn);
}
