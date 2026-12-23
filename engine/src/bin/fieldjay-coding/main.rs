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
//! `due` fails open: on any error it prints nothing on stdout, one line on
//! stderr, and exits 2. On a session start Claude Code shows that line to the
//! user only, and a session-start hook cannot block (vendor hooks page, read
//! live 2026-11-13). Exit 0 would hide the line from the user too.
//!
//! `fieldjay-coding ack|cancel|rearm|adopt|unadopt <id>` are the owner's close
//! commands (F-51.6b). Each is refused, and writes nothing, unless standard
//! input and standard output are both a terminal; it then shows the reminder
//! and whether it is adopted, asks the owner to type its id again, and only
//! then stores the request, always labelled `verified`. No flag sets a label. Without Claude Code's sandbox
//! this is a speed bump, not a boundary: a model can run the command under a
//! pseudo-terminal (for example `script`) and type the id itself (spec
//! section 11, honest limit). Lower still, one `sqlite3` UPDATE on the file
//! makes `due` print agent text; that needs no command here, so these
//! commands add no new hole. Until the sandbox keeps the model's shell out of
//! `~/.fieldjay` (F-51.7), no `verified` or adopted row is proven. After `adopt`,
//! `due` shows an agent-made reminder's text, marked "agent-made, adopted";
//! after a later `unadopt` it withholds the text again. An `unadopt` of a
//! reminder that is not adopted is accepted and changes nothing (F-51.6a).
//!
//! `fieldjay-coding event prompt|tool` is the recorder (F-51.8b): it reads one
//! hook input on standard input and stores at most one event, always labelled
//! `untrusted`. It prints nothing on stdout. It exits 0 when the event is
//! stored, was stored before, or is skipped; on any error it exits 1 with one
//! line on stderr that holds a fixed reason and no part of the input, never
//! exit 2. `event tool-failure` is the same recorder for a failed tool call
//! (`PostToolUseFailure`, F-B7): of that input it stores the `error` string.
//! The usage lines do not list it (a test pins them).
//!
//! `fieldjay-coding delete recorded|<event-id>` is the owner's delete of
//! recorded prompts and tool results (F-51.8f; memo D-086), under the close
//! commands' terminal check and with the argument typed again. It shows how
//! many events it will delete, never their text; deletes them and works the
//! reminders out again (`delete_recorded_events`); then compacts the file and
//! empties its write-ahead log (`scrub_file`), and prints what it did and what
//! it cannot reach. When nothing is left to delete it asks nothing and only
//! compacts, so running the same command again finishes an earlier run that
//! could not. After a delete it scans `coding.db`, `coding.db-wal` and
//! `coding.db-shm` for windows of the deleted text (P13 feature 1, IP-5) and
//! prints counts and file names only. It then names, by id and state only,
//! each kept reminder and fact that still holds a window of the deleted text
//! (P13 feature 2, IP-8); that list changes neither the exit code nor the
//! clean line. Exit 0 when compaction completed, the
//! scan found no window of the deleted text or of its row's trace, session
//! and task values, and its controls held; 1 otherwise. The clean line is
//! printed only over such a scan that searched for at least one window of a
//! deleted body; with none (every deleted body too short, low-variety or also
//! held by a kept row, whatever trace, session or task windows are left) it
//! says so and exits 0 (owner decision D-093). While another program holds
//! the file, the compaction is tried up to three times in all, the deleted
//! text's windows still in memory, and the scan runs once, after the last try
//! (IP-6). The run with nothing left to delete has no deleted text to scan
//! for: it prints that the scan did not run, never the clean line, and exits
//! 0 when compaction completed. No hook and no MCP tool calls it.
//!
//! `fieldjay-coding delete recorded --older-than <days>` (P13 feature 3,
//! IP-12) deletes only the recorded events stored more than `<days>` days
//! ago, by the clock read once through SQLite. `<days>` is one whole number
//! from 1 to 36500 in digits and has no default; anything else is refused,
//! exit 1, before the file is opened. An old event that fired a reminder
//! still open (`fired`) is kept, so that reminder stays due, and how many
//! were kept is printed. The owner types the number of days again. The rest
//! (scrub, scan, exit code, clean line, kept copies, nothing left to delete)
//! is the delete's above; its reminder lines name no trigger id.
//!
//! `fieldjay-coding growth` is the owner's read-only growth report (F-51.13):
//! for the coding principal and audience, the events and their body bytes in
//! all and per kind, the bytes of `coding.db` and `coding.db-wal`, the oldest
//! and newest store times, the store time of the newest tool result, and how
//! many bodies the recorder withheld, counted in SQL. It opens the file with
//! `SQLITE_OPEN_READ_ONLY`, never through `coding_file`: it makes no folder
//! and sets no mode, and it prints no body, cue word, reminder text, trace,
//! `cwd`, session or id. When no other program has the file open, SQLite
//! itself makes an empty `coding.db-wal` and a `coding.db-shm` for the read
//! (sqlite.org `wal.html` section 5) and, as measured with SQLite 3.54.1,
//! leaves them; a program that writes the file removes them when it closes and
//! no other program has it open. No file prints one line and exits 0; an error
//! prints one line on stderr and exits 1. No hook and no MCP tool calls it.
//!
//! `fieldjay-coding waiting` is the owner's list of open reminders (F-51.16),
//! under the close commands' terminal check, so that its output does not go
//! into a pipe the model reads (with the same honest limit). It prints every
//! `dormant` or `fired` reminder of the coding audience, oldest first, with
//! its id, state and cue, every field escaped. Like `due`, it shows an
//! agent-made reminder's text only after `adopt`; a reminder with a
//! `task_scope` shows neither its cue nor its text. No hook and no MCP tool
//! calls it.

use fieldjay_engine::delete::{
    delete_and_index, delete_older_and_index, older_counts, recorded_counts, scrub_file_retrying, DeleteError,
    DeleteReport, KeptCopy, Scrub, ScrubFailure,
};
use fieldjay_engine::receipt::{Compaction, Form, Receipt, Scan, ScanFigures, UtcTime, WindowFigures};
use fieldjay_engine::scan::{verify_index, Files, Verdict, WindowIndex};
use fieldjay_engine::RebuildError;
use fieldjay_engine::{
    ack_intention, adopt_intention, cancel_intention, get_intention, intention_adopted,
    list_due_intentions, open_shared, rearm_intention, unadopt_intention, AppendError, DueItem,
    DuePage, DueReason, NewSourceEvent, OpenSharedError, RequestReport, SourceTrust,
    DUE_DEFAULT_MAX_ITEMS, DUE_DEFAULT_PREVIEW_BYTES,
};
use rusqlite::{Connection, ErrorCode, OpenFlags};
use fieldjay_engine::recorder::{
    prepare_cued, prepare_tool_failure_cued, record_cued, Channel, Prepared, HOOK_INPUT_MAX_BYTES,
};
use std::io::{BufRead, IsTerminal, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::process::ExitCode;
use std::time::{Duration, Instant};

#[cfg(feature = "mcp")]
mod mcp;

/// The owner's principal and the coding audience (spec section 3).
const PRINCIPAL: &str = "prn_abhishek";
const AUDIENCE: &str = "claude-code";
/// How long a statement waits for another process's write lock. A read of a
/// WAL file does not wait for a writer (F-51.1).
const BUSY_MS: u32 = 2000;
/// `event` opens the file again while it is busy, with this pause, until this
/// long after the first try: the first switch of a new file to WAL does not
/// wait (F-51.1).
const OPEN_PAUSE: Duration = Duration::from_millis(10);
const OPEN_TRIES_FOR: Duration = Duration::from_millis(1000);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["due"] => due(),
        #[cfg(feature = "mcp")]
        ["mcp"] => mcp::run(),
        ["event", "prompt"] => event(|input| prepare_cued(input, Channel::Prompt)),
        ["event", "tool"] => event(|input| prepare_cued(input, Channel::Tool)),
        ["event", "tool-failure"] => event(prepare_tool_failure_cued),
        ["event", ..] => {
            // Never exit 2 here: on `UserPromptSubmit`, exit 2 blocks the prompt.
            // Not `eprintln!`: it panics when stderr is closed.
            let _ = writeln!(std::io::stderr(), "usage: fieldjay-coding event prompt|tool");
            ExitCode::from(1)
        }
        ["ack", id] => close(Close::Ack, id),
        ["cancel", id] => close(Close::Cancel, id),
        ["rearm", id] => close(Close::Rearm, id),
        ["adopt", id] => close(Close::Adopt, id),
        ["unadopt", id] => close(Close::Unadopt, id),
        ["delete", what] => delete(what),
        ["delete", "recorded", "--older-than", days @ ..] => delete_older(days),
        ["growth"] => growth(),
        ["waiting"] => waiting(),
        _ => {
            eprintln!("usage: fieldjay-coding due | fieldjay-coding ack|cancel|rearm|adopt|unadopt <id> | fieldjay-coding event prompt|tool");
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

/// How one hook's input is read.
type Reader = fn(&[u8]) -> Result<(Prepared, String), &'static str>;

/// `fieldjay-coding event prompt|tool`: read one hook input on stdin and store
/// at most one event. Prints nothing on stdout (on `UserPromptSubmit`,
/// stdout would reach the model). Exit 0 when stored or skipped; exit 1
/// with one line on stderr when nothing could be stored. Never exit 2: on
/// `UserPromptSubmit` that would block the owner's prompt.
fn event(prepare: Reader) -> ExitCode {
    // A panic must not print any part of the input.
    std::panic::set_hook(Box::new(|_| {}));
    match caught(|| record_input(prepare)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            // Not `eprintln!`: it panics when stderr is closed.
            let _ = writeln!(std::io::stderr(), "fieldjay-coding: {reason}; nothing stored");
            ExitCode::from(1)
        }
    }
}

/// `work`'s result; a panic in it becomes a fixed reason.
fn caught(work: impl FnOnce() -> Result<(), &'static str>) -> Result<(), &'static str> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or(Err("the recorder failed"))
}

/// Read one hook input on stdin and store at most one event. `Err` is a fixed
/// reason that holds no part of the input; nothing is stored then.
fn record_input(prepare: Reader) -> Result<(), &'static str> {
    let mut input = Vec::new();
    let limit = HOOK_INPUT_MAX_BYTES as u64 + 1;
    std::io::stdin().take(limit).read_to_end(&mut input).map_err(|_| "could not read the hook input")?;
    let (prepared, cue_text) = prepare(&input)?;
    if matches!(prepared, Prepared::Skip(_)) {
        return Ok(());
    }
    let conn = open_while_busy()?;
    let now: String = conn
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')", [], |row| row.get(0))
        .map_err(|error| sql_reason(&error))?;
    match record_cued(&conn, &prepared, &cue_text, PRINCIPAL, AUDIENCE, &now) {
        Ok(_) => Ok(()),
        Err(AppendError::Invalid(reason)) => Err(reason),
        Err(AppendError::Sql(error)) => Err(sql_reason(&error)),
    }
}

/// `coding_file`, called again while the file is busy, for at most
/// `OPEN_TRIES_FOR`.
fn open_while_busy() -> Result<Connection, &'static str> {
    let started = Instant::now();
    loop {
        let reason = match coding_file() {
            Ok(conn) => return Ok(conn),
            Err(error) => error.reason(),
        };
        if reason != BUSY || started.elapsed() >= OPEN_TRIES_FOR {
            return Err(reason);
        }
        std::thread::sleep(OPEN_PAUSE);
    }
}

/// The reason of a file another process is writing to.
const BUSY: &str = "the file is busy";

/// Why SQLite failed, as a fixed reason: its own text can hold text from the
/// file.
fn sql_reason(error: &rusqlite::Error) -> &'static str {
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy) => BUSY,
        Some(ErrorCode::DiskFull) => "the disk is full",
        Some(ErrorCode::ReadOnly) => "the file cannot be written",
        Some(ErrorCode::CannotOpen) => "the file cannot be opened",
        Some(ErrorCode::SystemIoFailure) => "the file could not be read or written",
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => "the file is not a usable database",
        _ => "the file refused the event",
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
    let mut adopted = Vec::new();
    for item in &page.items {
        adopted.push(
            intention_adopted(&conn, PRINCIPAL, AUDIENCE, &item.intention_id)
                .map_err(|error| error.to_string())?,
        );
    }
    Ok(render(&page, &adopted))
}

/// Why the coding file could not be opened.
enum OpenError {
    Home,
    Files(std::path::PathBuf, std::io::Error),
    Shared(std::path::PathBuf, OpenSharedError),
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Home => write!(f, "HOME is not set"),
            Self::Files(dir, error) => write!(f, "{}: {error}", dir.display()),
            Self::Shared(path, error) => write!(f, "{}: {error:?}", path.display()),
        }
    }
}

impl OpenError {
    /// The same, as a fixed reason with no path in it.
    fn reason(&self) -> &'static str {
        match self {
            Self::Home => "HOME is not set",
            Self::Files(..) => "the folder or the file cannot be made or written",
            Self::Shared(_, OpenSharedError::Sql(error)) => sql_reason(error),
            Self::Shared(..) => "the file cannot be shared",
        }
    }
}

/// `coding_file`, with the error as a line of text.
fn open_coding_file() -> Result<Connection, String> {
    coding_file().map_err(|error| error.to_string())
}

/// Open `$HOME/.fieldjay/coding.db` with `open_shared`. The folder and the file
/// are made if they are missing, and set to 0700 and 0600 on every run,
/// before SQLite opens the file, so its `-wal` and `-shm` files are 0600
/// too.
fn coding_file() -> Result<Connection, OpenError> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or(OpenError::Home)?;
    let dir = std::path::Path::new(&home).join(".fieldjay");
    let path = dir.join("coding.db");
    let shown = |error: std::io::Error| OpenError::Files(dir.clone(), error);
    std::fs::create_dir_all(&dir).map_err(shown)?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).map_err(shown)?;
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(shown)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(shown)?;
    open_shared(&path, BUSY_MS).map_err(|error| OpenError::Shared(path, error))
}

/// The page as plain text: a header line, one line per item, and a footer
/// line. An empty page is the empty string. `adopted[n]` says whether item
/// `n` was adopted.
fn render(page: &DuePage, adopted: &[bool]) -> String {
    if page.items.is_empty() {
        return String::new();
    }
    let mut text = format!("Fieldjay: {} reminder(s) due for this coding agent", page.items.len());
    if page.left_out > 0 {
        text.push_str(&format!(", {} more not shown", page.left_out));
    }
    text.push_str(".\n");
    for (item, adopted) in page.items.iter().zip(adopted) {
        text.push_str(&render_item(item, *adopted));
        text.push('\n');
    }
    text.push_str("Only the owner closes a reminder, from a terminal outside this session.\n");
    text
}

/// One item on one line. The text of an agent-made item that was not adopted
/// is never read here.
fn render_item(item: &DueItem, adopted: bool) -> String {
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
    if item.created_trust == "untrusted" && !adopted {
        line.push_str("agent-made, not adopted");
    } else {
        let made = if item.created_trust == "untrusted" {
            String::from("agent-made, adopted")
        } else {
            format!("created {}", item.created_trust)
        };
        line.push_str(&format!("{made}; text: {}", one_line(&item.preview)));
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

/// `text` with every control character (a line break included) and the line
/// and paragraph separators U+2028 and U+2029 replaced by a space, so an item
/// stays on its line even for a reader that splits lines on those separators.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') { ' ' } else { c })
        .collect()
}

/// The owner's five close commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Close {
    Ack,
    Cancel,
    Rearm,
    Adopt,
    Unadopt,
}

