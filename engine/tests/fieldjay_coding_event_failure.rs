//! Runs `fieldjay-coding event tool-failure` as Claude Code's
//! `PostToolUseFailure` hook does (F-B7). Each test has its own `HOME`.
//! Standard output must stay empty and the exit code must be 0 or 1.

use fieldjay_engine::{get_intention, intend, open_shared, IntentionCue, NewSourceEvent, SourceTrust};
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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-failure-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

/// A `PostToolUseFailure` input with the fields the hooks page names.
fn failure(id: &str, tool: &str, command: &str, error: serde_json::Value) -> String {
    serde_json::json!({
        "session_id": "ses_1", "tool_use_id": id, "cwd": "/w/proj",
        "hook_event_name": "PostToolUseFailure", "tool_name": tool,
        "tool_input": {"command": command}, "error": error,
        "is_interrupt": false, "duration_ms": 4187
    })
    .to_string()
}

/// Runs `event <channel>` on `input`: its exit code and standard error.
/// Standard output must be empty.
fn run(home: &Path, channel: &str, input: &str) -> (Option<i32>, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"))
        .env("HOME", home)
        .args(["event", channel])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start");
    let _ = child.stdin.take().expect("stdin").write_all(input.as_bytes());
    let output = child.wait_with_output().expect("wait");
    assert!(output.stdout.is_empty(), "{output:?}");
    (output.status.code(), String::from_utf8(output.stderr).expect("utf-8"))
}

const STORED: (Option<i32>, String) = (Some(0), String::new());

fn refused(reason: &str) -> (Option<i32>, String) {
    (Some(1), format!("fieldjay-coding: {reason}; nothing stored\n"))
}

fn file(home: &Path) -> PathBuf {
    home.join(".fieldjay/coding.db")
}

/// Every stored event: id, kind, trust, body, trace.
fn rows(home: &Path) -> Vec<[String; 5]> {
    let conn = open_shared(&file(home), 2000).expect("open_shared");
    let mut statement = conn
        .prepare("SELECT event_id, kind, source_trust, body, trace_ids FROM source_event ORDER BY seq")
        .expect("prepare");
    let rows = statement
        .query_map([], |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?]))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    rows
}

const MODULE_ERROR: &str = "Exit code 1\nError: Cannot find module 'zebrafish'";

#[test]
fn a_failed_call_is_stored_once_as_untrusted_tool_output() {
    let home = home("stored");
    let input = failure("toolu_1", "Bash", "node app.js", MODULE_ERROR.into());
    for _ in 0..2 {
        assert_eq!(run(&home, "tool-failure", &input), STORED);
    }
    let rows = rows(&home);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let [id, kind, trust, body, trace] = &rows[0];
    assert_eq!((id.as_str(), kind.as_str(), trust.as_str()), ("cc-tool-toolu_1", "coding.tool_output", "untrusted"));
    assert_eq!(body, "1 cannot code error exit find module zebrafish");
    // Neither `is_interrupt` nor `duration_ms` is kept, nor the command.
    let trace: serde_json::Value = serde_json::from_str(trace).expect("trace");
    assert_eq!(
        trace,
        serde_json::json!({"hook": "PostToolUseFailure", "tool": "Bash", "text_bytes": MODULE_ERROR.len(),
                           "redactions": {}, "words": 8, "dropped": 0, "unmatchable_dropped": 0})
    );
}

#[test]
fn a_token_in_the_error_is_not_stored() {
    let home = home("token");
    // Built here from a prefix and generated characters; no vendor issued it.
    const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut n: u64 = 7;
    let secret: String = (0..36)
        .map(|_| {
            n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ALNUM[(n >> 33) as usize % ALNUM.len()] as char
        })
        .collect();
    let token = format!("gh{}_{secret}", "p");
    let error = format!("Exit code 1\nremote: bad credentials {token} zebrafish");
    assert_eq!(run(&home, "tool-failure", &failure("toolu_2", "Bash", "git push", error.into())), STORED);
    let rows = rows(&home);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let [_, _, _, body, trace] = &rows[0];
    assert!(body.split(' ').any(|word| word == "zebrafish"), "{body}");
    let kept = format!("{body} {trace}").to_lowercase();
    let token = token.to_lowercase();
    for start in 0..=token.len() - 8 {
        assert!(!kept.contains(&token[start..start + 8]), "8 characters of the token at {start}");
    }
}

#[test]
fn a_failed_call_fires_a_reminder_that_waits_on_a_word_of_its_error() {
    let home = home("fire");
    let first = failure("toolu_3", "Read", "", "File does not exist.".into());
    assert_eq!(run(&home, "tool-failure", &first), STORED);
    let conn = open_shared(&file(&home), 2000).expect("open_shared");
    // The coding pair, as the program itself writes it.
    let (principal, audience): (String, String) = conn
        .query_row("SELECT principal_id, audience FROM source_event", [], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("pair");
    intend(
        &conn,
        &NewSourceEvent {
            event_id: "create-1",
            body: "check the module list",
            occurred_at: "2026-01-01T00:00:00Z",
            session_id: "ses_0",
            task_id: "",
            trace_ids: "{}",
            contract_version: "test",
            kind: "intention.create",
            principal_id: &principal,
            audience: &audience,
            source_trust: SourceTrust::Untrusted,
        },
        &IntentionCue::Words { words: &["zebrafish"], task_scope: None, expires_at: None },
    )
    .expect("intend");
    let fired_by = || get_intention(&conn, &principal, &audience, "create-1").expect("get").expect("reminder").fired_by_event_id;
    assert_eq!(fired_by(), None);
    let second = failure("toolu_4", "Bash", "node app.js", MODULE_ERROR.into());
    assert_eq!(run(&home, "tool-failure", &second), STORED);
    assert_eq!(fired_by().as_deref(), Some("cc-tool-toolu_4"));
}

#[test]
fn each_tool_channel_refuses_the_other_hooks_input() {
    let home = home("wrong-hook");
    let failed = failure("toolu_5", "Bash", "ls", MODULE_ERROR.into());
    let succeeded = failed.replace("PostToolUseFailure", "PostToolUse");
    let wrong = refused("hook_event_name: not the hook this command records");
    assert_eq!(run(&home, "tool-failure", &succeeded), wrong);
    assert_eq!(run(&home, "tool", &failed), wrong);
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn a_failed_call_without_an_error_string_is_refused() {
    let home = home("no-error");
    let without = failure("toolu_6", "Bash", "ls", serde_json::Value::Null).replace(r#""error":null,"#, "");
    assert!(!without.contains("error"), "{without}");
    // A tool result is not read for this hook.
    let response = without.replacen('{', r#"{"tool_response":{"stdout":"zebrafish"},"#, 1);
    let number = failure("toolu_6", "Bash", "ls", 1.into());
    let object = failure("toolu_6", "Bash", "ls", serde_json::json!({"message": "zebrafish"}));
    for input in [without, response, number, object] {
        assert_eq!(run(&home, "tool-failure", &input), refused("error: missing"), "{input}");
    }
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn fauna_s_own_failed_calls_are_skipped() {
    let home = home("own");
    let own_command = failure("toolu_7", "Bash", "fieldjay-coding due", MODULE_ERROR.into());
    let own_tool = failure("toolu_8", "mcp__fieldjay__list", "", MODULE_ERROR.into());
    for input in [own_command, own_tool] {
        assert_eq!(run(&home, "tool-failure", &input), STORED);
    }
    assert!(!home.join(".fieldjay").exists());
}
