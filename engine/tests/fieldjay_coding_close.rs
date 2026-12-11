//! The owner's close commands of `fieldjay-coding` (F-51.6b), run with no
//! terminal, as a model's shell runs them. Each test has its own `HOME`.

use fieldjay_engine::{
    adopt_intention, intend, open_shared, unadopt_intention, IntendReport, IntentionCue,
    NewSourceEvent, RequestReport, SourceTrust,
};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
    let home = std::env::temp_dir().join(format!("fieldjay-coding-close-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir(&home).expect("home");
    Home(home)
}

/// Runs `fieldjay-coding` with `args` and this `HOME`; standard input is empty
/// and standard output is a pipe, so neither is a terminal.
fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fieldjay-coding"))
        .args(args)
        .env("HOME", home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run fieldjay-coding")
}

fn event<'a>(event_id: &'a str, body: &'a str, kind: &'a str, trust: SourceTrust) -> NewSourceEvent<'a> {
    NewSourceEvent {
        event_id,
        body,
        occurred_at: "2026-11-10T10:00:00Z",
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

#[test]
fn close_commands_refuse_without_a_terminal_and_store_nothing() {
    let home = home("no-terminal");
    for command in ["ack", "cancel", "rearm", "adopt", "unadopt"] {
        let output = run(&home, &[command, "evt_any"]);
        assert_eq!(output.status.code(), Some(1), "{command:?}");
        assert!(output.stdout.is_empty(), "{command:?}");
        let stderr = String::from_utf8(output.stderr).expect("utf-8");
        assert!(stderr.ends_with("needs a terminal for its input and its output; nothing was stored\n"), "{stderr:?}");
    }
    // Nothing was made: not the folder, not the file.
    assert!(!home.join(".fieldjay").exists());
    // No flag, and no other shape of the command, is accepted.
    for args in [
        &["ack"][..],
        &["ack", "evt_any", "--trust", "verified"][..],
        &["adopt", "evt_any", "yes"][..],
        &["unadopt"][..],
        &["unadopt", "evt_any", "--trust", "verified"][..],
    ] {
        let output = run(&home, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&output.stderr).starts_with("usage: fieldjay-coding "));
    }
    assert!(!home.join(".fieldjay").exists());
}

#[test]
fn due_shows_the_text_of_an_adopted_reminder_only() {
    let home = home("adopted");
    std::fs::create_dir_all(home.join(".fieldjay")).expect("folder");
    let conn = open_shared(&home.join(".fieldjay/coding.db"), 2000).expect("open_shared");
    for (event_id, body, due_at) in [
        // U+2028 and U+2029 must not start a new line for any reader.
        ("evt_cc_adopted", "rotate\u{2028}the\u{2029}keys", "2020-01-01T00:00:00Z"),
        ("evt_cc_refused", "MARKER-REFUSED", "2020-01-02T00:00:00Z"),
        ("evt_cc_taken_back", "MARKER-TAKEN-BACK", "2020-01-03T00:00:00Z"),
    ] {
        let cue = IntentionCue::DueAt { due_at };
        let create = event(event_id, body, "intention.create", SourceTrust::Untrusted);
        assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
    }
    let owner = event("evt_cc_adopt_v", "", "intention.adopt", SourceTrust::Verified);
    assert_eq!(adopt_intention(&conn, &owner, "evt_cc_adopted").expect("adopt"), RequestReport::Accepted);
    let model = event("evt_cc_adopt_u", "", "intention.adopt", SourceTrust::Untrusted);
    assert!(matches!(
        adopt_intention(&conn, &model, "evt_cc_refused").expect("adopt"),
        RequestReport::Refused(_)
    ));
    // Adopted, then the adoption taken back: withheld again.
    let adopt = event("evt_cc_adopt_t", "", "intention.adopt", SourceTrust::Verified);
    assert_eq!(adopt_intention(&conn, &adopt, "evt_cc_taken_back").expect("adopt"), RequestReport::Accepted);
    let undo = event("evt_cc_unadopt_t", "", "intention.unadopt", SourceTrust::Verified);
    assert_eq!(unadopt_intention(&conn, &undo, "evt_cc_taken_back").expect("unadopt"), RequestReport::Accepted);
    let output = run(&home, &["due"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).expect("utf-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[1..4],
        [
            "- evt_cc_adopted: due; due at 2020-01-01T00:00:00Z; agent-made, adopted; text: rotate the keys",
            "- evt_cc_refused: due; due at 2020-01-02T00:00:00Z; agent-made, not adopted",
            "- evt_cc_taken_back: due; due at 2020-01-03T00:00:00Z; agent-made, not adopted",
        ],
        "{text:?}"
    );
    assert!(!text.contains("MARKER"), "{text:?}");
    assert!(!text.contains(['\u{2028}', '\u{2029}']), "{text:?}");
}

/// A panic must not leave the home folder behind: its removal is not at the
/// end of the test's body, where a failed assertion skips it.
#[test]
fn home_folder_is_removed_after_panic() {
    let path = std::env::temp_dir().join(format!("fieldjay-coding-close-drop-check-{}", std::process::id()));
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