impl Close {
    /// The verb shown to the owner, and the request kind stored.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Ack => ("acknowledge", "intention.ack"),
            Self::Cancel => ("cancel", "intention.cancel"),
            Self::Rearm => ("re-arm", "intention.rearm"),
            Self::Adopt => ("adopt", "intention.adopt"),
            Self::Unadopt => ("unadopt", "intention.unadopt"),
        }
    }
}

/// `fieldjay-coding <close> <id>`: refused, writing nothing, unless standard
/// input and standard output are both a terminal. Exit 0 when the engine
/// accepted the request, 1 otherwise.
fn close(kind: Close, id: &str) -> ExitCode {
    if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        eprintln!(
            "fieldjay-coding: {} needs a terminal for its input and its output; nothing was stored",
            kind.names().0
        );
        return ExitCode::from(1);
    }
    let conn = match open_coding_file() {
        Ok(conn) => conn,
        Err(error) => {
            eprintln!("fieldjay-coding: {error}; nothing was stored");
            return ExitCode::from(1);
        }
    };
    let mut input = std::io::stdin().lock();
    match close_on(&conn, kind, id, &mut input, &mut std::io::stdout()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("fieldjay-coding: {error}");
            ExitCode::from(1)
        }
    }
}

/// Show reminder `id` (every field escaped) and whether it is adopted, ask
/// for its id again on `input`, and send one `verified` request. `Ok(true)` when the engine
/// accepted it. Writes nothing when the id is unknown or not typed again
/// exactly.
fn close_on(
    conn: &Connection,
    kind: Close,
    id: &str,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let (verb, request_kind) = kind.names();
    let shown = |error: std::io::Error| error.to_string();
    let Some(record) = get_intention(conn, PRINCIPAL, AUDIENCE, id).map_err(|e| e.to_string())? else {
        writeln!(out, "No reminder {} in this audience. Nothing was stored.", id.escape_debug())
            .map_err(shown)?;
        return Ok(false);
    };
    let cue = match (&record.words, &record.due_at) {
        (Some(words), _) => format!("cue words: {}", words.escape_debug()),
        (_, due_at) => format!("due at {}", due_at.as_deref().unwrap_or("-").escape_debug()),
    };
    let adopted = if intention_adopted(conn, PRINCIPAL, AUDIENCE, id).map_err(|e| e.to_string())? {
        "adopted"
    } else {
        "not adopted"
    };
    writeln!(
        out,
        "Reminder {}: {}, created {}, {adopted}, {cue}.\nText: {}",
        record.intention_id.escape_debug(),
        record.state.escape_debug(),
        record.created_trust.escape_debug(),
        record.text.escape_debug()
    )
    .map_err(shown)?;
    write!(out, "To {verb} it, type its id again: ").map_err(shown)?;
    out.flush().map_err(shown)?;
    let mut typed = String::new();
    input.read_line(&mut typed).map_err(shown)?;
    if typed.trim_end_matches(['\n', '\r']) != id {
        writeln!(out, "Not the same id. Nothing was stored.").map_err(shown)?;
        return Ok(false);
    }
    let now: String = conn
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    let mut random = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut random))
        .map_err(shown)?;
    let event_id: String = std::iter::once(String::from("evt_fc_"))
        .chain(random.iter().map(|byte| format!("{byte:02x}")))
        .collect();
    let event = NewSourceEvent {
        event_id: &event_id,
        body: "",
        occurred_at: &now,
        session_id: "terminal",
        task_id: "",
        trace_ids: "[]",
        contract_version: "fieldjay-coding-0.1",
        kind: request_kind,
        principal_id: PRINCIPAL,
        audience: AUDIENCE,
        source_trust: SourceTrust::Verified,
    };
    let call = match kind {
        Close::Ack => ack_intention,
        Close::Cancel => cancel_intention,
        Close::Rearm => rearm_intention,
        Close::Adopt => adopt_intention,
        Close::Unadopt => unadopt_intention,
    };
    let report = call(conn, &event, id).map_err(|error| format!("{error:?}"))?;
    match report {
        RequestReport::Accepted | RequestReport::AlreadyStored => {
            writeln!(out, "Done: {verb} {}.", id.escape_debug()).map_err(shown)?;
            Ok(true)
        }
        RequestReport::Refused(refusal) => {
            writeln!(out, "Refused ({refusal:?}). The reminder is unchanged.").map_err(shown)?;
            Ok(false)
        }
    }
}

/// `fieldjay-coding delete recorded|<event-id>`: refused, deleting nothing,
/// unless standard input and standard output are both a terminal.
fn delete(what: &str) -> ExitCode {
    let mut run = match delete_run() {
        Ok(run) => run,
        Err(code) => return code,
    };
    let mut input = std::io::stdin().lock();
    match delete_on(&mut run, what, &mut input, &mut std::io::stdout()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("fieldjay-coding: {error}");
            ExitCode::from(1)
        }
    }
}

/// Both delete forms: refused, with one line and exit 1, unless standard
/// input and standard output are both a terminal; then the file, opened as
/// `due` opens it.
fn delete_run() -> Result<DeleteRun, ExitCode> {
    if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        eprintln!("fieldjay-coding: delete needs a terminal for its input and its output; nothing was deleted");
        return Err(ExitCode::from(1));
    }
    match open_coding_file() {
        Ok(conn) => Ok(DeleteRun { conn, scan_files: Default::default() }),
        Err(error) => {
            eprintln!("fieldjay-coding: {error}; nothing was deleted");
            Err(ExitCode::from(1))
        }
    }
}

/// The delete's connection, then the scan's handles on `coding.db`,
/// `coding.db-wal` and `coding.db-shm`, in this order on purpose: Rust drops a
/// struct's fields in the order they are declared, so `conn` is always closed
/// before any of the handles. A `close()` of any descriptor on these files
/// while a SQLite connection of this process is open cancels that process's
/// POSIX locks on the file (sqlite.org/howtocorrupt.html, section 2.2), and the
/// connection could then take itself for the last one and checkpoint and
/// delete `-wal` and `-shm` while another program still uses them. The handles
/// are opened while `conn` is open, so they read the files as the scan left
/// them, and nothing closes them before the whole struct is dropped.
struct DeleteRun {
    conn: Connection,
    scan_files: [Option<std::fs::File>; 3],
}

/// What a delete run read once at its start, for its receipt block (P13
/// IP-19): a random id from SQLite's `randomblob(16)`, the clock through
/// SQLite, the form, and the file's own layout number (`PRAGMA
/// user_version`). Nothing of any event.
struct RunStart {
    id: [u8; 16],
    time: UtcTime,
    form: Form,
    file_layout: i32,
}

/// The id and the time from one row of a statement that selected
/// `randomblob(16)` and `strftime('%Y-%m-%dT%H:%M:%SZ', 'now')`, then the
/// file's layout number.
fn run_start(conn: &Connection, form: Form, id: Vec<u8>, time: Option<String>) -> Result<RunStart, String> {
    let unread = || String::from("the clock could not be read; nothing was deleted");
    let id: [u8; 16] = id.try_into().map_err(|_| unread())?;
    let time = time.as_deref().and_then(UtcTime::parse).ok_or_else(unread)?;
    let file_layout: i32 =
        conn.pragma_query_value(None, "user_version", |row| row.get(0)).map_err(|error| sql_reason(&error).to_string())?;
    Ok(RunStart { id, time, form, file_layout })
}

/// The receipt block of a run that reached the file: printed last, after
/// what the delete cannot reach. It holds no deleted text, no deleted id and
/// no hash of either (P13 feature 6, item 2); `Receipt` has no field that
/// could.
fn receipt_block(start: &RunStart, deleted: (usize, usize, usize), scrub: &Scrub, scan: Scan) -> String {
    let (prompts, tool_results, kept) = deleted;
    fieldjay_engine::receipt::render(&Receipt {
        id: start.id,
        time: start.time,
        form: start.form,
        prompts: prompts as u64,
        tool_results: tool_results as u64,
        kept_for_open_reminders: kept as u64,
        compaction: Compaction::of(scrub),
        scan,
        file_layout: start.file_layout,
        not_reached: NOT_REACHED,
    })
}

/// What the delete cannot reach, printed after every run that reaches the
/// file.
const NOT_REACHED: &str = "Not reached by this command: the copy Claude Code already sent to the model provider with each prompt and tool result; Claude Code's own session transcripts, kept in plain text under ~/.claude/projects for 30 days by default, which hold the same prompts and tool output before redaction; backups and copies of ~/.fieldjay (Time Machine, snapshots, synced folders); old blocks the disk keeps (a truncated or deleted -wal file, or a deleted -journal file, is not overwritten); and the text of reminders and facts.\nRecording goes on: events recorded after this are kept.\n";

/// The receipt's line about the three files.
fn scrub_line(scrub: &Scrub) -> &'static str {
    match (scrub.vacuum_failed, scrub.clean()) {
        (_, true) => "The file was compacted and its write-ahead log emptied: deleted text is no longer in coding.db, coding.db-wal or coding.db-shm.",
        (Some(ScrubFailure::DiskFull), _) => "The disk is too full to compact the file (it can need up to twice the file's size free): deleted text may still be in coding.db and coding.db-wal. Free some space and run the same command again.",
        (Some(ScrubFailure::Other), _) => "The file could not be compacted: deleted text may still be in coding.db and coding.db-wal. Run the same command again.",
        _ => "Another program has the file open (a running Claude Code session), so the file was not compacted or its write-ahead log not emptied: deleted text may still be in coding.db and coding.db-wal. Close the sessions and run the same command again.",
    }
}

/// Why the delete stopped, as a plain line; nothing was deleted.
fn delete_error_line(error: &DeleteError) -> String {
    match error {
        DeleteError::Rebuild(RebuildError::Unreplayable { event_id, reason }) => format!(
            "nothing was deleted: the log cannot be replayed at event {} ({reason}); removing coding.db and its -wal and -shm files, while no session runs, is the way out",
            event_id.escape_debug()
        ),
        DeleteError::Rebuild(RebuildError::Sql(error)) | DeleteError::Sql(error) => {
            format!("nothing was deleted: {}", sql_reason(error))
        }
        DeleteError::NotFound | DeleteError::NotRecorded => String::from("nothing was deleted: the event is not a recorded event of this audience"),
        DeleteError::Scan(_) => String::from("nothing was deleted: the deleted text is too large to scan"),
        DeleteError::BadCutoff => String::from("nothing was deleted: the age limit is not a time in the form YYYY-MM-DDTHH:MM:SSZ"),
    }
}

/// Compaction completed, without a claim about the bytes.
const COMPACTED: &str = "The file was compacted and its write-ahead log emptied.";

/// The scrub runs this many times in all while another program holds the
/// file, with `SCRUB_PAUSE` before each try after the first (P13 feature 1).
/// Each try's checkpoint already waits up to `BUSY_MS` for readers, and a try
/// whose `VACUUM` a writer keeps busy waits up to `BUSY_MS` for it too, so the
/// delete waits about 7 s with a reader held throughout, and up to about
/// 13.5 s if a writer holds the write lock (measured in review). A short read
/// of a hook ends well inside that.
const SCRUB_TRIES: u32 = 3;
const SCRUB_PAUSE: Duration = Duration::from_millis(250);

/// The scan's line on a run with nothing left to delete (P13 section 5).
const NOT_RUN: &str = "scan: not run, deleted text is no longer known";

