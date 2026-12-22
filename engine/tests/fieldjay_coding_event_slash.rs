//! Runs `fieldjay-coding event prompt|tool` on local slash events that carry no
//! `prompt_id` (Claude Code `/login`, `/clear`) and on boundary inputs that must
//! still be refused (F-B6). Each test has its own `HOME`, removed on drop.
//! Standard output stays empty and the exit code is 0 or 1: on
//! `UserPromptSubmit`, standard output reaches the model and exit 2 blocks it.

use fieldjay_engine::open_shared;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MARK: &str = "zebrafinch";

/// A test's `HOME` folder. Dropping it removes the folder.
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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-slash-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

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
    let stderr = String::from_utf8(output.stderr).expect("utf-8");
    assert!(!stderr.contains(MARK), "{stderr:?}");
    (output.status.code(), stderr)
}

fn refused(reason: &str) -> (Option<i32>, String) {
    (Some(1), format!("fieldjay-coding: {reason}; nothing stored\n"))
}

const SILENT_OK: (Option<i32>, String) = (Some(0), String::new());

#[test]
fn a_slash_event_without_prompt_id_is_skipped_silently_and_makes_no_file() {
    let home = home("skip");
    for text in ["/login", "/clear"] {
        let input = format!(
            r#"{{"session_id":"ses_{MARK}","cwd":"/w/proj","hook_event_name":"UserPromptSubmit","prompt":"{text}"}}"#
        );
        assert_eq!(run(&home, "prompt", &input), SILENT_OK);
    }
    let null_id = format!(
        r#"{{"session_id":"ses_{MARK}","prompt_id":null,"cwd":"/w/proj","hook_event_name":"UserPromptSubmit","prompt":"/login"}}"#
    );
    assert_eq!(run(&home, "prompt", &null_id), SILENT_OK);
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn a_prompt_with_prompt_id_is_still_stored() {
    let home = home("stored");
    let input = format!(
        r#"{{"session_id":"ses_{MARK}","prompt_id":"p-slash-1","cwd":"/w/proj","hook_event_name":"UserPromptSubmit","prompt":"Deploy {MARK}"}}"#
    );
    assert_eq!(run(&home, "prompt", &input), SILENT_OK);
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    let id: String = conn
        .query_row("SELECT event_id FROM source_event", [], |row| row.get(0))
        .expect("event_id");
    assert_eq!(id, "cc-prompt-p-slash-1");
}

#[test]
fn empty_ids_missing_session_and_tool_without_id_stay_refused() {
    let cases = [
        ("prompt", format!(r#"{{"session_id":"ses_{MARK}","prompt_id":"","cwd":"/w/proj","hook_event_name":"UserPromptSubmit","prompt":"{MARK}"}}"#), "prompt_id: empty"),
        ("prompt", format!(r#"{{"cwd":"/w/proj","hook_event_name":"UserPromptSubmit","prompt":"{MARK}"}}"#), "session_id: missing"),
        ("tool", format!(r#"{{"session_id":"ses_{MARK}","cwd":"/w/proj","hook_event_name":"PostToolUse","tool_name":"Bash","tool_input":{{"command":"ls"}},"tool_response":{{"stdout":"{MARK}"}}}}"#), "tool_use_id: missing"),
    ];
    for (channel, input, reason) in cases {
        let home = home("refused");
        assert_eq!(run(&home, channel, &input), refused(reason));
        assert!(!home.join(".fieldjay").exists());
    }
}
