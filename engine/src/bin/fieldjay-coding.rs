//! `fieldjay-coding`, the coding agent's Fieldjay command (F-51.4; spec section 11).
//!
//! `fieldjay-coding due` prints the reminders that are due for the coding
//! audience, for Claude Code's session-start hook. The principal, the
//! audience, and the file are fixed here: no argument, environment variable,
//! or text chooses them. The file is `$HOME/.fieldjay/coding.db`, in a folder
//! made 0700, the file made 0600 (hygiene, not a boundary). The engine reads
//! no clock; this program reads it once, through SQLite, and passes it as
//! `now`.
//!
//! What it prints (spec section 11, PRD FR-24 and FR-63): at most
//! `DUE_DEFAULT_MAX_ITEMS` items. An item whose create request was
//! `untrusted` (agent-made) shows only its id, why it is due, its cue, and
//! "agent-made, not adopted"; its text, its `task_scope`, and its trigger's
//! text are never printed. Any other item also shows its text cut to
//! `DUE_DEFAULT_PREVIEW_BYTES`. No `task_scope` is printed, and no command
//! that closes a reminder. Nothing due prints nothing.
//!
//! It fails open: on any error it prints nothing on stdout, one line on
//! stderr, and exits 2. On a session start Claude Code shows that line to the
//! user only, and a session-start hook cannot block (vendor hooks page, read
//! live 2026-11-13). Exit 0 would hide the line from the user too.

use fieldjay_engine::{
    list_due_intentions, open_shared, DueItem, DuePage, DueReason, DUE_DEFAULT_MAX_ITEMS,
    DUE_DEFAULT_PREVIEW_BYTES,
};
use rusqlite::Connection;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::ExitCode;

/// The owner's principal and the coding audience (spec section 3).
const PRINCIPAL: &str = "prn_abhishek";
const AUDIENCE: &str = "claude-code";
/// How long a statement waits for another process's write lock. A read of a
/// WAL file does not wait for a writer (F-51.1).
const BUSY_MS: u32 = 2000;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["due"] => due(),
        _ => {
            eprintln!("usage: fieldjay-coding due");
            ExitCode::from(2)
        }
    }
}

/// `fieldjay-coding due`: the page on stdout and exit 0, or one line on stderr
/// and exit 2.
fn due() -> ExitCode {
    match due_text() {
        Ok(text) => {
            let _ = std::io::stdout().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("fieldjay-coding due: no reminders shown: {error}");
            ExitCode::from(2)
        }
    }
}

fn due_text() -> Result<String, String> {
    let conn = open_coding_file()?;
    let now: String = conn
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    let page = list_due_intentions(
        &conn,
        PRINCIPAL,
        AUDIENCE,
        &now,
        DUE_DEFAULT_MAX_ITEMS,
        DUE_DEFAULT_PREVIEW_BYTES,
    )
    .map_err(|error| format!("{error:?}"))?;
    Ok(render(&page))
}

/// Open `$HOME/.fieldjay/coding.db` with `open_shared`. The folder and the file
/// are made if they are missing, and set to 0700 and 0600 on every run,
/// before SQLite opens the file, so its `-wal` and `-shm` files are 0600
/// too.
fn open_coding_file() -> Result<Connection, String> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or("HOME is not set")?;
    let dir = std::path::Path::new(&home).join(".fieldjay");
    let path = dir.join("coding.db");
    let shown = |error: std::io::Error| format!("{}: {error}", dir.display());
    std::fs::create_dir_all(&dir).map_err(shown)?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).map_err(shown)?;
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(shown)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(shown)?;
    open_shared(&path, BUSY_MS).map_err(|error| format!("{}: {error:?}", path.display()))
}

/// The page as plain text: a header line, one line per item, and a footer
/// line. An empty page is the empty string.
fn render(page: &DuePage) -> String {
    if page.items.is_empty() {
        return String::new();
    }
    let mut text = format!("Fieldjay: {} reminder(s) due for this coding agent", page.items.len());
    if page.left_out > 0 {
        text.push_str(&format!(", {} more not shown", page.left_out));
    }
    text.push_str(".\n");
    for item in &page.items {
        text.push_str(&render_item(item));
        text.push('\n');
    }
    text.push_str("Only the owner closes a reminder, from a terminal outside this session.\n");
    text
}

/// One item on one line. The text of an agent-made item is never read here.
fn render_item(item: &DueItem) -> String {
    let reason = match (item.reason, item.fired_by_trust.as_deref()) {
        (DueReason::Fired, Some("untrusted")) => "fired by untrusted text",
        (DueReason::Fired, _) => "fired",
        (DueReason::TimeDue, _) => "due",
        (DueReason::ExpiredUnfired, _) => "expired without its cue",
    };
    let cue = match (&item.words, &item.due_at) {
        (Some(words), _) => format!("cue words: {words}"),
        (None, Some(due_at)) => format!("due at {due_at}"),
        (None, None) => String::from("no cue"),
    };
    let mut line = format!("- {}: {reason}; {cue}; ", shown_id(&item.intention_id));
    if item.created_trust == "untrusted" {
        line.push_str("agent-made, not adopted");
    } else {
        line.push_str(&format!("created {}; text: {}", item.created_trust, one_line(&item.preview)));
        if item.truncated {
            line.push_str(" [cut]");
        }
    }
    line
}

/// The id when it is 1 to 64 ASCII letters, digits, `_`, or `-`; otherwise a
/// fixed note, so an id cannot carry text into the session.
fn shown_id(id: &str) -> &str {
    let plain = (1..=64).contains(&id.len())
        && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    if plain {
        id
    } else {
        "(id not shown: not 1 to 64 letters, digits, _ or -)"
    }
}

/// `text` with every control character (a line break included) replaced by a
/// space, so an item stays on its line.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}