/// Opens `coding.db`, `coding.db-wal` and `coding.db-shm` next to `conn`'s
/// file into `files`, while `conn` is open. A file that does not exist is
/// `None` and is scanned as empty. Refuses, changing nothing, when `files`
/// already holds a handle: replacing it would close it while `conn` is open
/// (sqlite.org/howtocorrupt.html, section 2.2).
fn open_scan_files(conn: &Connection, files: &mut [Option<std::fs::File>; 3]) -> std::io::Result<()> {
    if files.iter().any(Option::is_some) {
        return Err(std::io::Error::other("the scan's files are already open"));
    }
    let db = conn.path().unwrap_or_default();
    for (slot, suffix) in files.iter_mut().zip(["", "-wal", "-shm"]) {
        *slot = match std::fs::File::open(format!("{db}{suffix}")) {
            Ok(file) => Some(file),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
    }
    Ok(())
}

/// Opens the three files into `files` and scans them with `index`. The
/// handles stay in `files`, so they are closed only with the `DeleteRun` that
/// holds them, after its connection.
fn scan_three(
    conn: &Connection,
    files: &mut [Option<std::fs::File>; 3],
    index: &WindowIndex,
    compaction_completed: bool,
) -> std::io::Result<Verdict> {
    open_scan_files(conn, files)?;
    let [mut no_db, mut no_wal, mut no_shm] = [std::io::empty(), std::io::empty(), std::io::empty()];
    let [db, wal, shm] = files;
    let files = Files { db: reader(db, &mut no_db), wal: reader(wal, &mut no_wal), shm: reader(shm, &mut no_shm) };
    verify_index(index, files, compaction_completed)
}

/// The open file, or `none` (empty) when it does not exist.
fn reader<'a>(file: &'a mut Option<std::fs::File>, none: &'a mut std::io::Empty) -> &'a mut dyn Read {
    match file {
        Some(file) => file,
        None => none,
    }
}

/// The scan's lines: counts and file names only (P13 rule 3).
fn scan_lines(verdict: &Verdict) -> String {
    let mut text = String::new();
    for file in verdict.files() {
        text += &format!("Scan of {}: {} bytes, {} window(s) of deleted text found.\n", file.name, file.size, file.body_finds);
    }
    let [db, wal, shm] = verdict.files();
    text += &format!(
        "Row leftovers (trace, session and task values of the deleted events): {} window(s) found in {}, {} in {}, {} in {}.\n",
        db.metadata_finds, db.name, wal.metadata_finds, wal.name, shm.metadata_finds, shm.name
    );
    let stats = verdict.stats();
    text += &format!(
        "Windows: {} made from the deleted text, {} low-variety and not searched, {} dropped because a kept row holds them too; {} text(s) under 16 bytes not searched.\n",
        stats.windows_made, stats.low_variety, stats.dropped, stats.too_short_texts
    );
    let found = |held: bool| if held { "was found" } else { "was not found" };
    let kept = match verdict.kept_control_held() {
        Some(held) => format!("a window of a kept text {} in coding.db", found(held)),
        None => String::from("no kept text to check"),
    };
    text += &format!(
        "Controls: the SQLite header {} in coding.db; {kept}; a never-written window {}; the probe {}.\n",
        found(verdict.header_control_held()),
        if verdict.negative_control_held() { "was found nowhere" } else { "was found" },
        if verdict.probe_held() { "held" } else { "failed" },
    );
    text
}

/// One line per kept reminder and fact that holds its own copy of a window
/// of the deleted text, or one line saying none does (P13 feature 2, step 1).
/// Windows start every 8 bytes, so only a copy of 23 bytes or more of the
/// stored text is sure to hold one; the none line says so. Ids and states
/// only: never a text, cue word, subject or value (P13 rule 3).
fn kept_copy_lines(copies: &[KeptCopy]) -> String {
    if copies.is_empty() {
        return String::from("No kept reminder or fact holds a copy of 23 bytes or more of the deleted text as stored. A shorter or reworded copy, or one of text with few different characters, can be missed.\n");
    }
    let mut text = String::new();
    for copy in copies {
        text += &match copy {
            KeptCopy::Reminder { intention_id, state, created_trust, adopted } => format!(
                "Kept reminder {} holds its own copy of a piece of the deleted text: {}, created {}, {}.\n",
                intention_id.escape_debug(),
                state.escape_debug(),
                created_trust.escape_debug(),
                if *adopted { "adopted" } else { "not adopted" }
            ),
            KeptCopy::Fact { fact_id, current } => format!(
                "Kept fact {} holds its own copy of a piece of the deleted text: {}.\n",
                fact_id.escape_debug(),
                if *current { "current" } else { "replaced" }
            ),
        };
    }
    text
}

/// Show how many recorded events `what` (`recorded`, or one event id) names,
/// ask for `what` again on `input`, then delete, scrub, scan, and print the
/// receipt. `Ok(true)` when compaction completed and the scan passed. When
/// none is left, ask nothing and only scrub; then say the scan did not run
/// (the deleted text is no longer known), never print the clean line, and
/// `Ok(true)` when compaction completed (IP-6). The scrub is tried up to
/// `SCRUB_TRIES` times while another program holds the file. Deletes nothing
/// when `what` is not typed again exactly, and then does not scrub either.
fn delete_on(run: &mut DeleteRun, what: &str, input: &mut dyn BufRead, out: &mut dyn Write) -> Result<bool, String> {
    delete_with_pause(run, what, input, out, &mut || std::thread::sleep(SCRUB_PAUSE))
}

/// `delete_on` with `pause` run between the scrub's tries in place of the
/// `SCRUB_PAUSE` sleep, so a test can end another connection's read there
/// without a timed wait.
fn delete_with_pause(
    run: &mut DeleteRun,
    what: &str,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    pause: &mut dyn FnMut(),
) -> Result<bool, String> {
    let conn = &run.conn;
    let shown = |error: std::io::Error| error.to_string();
    let only = (what != "recorded").then_some(what);
    let form = if only.is_some() { Form::OneEvent } else { Form::Recorded };
    let (id, time) = conn
        .query_row("SELECT randomblob(16), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')", [], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|error| sql_reason(&error).to_string())?;
    let start = run_start(conn, form, id, time)?;
    let (prompts, tools) = recorded_counts(conn, PRINCIPAL, AUDIENCE, only).map_err(|e| sql_reason(&e).to_string())?;
    if (prompts, tools) == (0, 0) {
        match only {
            Some(_) => writeln!(out, "No recorded event {} in this audience. Nothing was deleted.", what.escape_debug()),
            None => writeln!(out, "No recorded prompt or tool result of this coding agent is left to delete."),
        }
        .map_err(shown)?;
    } else {
        writeln!(
            out,
            "This deletes {prompts} recorded prompt(s) and {tools} recorded tool result(s) of this coding agent, as counted now; the receipt counts what was deleted. Reminders are kept; a reminder one of them fired loses that fire, and an open one waits for its cue words again."
        )
        .map_err(shown)?;
        write!(out, "To delete, type {} again: ", what.escape_debug()).map_err(shown)?;
        out.flush().map_err(shown)?;
        let mut typed = String::new();
        input.read_line(&mut typed).map_err(shown)?;
        if typed.trim_end_matches(['\n', '\r']) != what {
            writeln!(out, "Not the same. Nothing was deleted.").map_err(shown)?;
            return Ok(false);
        }
        let (report, index) = delete_and_index(conn, PRINCIPAL, AUDIENCE, only).map_err(|error| delete_error_line(&error))?;
        writeln!(
            out,
            "Deleted {} recorded prompt(s) and {} recorded tool result(s).",
            report.prompts, report.tool_results
        )
        .map_err(shown)?;
        let named = |state: &Option<(String, Option<String>)>| match state {
            Some((state, Some(by))) => format!("{} by {}", state.escape_debug(), by.escape_debug()),
            Some((state, None)) => state.escape_debug().to_string(),
            None => String::from("absent"),
        };
        for change in &report.changed {
            writeln!(
                out,
                "Reminder {}: was {}, now {}.",
                change.intention_id.escape_debug(),
                named(&change.before),
                named(&change.after)
            )
            .map_err(shown)?;
        }
        return scrub_scan_and_report(run, &report, index, out, pause, &start);
    }
    nothing_left(run, out, pause, &start, 0)
}

/// After a delete: scrub (up to `SCRUB_TRIES` times), scan the three files
/// for `index`, and print the receipt's lines, the kept copies of the
/// report, what the delete cannot reach and, last, the receipt block
/// (IP-19). `Ok(true)` when compaction
/// completed and the scan passed. The pinned clean line only over a scan
/// that ran, searched for a window of a deleted body and passed (D-093).
fn scrub_scan_and_report(
    run: &mut DeleteRun,
    report: &DeleteReport,
    index: WindowIndex,
    out: &mut dyn Write,
    pause: &mut dyn FnMut(),
    start: &RunStart,
) -> Result<bool, String> {
    let conn = &run.conn;
    let shown = |error: std::io::Error| error.to_string();
    let scrub = scrub_file_retrying(conn, SCRUB_TRIES, pause)
        .map_err(|error| format!("the file could not be compacted: {}; run the same command again", sql_reason(&error)))?;
    let verdict = scan_three(conn, &mut run.scan_files, &index, scrub.clean());
    // The windows made are known even when the files cannot be read; the
    // receipt block counts them (IP-19, review round 1).
    let windows = WindowFigures::of(index.stats());
    drop(index);
    let passed = match &verdict {
        Ok(verdict) => verdict.passed(),
        Err(_) => false,
    };
    // Searched: at least one window of a deleted body was looked for. Live
    // metadata windows alone do not count (owner decision D-093).
    let searched = verdict.as_ref().is_ok_and(|verdict| verdict.stats().live_body_windows > 0);
    // The pinned clean line only over a scan that ran, searched and passed.
    if (passed && searched) || !scrub.clean() {
        writeln!(out, "{}", scrub_line(&scrub)).map_err(shown)?;
    } else {
        writeln!(out, "{COMPACTED}").map_err(shown)?;
    }
    match &verdict {
        Ok(verdict) => {
            write!(out, "{}", scan_lines(verdict)).map_err(shown)?;
            if !passed {
                let failures: Vec<String> = verdict.failures().iter().map(ToString::to_string).collect();
                writeln!(out, "Not clean: {}.", failures.join("; ")).map_err(shown)?;
            } else if !searched {
                writeln!(out, "The scan had nothing of the deleted text to search for: every deleted body was under 16 bytes, low-variety, or also held by a kept row, so it cannot show that the deleted text is gone.").map_err(shown)?;
            }
        }
        Err(_) => writeln!(out, "Not clean: the scan could not read the files, so it cannot show that the deleted text is gone.").map_err(shown)?,
    }
    // Information only: a kept copy is not residue of what was deleted,
    // so it changes neither the exit code nor the clean line.
    write!(out, "{}", kept_copy_lines(&report.kept_copies)).map_err(shown)?;
    write!(out, "{NOT_REACHED}").map_err(shown)?;
    let scan = match &verdict {
        Ok(verdict) => Scan::Ran(ScanFigures::of(verdict)),
        Err(_) => Scan::Unreadable(windows),
    };
    let deleted = (report.prompts, report.tool_results, report.kept_for_open_reminders);
    write!(out, "{}", receipt_block(start, deleted, &scrub, scan)).map_err(shown)?;
    Ok(passed)
}

/// With nothing left to delete: scrub only. The deleted text is no longer
/// known, so the scan does not run and the clean line is never printed;
/// `Ok(true)` when compaction completed (IP-6, D-3). The receipt block comes
/// last and says the scan did not run; `kept` is what `--older-than` kept.
fn nothing_left(
    run: &mut DeleteRun,
    out: &mut dyn Write,
    pause: &mut dyn FnMut(),
    start: &RunStart,
    kept: usize,
) -> Result<bool, String> {
    let conn = &run.conn;
    let shown = |error: std::io::Error| error.to_string();
    let scrub = scrub_file_retrying(conn, SCRUB_TRIES, pause)
        .map_err(|error| format!("the file could not be compacted: {}; run the same command again", sql_reason(&error)))?;
    // The deleted text is no longer known, so there is nothing to scan for and
    // the clean line is never printed; exit 0 when compaction completed (P13
    // section 5, open decision D-3).
    if scrub.clean() {
        writeln!(out, "{COMPACTED}").map_err(shown)?;
    } else {
        writeln!(out, "{}", scrub_line(&scrub)).map_err(shown)?;
    }
    writeln!(out, "{NOT_RUN}").map_err(shown)?;
    write!(out, "{NOT_REACHED}").map_err(shown)?;
    write!(out, "{}", receipt_block(start, (0, 0, kept), &scrub, Scan::NotRun)).map_err(shown)?;
    Ok(scrub.clean())
}

/// The most days `delete recorded --older-than` takes: 100 years. A limit
/// that far back reaches no event a file of this program holds, and a fixed
/// bound keeps SQLite's date arithmetic inside the years it handles.
const OLDER_THAN_MAX_DAYS: u32 = 36500;

/// Why `delete recorded --older-than` refused before it opened anything.
const OLDER_THAN_REFUSED: &str = "delete recorded --older-than needs one whole number of days, from 1 to 36500, written in digits only; there is no default; nothing was deleted";

/// The words after `delete recorded --older-than`: exactly one whole number
/// of days from 1 to `OLDER_THAN_MAX_DAYS`, in ASCII digits only (no sign,
/// no space, no unit). There is no default (P13 D-9): a missing number is
/// refused like a wrong one.
fn older_than_days(args: &[&str]) -> Result<u32, &'static str> {
    match args {
        [days] if !days.is_empty() && days.bytes().all(|byte| byte.is_ascii_digit()) => match days.parse::<u32>() {
            Ok(days) if (1..=OLDER_THAN_MAX_DAYS).contains(&days) => Ok(days),
            _ => Err(OLDER_THAN_REFUSED),
        },
        _ => Err(OLDER_THAN_REFUSED),
    }
}

/// `fieldjay-coding delete recorded --older-than <days>`: refused, before
/// any file is opened, unless the number of days is well formed; then
/// `delete_run`, as `delete`.
fn delete_older(args: &[&str]) -> ExitCode {
    let days = match older_than_days(args) {
        Ok(days) => days,
        Err(line) => {
            eprintln!("fieldjay-coding: {line}");
            return ExitCode::from(1);
        }
    };
    let mut run = match delete_run() {
        Ok(run) => run,
        Err(code) => return code,
    };
    let mut input = std::io::stdin().lock();
    match delete_older_on(&mut run, days, &mut input, &mut std::io::stdout()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("fieldjay-coding: {error}");
            ExitCode::from(1)
        }
    }
}

/// The age-limited delete (P13 feature 3). Reads the clock once, through
/// SQLite, as the limit `days` days back; shows how many recorded events
/// stored before it will go and how many are kept because they fired a
/// reminder still open; asks for the number of days again on `input`; then
/// deletes with that same limit, so the count shown is the count deleted
/// unless a reminder changes state meanwhile. The rest is `delete_on`'s:
/// scrub, scan, kept copies, what it cannot reach, and nothing left to
/// delete asks nothing and only scrubs. A reminder's change line names no
/// trigger id: the trigger can be a deleted event (P13 rule 3).
fn delete_older_on(run: &mut DeleteRun, days: u32, input: &mut dyn BufRead, out: &mut dyn Write) -> Result<bool, String> {
    delete_older_with_pause(run, days, input, out, &mut || std::thread::sleep(SCRUB_PAUSE))
}

/// `delete_older_on` with `pause` between the scrub's tries, as
/// `delete_with_pause`.
fn delete_older_with_pause(
    run: &mut DeleteRun,
    days: u32,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    pause: &mut dyn FnMut(),
) -> Result<bool, String> {
    let conn = &run.conn;
    let shown = |error: std::io::Error| error.to_string();
    // One statement, one step: SQLite gives every 'now' in one
    // sqlite3_step() the same value (sqlite.org/lang_datefunc.html), so the
    // limit and the receipt's time are one clock read.
    let (before, id, time): (Option<String>, Vec<u8>, Option<String>) = conn
        .query_row(
            "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?1), randomblob(16), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
            [format!("-{days} days")],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|error| sql_reason(&error).to_string())?;
    let before = before.ok_or_else(|| String::from("the clock could not be read; nothing was deleted"))?;
    let start = run_start(conn, Form::OlderThan { days }, id, time)?;
    let counts = older_counts(conn, PRINCIPAL, AUDIENCE, &before).map_err(|error| delete_error_line(&error))?;
    let kept = counts.kept_for_open_reminders;
    if (counts.prompts, counts.tool_results) == (0, 0) {
        writeln!(out, "No recorded prompt or tool result of this coding agent stored more than {days} day(s) ago is left to delete; {kept} older one(s) are kept because they fired a reminder that is still open.").map_err(shown)?;
        return nothing_left(run, out, pause, &start, kept);
    }
    writeln!(
        out,
        "This deletes {} recorded prompt(s) and {} recorded tool result(s) of this coding agent stored more than {days} day(s) ago, as counted now, and keeps {kept} older one(s) that fired a reminder that is still open, so that it stays due; the receipt counts what was deleted. Reminders are kept; an acknowledged or cancelled reminder one of them fired stays closed.",
        counts.prompts, counts.tool_results
    )
    .map_err(shown)?;
    write!(out, "To delete, type {days} again: ").map_err(shown)?;
    out.flush().map_err(shown)?;
    let mut typed = String::new();
    input.read_line(&mut typed).map_err(shown)?;
    if typed.trim_end_matches(['\n', '\r']) != days.to_string() {
        writeln!(out, "Not the same. Nothing was deleted.").map_err(shown)?;
        return Ok(false);
    }
    let (report, index) =
        delete_older_and_index(conn, PRINCIPAL, AUDIENCE, &before).map_err(|error| delete_error_line(&error))?;
    writeln!(
        out,
        "Deleted {} recorded prompt(s) and {} recorded tool result(s) stored more than {days} day(s) ago; kept {} older one(s) that fired a reminder that is still open.",
        report.prompts, report.tool_results, report.kept_for_open_reminders
    )
    .map_err(shown)?;
    let named = |state: &Option<(String, Option<String>)>| match state {
        Some((state, Some(_))) => format!("{} with a trigger", state.escape_debug()),
        Some((state, None)) => format!("{} with no trigger", state.escape_debug()),
        None => String::from("absent"),
    };
    for change in &report.changed {
        writeln!(
            out,
            "Reminder {}: was {}, now {}.",
            change.intention_id.escape_debug(),
            named(&change.before),
            named(&change.after)
        )
        .map_err(shown)?;
    }
    scrub_scan_and_report(run, &report, index, out, pause, &start)
}

