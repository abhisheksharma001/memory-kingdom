//! Runs the three `fieldjay-coding event` hooks on long texts (F-B9): a
//! reminder cued on a word the stored body leaves out still fires. Each test
//! has its own `HOME`.

use fieldjay_engine::{get_intention, intend, open_shared, rebuild_intentions, IntentionCue, NewSourceEvent, SourceTrust};
use rusqlite::{types::Value, Connection};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A test's `HOME` folder, removed when dropped.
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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-cue-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

/// Runs `event <channel>` on `input`, which must be stored in silence.
fn store(home: &Path, channel: &str, input: &serde_json::Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"))
        .env("HOME", home)
        .args(["event", channel])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start");
    let _ = child.stdin.take().expect("stdin").write_all(input.to_string().as_bytes());
    let output = child.wait_with_output().expect("wait");
    assert!(output.status.success() && output.stdout.is_empty() && output.stderr.is_empty(), "{output:?}");
}

/// Every column of every `intention` and `intention_word` row.
fn projection(conn: &Connection) -> Vec<Vec<Value>> {
    ["SELECT * FROM intention ORDER BY intention_id", "SELECT * FROM intention_word ORDER BY 1, 2, 3, 4"]
        .iter()
        .flat_map(|sql| {
            let mut statement = conn.prepare(sql).expect("prepare");
            let columns = statement.column_count();
            let rows: Vec<Vec<Value>> = statement
                .query_map([], |row| (0..columns).map(|n| row.get(n)).collect())
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("rows");
            rows
        })
        .collect()
}

/// Stores a first event, makes a reminder of the program's own pair that waits
/// on `zebra`, stores `input` through `channel`, and checks that it fired the
/// reminder although the stored body does not hold the word, and that a
/// rebuild keeps every row.
fn assert_fires(name: &str, channel: &str, input: serde_json::Value, event_id: &str) {
    let home = home(name);
    store(&home, "prompt", &serde_json::json!({"session_id": "s", "prompt_id": "first", "cwd": "/w/proj",
        "hook_event_name": "UserPromptSubmit", "prompt": "hello"}));
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let (principal, audience): (String, String) = conn
        .query_row("SELECT principal_id, audience FROM source_event", [], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("pair");
    let create = NewSourceEvent {
        event_id: "create-1",
        body: "check the herd",
        occurred_at: "2026-01-01T00:00:00Z",
        session_id: "ses_0",
        task_id: "",
        trace_ids: "[]",
        contract_version: "test",
        kind: "intention.create",
        principal_id: &principal,
        audience: &audience,
        source_trust: SourceTrust::Untrusted,
    };
    let cue = IntentionCue::Words { words: &["zebra"], task_scope: None, expires_at: None };
    intend(&conn, &create, &cue).expect("intend");
    store(&home, channel, &input);
    let body: String = conn
        .query_row("SELECT body FROM source_event WHERE event_id = ?1", [event_id], |row| row.get(0))
        .expect("body");
    assert!(body.len() <= fieldjay_engine::EVENT_BODY_MAX_BYTES && !body.contains("zebra"));
    let fired = get_intention(&conn, &principal, &audience, "create-1").expect("get").expect("reminder");
    assert_eq!((fired.state.as_str(), fired.fired_by_event_id.as_deref()), ("fired", Some(event_id)));
    let fires: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM intention_fire WHERE event_id = ?1 AND intention_id = 'create-1'",
            [event_id],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(fires, 1);
    let live = projection(&conn);
    rebuild_intentions(&conn).expect("rebuild");
    assert_eq!(projection(&conn), live);
}

/// Words that sort before `zebra` and fill more than a body, then `zebra`.
fn long_text() -> String {
    (0..1500).map(|n| format!("alpha{n} ")).chain(["zebra".to_string()]).collect()
}

#[test]
fn a_long_tool_output_fires_on_a_word_its_body_drops() {
    let input = serde_json::json!({"session_id": "s", "tool_use_id": "t1", "cwd": "/w/proj",
        "hook_event_name": "PostToolUse", "tool_name": "Read", "tool_input": {"file_path": "/x"},
        "tool_response": {"type": "text", "file": {"content": long_text()}}});
    assert_fires("tool", "tool", input, "cc-tool-t1");
}

#[test]
fn a_long_prompt_fires_on_a_word_in_its_cut_middle() {
    let filler = "word ".repeat(2000);
    let input = serde_json::json!({"session_id": "s", "prompt_id": "p1", "cwd": "/w/proj",
        "hook_event_name": "UserPromptSubmit", "prompt": format!("{filler}zebra {filler}")});
    assert_fires("prompt", "prompt", input, "cc-prompt-p1");
}

#[test]
fn a_long_error_fires_on_a_word_its_body_drops() {
    let input = serde_json::json!({"session_id": "s", "tool_use_id": "t2", "cwd": "/w/proj",
        "hook_event_name": "PostToolUseFailure", "tool_name": "Bash", "tool_input": {"command": "make"},
        "error": long_text()});
    assert_fires("failure", "tool-failure", input, "cc-tool-t2");
}
