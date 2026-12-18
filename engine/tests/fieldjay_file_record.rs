//! `fieldjay-file record` writes one fact into the file it is given, and
//! refuses the coding-agent database without opening it.

use fieldjay_engine::fact::{read_current_fact, read_fact};
use fieldjay_engine::open;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("fieldjay-file-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).expect("dir");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_fieldjay-file"))
        .args(args)
        .output()
        .expect("run fieldjay-file")
}

#[test]
fn the_coding_agent_database_is_not_opened() {
    let scratch = Scratch::new("coding");
    let folder = scratch.0.join(".fieldjay");
    std::fs::create_dir(&folder).expect("folder");
    let db = folder.join("coding.db");
    let output = run(&[
        "record",
        "--db",
        db.to_str().unwrap(),
        "--principal",
        "org_1",
        "--audience",
        "ella",
        "--subject",
        "item:1",
        "--as-of",
        "2026-11-30T12:00:00Z",
        "--event",
        "ella-item-1",
        "--session",
        "meet_1",
        "--value",
        "Ship on Friday",
    ]);
    assert_ne!(output.status.code(), Some(0));
    assert!(
        !db.exists(),
        "the coding-agent database must not be created"
    );
    let err = String::from_utf8(output.stderr).expect("stderr");
    assert!(err.contains("refusing the coding-agent database"));
    assert!(!err.contains("Ship on Friday"));
}

#[test]
fn a_record_is_the_current_fact_and_a_repeat_stores_nothing() {
    let scratch = Scratch::new("record");
    let db = scratch.0.join("ella.sqlite");
    let db_arg = db.to_str().unwrap();
    let first = run(&[
        "record",
        "--db",
        db_arg,
        "--principal",
        "org_1",
        "--audience",
        "ella",
        "--subject",
        "item:4",
        "--as-of",
        "2026-10-31T00:00:00Z",
        "--event",
        "ella-item-9",
        "--session",
        "meet_9",
        "--value",
        "The price is 40",
    ]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(
        std::str::from_utf8(&first.stdout).unwrap().trim(),
        "recorded"
    );

    let again = run(&[
        "record",
        "--db",
        db_arg,
        "--principal",
        "org_1",
        "--audience",
        "ella",
        "--subject",
        "item:4",
        "--as-of",
        "2026-10-31T00:00:00Z",
        "--event",
        "ella-item-9",
        "--session",
        "meet_9",
        "--value",
        "The price is 40",
    ]);
    assert_eq!(again.status.code(), Some(0));
    assert_eq!(
        std::str::from_utf8(&again.stdout).unwrap().trim(),
        "already-stored"
    );

    let second = run(&[
        "record",
        "--db",
        db_arg,
        "--principal",
        "org_1",
        "--audience",
        "ella",
        "--subject",
        "item:4",
        "--as-of",
        "2026-11-30T00:00:00Z",
        "--event",
        "ella-item-12",
        "--session",
        "meet_12",
        "--value",
        "The price is 42",
    ]);
    assert_eq!(
        second.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(
        std::str::from_utf8(&second.stdout).unwrap().trim(),
        "recorded"
    );

    let conn = open(Path::new(db_arg)).expect("open");
    let current = read_current_fact(&conn, "org_1", "ella", "item:4")
        .expect("read")
        .expect("current");
    assert_eq!(current.value, "The price is 42");
    assert_eq!(current.as_of, "2026-11-30T00:00:00Z");
    assert_eq!(current.replaced_by, None);
    let old = read_fact(&conn, "org_1", "ella", "ella-item-9")
        .expect("old")
        .expect("kept");
    assert_eq!(old.value, "The price is 40");
    assert_eq!(old.replaced_by.as_deref(), Some("ella-item-12"));
}

#[test]
fn ask_returns_one_line_and_refuses_the_coding_agent_database() {
    let scratch = Scratch::new("ask");
    let db = scratch.0.join("ella.sqlite");
    let db_arg = db.to_str().unwrap();
    let recorded = run(&[
        "record",
        "--db",
        db_arg,
        "--principal",
        "org_1",
        "--audience",
        "ella",
        "--subject",
        "Acme renewal",
        "--as-of",
        "2026-11-30T00:00:00Z",
        "--event",
        "ella-item-1",
        "--session",
        "meet_1",
        "--value",
        "The price is 42",
    ]);
    assert_eq!(
        recorded.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&recorded.stderr)
    );
    let asked = run(&[
        "ask",
        "--db",
        db_arg,
        "--principal",
        "org_1",
        "--audience",
        "ella",
        "--word",
        "Acme",
    ]);
    assert_eq!(
        asked.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&asked.stderr)
    );
    let line = std::str::from_utf8(&asked.stdout).unwrap();
    assert!(line.contains("\"kind\":\"one\""), "{line}");
    assert!(line.contains("The price is 42"), "{line}");
    assert!(line.contains("2026-11-30T00:00:00Z"), "{line}");

    let folder = scratch.0.join(".fieldjay");
    std::fs::create_dir(&folder).expect("folder");
    let coding = folder.join("coding.db");
    let refused = run(&[
        "ask",
        "--db",
        coding.to_str().unwrap(),
        "--principal",
        "org_1",
        "--audience",
        "ella",
        "--word",
        "Acme",
    ]);
    assert_ne!(refused.status.code(), Some(0));
    assert!(!coding.exists());
}