/// `fieldjay-coding growth`: the report on stdout and exit 0, or one line on
/// stderr and exit 1.
fn growth() -> ExitCode {
    match growth_text() {
        Ok(text) => {
            let _ = std::io::stdout().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("fieldjay-coding growth: {error}");
            ExitCode::from(1)
        }
    }
}

/// The bytes of the file at `path`, or `None` when there is no such file.
fn file_bytes(path: &std::path::Path) -> Result<Option<u64>, String> {
    match std::fs::metadata(path) {
        Ok(meta) => Ok(Some(meta.len())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// One kind's numbers in the growth report.
struct KindGrowth {
    kind: String,
    events: i64,
    body_bytes: i64,
    oldest: String,
    newest: String,
    withheld: i64,
}

/// The growth report as plain text. Opens `$HOME/.fieldjay/coding.db`
/// read-only, never through `coding_file`; makes no folder and sets no mode.
fn growth_text() -> Result<String, String> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or("HOME is not set")?;
    let dir = std::path::Path::new(&home).join(".fieldjay");
    let path = dir.join("coding.db");
    let Some(db_bytes) = file_bytes(&path)? else {
        return Ok(String::from("No coding file at ~/.fieldjay/coding.db: nothing is recorded yet.\n"));
    };
    let wal_bytes = file_bytes(&dir.join("coding.db-wal"))?.unwrap_or(0);
    let conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| error.to_string())?;
    // One statement, so every number comes from one snapshot. Of a trace, only
    // whether it holds `withheld` is read, and only as a count.
    let mut statement = conn
        .prepare(
            "SELECT kind, count(*), sum(octet_length(body)), min(recorded_at), max(recorded_at),
                    sum(CASE WHEN json_valid(trace_ids) THEN json_extract(trace_ids, '$.withheld') IS NOT NULL ELSE 0 END)
             FROM source_event WHERE principal_id = ?1 AND audience = ?2
             GROUP BY kind ORDER BY kind",
        )
        .map_err(|error| error.to_string())?;
    let kinds: Vec<KindGrowth> = statement
        .query_map([PRINCIPAL, AUDIENCE], |row| {
            Ok(KindGrowth {
                kind: row.get(0)?,
                events: row.get(1)?,
                body_bytes: row.get(2)?,
                oldest: row.get(3)?,
                newest: row.get(4)?,
                withheld: row.get(5)?,
            })
        })
        .and_then(|rows| rows.collect())
        .map_err(|error| error.to_string())?;
    let events: i64 = kinds.iter().map(|kind| kind.events).sum();
    let body_bytes: i64 = kinds.iter().map(|kind| kind.body_bytes).sum();
    let mut text = format!(
        "coding.db: {db_bytes} bytes\ncoding.db-wal: {wal_bytes} bytes\nevents of this coding agent: {events}, {body_bytes} body bytes\n"
    );
    for kind in &kinds {
        text.push_str(&format!(
            "- {}: {} event(s), {} body bytes\n",
            kind.kind.escape_debug(),
            kind.events,
            kind.body_bytes
        ));
    }
    let oldest = kinds.iter().map(|kind| kind.oldest.as_str()).min().unwrap_or("none");
    let newest = kinds.iter().map(|kind| kind.newest.as_str()).max().unwrap_or("none");
    let newest_tool = kinds
        .iter()
        .find(|kind| kind.kind == "coding.tool_output")
        .map_or("none", |kind| kind.newest.as_str());
    let withheld: i64 = kinds.iter().map(|kind| kind.withheld).sum();
    text.push_str(&format!(
        "oldest event stored: {}\nnewest event stored: {}\nnewest tool result stored: {}\nbodies the recorder withheld: {withheld}\n",
        oldest.escape_debug(),
        newest.escape_debug(),
        newest_tool.escape_debug()
    ));
    Ok(text)
}

/// `fieldjay-coding waiting`: refused, showing nothing, unless standard input
/// and standard output are both a terminal. Exit 0 when the list was shown, 1
/// otherwise.
fn waiting() -> ExitCode {
    if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        eprintln!("fieldjay-coding: waiting needs a terminal for its input and its output; nothing was shown");
        return ExitCode::from(1);
    }
    match open_coding_file().and_then(|conn| waiting_text(&conn)) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("fieldjay-coding: {error}; nothing was shown");
            ExitCode::from(1)
        }
    }
}

/// The open reminders of this principal and audience, in the order their
/// creates were stored, one line each. The text of an agent-made reminder that
/// was not adopted, and the cue and text of a scoped one, are never read from
/// the file here: the first query reads no text and no scoped cue.
fn waiting_text(conn: &Connection) -> Result<String, String> {
    let mut statement = conn
        .prepare(
            "SELECT i.intention_id, i.state, i.task_scope IS NOT NULL,
                    CASE WHEN i.task_scope IS NULL THEN i.words END,
                    CASE WHEN i.task_scope IS NULL THEN i.due_at END, i.created_trust
             FROM intention i JOIN source_event e ON e.event_id = i.intention_id
             WHERE i.principal_id = ?1 AND i.audience = ?2 AND i.state IN ('dormant', 'fired')
             ORDER BY e.seq",
        )
        .map_err(|error| error.to_string())?;
    let lines = statement
        .query_map((PRINCIPAL, AUDIENCE), |row| {
            let id: String = row.get(0)?;
            let state: String = row.get(1)?;
            let mut line = format!("- {}: {}; ", id.escape_debug(), state.escape_debug());
            if row.get::<_, bool>(2)? {
                line.push_str("scoped to a project; text hidden here");
                return Ok(line);
            }
            match (row.get::<_, Option<String>>(3)?, row.get::<_, Option<String>>(4)?) {
                (Some(words), _) => line.push_str(&format!("cue words: {}", words.escape_debug())),
                (None, Some(due_at)) => line.push_str(&format!("due at {}", due_at.escape_debug())),
                (None, None) => line.push_str("no cue"),
            }
            let trust: String = row.get(5)?;
            if trust == "untrusted" && !intention_adopted(conn, PRINCIPAL, AUDIENCE, &id)? {
                line.push_str("; agent-made, not adopted");
                return Ok(line);
            }
            let made = if trust == "untrusted" {
                String::from("agent-made, adopted")
            } else {
                format!("created {}", trust.escape_debug())
            };
            let text: String =
                conn.query_row("SELECT text FROM intention WHERE intention_id = ?1", [&id], |row| row.get(0))?;
            line.push_str(&format!("; {made}; text: {}", text.escape_debug()));
            Ok(line)
        })
        .and_then(|rows| rows.collect::<Result<Vec<String>, _>>())
        .map_err(|error| error.to_string())?;
    if lines.is_empty() {
        return Ok(String::from("No reminder is waiting for this coding agent.\n"));
    }
    let mut text = format!("Fieldjay: {} reminder(s) waiting for this coding agent, oldest first.\n", lines.len());
    for line in &lines {
        text.push_str(line);
        text.push('\n');
    }
    text.push_str("fieldjay-coding adopt <id> shows an agent-made reminder's text and stores nothing unless its id is typed again.\n");
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::{close_on, Close, AUDIENCE, PRINCIPAL};
    use fieldjay_engine::{
        append_source_event, get_intention, intend, intention_adopted, open_shared, AppendReport,
        IntendReport, IntentionCue, NewSourceEvent, SourceTrust,
    };

    /// Not a test. A new shared file with one `untrusted` time reminder,
    /// `evt_cl_1`, due in 2020, whose text is `text`.
    fn file_with_reminder(name: &str, text: &str) -> (std::path::PathBuf, rusqlite::Connection) {
        let path = std::env::temp_dir().join(format!("fieldjay-coding-close-{name}-{}.db", std::process::id()));
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
        let conn = open_shared(&path, 2000).expect("open_shared");
        let create = NewSourceEvent {
            event_id: "evt_cl_1",
            body: text,
            occurred_at: "2020-01-01T00:00:00Z",
            session_id: "ses_test",
            task_id: "tsk_test",
            trace_ids: "[]",
            contract_version: "fieldjay-coding-test",
            kind: "intention.create",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Untrusted,
        };
        let cue = IntentionCue::DueAt { due_at: "2020-01-02T00:00:00Z" };
        assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
        (path, conn)
    }

    /// Not a test. Runs `close_on` with `typed` as the owner's input, and
    /// returns its answer and what it printed.
    fn close(conn: &rusqlite::Connection, kind: Close, id: &str, typed: &str) -> (bool, String) {
        let mut out = Vec::new();
        let done = close_on(conn, kind, id, &mut typed.as_bytes(), &mut out).expect("close_on");
        (done, String::from_utf8(out).expect("utf-8"))
    }

    fn requests(conn: &rusqlite::Connection) -> Vec<(String, String)> {
        let mut statement = conn
            .prepare("SELECT kind, source_trust FROM source_event WHERE kind <> 'intention.create' ORDER BY seq")
            .expect("prepare");
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    #[test]
    fn close_on_stores_a_verified_request_only_after_the_id_is_typed_again() {
        let (path, conn) = file_with_reminder("retype", "rotate the keys");
        // A wrong id, an empty line, a prefix, no input, a space or a tab
        // after the id, a space before it, and the id in capitals store
        // nothing.
        for typed in ["evt_cl_2\n", "\n", "evt_cl\n", "", "evt_cl_1 \n", "evt_cl_1\t\n", " evt_cl_1\n", "EVT_CL_1\n"] {
            let (done, out) = close(&conn, Close::Adopt, "evt_cl_1", typed);
            assert!(!done, "{typed:?}");
            assert!(out.ends_with("Not the same id. Nothing was stored.\n"), "{out:?}");
        }
        assert!(requests(&conn).is_empty());
        // The id typed again: one `verified` adopt is stored and accepted.
        let (done, out) = close(&conn, Close::Adopt, "evt_cl_1", "evt_cl_1\n");
        assert!(done, "{out:?}");
        assert!(out.starts_with("Reminder evt_cl_1: dormant, created untrusted, not adopted, due at 2020-01-02T00:00:00Z.\nText: rotate the keys\nTo adopt it, type its id again: "), "{out:?}");
        assert!(out.ends_with("Done: adopt evt_cl_1.\n"), "{out:?}");
        assert_eq!(requests(&conn), [("intention.adopt".to_string(), "verified".to_string())]);
        assert!(intention_adopted(&conn, PRINCIPAL, AUDIENCE, "evt_cl_1").expect("adopted"));
        // Ack, then a second ack is refused by the engine and changes nothing.
        let (done, _) = close(&conn, Close::Ack, "evt_cl_1", "evt_cl_1\r\n");
        assert!(done);
        let state = |conn: &rusqlite::Connection| {
            get_intention(conn, PRINCIPAL, AUDIENCE, "evt_cl_1").expect("get").expect("record").state
        };
        assert_eq!(state(&conn), "acked");
        let (done, out) = close(&conn, Close::Cancel, "evt_cl_1", "evt_cl_1\n");
        assert!(!done);
        assert!(out.ends_with("Refused (Closed). The reminder is unchanged.\n"), "{out:?}");
        assert_eq!(
            requests(&conn),
            [
                ("intention.adopt".to_string(), "verified".to_string()),
                ("intention.ack".to_string(), "verified".to_string()),
                ("intention.cancel".to_string(), "verified".to_string()),
            ]
        );
        // An unknown id stores nothing.
        let (done, out) = close(&conn, Close::Rearm, "evt_cl_none", "evt_cl_none\n");
        assert!(!done);
        assert_eq!(out, "No reminder evt_cl_none in this audience. Nothing was stored.\n");
        assert_eq!(requests(&conn).len(), 3);
        // A re-arm is accepted from `fired` only: a word reminder that a
        // later event fired goes back to `dormant`.
        let create = NewSourceEvent {
            event_id: "evt_cl_w",
            body: "renew the cert",
            occurred_at: "2020-01-01T00:00:00Z",
            session_id: "ses_test",
            task_id: "tsk_test",
            trace_ids: "[]",
            contract_version: "fieldjay-coding-test",
            kind: "intention.create",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Untrusted,
        };
        let cue = IntentionCue::Words { words: &["renew"], task_scope: None, expires_at: None };
        assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
        let later = NewSourceEvent { event_id: "evt_cl_renew", body: "renew it", kind: "test.event", ..create };
        assert_eq!(append_source_event(&conn, &later).expect("append"), AppendReport::Stored);
        let state_of = |id: &str| get_intention(&conn, PRINCIPAL, AUDIENCE, id).expect("get").expect("record").state;
        assert_eq!(state_of("evt_cl_w"), "fired");
        let (done, out) = close(&conn, Close::Rearm, "evt_cl_w", "evt_cl_w\n");
        assert!(done, "{out:?}");
        assert!(out.ends_with("Done: re-arm evt_cl_w.\n"), "{out:?}");
        assert_eq!(state_of("evt_cl_w"), "dormant");
        assert_eq!(requests(&conn).last(), Some(&("intention.rearm".to_string(), "verified".to_string())));
        // Every request has an `event_id` of `evt_fc_` and 32 lower-case hex
        // digits, the session `terminal`, an empty body and task, the trace
        // text `[]`, and the contract version `fieldjay-coding-0.1`.
        let mut statement = conn
            .prepare("SELECT event_id, session_id, body, task_id, trace_ids, contract_version FROM source_event WHERE kind LIKE 'intention.%' AND kind <> 'intention.create'")
            .expect("prepare");
        let stored: Vec<(String, String, String, String, String, String)> = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows");
        assert_eq!(stored.len(), 4);
        for (event_id, session_id, body, task_id, trace_ids, contract_version) in &stored {
            let hex = event_id.strip_prefix("evt_fc_").unwrap_or("");
            assert!(hex.len() == 32 && hex.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')), "{event_id:?}");
            assert_eq!(session_id, "terminal", "{event_id:?}");
            assert_eq!(
                (body.as_str(), task_id.as_str(), trace_ids.as_str(), contract_version.as_str()),
                ("", "", "[]", "fieldjay-coding-0.1"),
                "{event_id:?}"
            );
        }
        drop(statement);
        drop(conn);
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    #[test]
    fn close_on_unadopt_takes_an_adoption_back_and_changes_nothing_when_not_adopted() {
        let (path, conn) = file_with_reminder("unadopt", "rotate the keys");
        // Never adopted: shown as not adopted; the engine accepts the
        // unadopt, stores it, and nothing changes.
        let (done, out) = close(&conn, Close::Unadopt, "evt_cl_1", "evt_cl_1\n");
        assert!(done, "{out:?}");
        assert!(out.starts_with("Reminder evt_cl_1: dormant, created untrusted, not adopted, due at 2020-01-02T00:00:00Z.\nText: rotate the keys\nTo unadopt it, type its id again: "), "{out:?}");
        assert!(out.ends_with("Done: unadopt evt_cl_1.\n"), "{out:?}");
        assert!(!intention_adopted(&conn, PRINCIPAL, AUDIENCE, "evt_cl_1").expect("adopted"));
        // Adopted, then taken back: shown as adopted, and no longer adopted after.
        let (done, _) = close(&conn, Close::Adopt, "evt_cl_1", "evt_cl_1\n");
        assert!(done);
        assert!(intention_adopted(&conn, PRINCIPAL, AUDIENCE, "evt_cl_1").expect("adopted"));
        let (done, out) = close(&conn, Close::Unadopt, "evt_cl_1", "evt_cl_1\n");
        assert!(done, "{out:?}");
        assert!(out.starts_with("Reminder evt_cl_1: dormant, created untrusted, adopted, due at "), "{out:?}");
        assert!(!intention_adopted(&conn, PRINCIPAL, AUDIENCE, "evt_cl_1").expect("adopted"));
        assert_eq!(
            requests(&conn),
            [
                ("intention.unadopt".to_string(), "verified".to_string()),
                ("intention.adopt".to_string(), "verified".to_string()),
                ("intention.unadopt".to_string(), "verified".to_string()),
            ]
        );
        drop(conn);
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    #[test]
    fn close_on_shows_every_field_with_control_characters_escaped() {
        let text = "pay\u{1b}[2J\u{1b}[Hthe invoice\nnow, café";
        let (path, conn) = file_with_reminder("escape", text);
        let (done, out) = close(&conn, Close::Cancel, "evt_cl_1", "no\n");
        assert!(!done);
        assert!(out.contains("Text: pay\\u{1b}[2J\\u{1b}[Hthe invoice\\nnow, café\n"), "{out:?}");
        assert!(!out.contains('\u{1b}'), "{out:?}");
        // The id the owner typed on the command line is escaped where the
        // program repeats it: for an unknown id (the "No reminder" line), and
        // for a reminder whose id holds an escape sequence and that is
        // accepted (the "Done" line).
        let (done, out) = close(&conn, Close::Ack, "evt\u{1b}[2J_x", "no\n");
        assert!(!done);
        assert_eq!(out, "No reminder evt\\u{1b}[2J_x in this audience. Nothing was stored.\n");
        let create = NewSourceEvent {
            event_id: "evt\u{1b}[2J_d",
            body: "second reminder",
            occurred_at: "2020-01-01T00:00:00Z",
            session_id: "ses_test",
            task_id: "tsk_test",
            trace_ids: "[]",
            contract_version: "fieldjay-coding-test",
            kind: "intention.create",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Untrusted,
        };
        let cue = IntentionCue::DueAt { due_at: "2020-01-03T00:00:00Z" };
        assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
        let (done, out) = close(&conn, Close::Ack, "evt\u{1b}[2J_d", "evt\u{1b}[2J_d\n");
        assert!(done, "{out:?}");
        assert!(out.ends_with("Done: acknowledge evt\\u{1b}[2J_d.\n"), "{out:?}");
        assert!(!out.contains('\u{1b}') && out.lines().count() == 3, "{out:?}");
        // A hand-written row (the engine never writes one): the cue shown
        // before the text is escaped too, and its non-ASCII character is not.
        let edit = |sql: &str| conn.execute(sql, []).expect("hand edit");
        edit("UPDATE intention SET words = 'alpha\u{1b}[2J\nbéta' WHERE intention_id = 'evt_cl_1'");
        let (done, out) = close(&conn, Close::Cancel, "evt_cl_1", "no\n");
        assert!(!done);
        assert!(out.starts_with("Reminder evt_cl_1: dormant, created untrusted, not adopted, cue words: alpha\\u{1b}[2J\\nbéta.\n"), "{out:?}");
        assert!(!out.contains('\u{1b}') && out.lines().count() == 3, "{out:?}");
        edit("UPDATE intention SET words = NULL, due_at = '2020\u{1b}[2J\n01' WHERE intention_id = 'evt_cl_1'");
        let (done, out) = close(&conn, Close::Cancel, "evt_cl_1", "no\n");
        assert!(!done);
        assert!(out.contains(", not adopted, due at 2020\\u{1b}[2J\\n01.\n"), "{out:?}");
        assert!(!out.contains('\u{1b}') && out.lines().count() == 3, "{out:?}");
        // The id, `state`, and `created_trust` are escaped too. The table's
        // CHECK constraints refuse such a `state` or `created_trust` unless a
        // hand-editor turns the checks off, as here; the program escapes them
        // anyway.
        edit("PRAGMA ignore_check_constraints = ON");
        edit("UPDATE intention SET intention_id = 'evt\u{1b}[2J', state = 'dormant\u{1b}[2J', created_trust = 'untrusted\u{1b}[H' WHERE intention_id = 'evt_cl_1'");
        let (done, out) = close(&conn, Close::Cancel, "evt\u{1b}[2J", "no\n");
        assert!(!done);
        assert!(out.starts_with("Reminder evt\\u{1b}[2J: dormant\\u{1b}[2J, created untrusted\\u{1b}[H, not adopted, due at "), "{out:?}");
        assert!(!out.contains('\u{1b}') && out.lines().count() == 3, "{out:?}");
        drop(conn);
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    #[test]
    fn a_panic_while_recording_becomes_a_fixed_reason() {
        use super::caught;
        assert_eq!(caught(|| panic!("text of the input")), Err("the recorder failed"));
        assert_eq!(caught(|| Err("prompt: missing")), Err("prompt: missing"));
        assert_eq!(caught(|| Ok(())), Ok(()));
    }

    #[test]
    fn every_sqlite_failure_has_a_fixed_reason_without_sqlite_s_own_text() {
        use super::{sql_reason, OpenError, OpenSharedError};
        for (code, reason) in [
            (5, "the file is busy"),
            (5 | (1 << 8), "the file is busy"),
            (13, "the disk is full"),
            (8, "the file cannot be written"),
            (14, "the file cannot be opened"),
            (10, "the file could not be read or written"),
            (26, "the file is not a usable database"),
            (11, "the file is not a usable database"),
            (19, "the file refused the event"),
        ] {
            let error = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), Some("text of the file".to_string()));
            assert_eq!(sql_reason(&error), reason, "{code}");
            assert_eq!(OpenError::Shared("f".into(), OpenSharedError::Sql(error)).reason(), reason, "{code}");
        }
        assert_eq!(sql_reason(&rusqlite::Error::QueryReturnedNoRows), "the file refused the event");
        let error = OpenError::Shared("f".into(), OpenSharedError::NotWal("memory".into()));
        assert_eq!(error.reason(), "the file cannot be shared");
        // The line `due` and the close commands show names the file and the error.
        assert_eq!(error.to_string(), "f: NotWal(\"memory\")");
        assert_eq!(OpenError::Home.to_string(), "HOME is not set");
    }

    #[test]
    fn the_receipt_names_each_scrub_outcome_and_where_text_may_be_left() {
        use super::scrub_line;
        use fieldjay_engine::delete::{Scrub, ScrubFailure};
        let line = |vacuum_failed, wal_emptied| scrub_line(&Scrub { vacuum_failed, wal_emptied });
        assert!(line(None, true).starts_with("The file was compacted and its write-ahead log emptied"));
        for (vacuum_failed, wal_emptied, start) in [
            (None, false, "Another program has the file open"),
            (Some(ScrubFailure::Busy), true, "Another program has the file open"),
            (Some(ScrubFailure::Busy), false, "Another program has the file open"),
            (Some(ScrubFailure::DiskFull), true, "The disk is too full to compact the file"),
            (Some(ScrubFailure::DiskFull), false, "The disk is too full to compact the file"),
            (Some(ScrubFailure::Other), true, "The file could not be compacted"),
        ] {
            let text = line(vacuum_failed, wal_emptied);
            assert!(text.starts_with(start), "{vacuum_failed:?} {wal_emptied}: {text}");
            assert!(text.contains("may still be in coding.db and coding.db-wal"), "{text}");
            assert!(text.to_lowercase().contains("run the same command again"), "{text}");
        }
    }

    #[test]
    fn a_delete_that_stops_says_so_in_plain_words() {
        use super::delete_error_line;
        use fieldjay_engine::delete::DeleteError;
        use fieldjay_engine::RebuildError;
        let unreplayable = DeleteError::Rebuild(RebuildError::Unreplayable {
            event_id: "evt_dl_9".to_string(),
            reason: "fire: the live rows hold a fire the log does not",
        });
        assert_eq!(
            delete_error_line(&unreplayable),
            "nothing was deleted: the log cannot be replayed at event evt_dl_9 (fire: the live rows hold a fire the log does not); removing coding.db and its -wal and -shm files, while no session runs, is the way out"
        );
        let full = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(13), Some("text of the file".to_string()));
        assert_eq!(delete_error_line(&DeleteError::Sql(full)), "nothing was deleted: the disk is full");
        let busy = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(5), None);
        assert_eq!(delete_error_line(&DeleteError::Rebuild(RebuildError::Sql(busy))), "nothing was deleted: the file is busy");
        assert_eq!(
            delete_error_line(&DeleteError::NotFound),
            "nothing was deleted: the event is not a recorded event of this audience"
        );
    }

    // ---- IP-5: the scan after `delete` (P13 feature 1) ----

    /// The receipt's clean line, as the delete integration test pins it.
    const CLEAN: &str = "The file was compacted and its write-ahead log emptied: deleted text is no longer in coding.db, coding.db-wal or coding.db-shm.\n";
    /// The receipt's line when another connection reads the file.
    const LEFT: &str = "Another program has the file open (a running Claude Code session), so the file was not compacted or its write-ahead log not emptied: deleted text may still be in coding.db and coding.db-wal. Close the sessions and run the same command again.\n";
    /// Compaction completed, but the scan does not let the program say more.
    const COMPACTED: &str = "The file was compacted and its write-ahead log emptied.\n";
    /// Owner decision D-093: no live body window, so no clean line.
    const NOTHING: &str = "The scan had nothing of the deleted text to search for: every deleted body was under 16 bytes, low-variety, or also held by a kept row, so it cannot show that the deleted text is gone.\n";
    /// Made-up values no redaction rule knows, so the recorder stores them.
    const IN_PROMPT: &str = "zqxjscanprompt1";
    const IN_TOOL: &str = "zqxjscantool1";

    /// Not a test. A new shared file at a scratch path, the program's run on
    /// it, and a second connection the test keeps open (as a running session
    /// would), so the program's connection is never the file's last.
    fn scan_file(name: &str) -> (std::path::PathBuf, super::DeleteRun, rusqlite::Connection) {
        let path = std::env::temp_dir().join(format!("fieldjay-coding-scan-{name}-{}.db", std::process::id()));
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
        let conn = open_shared(&path, 2000).expect("open_shared");
        let other = open_shared(&path, 2000).expect("open_shared");
        (path, super::DeleteRun { conn, scan_files: Default::default() }, other)
    }

    fn remove_scan_file(path: &std::path::Path) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    /// Not a test. Records a prompt (`cc-prompt-<id>`) or a tool result
    /// (`cc-tool-<id>`) through the recorder, in session `session`.
    fn recorded(conn: &rusqlite::Connection, tool: bool, id: &str, text: &str, session: &str) {
        use fieldjay_engine::recorder::{prepare, record, Channel};
        let (input, channel) = if tool {
            let input = serde_json::json!({
                "hook_event_name": "PostToolUse", "session_id": session, "cwd": "/work/fake",
                "tool_name": "Bash", "tool_use_id": id, "tool_input": {"command": "cat notes"},
                "tool_response": {"stdout": text},
            });
            (input, Channel::Tool)
        } else {
            let input = serde_json::json!({
                "hook_event_name": "UserPromptSubmit", "session_id": session, "cwd": "/work/fake",
                "prompt_id": id, "prompt": text,
            });
            (input, Channel::Prompt)
        };
        let prepared = prepare(input.to_string().as_bytes(), channel).expect("prepare");
        record(conn, &prepared, PRINCIPAL, AUDIENCE, "2026-12-01T10:00:00Z").expect("record").expect("stored");
    }

    /// Not a test. A verified word reminder that no recorded text fires; its
    /// body is a kept text of at least 16 bytes.
    fn kept_reminder(conn: &rusqlite::Connection) {
        let create = NewSourceEvent {
            event_id: "evt_sc_1",
            body: "check the migration notes",
            occurred_at: "2020-01-01T00:00:00Z",
            session_id: "terminal",
            task_id: "",
            trace_ids: "[]",
            contract_version: "fieldjay-coding-test",
            kind: "intention.create",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Verified,
        };
        let cue = IntentionCue::Words { words: &["rollback", "window"], task_scope: None, expires_at: None };
        assert_eq!(intend(conn, &create, &cue).expect("intend"), IntendReport::Created);
    }

    /// Not a test. Runs `delete_on` with `what` typed again, and returns its
    /// answer and what it printed.
    fn delete(run: &mut super::DeleteRun, what: &str) -> (bool, String) {
        let mut out = Vec::new();
        let typed = format!("{what}\n");
        let done = super::delete_on(run, what, &mut typed.as_bytes(), &mut out).expect("delete_on");
        (done, String::from_utf8(out).expect("utf-8"))
    }

    /// How often `value` is in the file, its `-wal` and its `-shm`, counted by
    /// a child process, so this process opens and closes no descriptor on them.
    fn hits(path: &std::path::Path, value: &str) -> [usize; 3] {
        ["", "-wal", "-shm"].map(|suffix| {
            let out = std::process::Command::new("sh")
                .args(["-c", r#"if [ -f "$1" ]; then grep -a -o "$2" "$1" | wc -l; else echo 0; fi"#, "sh"])
                .arg(format!("{}{suffix}", path.display()))
                .arg(value)
                .output()
                .expect("run sh");
            String::from_utf8_lossy(&out.stdout).trim().parse().expect("a count")
        })
    }

    /// The count on the scan's line for `file`: "Scan of <file>: <size> bytes,
    /// <n> window(s) of deleted text found."
    fn found(shown: &str, file: &str) -> u64 {
        let start = format!("Scan of {file}: ");
        let line = shown.lines().find(|line| line.starts_with(&start)).unwrap_or_else(|| panic!("no scan line for {file}: {shown:?}"));
        let rest = line.split(", ").nth(1).unwrap_or_else(|| panic!("{line:?}"));
        assert!(rest.ends_with(" window(s) of deleted text found."), "{line:?}");
        rest.split(' ').next().expect("count").parse().expect("a number")
    }

    /// Rule 3: counts and file names only. Never the deleted text, never a
    /// deleted event's id.
    fn assert_no_leak(shown: &str, deleted_ids: &[&str]) {
        for value in [IN_PROMPT, IN_TOOL].iter().chain(deleted_ids) {
            assert!(!shown.contains(value), "{value} printed: {shown:?}");
        }
    }

    #[test]
    fn the_reader_case_now_reports_deleted_text_found_by_the_scan_and_is_not_clean() {
        let (path, mut run, other) = scan_file("reader");
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        recorded(&other, true, "t1", &format!("deploy staging {IN_TOOL}"), "ses_fake");
        let busy: i64 = other.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0)).expect("checkpoint");
        assert_eq!(busy, 0);
        other.execute_batch("BEGIN; SELECT COUNT(*) FROM source_event;").expect("read");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(!done, "{shown:?}");
        assert!(shown.contains(LEFT), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        // The scan reads the bytes and finds what the line above only guesses.
        assert!(found(&shown, "coding.db") > 0, "{shown:?}");
        assert!(shown.contains("Not clean: compaction did not complete; deleted body windows found"), "{shown:?}");
        assert!(hits(&path, IN_PROMPT)[0] > 0);
        assert_no_leak(&shown, &["cc-prompt-p1", "cc-tool-t1"]);
        other.execute_batch("COMMIT").expect("end read");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn the_scan_not_the_scrub_says_not_clean_when_deleted_text_is_where_compaction_does_not_reach() {
        let (path, mut run, other) = scan_file("planted");
        kept_reminder(&other);
        let body = format!("note {IN_PROMPT} for later");
        recorded(&other, false, "p1", &body, "ses_fake");
        // Plant the stored body past the first 32 KiB of `coding.db-shm`, a part
        // of the wal-index SQLite does not use for a short log, so neither
        // VACUUM nor the checkpoint touches it. A child process writes it: this
        // process closes no descriptor on the file.
        let shm = format!("{}-shm", path.display());
        assert_eq!(std::fs::metadata(&shm).expect("shm").len(), 32768);
        let status = std::process::Command::new("sh")
            .args(["-c", r#"printf '%s' "$2" >> "$1""#, "sh", &shm, &body])
            .status()
            .expect("run sh");
        assert!(status.success());
        let (done, shown) = delete(&mut run, "recorded");
        assert!(!done, "{shown:?}");
        // Compaction completed, so the scrub alone would have printed clean.
        assert!(shown.contains(COMPACTED), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        assert_eq!((found(&shown, "coding.db"), found(&shown, "coding.db-wal")), (0, 0), "{shown:?}");
        assert!(found(&shown, "coding.db-shm") > 0, "{shown:?}");
        assert!(shown.contains("Not clean: deleted body windows found.\n"), "{shown:?}");
        assert_no_leak(&shown, &["cc-prompt-p1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_full_delete_prints_the_clean_line_then_the_scan_and_passes() {
        let (path, mut run, other) = scan_file("full");
        kept_reminder(&other);
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        recorded(&other, true, "t1", &format!("deploy staging {IN_TOOL}"), "ses_fake");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        assert!(shown.contains(&format!("{CLEAN}Scan of coding.db: ")), "{shown:?}");
        for file in ["coding.db", "coding.db-wal", "coding.db-shm"] {
            assert_eq!(found(&shown, file), 0, "{file} {shown:?}");
        }
        assert!(shown.contains("Row leftovers (trace, session and task values of the deleted events): 0 window(s) found in coding.db, 0 in coding.db-wal, 0 in coding.db-shm.\n"), "{shown:?}");
        assert!(shown.contains("Controls: the SQLite header was found in coding.db; a window of a kept text was found in coding.db; a never-written window was found nowhere; the probe held.\n"), "{shown:?}");
        assert!(!shown.contains("Not clean") && !shown.contains(NOTHING), "{shown:?}");
        assert!(before_receipt(&shown).ends_with("Recording goes on: events recorded after this are kept.\n"), "{shown:?}");
        assert_eq!(hits(&path, IN_PROMPT), [0, 0, 0]);
        assert_no_leak(&shown, &["cc-prompt-p1", "cc-tool-t1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_delete_of_only_short_or_kept_text_says_the_scan_had_nothing_to_search_for() {
        let (path, mut run, other) = scan_file("nothing");
        // Two prompts of the same length: one body under 16 bytes, and the
        // same trace, session and folder as the prompt that stays.
        recorded(&other, false, "p1", "note a", "ses_fake");
        recorded(&other, false, "p2", "note b", "ses_fake");
        let (done, shown) = delete(&mut run, "cc-prompt-p1");
        assert!(done, "{shown:?}");
        assert!(shown.contains(&format!("Deleted 1 recorded prompt(s) and 0 recorded tool result(s).\n{COMPACTED}")), "{shown:?}");
        assert!(shown.contains(NOTHING), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        // The body, the session id and the folder are each under 16 bytes.
        assert!(shown.contains("3 text(s) under 16 bytes not searched"), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_kept_row_in_the_same_session_does_not_make_the_delete_fail() {
        let (path, mut run, other) = scan_file("same-session");
        // A session id long enough to be scanned, shared by a kept prompt.
        let session = "ses_7f3a9c21-b84e-4d6a";
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), session);
        recorded(&other, false, "p2", "a different prompt that stays", session);
        let (done, shown) = delete(&mut run, "cc-prompt-p1");
        assert!(done, "{shown:?}");
        assert!(shown.contains(CLEAN), "{shown:?}");
        let windows = shown.lines().find(|line| line.starts_with("Windows: ")).expect("windows line");
        let dropped: u64 = windows
            .split(", ")
            .find(|part| part.contains(" dropped because a kept row holds them too"))
            .and_then(|part| part.split(' ').next()?.parse().ok())
            .unwrap_or_else(|| panic!("{windows:?}"));
        assert!(dropped > 0, "{windows:?}");
        assert!(hits(&path, session).iter().sum::<usize>() > 0);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_delete_of_only_low_variety_or_kept_text_also_has_nothing_to_search_for() {
        let (path, mut run, other) = scan_file("low-variety");
        // Every window of the deleted body has under 6 different bytes; the
        // kept prompt has the same length, so the same trace, session and folder.
        recorded(&other, false, "p1", &"a".repeat(24), "ses_fake");
        recorded(&other, false, "p2", &"b".repeat(24), "ses_fake");
        let (done, shown) = delete(&mut run, "cc-prompt-p1");
        assert!(done, "{shown:?}");
        assert!(shown.contains(NOTHING), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        assert!(shown.contains(" made from the deleted text, 2 low-variety and not searched, "), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_file_the_scan_cannot_open_is_not_clean_and_a_missing_one_is_read_as_empty() {
        use std::os::unix::fs::PermissionsExt;
        // Unreadable `-wal`: the scan cannot run, so no clean line.
        let (path, mut run, other) = scan_file("unreadable");
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        // The program's connection reads once, so it holds its own handle on
        // the log before the file's mode is taken away.
        let rows: i64 = run.conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0)).expect("read");
        assert_eq!(rows, 1);
        let wal = format!("{}-wal", path.display());
        std::fs::set_permissions(&wal, std::fs::Permissions::from_mode(0o000)).expect("chmod");
        let (done, shown) = delete(&mut run, "recorded");
        std::fs::set_permissions(&wal, std::fs::Permissions::from_mode(0o600)).expect("chmod back");
        assert!(!done, "{shown:?}");
        assert!(shown.contains("Not clean: the scan could not read the files, so it cannot show that the deleted text is gone.\n"), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
        // Missing `-shm` (removed by name while the connections keep theirs):
        // scanned as an empty file, not an error.
        let (path, mut run, other) = scan_file("missing");
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        std::fs::remove_file(format!("{}-shm", path.display())).expect("remove shm");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        assert!(shown.contains("Scan of coding.db-shm: 0 bytes, 0 window(s) of deleted text found.\n"), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_short_deleted_body_with_a_searchable_trace_left_still_has_nothing_of_the_text_to_search_for() {
        // Senior review of IP-5, finding 1: the deleted prompt's body is under
        // 16 bytes, so no window of it is searched, but its trace ends in its
        // own length and leaves a live metadata window. Only the metadata was
        // looked for, so the clean line must not be printed.
        let (path, mut run, other) = scan_file("short-body");
        recorded(&other, false, "p1", "pin 4821", "ses_fake");
        recorded(&other, false, "p2", "a longer prompt that is kept", "ses_fake");
        let (done, shown) = delete(&mut run, "cc-prompt-p1");
        assert!(done, "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        assert!(shown.contains(NOTHING), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn the_scan_files_are_opened_once_and_a_second_open_closes_nothing() {
        let (path, mut run, other) = scan_file("open-twice");
        super::open_scan_files(&run.conn, &mut run.scan_files).expect("first open");
        assert!(run.scan_files.iter().all(Option::is_some));
        let first: Vec<_> = run.scan_files.iter().flatten().map(|file| file.metadata().expect("metadata").len()).collect();
        // A second open is refused and leaves the first handles in place,
        // still open: none was closed while the connection is open.
        let error = super::open_scan_files(&run.conn, &mut run.scan_files).expect_err("second open");
        assert_eq!(error.to_string(), "the scan's files are already open");
        let again: Vec<_> = run.scan_files.iter().flatten().map(|file| file.metadata().expect("metadata").len()).collect();
        assert_eq!(again, first);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_deleted_body_that_a_kept_row_also_holds_leaves_nothing_of_the_text_to_search_for() {
        // The same prompt twice: every window of the deleted body is dropped
        // because the kept one holds it, so no body window is live.
        let (path, mut run, other) = scan_file("kept-body");
        recorded(&other, false, "p1", "the same prompt typed twice", "ses_fake");
        recorded(&other, false, "p2", "the same prompt typed twice", "ses_fake");
        let (done, shown) = delete(&mut run, "cc-prompt-p1");
        assert!(done, "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        assert!(shown.contains(NOTHING), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    // ---- IP-6: the bounded retry, and the rerun that cannot scan ----

    /// The rerun's line for the scan (P13 section 5, open decision D-3).
    const NOT_RUN: &str = "scan: not run, deleted text is no longer known\n";
    /// The rerun's first line when nothing recorded is left.
    const NONE_LEFT: &str = "No recorded prompt or tool result of this coding agent is left to delete.\n";
    /// The receipt block's fixed first and last lines (P13 IP-19).
    const RECEIPT_FIRST: &str = "fieldjay-coding delete receipt v1\n";
    const RECEIPT_LAST: &str = "end of delete receipt v1\n";

    /// What a delete printed before its receipt block, which a run that reaches
    /// the file prints last (P13 IP-19, owner decision of 2026-12-23). Panics
    /// unless exactly one block is there, it runs from its first line to its last
    /// line with nothing after it, and it keeps the byte rules: ASCII, `\n` line
    /// ends, no tab, no carriage return, no empty line, no trailing space.
    fn before_receipt(shown: &str) -> &str {
        let start = shown.find(RECEIPT_FIRST).unwrap_or_else(|| panic!("no receipt block: {shown:?}"));
        assert!(start == 0 || shown[..start].ends_with('\n'), "the block starts mid-line: {shown:?}");
        let block = &shown[start..];
        assert_eq!(block.matches(RECEIPT_FIRST).count(), 1, "{shown:?}");
        assert_eq!(block.matches(RECEIPT_LAST).count(), 1, "{shown:?}");
        assert!(block.ends_with(&format!("\n{RECEIPT_LAST}")), "something after the block: {shown:?}");
        assert!(block.is_ascii() && !block.contains('\t') && !block.contains('\r'), "{block:?}");
        for line in block.split_terminator('\n') {
            assert!(!line.is_empty() && !line.ends_with(' '), "{line:?} in {block:?}");
        }
        &shown[..start]
    }

    /// Not a test. `delete_with_pause` with `what` typed again; `pause` runs
    /// where the program would wait between the scrub's tries.
    fn delete_pausing(run: &mut super::DeleteRun, what: &str, pause: &mut dyn FnMut()) -> (bool, String) {
        let mut out = Vec::new();
        let typed = format!("{what}\n");
        let done = super::delete_with_pause(run, what, &mut typed.as_bytes(), &mut out, pause).expect("delete_with_pause");
        (done, String::from_utf8(out).expect("utf-8"))
    }

    /// Not a test. `scan_file` with a kept reminder, a recorded prompt and a
    /// recorded tool result, all copied into the database file, and the
    /// second connection holding a read. The program's own busy wait is cut
    /// to 50 ms, so a try whose checkpoint the read blocks ends quickly.
    fn file_with_a_reader(name: &str) -> (std::path::PathBuf, super::DeleteRun, rusqlite::Connection) {
        let (path, run, other) = scan_file(name);
        kept_reminder(&other);
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        recorded(&other, true, "t1", &format!("deploy staging {IN_TOOL}"), "ses_fake");
        let busy: i64 = other.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0)).expect("checkpoint");
        assert_eq!(busy, 0);
        run.conn.busy_timeout(std::time::Duration::from_millis(50)).expect("busy timeout");
        other.execute_batch("BEGIN; SELECT COUNT(*) FROM source_event;").expect("read");
        (path, run, other)
    }

    #[test]
    fn a_reader_that_ends_between_tries_lets_the_same_run_complete_and_pass() {
        let (path, mut run, other) = file_with_a_reader("retry-ends");
        let mut pauses = 0;
        let (done, shown) = delete_pausing(&mut run, "recorded", &mut || {
            pauses += 1;
            if pauses == 1 {
                other.execute_batch("COMMIT").expect("end read");
            }
        });
        assert!(done, "{shown:?}");
        assert_eq!(pauses, 1, "{shown:?}");
        assert!(shown.contains(&format!("{CLEAN}Scan of coding.db: ")), "{shown:?}");
        assert!(!shown.contains(LEFT) && !shown.contains("Not clean"), "{shown:?}");
        for file in ["coding.db", "coding.db-wal", "coding.db-shm"] {
            assert_eq!(found(&shown, file), 0, "{file} {shown:?}");
        }
        assert_eq!(hits(&path, IN_PROMPT), [0, 0, 0]);
        assert_eq!(hits(&path, IN_TOOL), [0, 0, 0]);
        assert_no_leak(&shown, &["cc-prompt-p1", "cc-tool-t1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_reader_held_through_every_try_is_not_clean_and_the_scan_counts_what_is_left() {
        let (path, mut run, other) = file_with_a_reader("retry-held");
        let mut pauses = 0;
        let (done, shown) = delete_pausing(&mut run, "recorded", &mut || pauses += 1);
        assert!(!done, "{shown:?}");
        assert_eq!(pauses, super::SCRUB_TRIES - 1, "{shown:?}");
        assert!(shown.contains(LEFT), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        assert!(found(&shown, "coding.db") > 0, "{shown:?}");
        assert!(shown.contains("Not clean: compaction did not complete; deleted body windows found"), "{shown:?}");
        assert!(hits(&path, IN_PROMPT)[0] > 0);
        assert_no_leak(&shown, &["cc-prompt-p1", "cc-tool-t1"]);
        other.execute_batch("COMMIT").expect("end read");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_rerun_after_a_reader_says_the_scan_did_not_run_and_never_prints_the_clean_line() {
        let (path, mut run, other) = file_with_a_reader("rerun");
        let (done, shown) = delete_pausing(&mut run, "recorded", &mut || {});
        assert!(!done && shown.contains(LEFT), "{shown:?}");
        // Again while the read still holds: the same tries, still not
        // compacted, exit 1, and no scan, since the deleted text is gone from
        // memory with the first run.
        let mut pauses = 0;
        let (done, shown) = delete_pausing(&mut run, "recorded", &mut || pauses += 1);
        assert!(!done, "{shown:?}");
        assert_eq!(pauses, super::SCRUB_TRIES - 1, "{shown:?}");
        assert_eq!(before_receipt(&shown), format!("{NONE_LEFT}{LEFT}{NOT_RUN}{}", super::NOT_REACHED));
        assert!(hits(&path, IN_PROMPT)[0] > 0);
        // Again, and the read ends between tries: compacted, exit 0 (D-3),
        // still no scan and no clean line, although the text is now gone.
        let mut pauses = 0;
        let (done, shown) = delete_pausing(&mut run, "recorded", &mut || {
            pauses += 1;
            if pauses == 1 {
                other.execute_batch("COMMIT").expect("end read");
            }
        });
        assert!(done, "{shown:?}");
        assert_eq!(pauses, 1, "{shown:?}");
        assert_eq!(before_receipt(&shown), format!("{NONE_LEFT}{COMPACTED}{NOT_RUN}{}", super::NOT_REACHED));
        assert!(!shown.contains(CLEAN) && !shown.contains("Scan of"), "{shown:?}");
        assert_eq!(hits(&path, IN_PROMPT), [0, 0, 0]);
        // An unknown id takes the same path.
        let (done, shown) = delete_pausing(&mut run, "cc-tool-none", &mut || {});
        assert!(done, "{shown:?}");
        assert_eq!(
            before_receipt(&shown),
            format!("No recorded event cc-tool-none in this audience. Nothing was deleted.\n{COMPACTED}{NOT_RUN}{}", super::NOT_REACHED)
        );
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    // ---- IP-8: kept reminders and facts that hold a piece of the deleted text ----

    /// The line when no kept reminder or fact holds a window of the deleted text.
    const NO_KEPT_COPY: &str = "No kept reminder or fact holds a copy of 23 bytes or more of the deleted text as stored. A shorter or reworded copy, or one of text with few different characters, can be missed.\n";
    /// A prompt of made-up words, stored as typed. Bytes 16 to 40 hold its
    /// window at 16 (and 24); bytes 32 to 56 its window at 32 (and 40).
    const COPIED: &str = "zqxjledgerexport moves to the night batch before friday, after the audit";

    /// Not a test. A word reminder `id` made by the agent (`untrusted`), as
    /// the MCP `create` stores one.
    fn agent_reminder(conn: &rusqlite::Connection, id: &str, text: &str, word: &str) {
        let create = NewSourceEvent {
            event_id: id,
            body: text,
            occurred_at: "2026-12-01T11:00:00Z",
            session_id: "",
            task_id: "",
            trace_ids: "",
            contract_version: "fieldjay-coding-test",
            kind: "intention.create",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Untrusted,
        };
        let cue = IntentionCue::Words { words: &[word], task_scope: None, expires_at: None };
        assert_eq!(intend(conn, &create, &cue).expect("intend"), IntendReport::Created);
    }

    /// Not a test. The owner adopts reminder `id`.
    fn adopt(conn: &rusqlite::Connection, id: &str) {
        let request = NewSourceEvent {
            event_id: "evt_kc_adopt",
            body: "",
            occurred_at: "2026-12-01T12:00:00Z",
            session_id: "terminal",
            task_id: "",
            trace_ids: "[]",
            contract_version: "fieldjay-coding-test",
            kind: "intention.adopt",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Verified,
        };
        fieldjay_engine::adopt_intention(conn, &request, id).expect("adopt");
        assert!(intention_adopted(conn, PRINCIPAL, AUDIENCE, id).expect("adopted"));
    }

    /// Not a test. A fact of the coding pair, written through the library:
    /// no command writes one into this file.
    fn kept_fact(conn: &rusqlite::Connection, id: &str, subject: &str, value: &str) {
        use fieldjay_engine::fact::{record_fact, FactReport, NewFact};
        let event = NewSourceEvent {
            event_id: id,
            body: value,
            occurred_at: "2026-12-01T11:00:00Z",
            session_id: "",
            task_id: "",
            trace_ids: "",
            contract_version: "fieldjay-coding-test",
            kind: "fact.record",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Verified,
        };
        let fact = NewFact { event: &event, subject, as_of: "2026-12-01T08:00:00Z" };
        assert_eq!(record_fact(conn, &fact).expect("record_fact"), FactReport::Recorded);
    }

    #[test]
    fn a_reminder_made_from_a_deleted_prompts_words_is_named_by_id_and_its_text_is_not_printed() {
        let (path, mut run, other) = scan_file("kept-reminder");
        kept_reminder(&other);
        recorded(&other, false, "p1", COPIED, "ses_fake");
        let text = format!("remember:{} please", &COPIED[16..40]);
        agent_reminder(&other, "evt_kc_1", &text, "ledger");
        let (done, shown) = delete(&mut run, "recorded");
        // Information, not residue: the exit code and the clean line are as
        // they would be without the copy.
        assert!(done, "{shown:?}");
        assert!(shown.contains(CLEAN), "{shown:?}");
        let line = "Kept reminder evt_kc_1 holds its own copy of a piece of the deleted text: dormant, created untrusted, not adopted.\n";
        assert!(shown.contains(&format!("{line}{}", super::NOT_REACHED)), "{shown:?}");
        // What the command does not reach names the facts too.
        assert!(before_receipt(&shown).contains("and the text of reminders and facts.\n"), "{shown:?}");
        // The reminder that holds none of it is not listed, and the none line is not printed.
        assert!(!shown.contains("evt_sc_1") && !shown.contains(NO_KEPT_COPY), "{shown:?}");
        // Never the reminder's text, its cue word or the deleted text.
        for value in [text.as_str(), &COPIED[16..32], "ledger", "zqxjledger"] {
            assert!(!shown.contains(value), "{value} printed: {shown:?}");
        }
        assert_no_leak(&shown, &["cc-prompt-p1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_kept_fact_is_named_as_current_or_replaced_and_its_subject_and_value_are_not_printed() {
        let (path, mut run, other) = scan_file("kept-fact");
        recorded(&other, false, "p1", COPIED, "ses_fake");
        let old_value = format!("plan:{}", &COPIED[16..40]);
        let subject = format!("when{}", &COPIED[32..56]);
        kept_fact(&other, "fct_kc_old", "ledger export plan", &old_value);
        kept_fact(&other, "fct_kc_new", "ledger export plan", "ship after the freeze ends");
        kept_fact(&other, "fct_kc_subj", &subject, "yes it does");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        assert!(shown.contains("Kept fact fct_kc_old holds its own copy of a piece of the deleted text: replaced.\nKept fact fct_kc_subj holds its own copy of a piece of the deleted text: current.\n"), "{shown:?}");
        assert!(!shown.contains("fct_kc_new") && !shown.contains(NO_KEPT_COPY), "{shown:?}");
        for value in [old_value.as_str(), subject.as_str(), "ledger export plan", "ship after the freeze ends", "yes it does", &COPIED[32..48]] {
            assert!(!shown.contains(value), "{value} printed: {shown:?}");
        }
        assert_no_leak(&shown, &["cc-prompt-p1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn every_kept_copy_of_one_window_is_named_not_only_the_first() {
        // Two reminders and a fact hold the same window. The drop of kept
        // windows removes it at the first value that holds it, so naming the
        // copies from the drop would name only one of them.
        let (path, mut run, other) = scan_file("kept-shared");
        recorded(&other, false, "p1", COPIED, "ses_fake");
        let piece = &COPIED[16..32];
        agent_reminder(&other, "evt_kc_a", &format!("first {piece}"), "first");
        agent_reminder(&other, "evt_kc_b", &format!("second {piece}"), "second");
        adopt(&other, "evt_kc_b");
        kept_fact(&other, "fct_kc_c", "night batch", &format!("third {piece}"));
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        assert!(
            shown.contains(concat!(
                "Kept reminder evt_kc_a holds its own copy of a piece of the deleted text: dormant, created untrusted, not adopted.\n",
                "Kept reminder evt_kc_b holds its own copy of a piece of the deleted text: dormant, created untrusted, adopted.\n",
                "Kept fact fct_kc_c holds its own copy of a piece of the deleted text: current.\n",
            )),
            "{shown:?}"
        );
        assert_no_leak(&shown, &["cc-prompt-p1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_delete_with_no_kept_copy_says_so_in_one_line() {
        let (path, mut run, other) = scan_file("kept-none");
        kept_reminder(&other);
        kept_fact(&other, "fct_kc_1", "release day", "the second tuesday of the month");
        recorded(&other, false, "p1", COPIED, "ses_fake");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        assert!(shown.contains(&format!("{NO_KEPT_COPY}{}", super::NOT_REACHED)), "{shown:?}");
        assert!(!shown.contains("Kept reminder") && !shown.contains("Kept fact"), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    // ---- IP-12: delete recorded --older-than <days> (P13 feature 3) ----

    /// A store time older than any limit these tests pass.
    const LONG_AGO: &str = "2000-01-01T00:00:00Z";
    /// Made-up words, stored as typed, that a kept old prompt and a deleted
    /// one share.
    const SHARED: &str = "zqxjsharedpiece moves to the night batch on friday";

    /// Not a test. Sets the store time of each event in `ids` to `LONG_AGO`.
    fn stored_long_ago(conn: &rusqlite::Connection, ids: &[&str]) {
        for id in ids {
            let changed = conn
                .execute("UPDATE source_event SET recorded_at = ?1 WHERE event_id = ?2", (LONG_AGO, id))
                .expect("update");
            assert_eq!(changed, 1, "{id}");
        }
    }

    /// Every event id in the file, in store order.
    fn events(conn: &rusqlite::Connection) -> Vec<String> {
        let mut statement = conn.prepare("SELECT event_id FROM source_event ORDER BY seq").expect("prepare");
        statement.query_map([], |row| row.get(0)).expect("query").collect::<Result<_, _>>().expect("rows")
    }

    /// A reminder's `(state, fired_by_event_id)`.
    fn state_of(conn: &rusqlite::Connection, id: &str) -> (String, Option<String>) {
        let record = get_intention(conn, PRINCIPAL, AUDIENCE, id).expect("get").expect("a reminder");
        (record.state, record.fired_by_event_id)
    }

    /// The reminders on the due page, with why each is due.
    fn due_now(conn: &rusqlite::Connection) -> Vec<(String, fieldjay_engine::DueReason)> {
        let page = fieldjay_engine::list_due_intentions(conn, PRINCIPAL, AUDIENCE, "2026-12-23T00:00:00Z", 10, 100).expect("due");
        page.items.into_iter().map(|item| (item.intention_id, item.reason)).collect()
    }

    /// The count of windows dropped because a kept row holds them too.
    fn dropped(shown: &str) -> u64 {
        let windows = shown.lines().find(|line| line.starts_with("Windows: ")).expect("windows line");
        windows
            .split(", ")
            .find(|part| part.contains(" dropped because a kept row holds them too"))
            .and_then(|part| part.split(' ').next()?.parse().ok())
            .unwrap_or_else(|| panic!("{windows:?}"))
    }

    /// Not a test. Runs `delete_older_on` for `days` with `typed` as what the
    /// owner types, and returns its answer and what it printed.
    fn older(run: &mut super::DeleteRun, days: u32, typed: &str) -> (bool, String) {
        let mut out = Vec::new();
        let done = super::delete_older_on(run, days, &mut typed.as_bytes(), &mut out).expect("delete_older_on");
        (done, String::from_utf8(out).expect("utf-8"))
    }

    #[test]
    fn an_old_prompt_that_fired_an_open_reminder_is_kept_and_counted_and_the_reminder_stays_due() {
        let (path, mut run, other) = scan_file("older-open");
        kept_reminder(&other);
        recorded(&other, false, "p1", "rollback window before the zqxjolderkept1 release", "ses_fake");
        recorded(&other, false, "p2", &format!("note {IN_PROMPT} for later"), "ses_fake");
        recorded(&other, true, "t1", &format!("deploy staging {IN_TOOL}"), "ses_fake");
        recorded(&other, false, "p3", "a young prompt that stays", "ses_fake");
        stored_long_ago(&other, &["cc-prompt-p1", "cc-prompt-p2", "cc-tool-t1"]);
        assert_eq!(state_of(&other, "evt_sc_1"), ("fired".to_string(), Some("cc-prompt-p1".to_string())));
        let (done, shown) = older(&mut run, 30, "30\n");
        assert!(done, "{shown:?}");
        // The count asked about is the count deleted, the kept one included.
        assert!(shown.starts_with("This deletes 1 recorded prompt(s) and 1 recorded tool result(s) of this coding agent stored more than 30 day(s) ago, as counted now, and keeps 1 older one(s) that fired a reminder that is still open, so that it stays due; the receipt counts what was deleted."), "{shown:?}");
        assert!(shown.contains("To delete, type 30 again: Deleted 1 recorded prompt(s) and 1 recorded tool result(s) stored more than 30 day(s) ago; kept 1 older one(s) that fired a reminder that is still open.\n"), "{shown:?}");
        assert!(shown.contains(&format!("{CLEAN}Scan of coding.db: ")), "{shown:?}");
        assert!(!shown.contains("Reminder evt_sc_1"), "{shown:?}");
        // The reminder keeps its fire and stays due.
        assert_eq!(state_of(&other, "evt_sc_1"), ("fired".to_string(), Some("cc-prompt-p1".to_string())));
        assert_eq!(due_now(&other), [("evt_sc_1".to_string(), fieldjay_engine::DueReason::Fired)]);
        assert_eq!(events(&other), ["evt_sc_1", "cc-prompt-p1", "cc-prompt-p3"]);
        assert_no_leak(&shown, &["cc-prompt-p2", "cc-tool-t1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn an_old_prompt_that_fired_an_acknowledged_reminder_goes_and_no_line_names_its_id() {
        let (path, mut run, other) = scan_file("older-acked");
        kept_reminder(&other);
        recorded(&other, false, "p1", &format!("rollback window {IN_PROMPT} tonight"), "ses_fake");
        let ack = NewSourceEvent {
            event_id: "evt_ot_ack",
            body: "",
            occurred_at: "2026-12-01T12:00:00Z",
            session_id: "terminal",
            task_id: "",
            trace_ids: "[]",
            contract_version: "fieldjay-coding-test",
            kind: "intention.ack",
            principal_id: PRINCIPAL,
            audience: AUDIENCE,
            source_trust: SourceTrust::Verified,
        };
        let report = fieldjay_engine::ack_intention(&other, &ack, "evt_sc_1").expect("ack");
        assert_eq!(report, fieldjay_engine::RequestReport::Accepted);
        stored_long_ago(&other, &["cc-prompt-p1"]);
        let (done, shown) = older(&mut run, 7, "7\n");
        assert!(done, "{shown:?}");
        // The change is named without the deleted event's id (P13 rule 3).
        assert!(shown.contains("Deleted 1 recorded prompt(s) and 0 recorded tool result(s) stored more than 7 day(s) ago; kept 0 older one(s) that fired a reminder that is still open.\nReminder evt_sc_1: was acked with a trigger, now acked with no trigger.\n"), "{shown:?}");
        assert!(shown.contains(CLEAN), "{shown:?}");
        assert_eq!(state_of(&other, "evt_sc_1"), ("acked".to_string(), None));
        assert!(due_now(&other).is_empty());
        assert_eq!(events(&other), ["evt_sc_1", "evt_ot_ack"]);
        assert_no_leak(&shown, &["cc-prompt-p1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn with_nothing_old_enough_but_what_an_open_reminder_needs_it_asks_nothing_and_says_why() {
        let (path, mut run, other) = scan_file("older-none");
        kept_reminder(&other);
        recorded(&other, false, "p1", "rollback window tonight please", "ses_fake");
        recorded(&other, true, "t1", "a young tool result", "ses_fake");
        stored_long_ago(&other, &["cc-prompt-p1"]);
        let before = events(&other);
        let (done, shown) = older(&mut run, 30, "");
        // Compaction completed; the scan did not run and the clean line is not printed.
        assert!(done, "{shown:?}");
        assert_eq!(
            before_receipt(&shown),
            format!(
                "No recorded prompt or tool result of this coding agent stored more than 30 day(s) ago is left to delete; 1 older one(s) are kept because they fired a reminder that is still open.\n{COMPACTED}{}\n{}",
                super::NOT_RUN,
                super::NOT_REACHED
            )
        );
        assert_eq!(events(&other), before);
        assert_eq!(state_of(&other, "evt_sc_1"), ("fired".to_string(), Some("cc-prompt-p1".to_string())));
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn the_number_of_days_is_required_and_is_a_whole_number_from_1_to_36500() {
        use super::{older_than_days, OLDER_THAN_REFUSED};
        let refused: [&[&str]; 15] = [
            &[],
            &[""],
            &["0"],
            &["00"],
            &["-5"],
            &["+5"],
            &["5d"],
            &["1.5"],
            &["abc"],
            &[" 5"],
            &["36501"],
            &["99999999999999999999"],
            &["5", "6"],
            &["--older-than"],
            &["٣"],
        ];
        for args in refused {
            assert_eq!(older_than_days(args), Err(OLDER_THAN_REFUSED), "{args:?}");
        }
        for (args, days) in [(&["1"], 1), (&["30"], 30), (&["007"], 7), (&["36500"], 36500)] {
            assert_eq!(older_than_days(args), Ok(days), "{args:?}");
        }
        assert!(OLDER_THAN_REFUSED.contains("there is no default; nothing was deleted"));
    }

    #[test]
    fn any_answer_but_the_same_number_deletes_nothing() {
        let (path, mut run, other) = scan_file("older-typed");
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        stored_long_ago(&other, &["cc-prompt-p1"]);
        for typed in ["3\n", "recorded\n", "30 \n", "030\n", "\n", ""] {
            let (done, shown) = older(&mut run, 30, typed);
            assert!(!done, "{typed:?}");
            assert!(shown.ends_with("To delete, type 30 again: Not the same. Nothing was deleted.\n"), "{shown:?}");
            assert_eq!(events(&other), ["cc-prompt-p1"], "{typed:?}");
        }
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_kept_old_prompt_that_holds_a_piece_of_the_deleted_text_does_not_make_the_delete_fail() {
        let (path, mut run, other) = scan_file("older-shared");
        kept_reminder(&other);
        let session = "ses_7f3a9c21-b84e-4d6a";
        // Kept: it fired the open reminder. Deleted: it shares a piece with it.
        recorded(&other, false, "p1", &format!("rollback window {SHARED}"), session);
        recorded(&other, false, "p2", &format!("{SHARED} and {IN_PROMPT} goes"), session);
        stored_long_ago(&other, &["cc-prompt-p1", "cc-prompt-p2"]);
        let (done, shown) = older(&mut run, 30, "30\n");
        assert!(done, "{shown:?}");
        assert!(shown.contains(CLEAN), "{shown:?}");
        assert!(!shown.contains("Not clean"), "{shown:?}");
        for file in ["coding.db", "coding.db-wal", "coding.db-shm"] {
            assert_eq!(found(&shown, file), 0, "{file} {shown:?}");
        }
        // The shared piece and the session stay in the file, legitimately: dropped, not found.
        assert!(dropped(&shown) > 0, "{shown:?}");
        assert!(hits(&path, SHARED)[0] > 0);
        assert_eq!(hits(&path, IN_PROMPT), [0, 0, 0]);
        assert!(!shown.contains(SHARED), "{shown:?}");
        assert_no_leak(&shown, &["cc-prompt-p2"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_deleted_old_body_that_a_kept_old_prompt_holds_whole_leaves_nothing_to_search_for() {
        let (path, mut run, other) = scan_file("older-whole");
        kept_reminder(&other);
        recorded(&other, false, "p1", &format!("rollback window {SHARED}"), "ses_fake");
        recorded(&other, false, "p2", SHARED, "ses_fake");
        stored_long_ago(&other, &["cc-prompt-p1", "cc-prompt-p2"]);
        let (done, shown) = older(&mut run, 30, "30\n");
        // Owner decision D-093: no live window of a deleted body, so no clean line.
        assert!(done, "{shown:?}");
        assert!(shown.contains(&format!("kept 1 older one(s) that fired a reminder that is still open.\n{COMPACTED}")), "{shown:?}");
        assert!(shown.contains(NOTHING), "{shown:?}");
        assert!(!shown.contains(CLEAN), "{shown:?}");
        assert_eq!(events(&other), ["evt_sc_1", "cc-prompt-p1"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    // ---- IP-19: the receipt block, printed last ----

    /// Not a test. The receipt block at the end of `shown`, checked as
    /// `before_receipt` checks it.
    fn receipt_of(shown: &str) -> &str {
        &shown[before_receipt(shown).len()..]
    }

    /// Not a test. The value of the receipt line `<key>: <value>`.
    fn receipt_field<'a>(block: &'a str, key: &str) -> &'a str {
        let start = format!("{key}: ");
        block.lines().find_map(|line| line.strip_prefix(start.as_str())).unwrap_or_else(|| panic!("no {key}: {block:?}"))
    }

    /// Not a test. The numbers in `line`, in order.
    fn numbers(line: &str) -> Vec<u64> {
        line.split(|c: char| !c.is_ascii_digit()).filter(|run| !run.is_empty()).map(|run| run.parse().expect("a number")).collect()
    }

    /// Not a test. The rest of the first line of `shown` from `start` on
    /// (the line after the prompt to type again holds the answer's echo).
    fn line_of<'a>(shown: &'a str, start: &str) -> &'a str {
        shown.lines().find_map(|line| line.find(start).map(|at| &line[at..])).unwrap_or_else(|| panic!("no line {start:?}: {shown:?}"))
    }

    #[test]
    fn the_receipt_block_counts_what_the_lines_above_it_count() {
        let (path, mut run, other) = scan_file("receipt-counts");
        kept_reminder(&other);
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        recorded(&other, false, "p2", "short", "ses_fake");
        recorded(&other, true, "t1", &format!("deploy staging {IN_TOOL}"), "ses_fake");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        let block = receipt_of(&shown);
        assert_eq!(receipt_field(block, "form"), "delete recorded");
        assert_eq!(numbers(line_of(&shown, "Deleted ")), [2, 1]);
        assert_eq!(receipt_field(block, "deleted"), "2 prompt(s), 1 tool result(s)");
        assert_eq!(receipt_field(block, "kept because they fired an open reminder"), "0");
        assert_eq!(receipt_field(block, "compaction"), "completed");
        assert_eq!(receipt_field(block, "scan"), "ran");
        let leftovers = numbers(line_of(&shown, "Row leftovers "));
        for (index, file) in ["coding.db", "coding.db-wal", "coding.db-shm"].into_iter().enumerate() {
            let scan = numbers(line_of(&shown, &format!("Scan of {file}: ")));
            let size_and_finds = &scan[scan.len() - 2..];
            let receipt = numbers(receipt_field(block, file));
            assert_eq!(receipt, [size_and_finds[0], size_and_finds[1], leftovers[index]], "{file}: {shown}");
        }
        let windows = numbers(line_of(&shown, "Windows: "));
        let receipt = numbers(receipt_field(block, "windows"));
        // Made, low-variety, dropped, too-short texts; both lines then name 16 bytes as a number.
        assert_eq!(receipt[..5], windows[..5], "{shown}");
        assert!(receipt[3] >= 1 && receipt[5] > 0, "{block}");
        assert_eq!(receipt_field(block, "controls"), "SQLite header found; kept window found; never-written window found nowhere; probe held");
        assert_eq!(receipt_field(block, "result"), "clean");
        assert_eq!(receipt_field(block, "file layout"), format!("{0} (this program writes {0})", fieldjay_engine::SCHEMA_VERSION));
        assert_eq!(receipt_field(block, "key"), "unsigned");
        assert_no_leak(block, &["cc-prompt-p1", "cc-prompt-p2", "cc-tool-t1", "ses_fake", "/work/fake"]);
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_receipt_under_a_held_reader_says_compaction_did_not_complete_and_counts_what_the_scan_found() {
        let (path, mut run, other) = file_with_a_reader("receipt-held");
        let (done, shown) = delete_pausing(&mut run, "recorded", &mut || {});
        assert!(!done, "{shown:?}");
        let block = receipt_of(&shown);
        assert_eq!(receipt_field(block, "compaction"), "not completed, another program had the file open");
        assert_eq!(numbers(receipt_field(block, "coding.db"))[1], found(&shown, "coding.db"));
        assert!(found(&shown, "coding.db") > 0, "{shown}");
        assert!(receipt_field(block, "result").starts_with("not clean, compaction did not complete; deleted body windows found"), "{block}");
        assert_no_leak(block, &["cc-prompt-p1", "cc-tool-t1"]);
        other.execute_batch("COMMIT").expect("end read");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn the_one_event_receipt_names_no_id_and_the_age_receipt_names_its_days_and_what_it_kept() {
        let (path, mut run, other) = scan_file("receipt-forms");
        kept_reminder(&other);
        recorded(&other, false, "p1", "rollback window before the zqxjolderkept1 release", "ses_fake");
        recorded(&other, false, "p2", &format!("note {IN_PROMPT} for later"), "ses_fake");
        recorded(&other, true, "t1", &format!("deploy staging {IN_TOOL}"), "ses_fake");
        stored_long_ago(&other, &["cc-prompt-p1", "cc-tool-t1"]);
        let (done, shown) = delete(&mut run, "cc-prompt-p2");
        assert!(done, "{shown:?}");
        let block = receipt_of(&shown);
        assert_eq!(receipt_field(block, "form"), "delete one event, its id not shown");
        assert_eq!(receipt_field(block, "deleted"), "1 prompt(s), 0 tool result(s)");
        assert_no_leak(block, &["cc-prompt-p2", "p2"]);
        // A run scans once: the next delete is a new run, as each command is.
        drop(run);
        let mut run = super::DeleteRun { conn: open_shared(&path, 2000).expect("open_shared"), scan_files: Default::default() };
        let (done, shown) = older(&mut run, 30, "30\n");
        assert!(done, "{shown:?}");
        let block = receipt_of(&shown);
        assert_eq!(receipt_field(block, "form"), "delete recorded --older-than 30");
        let kept = numbers(line_of(&shown, "Deleted "));
        assert_eq!(receipt_field(block, "deleted"), format!("{} prompt(s), {} tool result(s)", kept[0], kept[1]));
        assert_eq!(receipt_field(block, "kept because they fired an open reminder"), kept[3].to_string(), "{shown}");
        assert_eq!(kept[3], 1, "{shown}");
        // With nothing old enough left: the receipt still says what it kept.
        let (done, shown) = older(&mut run, 30, "");
        assert!(done, "{shown:?}");
        let block = receipt_of(&shown);
        assert_eq!(receipt_field(block, "deleted"), "0 prompt(s), 0 tool result(s)");
        assert_eq!(receipt_field(block, "kept because they fired an open reminder"), "1");
        assert_eq!(receipt_field(block, "result"), "not verified, the scan did not run");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    #[test]
    fn a_wrong_answer_deletes_nothing_and_prints_no_receipt() {
        let (path, mut run, other) = scan_file("receipt-wrong");
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        let mut out = Vec::new();
        let done = super::delete_on(&mut run, "recorded", &mut "recorde\n".as_bytes(), &mut out).expect("delete_on");
        let shown = String::from_utf8(out).expect("utf-8");
        assert!(!done && shown.ends_with("Not the same. Nothing was deleted.\n"), "{shown:?}");
        assert!(!shown.contains(RECEIPT_FIRST.trim_end()), "{shown:?}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }

    /// Review round 1: a scan that cannot read the files still made its
    /// windows, so the receipt block counts them as a readable run of the
    /// same records does; only the files and the controls are "not scanned"
    /// and "not run".
    #[test]
    fn a_receipt_of_a_scan_that_cannot_read_the_files_still_counts_the_windows_it_made() {
        use std::os::unix::fs::PermissionsExt;
        let mut blocks = Vec::new();
        for unreadable in [false, true] {
            let (path, mut run, other) = scan_file(if unreadable { "receipt-unreadable" } else { "receipt-readable" });
            recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
            recorded(&other, true, "t1", &format!("deploy staging {IN_TOOL}"), "ses_fake");
            // The program's connection reads once, so it holds its own handle
            // on the log before the file's mode is taken away (as in
            // `a_file_the_scan_cannot_open_is_not_clean_and_a_missing_one_is_read_as_empty`).
            let rows: i64 = run.conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0)).expect("read");
            assert_eq!(rows, 2);
            let wal = format!("{}-wal", path.display());
            if unreadable {
                std::fs::set_permissions(&wal, std::fs::Permissions::from_mode(0o000)).expect("chmod");
            }
            let (done, shown) = delete(&mut run, "recorded");
            if unreadable {
                std::fs::set_permissions(&wal, std::fs::Permissions::from_mode(0o600)).expect("chmod back");
            }
            assert_eq!(done, !unreadable, "{shown:?}");
            blocks.push(receipt_of(&shown).to_string());
            drop(other);
            drop(run);
            remove_scan_file(&path);
        }
        let (readable, unreadable) = (&blocks[0], &blocks[1]);
        assert_eq!(receipt_field(readable, "result"), "clean", "{readable}");
        assert_eq!(receipt_field(unreadable, "scan"), "could not read the files", "{unreadable}");
        for file in ["coding.db", "coding.db-wal", "coding.db-shm"] {
            assert_eq!(receipt_field(unreadable, file), "not scanned", "{unreadable}");
        }
        assert_eq!(receipt_field(unreadable, "controls"), "not run", "{unreadable}");
        assert_eq!(receipt_field(unreadable, "result"), "not clean, the scan could not read the files", "{unreadable}");
        // The same records make the same windows, whether or not the files
        // could then be read.
        let windows = receipt_field(unreadable, "windows");
        assert_eq!(windows, receipt_field(readable, "windows"), "{unreadable}");
        assert!(numbers(windows)[0] > 0 && numbers(windows)[5] > 0, "{unreadable}");
    }

    /// Review round 1: a run that deleted nothing kept nothing for an open
    /// reminder; only `--older-than` passes a count of what it kept.
    #[test]
    fn a_rerun_or_an_unknown_id_receipt_says_it_kept_nothing() {
        let (path, mut run, other) = scan_file("receipt-kept-none");
        kept_reminder(&other);
        recorded(&other, false, "p1", &format!("note {IN_PROMPT} for later"), "ses_fake");
        let (done, shown) = delete(&mut run, "cc-tool-none");
        assert!(done, "{shown:?}");
        assert_eq!(receipt_field(receipt_of(&shown), "kept because they fired an open reminder"), "0", "{shown}");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        assert_eq!(receipt_field(receipt_of(&shown), "kept because they fired an open reminder"), "0", "{shown}");
        let (done, shown) = delete(&mut run, "recorded");
        assert!(done, "{shown:?}");
        let block = receipt_of(&shown);
        assert_eq!(receipt_field(block, "deleted"), "0 prompt(s), 0 tool result(s)", "{block}");
        assert_eq!(receipt_field(block, "kept because they fired an open reminder"), "0", "{block}");
        drop(other);
        drop(run);
        remove_scan_file(&path);
    }
}
