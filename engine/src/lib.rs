//! One append-only source event in an embedded SQLite file.
//!
//! This is not retrieval, not a Unix socket, not a model call, and not the
//! Light Harness sidecar. The table has `seq`, `event_id`, `body`, `recorded_at`,
//! `occurred_at`, `session_id`, `task_id`, `trace_ids`, `contract_version`,
//! `kind`, `principal_id`, `audience`, and `source_trust`.
//! Those columns are this slice's set, not the E/S/PR/IN/AR schema.
//! `kind`, `principal_id`, `audience`, and `source_trust` come from the
//! caller on the first insert. A repeated `event_id` leaves those four
//! values in place. Files written before those columns existed are not
//! altered.
//! `seq` is the primary key, set by SQLite on the first insert, and
//! `event_id` is unique. A later row gets a larger `seq`, and no number is
//! reused, even after a row is deleted. Numbers may skip. Files written
//! before `seq` existed are not altered.
//! `recorded_at` is the store time SQLite writes on the first insert.
//! `occurred_at` is the event time the caller passes on that same insert.
//! `session_id` is the session the caller passes on that same insert.
//! `task_id` is the task the caller passes on that same insert. `trace_ids`
//! is the trace text the caller passes on that same insert. This crate stores
//! that text and does not parse it. `contract_version` is the contract version
//! the caller passes on that same insert. A second append of the same
//! `event_id` keeps the first body, that first store time, that first event
//! time, that first session, that first task, that first trace text, and that
//! first contract version, and does not add a row. A different `event_id`
//! is its own row. That row keeps the store time SQLite wrote on its insert,
//! and the event time, session, task, trace text, and contract version from
//! its own insert. Repeating the first id does not change that second row,
//! including its store time, and keeps the first row's store time, event
//! time, session, task, trace text, and contract version. Repeating the second id returns
//! already stored,
//! keeps that row's first body, keeps that row's first store time, keeps that
//! row's first event time, session, task, trace text, and contract version,
//! and leaves the first row's body, store time, and those five fields in
//! place. The two store times may share one UTC second.
//! Dropping the connection and opening the file again leaves both bodies in
//! place. That body check does not read the caller envelope or the store
//! time. Dropping the connection after both rows exist and opening the file
//! again leaves the store time SQLite wrote for `evt_source_2`. That
//! store-time check does not read the caller envelope and does not read the
//! first row's store time. Dropping the connection after both rows exist and
//! opening the file again leaves the event time the caller passed for
//! `evt_source_2`. That event-time check does not read the store time, the
//! session, the task, the trace text, the contract version, or the first
//! row's event time. Dropping the connection after both rows exist and
//! opening the file again leaves the session the caller passed for
//! `evt_source_2`. That session check does not read the store time, the
//! event time, the task, the trace text, the contract version, or the first
//! row's session. Dropping the connection after both rows exist and
//! opening the file again leaves the task the caller passed for
//! `evt_source_2`. That task check does not read the store time, the
//! event time, the session, the trace text, the contract version, or the
//! first row's task. Dropping the connection after both rows exist and
//! opening the file again leaves the trace text the caller passed for
//! `evt_source_2`. That trace check does not read the store time, the
//! event time, the session, the task, the contract version, or the first
//! row's trace text. That text is not parsed.
//! Dropping the connection after both rows exist and
//! opening the file again leaves the contract version the caller passed for
//! `evt_source_2`. That contract-version check does not read the store time,
//! the event time, the session, the task, the trace text, or the first
//! row's contract version.
//! Dropping the connection after only `evt_source_1` is stored, opening the
//! file again, and appending that same event_id returns already stored and
//! leaves the first body in place. That repeat check does not read the store
//! time, the event time, the session, the task, the trace text, or the
//! contract version, and it does not store a second row.
//! Dropping the connection after both rows exist, opening the file again,
//! and appending `evt_source_2` returns already stored and leaves `body two`
//! and `worker started` in place. That repeat check does not read the store
//! time, the event time, the session, the task, the trace text, or the
//! contract version, and it does not store a third row.
//! That same later append leaves the event time, session, task, trace text,
//! and contract version from `evt_source_2`'s first insert in place, and
//! leaves the first row's five fields in place. That envelope check does
//! not read the store time and does not store a third row.
//! That same later append leaves the store time SQLite wrote for
//! `evt_source_2` on its first insert, and leaves the first row's store
//! time in place. The two store times may share one UTC second. That
//! store-time check does not read the caller envelope and does not store
//! a third row.
//! Dropping the connection after only `evt_source_1` is
//! stored and opening the file again leaves the store time SQLite wrote on
//! that first insert, leaves the event time the caller passed on that
//! first insert, leaves the session the caller passed on that first
//! insert, leaves the task the caller passed on that first insert, leaves
//! the trace text the caller passed on that first insert, and leaves the
//! contract version the caller passed on that first insert.
//! The store-time check does not read the caller envelope.
//! The event-time check does not read the store time, the session, the task,
//! the trace text, or the contract version, and does not store a second row.
//! The session check does not read the store time, the event time, the task,
//! the trace text, or the contract version, and does not store a second row.
//! The task check does not read the store time, the event time, the session,
//! the trace text, or the contract version, and does not store a second row.
//! The trace check does not read the store time, the event time, the session,
//! the task, or the contract version, and does not store a second row.
//! The contract-version check does not read the store time, the event time,
//! the session, the task, or the trace text, and does not store a second row.
//! The second-row store-time check does not read the caller envelope and
//! does not read the first row's store time.
//! The second-row event-time check does not read the store time, the
//! session, the task, the trace text, the contract version, or the first
//! row's event time.
//! The second-row session check does not read the store time, the event
//! time, the task, the trace text, the contract version, or the first row's
//! session.
//! The second-row task check does not read the store time, the event
//! time, the session, the trace text, the contract version, or the first
//! row's task.
//! The second-row trace check does not read the store time, the event
//! time, the session, the task, the contract version, or the first row's
//! trace text. That text is not parsed.
//! The second-row contract-version check does not read the store time, the
//! event time, the session, the task, the trace text, or the first row's
//! contract version.
//! The return value says whether this call stored
//! the row. `AlreadyStored`
//! means the first body
//! stayed. That report is this table's repeat signal, not a projection and
//! not a delivery-result type. `recorded_at` is not `occurred_at`. `task_id`
//! is not `trace_ids`. `trace_ids` is not a child table and not a projection.
//! `contract_version` is not a projection.
//!
//! SQLite access is rusqlite 0.41.1 with the `bundled` feature. SQLx is not
//! a dependency. Read from the installed crate manifest on 2026-11-06:
//! `bundled` enables `libsqlite3-sys`'s bundled SQLite.

use rusqlite::{Connection, OptionalExtension};
use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;
use std::path::Path;

pub mod redact;
pub mod stored_form;
pub mod recorder;
pub mod delete;
pub mod scan;
pub mod receipt;
pub mod fact;
#[cfg(test)]
mod registry;

/// Open a SQLite file and create the source-event table if it is absent.
/// It also creates `intention_spec` and `intention` (F-46),
/// `intention_outcome` (F-55), `intention_word` (F-47), and
/// `intention_fire`, the log of word fires, and `intention_words_given`, the
/// cue words as the caller gave them (ADR-016 addendum).
///
/// A file that already holds `evt_source_1` and `evt_source_2` still returns
/// both bodies on a later open. That body read does not include the caller
/// envelope or the store time. That same file still returns the store time
/// SQLite wrote for `evt_source_2`. That store-time read does not include
/// the caller envelope or the first row's store time. That same file still
/// returns the event time the caller passed for `evt_source_2`. That
/// event-time read does not include the store time, the session, the task,
/// the trace text, the contract version, or the first row's event time.
/// That same file still returns the session the caller passed for
/// `evt_source_2`. That session read does not include the store time, the
/// event time, the task, the trace text, the contract version, or the first
/// row's session.
/// That same file still returns the task the caller passed for
/// `evt_source_2`. That task read does not include the store time, the
/// event time, the session, the trace text, the contract version, or the
/// first row's task.
/// That same file still returns the trace text the caller passed for
/// `evt_source_2`. That trace read does not include the store time, the
/// event time, the session, the task, the contract version, or the first
/// row's trace text. That text is not parsed.
/// That same file still returns the contract version the caller passed for
/// `evt_source_2`. That contract-version read does not include the store
/// time, the event time, the session, the task, the trace text, or the
/// first row's contract version.
/// A file that holds only `evt_source_1` still
/// returns the store time SQLite wrote on the first insert, the event
/// time the caller passed on that insert, the session the caller passed
/// on that insert, the task the caller passed on that insert, the
/// trace text the caller passed on that insert, and the contract version
/// the caller passed on that insert.
/// The store-time read does not
/// include the caller envelope. The event-time read does not include the
/// store time, the session, the task, the trace text, or the contract
/// version. The session read does not include the store time, the event
/// time, the task, the trace text, or the contract version. The task
/// read does not include the store time, the event time, the session, the
/// trace text, or the contract version. The trace read does not include
/// the store time, the event time, the session, the task, or the contract
/// version. The contract-version read does not include the store time, the
/// event time, the session, the task, or the trace text.
/// Appending `evt_source_1` again on that later open returns already stored
/// and leaves the first body in place. That repeat does not read the store
/// time, the event time, the session, the task, the trace text, or the
/// contract version, and it does not store a second row.
/// Appending `evt_source_2` again on a later open of a file that already
/// holds both rows returns already stored and leaves `body two` and
/// `worker started` in place. That repeat does not read the store time,
/// the event time, the session, the task, the trace text, or the contract
/// version, and it does not store a third row.
/// That same later append leaves the event time, session, task, trace text,
/// and contract version from `evt_source_2`'s first insert in place, and
/// leaves the first row's five fields in place. That envelope check does
/// not read the store time and does not store a third row.
/// That same later append leaves the store time SQLite wrote for
/// `evt_source_2` on its first insert, and leaves the first row's store
/// time in place. The two store times may share one UTC second. That
/// store-time check does not read the caller envelope and does not store
/// a third row.
/// A new file, one with no source-event table yet, is stamped
/// `PRAGMA user_version` = `SCHEMA_VERSION`. A file that already has that
/// table keeps the stamp it had, including 0. A stamp below 0 or above
/// `SCHEMA_VERSION` is refused before any table is created.
pub fn open(path: &Path) -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open(path)?;
    let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if !(0..=SCHEMA_VERSION).contains(&version) {
        return Err(newer_file(version));
    }
    let already_a_log: bool = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'source_event'",
            [],
            |_| Ok(1_i32),
        )
        .optional()?
        .is_some();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS source_event (
            seq INTEGER PRIMARY KEY AUTOINCREMENT,
            event_id TEXT NOT NULL UNIQUE,
            body TEXT NOT NULL,
            recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now')),
            occurred_at TEXT NOT NULL,
            session_id TEXT NOT NULL,
            task_id TEXT NOT NULL,
            trace_ids TEXT NOT NULL,
            contract_version TEXT NOT NULL,
            kind TEXT NOT NULL,
            principal_id TEXT NOT NULL,
            audience TEXT NOT NULL,
            source_trust TEXT NOT NULL CHECK (source_trust IN ('verified','observed','untrusted'))
        );
        CREATE TABLE IF NOT EXISTS intention_spec (
            event_id TEXT PRIMARY KEY,
            words TEXT,
            due_at TEXT,
            expires_at TEXT,
            task_scope TEXT,
            CHECK ((words IS NULL) != (due_at IS NULL)),
            CHECK (expires_at IS NULL OR words IS NOT NULL),
            CHECK (task_scope IS NULL OR words IS NOT NULL)
        );
        CREATE TABLE IF NOT EXISTS intention_words_given (
            event_id TEXT PRIMARY KEY,
            words TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS intention (
            intention_id TEXT PRIMARY KEY,
            principal_id TEXT NOT NULL,
            audience TEXT NOT NULL,
            task_scope TEXT,
            text TEXT NOT NULL,
            words TEXT,
            due_at TEXT,
            expires_at TEXT,
            created_trust TEXT NOT NULL CHECK (created_trust IN ('verified','observed','untrusted')),
            created_occurred_at TEXT NOT NULL,
            state TEXT NOT NULL CHECK (state IN ('dormant','fired','acked','cancelled')),
            fired_by_event_id TEXT
        );
        CREATE TABLE IF NOT EXISTS intention_outcome (
            event_id TEXT PRIMARY KEY,
            outcome TEXT NOT NULL CHECK (outcome IN ('accepted','refused')),
            reason TEXT,
            existing_intention_id TEXT,
            CHECK ((outcome = 'accepted') = (reason IS NULL)),
            CHECK ((reason IS 'duplicate') = (existing_intention_id IS NOT NULL))
        );
        CREATE TABLE IF NOT EXISTS intention_ref (
            event_id TEXT PRIMARY KEY,
            intention_id TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS intention_ref_by_intention ON intention_ref (intention_id);
        CREATE TABLE IF NOT EXISTS intention_word (
            principal_id TEXT NOT NULL,
            audience TEXT NOT NULL,
            word TEXT NOT NULL,
            intention_id TEXT NOT NULL,
            PRIMARY KEY (principal_id, audience, word, intention_id)
        ) WITHOUT ROWID;
        CREATE TABLE IF NOT EXISTS intention_fire (
            event_id TEXT NOT NULL,
            intention_id TEXT NOT NULL,
            PRIMARY KEY (event_id, intention_id)
        ) WITHOUT ROWID;
        CREATE TABLE IF NOT EXISTS fact_spec (
            event_id TEXT PRIMARY KEY,
            subject TEXT NOT NULL,
            as_of TEXT NOT NULL,
            replaces_fact_id TEXT
        );
        CREATE TABLE IF NOT EXISTS fact (
            fact_id TEXT PRIMARY KEY,
            principal_id TEXT NOT NULL,
            audience TEXT NOT NULL,
            subject TEXT NOT NULL,
            value TEXT NOT NULL,
            as_of TEXT NOT NULL,
            replaced_by TEXT
        );
        CREATE INDEX IF NOT EXISTS fact_current_by_subject
            ON fact (principal_id, audience, subject, replaced_by);
        CREATE TABLE IF NOT EXISTS fact_cue (
            principal_id TEXT NOT NULL,
            audience TEXT NOT NULL,
            word TEXT NOT NULL,
            fact_id TEXT NOT NULL,
            PRIMARY KEY (principal_id, audience, word, fact_id)
        ) WITHOUT ROWID;",
    )?;
    if version == 0 && !already_a_log {
        conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }
    Ok(conn)
}

/// The file format this program writes on a new file (`PRAGMA user_version`).
///
/// `0` is a file written before the stamp. This program still opens it.
/// A later program that writes a higher stamp is refused by `open`.
pub const SCHEMA_VERSION: i32 = 1;

fn newer_file(version: i32) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error {
            code: rusqlite::ErrorCode::Unknown,
            extended_code: 1,
        },
        Some(format!(
            "this file is format {version}, and this program reads format {SCHEMA_VERSION} or older"
        )),
    )
}

/// Why `open_shared` failed. `Invalid` names the argument and means no file
/// was opened. `NotWal` carries the journal mode SQLite kept instead of
/// `wal`: `memory` for an in-memory database, `delete` for a temporary one
/// (an empty path). No other process can open either. `Sql` is a database
/// error.
#[derive(Debug)]
pub enum OpenSharedError {
    Invalid(&'static str),
    NotWal(String),
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for OpenSharedError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// Open a SQLite file that more than one process uses (F-51.1). It calls
/// `open`, then sets this connection's busy timeout to `busy_ms`
/// milliseconds, then puts the file in write-ahead-log mode
/// (`PRAGMA journal_mode = WAL`), and returns `NotWal` unless SQLite answers
/// `wal`. `open` is unchanged and sets neither.
///
/// The busy timeout is how long a statement on this connection waits for
/// another connection's lock before it fails with `SQLITE_BUSY`; `0` means
/// it does not wait. rusqlite's own default, which `open` keeps, is 5000.
/// WAL mode is stored in the file, so a later plain `open` of that file is
/// in WAL mode too. In WAL mode a reader does not wait for a writer.
/// Foreign keys stay on and `synchronous` stays at SQLite's default.
///
/// Three limits, measured on SQLite 3.54.1 (F-51.1 ticket):
/// - The first switch of a file to WAL does not wait: when another
///   connection holds a write lock on a file that is not yet in WAL mode,
///   this returns `Sql` (`SQLITE_BUSY`) at once, and so can two processes
///   that create the file at the same moment. Calling again succeeds. On a
///   file already in WAL mode the switch is a no-op and takes no lock.
/// - `open`'s own statements run before the timeout is set, under
///   rusqlite's 5000 ms. They wait only on a file that is not yet in WAL
///   mode and is locked exclusively.
/// - All processes must be on one machine and the file on a local disk.
///   SQLite's WAL does not work over a network filesystem, and this
///   function cannot tell.
///
/// A file that cannot be written opens when it is already in WAL mode
/// (reads work; a write fails with `Sql`), and fails with `Sql` otherwise.
pub fn open_shared(path: &Path, busy_ms: u32) -> Result<Connection, OpenSharedError> {
    if busy_ms > i32::MAX as u32 {
        return Err(OpenSharedError::Invalid("busy_ms: must be at most 2147483647"));
    }
    let conn = open(path)?;
    conn.busy_timeout(std::time::Duration::from_millis(u64::from(busy_ms)))?;
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if mode != "wal" {
        return Err(OpenSharedError::NotWal(mode));
    }
    Ok(conn)
}

/// Trust label stored on a source event.
///
/// The column text is `verified`, `observed`, or `untrusted`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceTrust {
    Verified,
    Observed,
    Untrusted,
}

impl SourceTrust {
    fn as_text(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Observed => "observed",
            Self::Untrusted => "untrusted",
        }
    }
}

/// One source event the caller wants stored.
///
/// `source_trust` is stored as `verified`, `observed`, or `untrusted`.
pub struct NewSourceEvent<'a> {
    pub event_id: &'a str,
    pub body: &'a str,
    pub occurred_at: &'a str,
    pub session_id: &'a str,
    pub task_id: &'a str,
    pub trace_ids: &'a str,
    pub contract_version: &'a str,
    pub kind: &'a str,
    pub principal_id: &'a str,
    pub audience: &'a str,
    pub source_trust: SourceTrust,
}

/// Kind, principal, audience, and trust stored for one event.
///
/// `source_trust` is the column text `verified`, `observed`, or `untrusted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventMeta {
    pub kind: String,
    pub principal_id: String,
    pub audience: String,
    pub source_trust: String,
}

/// Whether this call inserted the row.
///
/// `Stored` means this call wrote the body. `AlreadyStored` means `event_id`
/// was already present, so the first body stayed. This is not a delivery
/// result: it carries no memory id, provenance, or warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppendReport {
    Stored,
    AlreadyStored,
}

/// The most bytes of `body` one event may carry through
/// `append_source_event` (F-51.2; the owner's number, memo D-060 item 6).
/// Bytes, not characters. An adapter that shortens text before it appends
/// reads the limit from here.
pub const EVENT_BODY_MAX_BYTES: usize = 8192;

/// Why `append_source_event` failed. `Invalid` names the field and means
/// nothing was stored. `Sql` is a database error.
#[derive(Debug)]
pub enum AppendError {
    Invalid(&'static str),
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for AppendError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// Insert one source event. A repeated `event_id` keeps the stored body, the
/// first `recorded_at`, the first `occurred_at`, the first `session_id`, the
/// first `task_id`, the first `trace_ids` text, and the first
/// `contract_version`. A different `event_id` inserts another row and keeps
/// the store time SQLite wrote for that row, and that call's event time,
/// session, task, trace text, and contract version. Repeating an earlier id
/// does not change the other row, including its store time, and keeps that
/// earlier row's store time, event time, session, task, trace text, and
/// contract version. Repeating that
/// second id returns already stored, keeps that row's first body, keeps that
/// row's first store time, keeps that row's first event time, session, task,
/// trace text, and contract version, and leaves the earlier row's body, store
/// time, and those five fields in place. The two store times may share one
/// UTC second. This
/// function does
/// not update or delete, and it does not parse `trace_ids`. SQLite fills
/// `recorded_at` from the column default.
/// The caller passes `occurred_at`, `session_id`, `task_id`, `trace_ids`, and
/// `contract_version`. This function does not read a clock for those columns.
/// Dropping the connection after only the first row is stored, opening the
/// file again, and appending that same event_id returns already stored and
/// leaves the first body in place. That check does not read the store time,
/// the event time, the session, the task, the trace text, or the contract
/// version, and it does not store a second row.
/// Dropping the connection after both rows are stored, opening the file
/// again, and appending `evt_source_2` returns already stored and leaves
/// `body two` and `worker started` in place. That check does not read the
/// store time, the event time, the session, the task, the trace text, or
/// the contract version, and it does not store a third row.
/// That same later append leaves the event time, session, task, trace text,
/// and contract version from `evt_source_2`'s first insert in place, and
/// leaves the first row's five fields in place. That envelope check does
/// not read the store time and does not store a third row.
/// That same later append leaves the store time SQLite wrote for
/// `evt_source_2` on its first insert, and leaves the first row's store
/// time in place. The two store times may share one UTC second. That
/// store-time check does not read the caller envelope and does not store
/// a third row.
///
/// `kind`, `principal_id`, `audience`, and `source_trust` are written on
/// that same first insert and left in place when the id is appended again.
///
/// A `kind` that starts with `intention.` is refused with `Invalid` and
/// nothing is written, because only `intend` may create such an event. A
/// `kind` that starts with `fact.` is refused the same way, because only
/// `fact::record_fact` may create such an event. Each match is
/// case-sensitive.
///
/// A `body` longer than `EVENT_BODY_MAX_BYTES` (8192 bytes, not characters)
/// is refused with `Invalid` and nothing is written, a repeat of a stored
/// `event_id` included. The body is never cut. The kind is checked first.
/// `intend` and the request calls keep their own limit of 4096 bytes, and
/// `rebuild_intentions` replays a stored body of any length.
///
/// `Connection::execute` returns how many rows SQLite changed. A conflict
/// that does nothing changes zero rows, so the caller hears `AlreadyStored`.
///
/// When this call stores the event, it also fires every dormant word
/// intention the body cues (`append_source_event_cued` with the body as its
/// cue text), in the same transaction, so
/// the event and its fires are written together or not at all. A repeat
/// fires nothing. The transaction comes from
/// `Connection::unchecked_transaction`, as in `intend`, so this fails with
/// `Sql` when the caller already has a transaction open.
pub fn append_source_event(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
) -> Result<AppendReport, AppendError> {
    append_source_event_cued(conn, event, event.body)
}

/// `append_source_event`, with the word reminders fired by the words of
/// `cue_text` instead of the body's (F-B9). The body is stored as given and
/// `cue_text` is not stored. It may hold words the body does not: the recorder
/// passes the whole redacted text its capped body was made from, so it must
/// never be a text that `redact` did not return. The rebuild replays the
/// recorded fires, so it needs no cue text.
///
/// A body that holds a word `cue_text` does not is refused with `Invalid` and
/// nothing is written, so a body is never cued from unrelated text. The kind
/// and the body's length are checked first, as `append_source_event` says.
pub fn append_source_event_cued(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    cue_text: &str,
) -> Result<AppendReport, AppendError> {
    if event.kind.starts_with("intention.") {
        return Err(AppendError::Invalid(
            "kind: the intention. prefix is reserved for intention calls",
        ));
    }
    if event.kind.starts_with("fact.") {
        return Err(AppendError::Invalid(
            "kind: the fact. prefix is reserved for fact calls",
        ));
    }
    if event.body.len() > EVENT_BODY_MAX_BYTES {
        return Err(AppendError::Invalid("body: must be at most 8192 bytes"));
    }
    let cue_words = event_words(cue_text);
    if !event_words(event.body).is_subset(&cue_words) {
        return Err(AppendError::Invalid(
            "cue text: the body holds a word the cue text does not",
        ));
    }
    let tx = conn.unchecked_transaction()?;
    let report = insert_source_event(&tx, event)?;
    if report == AppendReport::Stored {
        fire_cues(&tx, event, &cue_words)?;
    }
    tx.commit()?;
    Ok(report)
}

/// Compose `text` to Unicode NFC (canonical composition, Unicode Standard
/// Annex #15) with the `unicode-normalization` crate, so an accent typed as a
/// separate mark (`e` then U+0301, as macOS file names hold it) becomes one
/// letter (`é`) before the split (memo O-031). `intend` composes each cue
/// word and `event_words` composes each event's text with it. NFC, not NFKC:
/// full-width letters, ligatures, and superscripts are left as they are.
fn compose(text: &str) -> String {
    text.nfc().collect()
}

/// Fold one word, or one piece of event text, for matching (spec section 5):
/// lowercase it with `str::to_lowercase`, then drop every U+0307 COMBINING
/// DOT ABOVE. `intend` folds each cue word with it and `event_words` folds
/// each piece of an event's text with it, so the two sides cannot drift.
///
/// Why the dot: `İ` (U+0130) lowercases to `i` followed by U+0307, which is
/// not a letter or digit, so `İSTANBUL` would never equal `istanbul` (memo
/// O-031). In the standard library's Unicode tables (17.0.0 in rustc 1.98.0)
/// `İ` is the only letter or digit whose lowercase is not one letter or
/// digit. A piece of event text never holds U+0307 of its own, because the
/// split removes it first, so only the dot that lowercasing `İ` makes is
/// dropped.
fn fold_word(piece: &str) -> String {
    piece.to_lowercase().replace('\u{307}', "")
}

/// The pieces of `body` that a word cue is matched against (spec section 5):
/// `body` is composed (`compose`), then split at every character that is not
/// a letter or digit (`char::is_alphanumeric`, the test `check_words` uses),
/// empty pieces are dropped, each piece is folded (`fold_word`), and a
/// repeated piece is kept once. An apostrophe, straight or curly, splits like
/// any other symbol, so `it's` gives `it` and `s`.
pub(crate) fn event_words(body: &str) -> BTreeSet<String> {
    let composed = compose(body);
    composed
        .split(|c: char| !c.is_alphanumeric())
        .filter(|piece| !piece.is_empty())
        .map(fold_word)
        .collect()
}

/// The word-index lookup: the intentions of one principal and audience that
/// wait on one word. It reads only that word's rows (the primary key starts
/// with these three columns), so its cost does not grow with how many
/// intentions are held.
const WORD_LOOKUP_SQL: &str = "SELECT intention_id FROM intention_word
     WHERE principal_id = ?1 AND audience = ?2 AND word = ?3";

/// `fire_cues` with the words of the event's own body. Only tests call it:
/// the store path passes the cue text's words.
#[cfg(test)]
fn fire_word_cues(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
) -> Result<usize, rusqlite::Error> {
    fire_cues(conn, event, &event_words(event.body))
}

/// Fire every dormant word intention that the stored `event` cues with the
/// words `pieces`, inside the caller's open transaction (spec section 5). An intention is cued when all
/// of these hold:
///
/// 1. the event is not an `intention.` kind: this function does not check it.
///    `append_source_event` refuses those kinds, and `rebuild_intentions`
///    never passes one here;
/// 2. the event has the intention's principal and audience: the word index is
///    read only for that pair;
/// 3. if the intention has a `task_scope`, the event's `task_id` equals it;
/// 4. the intention's create request, or its latest accepted re-arm request
///    of the same principal and audience when it has one, has a smaller `seq`
///    than the event. Only re-arm requests count;
/// 5. the intention is `dormant`;
/// 6. if the intention has `expires_at`, the event's `occurred_at` is before
///    it. The event time is used only when it is a real UTC date and time in
///    the form `YYYY-MM-DDTHH:MM:SSZ` (SQLite's `strftime` gives back the same
///    text); in any other form the event cannot be shown to be before the
///    expiry, so it fires nothing that expires;
///
/// and every word of the intention is among `pieces`. A
/// fired intention gets state `fired` and `fired_by_event_id`, and its rows
/// leave the word index, which holds dormant intentions only. The trigger's
/// trust is the event's own `source_trust`, kept in the log under
/// `fired_by_event_id`. One event may fire several intentions. Each fire is
/// also written to `intention_fire` (the event's id and the intention's id),
/// a log table that `rebuild_intentions` replays and never decides again
/// (ADR-016 addendum). This runs only when an event is first stored; the
/// rebuild never calls it.
///
/// Returns how many word-index rows it read, so a test can check that the
/// cost follows the event's words, not how many intentions are held.
fn fire_cues(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    pieces: &BTreeSet<String>,
) -> Result<usize, rusqlite::Error> {
    let mut candidates: BTreeSet<String> = BTreeSet::new();
    let mut index_rows_read = 0;
    let mut lookup = conn.prepare(WORD_LOOKUP_SQL)?;
    for piece in pieces {
        let mut rows = lookup.query((event.principal_id, event.audience, piece.as_str()))?;
        while let Some(row) = rows.next()? {
            index_rows_read += 1;
            candidates.insert(row.get(0)?);
        }
    }
    if candidates.is_empty() {
        return Ok(index_rows_read);
    }
    let event_seq: i64 = conn.query_row(
        "SELECT seq FROM source_event WHERE event_id = ?1",
        (event.event_id,),
        |row| row.get(0),
    )?;
    let normal: Option<String> = conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
        (event.occurred_at,),
        |row| row.get(0),
    )?;
    let event_time = normal.filter(|time| time.as_str() == event.occurred_at);
    for intention_id in candidates {
        let row: Option<(String, Option<String>, Option<String>, i64)> = conn
            .query_row(
                "SELECT i.words, i.task_scope, i.expires_at,
                        COALESCE((SELECT MAX(a.seq) FROM intention_ref r
                                  JOIN intention_outcome o ON o.event_id = r.event_id
                                  JOIN source_event a ON a.event_id = r.event_id
                                       AND a.principal_id = i.principal_id
                                       AND a.audience = i.audience
                                  WHERE r.intention_id = i.intention_id
                                    AND a.kind = 'intention.rearm'
                                    AND o.outcome = 'accepted'), s.seq)
                 FROM intention i JOIN source_event s ON s.event_id = i.intention_id
                 WHERE i.intention_id = ?1 AND i.state = 'dormant'",
                (&intention_id,),
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        let Some((words, task_scope, expires_at, armed_seq)) = row else {
            continue;
        };
        if !words.split(' ').all(|word| pieces.contains(word)) {
            continue;
        }
        if task_scope.is_some_and(|scope| scope != event.task_id) {
            continue;
        }
        if armed_seq >= event_seq {
            continue;
        }
        if let Some(expires) = expires_at {
            if !event_time.as_ref().is_some_and(|time| *time < expires) {
                continue;
            }
        }
        conn.execute(
            "UPDATE intention SET state = 'fired', fired_by_event_id = ?2
             WHERE intention_id = ?1",
            (&intention_id, event.event_id),
        )?;
        conn.execute(
            "INSERT INTO intention_fire (event_id, intention_id) VALUES (?1, ?2)",
            (event.event_id, &intention_id),
        )?;
        for word in words.split(' ') {
            conn.execute(
                "DELETE FROM intention_word
                 WHERE principal_id = ?1 AND audience = ?2 AND word = ?3 AND intention_id = ?4",
                (event.principal_id, event.audience, word, &intention_id),
            )?;
        }
    }
    Ok(index_rows_read)
}

/// The insert behind `append_source_event`, with no check on `kind`. `intend`
/// and `request_intention` call it directly, because only an intention call
/// may write an `intention.` kind. `fact::record_fact` calls it directly,
/// because only a fact call may write a `fact.` kind.
pub(crate) fn insert_source_event(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
) -> Result<AppendReport, rusqlite::Error> {
    let changed = conn.execute(
        "INSERT INTO source_event (
            event_id, body, occurred_at, session_id, task_id, trace_ids, contract_version,
            kind, principal_id, audience, source_trust
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(event_id) DO NOTHING",
        (
            event.event_id,
            event.body,
            event.occurred_at,
            event.session_id,
            event.task_id,
            event.trace_ids,
            event.contract_version,
            event.kind,
            event.principal_id,
            event.audience,
            event.source_trust.as_text(),
        ),
    )?;
    Ok(if changed == 0 {
        AppendReport::AlreadyStored
    } else {
        AppendReport::Stored
    })
}

/// Return the body stored for `event_id`, or `None` when that id is absent.
pub fn read_source_event(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT body FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Return the store time SQLite wrote for `event_id`, or `None` when that
/// id is absent.
///
/// This is the store time SQLite wrote for that row. A later append of the
/// same id does not change it, including when that id is the second row and
/// including when another row is already stored. Setting that store time to
/// `2000-01-01T00:00:00Z` and appending the same id again leaves
/// `2000-01-01T00:00:00Z` in place.
/// A later append of a different id does not change it either. Dropping the
/// connection after only that first row exists and opening the file again
/// leaves the store time in place. The store-time check on that later open
/// does not read the caller envelope. Dropping the connection after
/// `evt_source_2` is stored beside that first row and opening the file again
/// leaves the store time SQLite wrote for `evt_source_2`. That check does
/// not read the caller envelope and does not read the first row's store
/// time. This is not an event-time field and
/// not a projection.
pub fn read_recorded_at(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT recorded_at FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Return the event time stored for `event_id`, or `None` when that id is
/// absent.
///
/// This is the first insert's `occurred_at`, the value the caller passed.
/// A later append of the same id does not change it, including when another
/// row is already stored. Dropping the connection after only that first row
/// exists and opening the file again leaves that event time in place. That
/// later open does not read the store time, the session, the task, the
/// trace text, or the contract version. Dropping the connection after
/// `evt_source_2` is stored beside that first row and opening the file again
/// leaves the event time the caller passed for `evt_source_2`. That check
/// does not read the store time, the session, the task, the trace text, the
/// contract version, or the first row's event time. This is not the SQLite
/// store time and not a projection.
pub fn read_occurred_at(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT occurred_at FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Return the session stored for `event_id`, or `None` when that id is
/// absent.
///
/// This is the first insert's `session_id`, the value the caller passed.
/// A later append of the same id does not change it, including when another
/// row is already stored. Dropping the connection after only that first row
/// exists and opening the file again leaves that session in place. That
/// later open does not read the store time, the event time, the task, the
/// trace text, or the contract version. Dropping the connection after
/// `evt_source_2` is stored beside that first row and opening the file again
/// leaves the session the caller passed for `evt_source_2`. That check
/// does not read the store time, the event time, the task, the trace text, the
/// contract version, or the first row's session. This is not a task id
/// and not a projection.
pub fn read_session_id(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT session_id FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Return the task stored for `event_id`, or `None` when that id is absent.
///
/// This is the first insert's `task_id`, the value the caller passed.
/// A later append of the same id does not change it, including when another
/// row is already stored. Dropping the connection after only that first row
/// exists and opening the file again leaves that task in place. That
/// later open does not read the store time, the event time, the session, the
/// trace text, or the contract version. Dropping the connection after
/// `evt_source_2` is stored beside that first row and opening the file again
/// leaves the task the caller passed for `evt_source_2`. That check
/// does not read the store time, the event time, the session, the trace text, the
/// contract version, or the first row's task. This is not the trace
/// text and not a projection.
pub fn read_task_id(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT task_id FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Return the trace text stored for `event_id`, or `None` when that id is
/// absent.
///
/// This is the first insert's `trace_ids`, the text the caller passed.
/// A later append of the same id does not change it, including when another
/// row is already stored. Dropping the connection after only that first row
/// exists and opening the file again leaves that text in place. That
/// later open does not read the store time, the event time, the session, the
/// task, or the contract version. Dropping the connection after
/// `evt_source_2` is stored beside that first row and opening the file again
/// leaves the trace text the caller passed for `evt_source_2`. That check
/// does not read the store time, the event time, the session, the task, the
/// contract version, or the first row's trace text. This function does not
/// parse that text. This is not a child table and not a projection.
pub fn read_trace_ids(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT trace_ids FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Return the contract version stored for `event_id`, or `None` when that id
/// is absent.
///
/// This is the first insert's `contract_version`, the text the caller passed.
/// A later append of the same id does not change it, including when another
/// row is already stored. Dropping the connection after only that first row
/// exists and opening the file again leaves that text in place. That
/// later open does not read the store time, the event time, the session, the
/// task, or the trace text. Dropping the connection after
/// `evt_source_2` is stored beside that first row and opening the file again
/// leaves the contract version the caller passed for `evt_source_2`. That
/// check does not read the store time, the event time, the session, the
/// task, the trace text, or the first row's contract version. This is not a
/// projection.
pub fn read_contract_version(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT contract_version FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Return kind, principal, audience, and trust for `event_id`, or `None`
/// when that id is absent.
///
/// These are the first insert's values. A later append of the same id does
/// not change them. This is not a projection.
pub fn read_event_meta(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<EventMeta>, rusqlite::Error> {
    conn.query_row(
        "SELECT kind, principal_id, audience, source_trust FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| {
            Ok(EventMeta {
                kind: row.get(0)?,
                principal_id: row.get(1)?,
                audience: row.get(2)?,
                source_trust: row.get(3)?,
            })
        },
    )
    .optional()
}

/// Return the append sequence stored for `event_id`, or `None` when that id
/// is absent. SQLite sets `seq` on the first insert. A later row gets a
/// larger number, and no stored row's number is given to another row, even
/// after a row is deleted. Numbers may skip. This is
/// an internal reader for tests: it takes no principal or audience, so no
/// adapter may expose it.
pub fn read_event_seq(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<i64>, rusqlite::Error> {
    conn.query_row(
        "SELECT seq FROM source_event WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// The one cue an intention carries.
///
/// `Words` names 1 to 5 words that a later event must all contain; it may also
/// name a task and an expiry time. `DueAt` names the time the reminder is due.
/// `expires_at` and `task_scope` belong to `Words` only. Times are UTC text in
/// the form `YYYY-MM-DDTHH:MM:SSZ`. Nothing here reads a clock or matches events.
pub enum IntentionCue<'a> {
    Words {
        words: &'a [&'a str],
        task_scope: Option<&'a str>,
        expires_at: Option<&'a str>,
    },
    DueAt {
        due_at: &'a str,
    },
}

/// Whether `intend` stored the request.
///
/// `Created` means this call stored the event and its intention.
/// `AlreadyStored` means the `event_id` was already this principal and
/// audience's accepted `intention.create`, or one stored before F-55 kept an
/// outcome, so nothing changed. `Refused` means policy refused a well-formed
/// request: the source event and its spec are stored with an outcome row, and
/// no intention exists. A repeat of a refused create returns the same
/// `Refused` and writes nothing. An `event_id` held by anyone else, or by
/// another kind of event, is an error instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntendReport {
    Created,
    AlreadyStored,
    Refused(IntentionRefusal),
}

/// Why policy refused a well-formed create.
///
/// `Duplicate` names the lowest `intention_id` of the pair's intentions that
/// are active, or were acknowledged or cancelled less than 7 days before the
/// request's `occurred_at`, and that have the same text (trimmed,
/// lowercased), the same word set in any order, the same `task_scope`, and
/// the same `due_at`. An intention with no `fired_by_event_id` (dormant, or
/// acknowledged or cancelled while it had none; a re-arm clears it) whose
/// `expires_at` is at or before the request's `occurred_at` is not
/// matched, when that `occurred_at` is a real UTC date and time in the form
/// `YYYY-MM-DDTHH:MM:SSZ` (`2026-11-31T10:00:00Z` is not one); in any other
/// form nothing is skipped. `OverCap` means the pair already has 200 active
/// intentions, expired ones included. A request that is both is reported as
/// `Duplicate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntentionRefusal {
    Duplicate { existing: String },
    OverCap,
}

/// Why `intend` failed. `Invalid` names the field and means nothing was
/// stored; it is also returned when the `event_id` already belongs to another
/// principal and audience, or to an event that is not an `intention.create`.
/// `CommonWord` holds the entry of `COMMON_WORDS` or `CONTRACTION_PIECES`
/// that a focal word matched, and nothing was stored. `Sql` is a database
/// error.
#[derive(Debug)]
pub enum IntentionError {
    Invalid(&'static str),
    /// A focal word is on `COMMON_WORDS` or `CONTRACTION_PIECES`, and nothing
    /// was stored.
    CommonWord(&'static str),
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for IntentionError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// One intention as stored. Another pair's intention is never returned.
///
/// `state` is the column text `dormant`, `fired`, `acked`, or `cancelled`.
/// `created_trust` is `verified`, `observed`, or `untrusted`, copied from the
/// create request's event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentionRecord {
    pub intention_id: String,
    pub principal_id: String,
    pub audience: String,
    pub task_scope: Option<String>,
    pub text: String,
    pub words: Option<String>,
    pub due_at: Option<String>,
    pub expires_at: Option<String>,
    pub created_trust: String,
    pub created_occurred_at: String,
    pub state: String,
    pub fired_by_event_id: Option<String>,
}

const INTENTION_BODY_MAX_BYTES: usize = 4096;
const INTENTION_MAX_WORDS: usize = 5;
/// Most cue words one create may list, repeats and other spellings of one
/// word included: every word is kept as given (F-65), so this bounds that row.
const INTENTION_MAX_WORDS_GIVEN: usize = 5;
const INTENTION_WORD_MAX_CHARS: usize = 64;
const INTENTION_TASK_SCOPE_MAX_BYTES: usize = 256;
/// Most active (dormant or fired) intentions one principal and audience may hold.
const INTENTION_ACTIVE_CAP: i64 = 200;

// Common words that cannot be a focal word, because a reminder that waits for
// "the" would fire on almost every event.
//
// Source: the Snowball English stop list,
// https://snowballstem.org/algorithms/english/stop.txt
// Read live on 2026-11-09. The file is 4556 bytes, 174 entries, and its
// sha256 is 06b8b14bbe6f6e0b64c0830813819416d96a71bec1655668d83b3e602a651db6.
// The 50 contractions are left out, because a focal word cannot contain an
// apostrophe. The 124 entries below are the ones that are only letters or
// digits, in file order.
//
// The Snowball site (https://snowballstem.org/license.html, read live on
// 2026-11-09) covers this list with the 3-clause BSD License:
//
// Copyright (c) 2001, Dr Martin Porter,
// Copyright (c) 2002, Richard Boulton.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are met:
//
// 1. Redistributions of source code must retain the above copyright notice,
// this list of conditions and the following disclaimer.
//
// 2. Redistributions in binary form must reproduce the above copyright notice,
// this list of conditions and the following disclaimer in the documentation
// and/or other materials provided with the distribution.
//
// 3. Neither the name of the copyright holder nor the names of its
// contributors may be used to endorse or promote products derived from this
// software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
// AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
// IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
// ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
// LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
// CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
// SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
// INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
// CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
// ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
// POSSIBILITY OF SUCH DAMAGE.
pub(crate) const COMMON_WORDS: &[&str] = &[
    "i", "me", "my", "myself", "we", "our", "ours", "ourselves", "you", "your", "yours",
    "yourself", "yourselves", "he", "him", "his", "himself", "she", "her", "hers", "herself",
    "it", "its", "itself", "they", "them", "their", "theirs", "themselves", "what", "which",
    "who", "whom", "this", "that", "these", "those", "am", "is", "are", "was", "were", "be",
    "been", "being", "have", "has", "had", "having", "do", "does", "did", "doing", "would",
    "should", "could", "ought", "cannot", "a", "an", "the", "and", "but", "if", "or", "because",
    "as", "until", "while", "of", "at", "by", "for", "with", "about", "against", "between",
    "into", "through", "during", "before", "after", "above", "below", "to", "from", "up",
    "down", "in", "out", "on", "off", "over", "under", "again", "further", "then", "once",
    "here", "there", "when", "where", "why", "how", "all", "any", "both", "each", "few",
    "more", "most", "other", "some", "such", "no", "nor", "not", "only", "own", "same", "so",
    "than", "too", "very",
];

// FAUNA's own addition (owner decision 2026-11-10, memo D-055); it is not part
// of the Snowball list above. These are the pieces of Snowball's 50 left-out
// contractions, split as spec section 5 splits event text, that are not already
// in COMMON_WORDS. "can", "won" and "let" are also ordinary words and are
// refused on purpose.
pub(crate) const CONTRACTION_PIECES: &[&str] = &[
    "m", "re", "s", "ve", "d", "ll", "isn", "t", "aren", "wasn", "weren", "hasn", "haven",
    "hadn", "doesn", "don", "didn", "won", "wouldn", "shan", "shouldn", "can", "couldn",
    "mustn", "let",
];

/// A cue that passed validation. `given` is a word cue's words as given.
struct CheckedCue<'a> {
    words: Option<String>,
    given: Option<String>,
    due_at: Option<&'a str>,
    expires_at: Option<&'a str>,
    task_scope: Option<&'a str>,
}

/// Compose (`compose`) and fold (`fold_word`) each word, keep first-seen order,
/// drop repeats, and join with single spaces. Every word, once composed, is
/// letters or digits only, folds to 1 to 64 characters, and is on neither
/// `COMMON_WORDS` nor `CONTRACTION_PIECES`; 1 to 5 remain.
///
/// One pass, in the order given. The first word that fails ends the check, so
/// a word after a sixth distinct word is never read.
fn check_words(words: &[&str]) -> Result<String, IntentionError> {
    let mut kept: Vec<String> = Vec::new();
    for word in words {
        let composed = compose(word);
        let lower = fold_word(&composed);
        let length = lower.chars().count();
        if length == 0
            || length > INTENTION_WORD_MAX_CHARS
            || !composed.chars().all(char::is_alphanumeric)
        {
            return Err(IntentionError::Invalid(
                "words: each word must be 1 to 64 letters or digits",
            ));
        }
        if let Some(common) = COMMON_WORDS.iter().find(|entry| **entry == lower) {
            return Err(IntentionError::CommonWord(common));
        }
        if let Some(piece) = CONTRACTION_PIECES.iter().find(|entry| **entry == lower) {
            return Err(IntentionError::CommonWord(piece));
        }
        if !kept.contains(&lower) {
            if kept.len() == INTENTION_MAX_WORDS {
                return Err(IntentionError::Invalid(
                    "words: give 1 to 5 distinct words",
                ));
            }
            kept.push(lower);
        }
    }
    if kept.is_empty() {
        return Err(IntentionError::Invalid(
            "words: give 1 to 5 distinct words",
        ));
    }
    Ok(kept.join(" "))
}

/// Refuse the create when `redact` changes a cue word, as given or folded
/// and upper-cased, or cannot check it (F-65; the caller checks first,
/// F-51.11). The upper-cased fold catches a key id written in another letter
/// case or with a dotted capital I. The word is not echoed.
fn check_words_unredacted(words: &[&str]) -> Result<(), IntentionError> {
    for word in words {
        let upper = fold_word(&compose(word)).to_uppercase();
        for form in [*word, upper.as_str()] {
            match redact::redact(form) {
                redact::Redacted::Text { text, .. } if text == form => {}
                _ => {
                    return Err(IntentionError::Invalid(
                        "words: a word has the form of a secret or could not be checked",
                    ))
                }
            }
        }
    }
    Ok(())
}

/// A time is valid when SQLite's `strftime` returns the same text, so
/// `2026-02-30T09:00:00Z` and `2026-11-10 09:00:00Z` are refused.
fn check_time(
    conn: &Connection,
    time: &str,
    message: &'static str,
) -> Result<(), IntentionError> {
    let normal: Option<String> = conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
        (time,),
        |row| row.get(0),
    )?;
    if normal.as_deref() == Some(time) {
        Ok(())
    } else {
        Err(IntentionError::Invalid(message))
    }
}

/// Policy check for a well-formed create whose source event and spec are
/// already written in the open transaction. Two checks, in this order, so a
/// request that is both names the existing intention:
///
/// 1. Duplicate: among the pair's intentions, in
///    `intention_id` order, the first with the same text (both sides trimmed
///    and lowercased), the same checked words as a sorted list, the same
///    `task_scope`, and the same `due_at`. The request's `expires_at` is not
///    part of the match. An intention with no `fired_by_event_id` (dormant,
///    or acknowledged or cancelled while it had none; a re-arm clears it)
///    whose `expires_at` is at or before the request's
///    `occurred_at` has expired without its cue and is skipped (memo D-056;
///    for acknowledged and cancelled ones, the owner's choice of 2026-11-12,
///    F-49).
///    The request's time is used only when it is a real UTC date and time in
///    the form `YYYY-MM-DDTHH:MM:SSZ`, which is when SQLite's `strftime`
///    gives back the same text (`2026-11-31T10:00:00Z` does not); in any other
///    form nothing is skipped.
///    An `acked` or `cancelled` intention is left out of the query when its
///    accepted ack or cancel request, of the same principal and audience, has
///    an `occurred_at` in that form at or before the request's time minus 7
///    days (spec section 12 B, F-49). When either time is in another form, or
///    no such ack or cancel is in the log, it is not left out.
/// 2. Cap: the pair already holds `INTENTION_ACTIVE_CAP` active intentions.
///    An expired intention still counts.
///
/// Returns `None` when neither refuses. It writes nothing.
fn policy_refusal(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    checked: &CheckedCue<'_>,
) -> Result<Option<IntentionRefusal>, rusqlite::Error> {
    fn sorted_words(words: &str) -> Vec<&str> {
        let mut list: Vec<&str> = words.split(' ').collect();
        list.sort_unstable();
        list
    }
    let wanted_text = event.body.trim().to_lowercase();
    let wanted_words = checked.words.as_deref().map(sorted_words);
    let normal: Option<String> = conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
        (event.occurred_at,),
        |row| row.get(0),
    )?;
    let request_time = normal.filter(|time| time.as_str() == event.occurred_at);
    let window_start: Option<String> = match &request_time {
        Some(time) => conn.query_row(
            "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1, '-7 days')",
            (time,),
            |row| row.get(0),
        )?,
        None => None,
    };
    let mut statement = conn.prepare(
        "SELECT i.intention_id, i.text, i.words, i.task_scope, i.due_at, i.expires_at,
                i.fired_by_event_id
         FROM intention i
         WHERE i.principal_id = ?1 AND i.audience = ?2
           AND (i.state IN ('dormant','fired')
                OR NOT EXISTS (SELECT 1 FROM intention_ref r
                               JOIN intention_outcome o ON o.event_id = r.event_id
                               JOIN source_event c ON c.event_id = r.event_id
                                    AND c.principal_id = i.principal_id
                                    AND c.audience = i.audience
                               WHERE r.intention_id = i.intention_id
                                 AND o.outcome = 'accepted'
                                 AND c.kind IN ('intention.ack', 'intention.cancel')
                                 AND strftime('%Y-%m-%dT%H:%M:%SZ', c.occurred_at) = c.occurred_at
                                 AND c.occurred_at <= ?3))
         ORDER BY i.intention_id",
    )?;
    let mut rows = statement.query((event.principal_id, event.audience, &window_start))?;
    while let Some(row) = rows.next()? {
        let intention_id: String = row.get(0)?;
        let text: String = row.get(1)?;
        let words: Option<String> = row.get(2)?;
        let task_scope: Option<String> = row.get(3)?;
        let due_at: Option<String> = row.get(4)?;
        let expires_at: Option<String> = row.get(5)?;
        let fired_by_event_id: Option<String> = row.get(6)?;
        let expired = fired_by_event_id.is_none()
            && matches!(
                (expires_at.as_deref(), request_time.as_deref()),
                (Some(expires), Some(now)) if expires <= now
            );
        if expired {
            continue;
        }
        if text.trim().to_lowercase() == wanted_text
            && words.as_deref().map(sorted_words) == wanted_words
            && task_scope.as_deref() == checked.task_scope
            && due_at.as_deref() == checked.due_at
        {
            return Ok(Some(IntentionRefusal::Duplicate {
                existing: intention_id,
            }));
        }
    }
    let active: i64 = conn.query_row(
        "SELECT COUNT(*) FROM intention
         WHERE principal_id = ?1 AND audience = ?2 AND state IN ('dormant','fired')",
        (event.principal_id, event.audience),
        |row| row.get(0),
    )?;
    if active >= INTENTION_ACTIVE_CAP {
        return Ok(Some(IntentionRefusal::OverCap));
    }
    Ok(None)
}

/// The refusal recorded for `event_id`, or `None` when its outcome is
/// `accepted` or no outcome row exists (a create stored before F-55).
fn read_refusal(
    conn: &Connection,
    event_id: &str,
) -> Result<Option<IntentionRefusal>, rusqlite::Error> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT reason, existing_intention_id FROM intention_outcome
             WHERE event_id = ?1 AND outcome = 'refused'",
            (event_id,),
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(row.map(|(reason, existing)| match (reason.as_str(), existing) {
        ("duplicate", Some(existing)) => IntentionRefusal::Duplicate { existing },
        _ => IntentionRefusal::OverCap,
    }))
}

/// Store one `intention.create` request and, unless policy refuses it, its
/// dormant intention.
///
/// The request is validated first; on `Invalid` or `CommonWord` nothing is
/// written. A word cue lists at most 5 words, repeats included, and `redact`
/// must return each word, as given and folded and upper-cased, unchanged. A
/// `task_scope` must be 1 to 256 bytes. Then one transaction inserts the
/// source event and, only if that call stored it, writes the `intention_spec`
/// row, for a word cue an `intention_words_given` row (every word as given, in
/// order, joined with single spaces), and runs the policy check (duplicate,
/// then the cap of 200 active intentions per principal and audience). If policy refuses, the
/// source event and spec stay, an `intention_outcome` row records `refused`
/// with the reason, and no `intention` row is written: `Refused`. Otherwise
/// the `intention` row and an `accepted` outcome row are written: `Created`.
/// `created_trust` and `created_occurred_at` come from the event, never from
/// the body text.
///
/// A repeated `event_id` changes nothing, and only when the stored event is
/// an `intention.create` of the same principal and audience. It returns the
/// recorded `Refused` when that create was refused, and `AlreadyStored`
/// otherwise, so a caller that retries after a lost reply hears the first
/// answer. When the id is held by another principal and audience, or by an
/// event of another kind, `intend` returns `Invalid("event_id: already used")`
/// and changes nothing, so the caller never hears success for an intention
/// that does not exist for it. The insert here bypasses the `intention.`
/// prefix refusal of `append_source_event`.
///
/// The transaction comes from `Connection::unchecked_transaction`
/// (rusqlite 0.41.1, `src/transaction.rs` line 478), which takes `&Connection`.
/// It fails with `Sql` when the caller already has a transaction open.
/// An accepted word cue also writes one `intention_word` row per word, so
/// later events can find it. This does not match events: a create's own text
/// never cues a reminder (spec section 5, condition 1).
pub fn intend(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    cue: &IntentionCue<'_>,
) -> Result<IntendReport, IntentionError> {
    if event.kind != "intention.create" {
        return Err(IntentionError::Invalid("kind: must be intention.create"));
    }
    if event.body.is_empty() || event.body.len() > INTENTION_BODY_MAX_BYTES {
        return Err(IntentionError::Invalid("body: must be 1 to 4096 bytes"));
    }
    let checked = match cue {
        IntentionCue::Words {
            words,
            task_scope,
            expires_at,
        } => {
            let joined = check_words(words)?;
            if words.len() > INTENTION_MAX_WORDS_GIVEN {
                return Err(IntentionError::Invalid("words: list at most 5 words"));
            }
            check_words_unredacted(words)?;
            if let Some(time) = expires_at {
                check_time(
                    conn,
                    time,
                    "expires_at: must be a UTC time like 2026-11-10T09:00:00Z",
                )?;
            }
            if let Some(scope) = task_scope {
                if scope.is_empty() || scope.len() > INTENTION_TASK_SCOPE_MAX_BYTES {
                    return Err(IntentionError::Invalid(
                        "task_scope: must be 1 to 256 bytes",
                    ));
                }
            }
            CheckedCue {
                words: Some(joined),
                given: Some(words.join(" ")),
                due_at: None,
                expires_at: *expires_at,
                task_scope: *task_scope,
            }
        }
        IntentionCue::DueAt { due_at } => {
            check_time(
                conn,
                due_at,
                "due_at: must be a UTC time like 2026-11-10T09:00:00Z",
            )?;
            CheckedCue {
                words: None,
                given: None,
                due_at: Some(*due_at),
                expires_at: None,
                task_scope: None,
            }
        }
    };

    let tx = conn.unchecked_transaction()?;
    if insert_source_event(&tx, event)? == AppendReport::AlreadyStored {
        let ours = read_event_meta(&tx, event.event_id)?.is_some_and(|meta| {
            meta.kind == "intention.create"
                && meta.principal_id == event.principal_id
                && meta.audience == event.audience
        });
        return if ours {
            Ok(match read_refusal(&tx, event.event_id)? {
                Some(refusal) => IntendReport::Refused(refusal),
                None => IntendReport::AlreadyStored,
            })
        } else {
            Err(IntentionError::Invalid("event_id: already used"))
        };
    }
    tx.execute(
        "INSERT INTO intention_spec (event_id, words, due_at, expires_at, task_scope)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        (
            event.event_id,
            &checked.words,
            checked.due_at,
            checked.expires_at,
            checked.task_scope,
        ),
    )?;
    if let Some(given) = &checked.given {
        tx.execute(
            "INSERT INTO intention_words_given (event_id, words) VALUES (?1, ?2)",
            (event.event_id, given),
        )?;
    }
    if let Some(refusal) = policy_refusal(&tx, event, &checked)? {
        let (reason, existing) = match &refusal {
            IntentionRefusal::Duplicate { existing } => ("duplicate", Some(existing.as_str())),
            IntentionRefusal::OverCap => ("over_cap", None),
        };
        tx.execute(
            "INSERT INTO intention_outcome (event_id, outcome, reason, existing_intention_id)
             VALUES (?1, 'refused', ?2, ?3)",
            (event.event_id, reason, existing),
        )?;
        tx.commit()?;
        return Ok(IntendReport::Refused(refusal));
    }
    tx.execute(
        "INSERT INTO intention (
            intention_id, principal_id, audience, task_scope, text, words, due_at, expires_at,
            created_trust, created_occurred_at, state
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'dormant')",
        (
            event.event_id,
            event.principal_id,
            event.audience,
            checked.task_scope,
            event.body,
            &checked.words,
            checked.due_at,
            checked.expires_at,
            event.source_trust.as_text(),
            event.occurred_at,
        ),
    )?;
    if let Some(words) = &checked.words {
        for word in words.split(' ') {
            tx.execute(
                "INSERT INTO intention_word (principal_id, audience, word, intention_id)
                 VALUES (?1, ?2, ?3, ?4)",
                (event.principal_id, event.audience, word, event.event_id),
            )?;
        }
    }
    tx.execute(
        "INSERT INTO intention_outcome (event_id, outcome) VALUES (?1, 'accepted')",
        (event.event_id,),
    )?;
    tx.commit()?;
    Ok(IntendReport::Created)
}

/// Return the intention `intention_id` that belongs to `principal_id` and
/// `audience`, or `None`. An id that belongs to another pair gives the same
/// `None` as an id that does not exist, so a caller cannot tell them apart.
pub fn get_intention(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    intention_id: &str,
) -> Result<Option<IntentionRecord>, rusqlite::Error> {
    conn.query_row(
        "SELECT intention_id, principal_id, audience, task_scope, text, words, due_at,
                expires_at, created_trust, created_occurred_at, state, fired_by_event_id
         FROM intention
         WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3",
        (intention_id, principal_id, audience),
        |row| {
            Ok(IntentionRecord {
                intention_id: row.get(0)?,
                principal_id: row.get(1)?,
                audience: row.get(2)?,
                task_scope: row.get(3)?,
                text: row.get(4)?,
                words: row.get(5)?,
                due_at: row.get(6)?,
                expires_at: row.get(7)?,
                created_trust: row.get(8)?,
                created_occurred_at: row.get(9)?,
                state: row.get(10)?,
                fired_by_event_id: row.get(11)?,
            })
        },
    )
    .optional()
}

/// Why an intention is on the due list (spec section 7).
///
/// `Fired` is a word reminder that a later event cued. `TimeDue` is a time
/// reminder whose `due_at` is at or before the caller's `now`. `ExpiredUnfired`
/// is a dormant word reminder whose `expires_at` is at or before `now`: it
/// ended without its cue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueReason {
    Fired,
    TimeDue,
    ExpiredUnfired,
}

/// One due reminder, as the due list hands it to a consumer.
///
/// `preview` is the reminder text cut to the caller's `preview_bytes` at a
/// character boundary, and `truncated` says whether anything was cut off; the
/// full text comes from `get_intention`. `words` or `due_at` is the cue.
/// `fired_by_event_id` and `fired_by_trust` are set only for `Fired`; the
/// trust is read from that event in the log. `created_occurred_at` and
/// `created_trust` come from the create request. The item has no lease,
/// approval, action, executor, or command field (FR-30, contract case 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueItem {
    pub intention_id: String,
    pub reason: DueReason,
    pub preview: String,
    pub truncated: bool,
    pub words: Option<String>,
    pub due_at: Option<String>,
    pub fired_by_event_id: Option<String>,
    pub fired_by_trust: Option<String>,
    pub created_occurred_at: String,
    pub created_trust: String,
    pub principal_id: String,
    pub audience: String,
    pub task_scope: Option<String>,
}

/// One page of the due list: at most `max_items` items, and how many more were
/// due but left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuePage {
    pub items: Vec<DueItem>,
    pub left_out: usize,
}

/// The defaults of spec section 7. `list_due_intentions` takes the numbers as
/// arguments; an adapter that has no setting of its own passes these.
pub const DUE_DEFAULT_MAX_ITEMS: usize = 5;
pub const DUE_DEFAULT_PREVIEW_BYTES: usize = 200;

/// `text` cut to at most `preview_bytes` bytes at a character boundary, and
/// whether anything was cut off.
fn cut_preview(text: &str, preview_bytes: usize) -> (String, bool) {
    if text.len() <= preview_bytes {
        return (text.to_string(), false);
    }
    let mut end = preview_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    (text[..end].to_string(), true)
}

/// The intentions of one principal and audience that are due at `now`: those
/// whose create request was `verified` or `observed`, or that their owner
/// adopted (F-51.6a; the latest of its accepted adopts and unadopts is an
/// adopt), first, then the other `untrusted` ones (F-51.10, owner decision
/// D-060 item 5, issue #76); within
/// each group oldest due first, then by `intention_id`. There is no separate
/// cap for `untrusted` ones. The due time is the time cue's `due_at`,
/// the expiry of an expired word reminder, or, for a fired one, the
/// `occurred_at` of the event that fired it; the times are compared as text.
/// `state` is `fired`, or `dormant` with `due_at` or `expires_at` at or before
/// `now`. Acknowledged and cancelled intentions are never listed. A fired
/// intention whose trigger event is not in the log, or is in it under another
/// principal or audience, has no trigger time and no trigger trust; SQLite
/// sorts its missing time first within its trust group.
const DUE_SQL: &str = "SELECT i.intention_id, i.state, i.text, i.words, i.due_at,
            i.fired_by_event_id, f.source_trust, i.created_occurred_at,
            i.created_trust, i.principal_id, i.audience, i.task_scope
     FROM intention i LEFT JOIN source_event f ON f.event_id = i.fired_by_event_id
          AND f.principal_id = i.principal_id AND f.audience = i.audience
     WHERE i.principal_id = ?1 AND i.audience = ?2
       AND (i.state = 'fired'
            OR (i.state = 'dormant'
                AND (i.due_at <= ?3 OR i.expires_at <= ?3)))
     ORDER BY CASE WHEN i.created_trust IN ('verified','observed') THEN 0
                   WHEN (SELECT a.kind = 'intention.adopt' FROM intention_ref r
                         JOIN intention_outcome o ON o.event_id = r.event_id
                         JOIN source_event a ON a.event_id = r.event_id
                         WHERE r.intention_id = i.intention_id
                           AND a.principal_id = i.principal_id
                           AND a.audience = i.audience
                           AND a.kind IN ('intention.adopt','intention.unadopt')
                           AND a.source_trust IN ('verified','observed')
                           AND o.outcome = 'accepted'
                         ORDER BY a.seq DESC LIMIT 1) THEN 0
                   ELSE 1 END,
              CASE WHEN i.state = 'fired' THEN f.occurred_at
                   WHEN i.due_at IS NOT NULL THEN i.due_at
                   ELSE i.expires_at END,
              i.intention_id";

/// List what is due for `principal_id` and `audience` at the caller's `now`
/// (spec section 7). `now` must be a real UTC time in the form
/// `YYYY-MM-DDTHH:MM:SSZ`, otherwise the call returns `Invalid` naming `now`.
/// The page holds at most `max_items` items, trusted ones first (`DUE_SQL`),
/// each with its text cut to `preview_bytes`, and `left_out` counts the due
/// items that did not fit. It
/// reads no clock and writes nothing: no event, no state. An item stays
/// on the list on every call until it leaves `fired` or `dormant`: an
/// accepted ack or cancel moves it (F-49).
pub fn list_due_intentions(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    now: &str,
    max_items: usize,
    preview_bytes: usize,
) -> Result<DuePage, IntentionError> {
    check_time(conn, now, "now: must be a UTC time like 2026-11-10T09:00:00Z")?;
    let mut statement = conn.prepare(DUE_SQL)?;
    let mut rows = statement.query((principal_id, audience, now))?;
    let mut items = Vec::new();
    let mut due = 0;
    while let Some(row) = rows.next()? {
        due += 1;
        if items.len() == max_items {
            continue;
        }
        let state: String = row.get(1)?;
        let due_at: Option<String> = row.get(4)?;
        let reason = if state == "fired" {
            DueReason::Fired
        } else if due_at.is_some() {
            DueReason::TimeDue
        } else {
            DueReason::ExpiredUnfired
        };
        let text: String = row.get(2)?;
        let (preview, truncated) = cut_preview(&text, preview_bytes);
        items.push(DueItem {
            intention_id: row.get(0)?,
            reason,
            preview,
            truncated,
            words: row.get(3)?,
            due_at,
            fired_by_event_id: row.get(5)?,
            fired_by_trust: row.get(6)?,
            created_occurred_at: row.get(7)?,
            created_trust: row.get(8)?,
            principal_id: row.get(9)?,
            audience: row.get(10)?,
            task_scope: row.get(11)?,
        });
    }
    Ok(DuePage {
        left_out: due - items.len(),
        items,
    })
}

/// The earliest `due_at` or `expires_at` strictly after `after` among the
/// `dormant` intentions of one principal and audience, or `None`, so a host can
/// set one timer instead of polling (spec section 12, refinement 6). A host
/// passes as `after` the same time it passed as `now` to the due-list read this
/// follows, reading its clock once: a time at or before it is already due and is
/// on that page, so it is skipped, and the answer is the next time still to
/// come. A later `after` would skip a time due in between; an earlier one is
/// safe and only returns a time that is already due. A fired, acknowledged, or cancelled intention has no pending time.
/// `after` must be a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`,
/// otherwise the call returns `Invalid` naming `after`. It writes nothing.
pub fn next_due_at(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    after: &str,
) -> Result<Option<String>, IntentionError> {
    check_time(conn, after, "after: must be a UTC time like 2026-11-10T09:00:00Z")?;
    let next = conn.query_row(
        "SELECT MIN(COALESCE(due_at, expires_at)) FROM intention
         WHERE principal_id = ?1 AND audience = ?2 AND state = 'dormant'
           AND COALESCE(due_at, expires_at) > ?3",
        (principal_id, audience, after),
        |row| row.get(0),
    )?;
    Ok(next)
}

/// What an ack, cancel, re-arm, adopt, or unadopt request did (spec sections 6
/// and 8).
///
/// `Accepted` means this call stored the request and changed the intention.
/// `AlreadyStored` means the `event_id` was already this principal and
/// audience's accepted request of the same kind and the same `source_trust`,
/// so nothing changed.
/// `Refused` means policy refused a well-formed request: the source event,
/// its `intention_ref` row, and a `refused` outcome row are stored, and the
/// intention is unchanged. A repeat of a refused request returns the same
/// `Refused` and writes nothing. No variant carries a lease, approval, action,
/// executor, or command (FR-30, contract case 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestReport {
    Accepted,
    AlreadyStored,
    Refused(RequestRefusal),
}

/// Why policy refused a well-formed ack, cancel, re-arm, adopt, or unadopt, in the order the
/// checks run. `Untrusted`: the request's `source_trust` is `untrusted`.
/// `NotFound`: the principal and audience hold no intention with that id; an
/// id of another pair gives the same answer. `Closed`: the intention is
/// already acknowledged or cancelled. `NotDue`: an ack of a dormant intention
/// whose `due_at`, or `expires_at`, is not at or before the request's
/// `occurred_at`. `NotFired`: a re-arm of a dormant intention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestRefusal {
    Untrusted,
    NotFound,
    Closed,
    NotDue,
    NotFired,
}

impl RequestRefusal {
    const ALL: [Self; 5] = [
        Self::Untrusted,
        Self::NotFound,
        Self::Closed,
        Self::NotDue,
        Self::NotFired,
    ];

    /// The `reason` text stored in `intention_outcome`.
    fn as_text(self) -> &'static str {
        match self {
            Self::Untrusted => "untrusted",
            Self::NotFound => "not_found",
            Self::Closed => "closed",
            Self::NotDue => "not_due",
            Self::NotFired => "not_fired",
        }
    }
}

/// The five request kinds that name an existing intention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestKind {
    Ack,
    Cancel,
    Rearm,
    Adopt,
    Unadopt,
}

/// The state a request moves an intention to, or why it is refused
/// (spec section 8). `state` is the intention's stored state, `due` its
/// `due_at` or `expires_at`, and `request_time` the request's `occurred_at`
/// when it is a real UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`.
fn next_state(
    kind: RequestKind,
    state: &str,
    due: Option<&str>,
    request_time: Option<&str>,
) -> Result<&'static str, RequestRefusal> {
    match (kind, state) {
        (_, "acked" | "cancelled") => Err(RequestRefusal::Closed),
        (RequestKind::Ack, "fired") => Ok("acked"),
        (RequestKind::Ack, _) => match (due, request_time) {
            (Some(due), Some(time)) if due <= time => Ok("acked"),
            _ => Err(RequestRefusal::NotDue),
        },
        (RequestKind::Cancel, _) => Ok("cancelled"),
        (RequestKind::Rearm, "fired") => Ok("dormant"),
        (RequestKind::Rearm, _) => Err(RequestRefusal::NotFired),
        (RequestKind::Adopt, "fired") => Ok("fired"),
        (RequestKind::Adopt, _) => Ok("dormant"),
        (RequestKind::Unadopt, "fired") => Ok("fired"),
        (RequestKind::Unadopt, _) => Ok("dormant"),
    }
}

/// Store one ack, cancel, or re-arm request and, unless policy refuses it,
/// apply it, in one transaction (spec sections 6 and 8).
///
/// Malformed, nothing stored: a `kind` that is not the call's own, or a body
/// over 4096 bytes (the body is a free note and may be empty), or an
/// `event_id` already held by anything but this pair's request of the same
/// kind and the same `source_trust` (`Invalid("event_id: already used")`).
/// A repeat of this pair's request of the same kind and trust returns its
/// first answer: `AlreadyStored` when it was accepted, the same `Refused` when
/// it was refused. Comparing the trust means an `untrusted` replay of a
/// trusted request's id learns nothing about the intention it named.
///
/// Otherwise the source event and an `intention_ref` row naming
/// `intention_id` are stored, and the checks run in this order: an
/// `untrusted` request is refused before the intention is looked up; the
/// intention is looked up by `intention_id`, principal, and audience, so
/// another pair's id is `NotFound` like a missing one; then `next_state`.
/// An accepted ack or cancel sets the state and removes the intention's
/// `intention_word` rows; an accepted re-arm sets `dormant`, clears
/// `fired_by_event_id`, and writes one `intention_word` row per word under
/// the intention's own principal and audience. Every request gets an
/// `intention_outcome` row. Nothing here reads a clock or fires a reminder.
fn request_intention(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    intention_id: &str,
    kind: RequestKind,
) -> Result<RequestReport, IntentionError> {
    let (kind_text, kind_message) = match kind {
        RequestKind::Ack => ("intention.ack", "kind: must be intention.ack"),
        RequestKind::Cancel => ("intention.cancel", "kind: must be intention.cancel"),
        RequestKind::Rearm => ("intention.rearm", "kind: must be intention.rearm"),
        RequestKind::Adopt => ("intention.adopt", "kind: must be intention.adopt"),
        RequestKind::Unadopt => ("intention.unadopt", "kind: must be intention.unadopt"),
    };
    if event.kind != kind_text {
        return Err(IntentionError::Invalid(kind_message));
    }
    if event.body.len() > INTENTION_BODY_MAX_BYTES {
        return Err(IntentionError::Invalid("body: must be at most 4096 bytes"));
    }
    let tx = conn.unchecked_transaction()?;
    if insert_source_event(&tx, event)? == AppendReport::AlreadyStored {
        let ours = read_event_meta(&tx, event.event_id)?.is_some_and(|meta| {
            meta.kind == kind_text
                && meta.principal_id == event.principal_id
                && meta.audience == event.audience
                && meta.source_trust == event.source_trust.as_text()
        });
        if !ours {
            return Err(IntentionError::Invalid("event_id: already used"));
        }
        let reason: Option<String> = tx
            .query_row(
                "SELECT reason FROM intention_outcome
                 WHERE event_id = ?1 AND outcome = 'refused'",
                (event.event_id,),
                |row| row.get(0),
            )
            .optional()?;
        let refusal = reason.and_then(|text| {
            RequestRefusal::ALL
                .into_iter()
                .find(|refusal| refusal.as_text() == text)
        });
        return Ok(match refusal {
            Some(refusal) => RequestReport::Refused(refusal),
            None => RequestReport::AlreadyStored,
        });
    }
    tx.execute(
        "INSERT INTO intention_ref (event_id, intention_id) VALUES (?1, ?2)",
        (event.event_id, intention_id),
    )?;
    let decision = if event.source_trust == SourceTrust::Untrusted {
        Err(RequestRefusal::Untrusted)
    } else {
        let row: Option<(String, Option<String>, Option<String>)> = tx
            .query_row(
                "SELECT state, words, COALESCE(due_at, expires_at) FROM intention
                 WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3",
                (intention_id, event.principal_id, event.audience),
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        match row {
            None => Err(RequestRefusal::NotFound),
            Some((state, words, due)) => {
                let normal: Option<String> = tx.query_row(
                    "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
                    (event.occurred_at,),
                    |row| row.get(0),
                )?;
                let request_time = normal.filter(|time| time.as_str() == event.occurred_at);
                next_state(kind, &state, due.as_deref(), request_time.as_deref())
                    .map(|next| (next, words))
            }
        }
    };
    let (next, words) = match decision {
        Err(refusal) => {
            tx.execute(
                "INSERT INTO intention_outcome (event_id, outcome, reason)
                 VALUES (?1, 'refused', ?2)",
                (event.event_id, refusal.as_text()),
            )?;
            tx.commit()?;
            return Ok(RequestReport::Refused(refusal));
        }
        Ok(accepted) => accepted,
    };
    if matches!(kind, RequestKind::Adopt | RequestKind::Unadopt) {
        // An adoption or its undo changes no projection row:
        // `intention_adopted` reads it from the log (F-51.6a).
        tx.execute(
            "INSERT INTO intention_outcome (event_id, outcome) VALUES (?1, 'accepted')",
            (event.event_id,),
        )?;
        tx.commit()?;
        return Ok(RequestReport::Accepted);
    }
    let words: Vec<&str> = words.as_deref().map_or(Vec::new(), |words| words.split(' ').collect());
    if next == "dormant" {
        tx.execute(
            "UPDATE intention SET state = 'dormant', fired_by_event_id = NULL
             WHERE intention_id = ?1",
            (intention_id,),
        )?;
        for word in &words {
            tx.execute(
                "INSERT INTO intention_word (principal_id, audience, word, intention_id)
                 VALUES (?1, ?2, ?3, ?4)",
                (event.principal_id, event.audience, word, intention_id),
            )?;
        }
    } else {
        tx.execute(
            "UPDATE intention SET state = ?2 WHERE intention_id = ?1",
            (intention_id, next),
        )?;
        for word in &words {
            tx.execute(
                "DELETE FROM intention_word
                 WHERE principal_id = ?1 AND audience = ?2 AND word = ?3 AND intention_id = ?4",
                (event.principal_id, event.audience, word, intention_id),
            )?;
        }
    }
    tx.execute(
        "INSERT INTO intention_outcome (event_id, outcome) VALUES (?1, 'accepted')",
        (event.event_id,),
    )?;
    tx.commit()?;
    Ok(RequestReport::Accepted)
}

/// Acknowledge intention `intention_id` with an `intention.ack` request
/// (spec section 8). Accepted from `fired`, or from `dormant` once the
/// request's `occurred_at` is at or after the `due_at`, or the `expires_at`
/// of a word reminder; the intention becomes `acked` and leaves the due list
/// for good. Needs a `verified` or `observed` request. See
/// `request_intention` for what is stored and refused.
pub fn ack_intention(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    intention_id: &str,
) -> Result<RequestReport, IntentionError> {
    request_intention(conn, event, intention_id, RequestKind::Ack)
}

/// Cancel intention `intention_id` with an `intention.cancel` request
/// (spec section 8). Accepted from `dormant` or `fired`; the intention becomes
/// `cancelled` and never fires or appears on the due list again. Needs a
/// `verified` or `observed` request. See `request_intention`.
pub fn cancel_intention(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    intention_id: &str,
) -> Result<RequestReport, IntentionError> {
    request_intention(conn, event, intention_id, RequestKind::Cancel)
}

/// Re-arm intention `intention_id` with an `intention.rearm` request
/// (spec section 8, decision A). Accepted from `fired` only; the intention
/// becomes `dormant` again, with no `fired_by_event_id`, and only an event
/// appended after this request can fire it (`fire_cues`, condition 4).
/// Needs a `verified` or `observed` request. See `request_intention`.
pub fn rearm_intention(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    intention_id: &str,
) -> Result<RequestReport, IntentionError> {
    request_intention(conn, event, intention_id, RequestKind::Rearm)
}

/// Adopt intention `intention_id` with an `intention.adopt` request
/// (F-51.6a): its owner has read the reminder's text and lets it be shown,
/// although the create request was `untrusted` (PRD FR-24; spec section 11).
/// Accepted from `dormant` or `fired`, whoever made the reminder; the state,
/// the cue, and the word index do not change, and an adopted reminder still
/// fires, is listed, and is closed as before. Needs a `verified` or
/// `observed` request; refusals as in `request_intention` (`Untrusted`,
/// `NotFound`, `Closed`). Nothing is written to `intention` or
/// `intention_word`: whether a reminder is adopted is read from the log by
/// `intention_adopted`, so a rebuild cannot change it. A later
/// `unadopt_intention` takes the adoption back, and a later adopt gives it
/// again.
pub fn adopt_intention(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    intention_id: &str,
) -> Result<RequestReport, IntentionError> {
    request_intention(conn, event, intention_id, RequestKind::Adopt)
}

/// Take back the adoption of intention `intention_id` with an
/// `intention.unadopt` request (F-51.6a, owner decision 1 (b), 2026-11-19):
/// its text is withheld again until a later adopt. Accepted from `dormant` or
/// `fired`, adopted or not (an unadopt of a reminder that is not adopted
/// changes nothing); the state, the cue, and the word index do not change.
/// Needs a `verified` or `observed` request; refusals as in
/// `request_intention` (`Untrusted`, `NotFound`, `Closed`). Nothing is
/// written to `intention` or `intention_word`.
pub fn unadopt_intention(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    intention_id: &str,
) -> Result<RequestReport, IntentionError> {
    request_intention(conn, event, intention_id, RequestKind::Unadopt)
}

/// Whether intention `intention_id` of `principal_id` and `audience` is
/// adopted (F-51.6a): of the accepted `intention.adopt` and
/// `intention.unadopt` requests of that same principal and audience,
/// labelled `verified` or `observed`, that name it, the latest by `seq` is an
/// adopt. A refused request does not count, nor does an `untrusted` one that a
/// hand-edited log marks accepted (so it can neither adopt nor take an
/// adoption back), and another pair's id gives the same `false` as an id that
/// does not exist. It reads only the log tables (`source_event`,
/// `intention_ref`, `intention_outcome`) and writes nothing.
pub fn intention_adopted(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    intention_id: &str,
) -> Result<bool, rusqlite::Error> {
    conn.query_row(
        "SELECT COALESCE((SELECT a.kind = 'intention.adopt' FROM intention_ref r
                          JOIN intention_outcome o ON o.event_id = r.event_id
                          JOIN source_event a ON a.event_id = r.event_id
                          WHERE r.intention_id = ?1
                            AND a.principal_id = ?2 AND a.audience = ?3
                            AND a.kind IN ('intention.adopt','intention.unadopt')
                            AND a.source_trust IN ('verified','observed')
                            AND o.outcome = 'accepted'
                          ORDER BY a.seq DESC LIMIT 1), 0)",
        (intention_id, principal_id, audience),
        |row| row.get(0),
    )
}

/// Why `rebuild_intentions` stopped. `Unreplayable` names the first event, in
/// `seq` order, that the rebuild cannot replay, and why. `Sql` is a database
/// error. Either way nothing was written: the `intention` and `intention_word`
/// rows are the ones the file held before the call.
#[derive(Debug)]
pub enum RebuildError {
    Unreplayable {
        event_id: String,
        reason: &'static str,
    },
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for RebuildError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// The `outcome` text recorded for `event_id` (`accepted` or `refused`), or
/// `None` when no outcome row exists.
fn recorded_outcome(conn: &Connection, event_id: &str) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT outcome FROM intention_outcome WHERE event_id = ?1",
        (event_id,),
        |row| row.get(0),
    )
    .optional()
}

/// Write one `intention_word` row per word of intention `intention_id`, under
/// the intention's own principal and audience. A row that is already there is
/// kept (`OR IGNORE`): in a replay, an accepted re-arm of an intention that is
/// already dormant still holds its rows.
fn index_intention_words(conn: &Connection, intention_id: &str) -> Result<(), rusqlite::Error> {
    let (principal_id, audience, words): (String, String, Option<String>) = conn.query_row(
        "SELECT principal_id, audience, words FROM intention WHERE intention_id = ?1",
        (intention_id,),
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    for word in words.iter().flat_map(|words| words.split(' ')) {
        conn.execute(
            "INSERT OR IGNORE INTO intention_word (principal_id, audience, word, intention_id)
             VALUES (?1, ?2, ?3, ?4)",
            (&principal_id, &audience, word, intention_id),
        )?;
    }
    Ok(())
}

/// Replay one stored `intention.create`. Its recorded outcome decides: a
/// `refused` create writes nothing; an `accepted` one writes its dormant
/// intention from the source event and its `intention_spec` row, as `intend`
/// did, and its `intention_word` rows. No policy check runs (ADR-016).
fn replay_create(conn: &Connection, event_id: &str) -> Result<(), RebuildError> {
    match recorded_outcome(conn, event_id)?.as_deref() {
        Some("accepted") => {}
        Some(_) => return Ok(()),
        None => {
            return Err(RebuildError::Unreplayable {
                event_id: event_id.to_string(),
                reason: "create: no outcome row",
            })
        }
    }
    let changed = conn.execute(
        "INSERT INTO intention (
            intention_id, principal_id, audience, task_scope, text, words, due_at, expires_at,
            created_trust, created_occurred_at, state
         )
         SELECT e.event_id, e.principal_id, e.audience, s.task_scope, e.body, s.words, s.due_at,
                s.expires_at, e.source_trust, e.occurred_at, 'dormant'
         FROM source_event e JOIN intention_spec s ON s.event_id = e.event_id
         WHERE e.event_id = ?1",
        (event_id,),
    )?;
    if changed == 0 {
        return Err(RebuildError::Unreplayable {
            event_id: event_id.to_string(),
            reason: "create: no intention_spec row",
        });
    }
    index_intention_words(conn, event_id)?;
    Ok(())
}

/// Replay one stored ack, cancel, or re-arm. Its recorded outcome decides,
/// and `next_state` is not asked again (ADR-016): a `refused` request writes
/// nothing; an `accepted` one moves the intention its `intention_ref` row
/// names, which must be an open (`dormant` or `fired`) intention of the
/// request's principal and audience. An ack or cancel sets `acked` or
/// `cancelled`, keeps `fired_by_event_id`, and removes the intention's
/// `intention_word` rows; a re-arm sets `dormant`, clears
/// `fired_by_event_id`, and writes the rows back. The fire it undoes was
/// replayed before it from `intention_fire` (`replay_fires`).
fn replay_request(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    kind: RequestKind,
) -> Result<(), RebuildError> {
    let unreplayable = |reason| RebuildError::Unreplayable {
        event_id: event.event_id.to_string(),
        reason,
    };
    match recorded_outcome(conn, event.event_id)?.as_deref() {
        Some("accepted") => {}
        Some(_) => return Ok(()),
        None => return Err(unreplayable("request: no outcome row")),
    }
    let target: Option<String> = conn
        .query_row(
            "SELECT intention_id FROM intention_ref WHERE event_id = ?1",
            (event.event_id,),
            |row| row.get(0),
        )
        .optional()?;
    let Some(target) = target else {
        return Err(unreplayable("request: no intention_ref row"));
    };
    let next = match kind {
        RequestKind::Ack => "acked",
        RequestKind::Cancel => "cancelled",
        RequestKind::Rearm => "dormant",
        RequestKind::Adopt | RequestKind::Unadopt => {
            let open: bool = conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM intention
                                WHERE intention_id = ?1 AND principal_id = ?2
                                  AND audience = ?3 AND state IN ('dormant','fired'))",
                (&target, event.principal_id, event.audience),
                |row| row.get(0),
            )?;
            if !open {
                return Err(unreplayable("request: no open intention of its pair has that id"));
            }
            return Ok(());
        }
    };
    let changed = conn.execute(
        "UPDATE intention SET state = ?4,
                fired_by_event_id = CASE WHEN ?4 = 'dormant' THEN NULL ELSE fired_by_event_id END
         WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3
           AND state IN ('dormant','fired')",
        (&target, event.principal_id, event.audience, next),
    )?;
    if changed == 0 {
        return Err(unreplayable("request: no open intention of its pair has that id"));
    }
    if kind == RequestKind::Rearm {
        index_intention_words(conn, &target)?;
    } else {
        conn.execute("DELETE FROM intention_word WHERE intention_id = ?1", (&target,))?;
    }
    Ok(())
}

/// Replay the fires recorded for one stored event that is not an
/// `intention.` kind (ADR-016 addendum): each `intention_fire` row of the
/// event names an intention, which gets `fired` and `fired_by_event_id` and
/// leaves the word index, as `fire_cues` did when the event was stored.
/// No word match runs, so a later change to the text rules cannot change a
/// fire that happened. A recorded fire must name a dormant word intention of
/// the event's own principal and audience; otherwise the rebuild stops.
fn replay_fires(conn: &Connection, event: &NewSourceEvent<'_>) -> Result<(), RebuildError> {
    let targets: Vec<String> = conn
        .prepare("SELECT intention_id FROM intention_fire WHERE event_id = ?1 ORDER BY intention_id")?
        .query_map((event.event_id,), |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for target in targets {
        let changed = conn.execute(
            "UPDATE intention SET state = 'fired', fired_by_event_id = ?4
             WHERE intention_id = ?1 AND principal_id = ?2 AND audience = ?3
               AND state = 'dormant' AND words IS NOT NULL",
            (&target, event.principal_id, event.audience, event.event_id),
        )?;
        if changed == 0 {
            return Err(RebuildError::Unreplayable {
                event_id: event.event_id.to_string(),
                reason: "fire: no dormant word intention of its pair has that id",
            });
        }
        conn.execute("DELETE FROM intention_word WHERE intention_id = ?1", (&target,))?;
    }
    Ok(())
}

/// Rebuild the two intention projections, `intention` and `intention_word`,
/// from the log (spec section 9, P00 rules 8 and 10, NFR-6). One transaction
/// empties both tables and replays every source event in `seq` order:
///
/// - `intention.create`, `.ack`, `.cancel`, `.rearm`, `.adopt`, `.unadopt`:
///   the recorded outcome is applied (`replay_create`, `replay_request`); an
///   accepted adopt or unadopt must name an open intention of its pair and
///   writes nothing. The duplicate
///   rule, the 7-day window, the cap, the common-word list, and `next_state`
///   are not run again, so a later change to any of them cannot rewrite
///   history.
/// - any other `intention.` kind: not a request kind, so the rebuild stops.
/// - every other event: its recorded fires (`replay_fires`). No word match
///   runs, so a change to the text rules cannot change what fired (ADR-016
///   addendum). An `intention.` event has no fires, so a request's body
///   never cues a reminder.
///
/// It empties `intention_word` first, so its transaction starts with a write
/// and waits for another writer instead of failing at once (ADR-016,
/// addendum of 2026-11-13). Then, before it empties `intention`, it checks
/// that the log holds every fire the live rows hold: an intention whose
/// `fired_by_event_id` names a stored event with no `intention_fire` row for
/// that pair (a file written, or an event appended, by a build before F-64)
/// stops the rebuild with `Unreplayable` naming that event, and the rollback
/// puts `intention_word` back, so a rebuild never takes back a fire it cannot
/// replay.
///
/// A time cue has no event and an expiry writes nothing; both are read at
/// list time, so there is nothing to replay. The log tables (`source_event`,
/// `intention_spec`, `intention_ref`, `intention_outcome`, `intention_fire`)
/// are only read, and `intention_words_given` is not touched: the rebuild
/// writes no event, no outcome, and no fire. On a log row it cannot replay it
/// returns `Unreplayable` naming that row, and the transaction is rolled back,
/// so the rows from before the call stay. It reads no clock. The transaction
/// comes from `Connection::unchecked_transaction`, as in `intend`, so this
/// fails with `Sql` when the caller already has a transaction open. An event
/// stored before `intention_fire` existed has no recorded fire, so the rebuild
/// leaves dormant a reminder that only such an event fired (spec section 9).
pub fn rebuild_intentions(conn: &Connection) -> Result<(), RebuildError> {
    let tx = conn.unchecked_transaction()?;
    replay_log(&tx)?;
    tx.commit()?;
    Ok(())
}

/// The body of `rebuild_intentions`, run inside the caller's open
/// transaction, which the caller commits or drops. `delete::delete_recorded_events`
/// (F-51.8f) runs it in the same transaction as its delete.
pub(crate) fn replay_log(tx: &Connection) -> Result<(), RebuildError> {
    tx.execute_batch("DELETE FROM intention_word;")?;
    let unrecorded: Option<String> = tx
        .query_row(
            "SELECT i.fired_by_event_id FROM intention i
             JOIN source_event e ON e.event_id = i.fired_by_event_id
             WHERE NOT EXISTS (SELECT 1 FROM intention_fire f
                               WHERE f.event_id = i.fired_by_event_id
                                 AND f.intention_id = i.intention_id)
             ORDER BY e.seq, i.intention_id LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(event_id) = unrecorded {
        return Err(RebuildError::Unreplayable {
            event_id,
            reason: "fire: the live rows hold a fire the log does not",
        });
    }
    tx.execute_batch("DELETE FROM intention;")?;
    {
        let mut log = tx.prepare(
            "SELECT event_id, body, occurred_at, session_id, task_id, trace_ids,
                    contract_version, kind, principal_id, audience, source_trust
             FROM source_event ORDER BY seq",
        )?;
        let mut rows = log.query([])?;
        while let Some(row) = rows.next()? {
            let event_id: String = row.get(0)?;
            let body: String = row.get(1)?;
            let occurred_at: String = row.get(2)?;
            let session_id: String = row.get(3)?;
            let task_id: String = row.get(4)?;
            let trace_ids: String = row.get(5)?;
            let contract_version: String = row.get(6)?;
            let kind: String = row.get(7)?;
            let principal_id: String = row.get(8)?;
            let audience: String = row.get(9)?;
            let source_trust: String = row.get(10)?;
            let event = NewSourceEvent {
                event_id: &event_id,
                body: &body,
                occurred_at: &occurred_at,
                session_id: &session_id,
                task_id: &task_id,
                trace_ids: &trace_ids,
                contract_version: &contract_version,
                kind: &kind,
                principal_id: &principal_id,
                audience: &audience,
                // The column's CHECK allows only these three texts.
                source_trust: match source_trust.as_str() {
                    "verified" => SourceTrust::Verified,
                    "observed" => SourceTrust::Observed,
                    _ => SourceTrust::Untrusted,
                },
            };
            match kind.as_str() {
                "intention.create" => replay_create(tx, &event_id)?,
                "intention.ack" => replay_request(tx, &event, RequestKind::Ack)?,
                "intention.cancel" => replay_request(tx, &event, RequestKind::Cancel)?,
                "intention.rearm" => replay_request(tx, &event, RequestKind::Rearm)?,
                "intention.adopt" => replay_request(tx, &event, RequestKind::Adopt)?,
                "intention.unadopt" => replay_request(tx, &event, RequestKind::Unadopt)?,
                _ if kind.starts_with("intention.") => {
                    return Err(RebuildError::Unreplayable {
                        event_id,
                        reason: "kind: not an intention request kind",
                    });
                }
                _ => replay_fires(tx, &event)?,
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        append_source_event, open, read_contract_version, read_event_meta, read_occurred_at,
        read_recorded_at, read_session_id, read_source_event, read_task_id, read_trace_ids,
        AppendReport, NewSourceEvent, SourceTrust,
    };

    /// Exact caller text for this slice. Stored as text. Not parsed.
    const TRACE_TEXT: &str = r#"["trace_before","trace_after"]"#;

    /// Exact caller contract version for this slice. Stored as text.
    const CONTRACT_VERSION: &str = "lh-fauna-0.1";

    /// Existing tests share this kind, principal, audience, and trust.
    fn test_event<'a>(
        event_id: &'a str,
        body: &'a str,
        occurred_at: &'a str,
        session_id: &'a str,
        task_id: &'a str,
        trace_ids: &'a str,
        contract_version: &'a str,
    ) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id,
            body,
            occurred_at,
            session_id,
            task_id,
            trace_ids,
            contract_version,
            kind: "test.event",
            principal_id: "prn_test",
            audience: "aud_test",
            source_trust: SourceTrust::Observed,
        }
    }

    #[test]
    fn appended_source_event_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            ).expect("append");
        }
        let conn = open(&path).expect("reopen");
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeated_event_id_keeps_first_body_and_one_row() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-repeat-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        ).expect("append");
        append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        ).expect("append again");
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM source_event WHERE event_id = ?1",
                ("evt_source_1",),
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(count, 1);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn first_append_reports_stored_and_repeat_reports_already_stored() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-report-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        ).expect("append");
        assert_eq!(first, AppendReport::Stored);
        let second =
            append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started again",
                    "2021-06-07T08:09:10Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            ).expect("append again");
        assert_eq!(second, AppendReport::AlreadyStored);
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_sqlite_recorded_at() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-recorded-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        ).expect("append");
        assert_eq!(first, AppendReport::Stored);
        let recorded = read_recorded_at(&conn, "evt_source_1")
            .expect("read time")
            .expect("stored time");
        let roundtrip: String = conn
            .query_row(
                "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
                [&recorded],
                |row| row.get(0),
            )
            .expect("roundtrip");
        assert_eq!(roundtrip, recorded);
        let second =
            append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started again",
                    "2021-06-07T08:09:10Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            ).expect("append again");
        assert_eq!(second, AppendReport::AlreadyStored);
        let again = read_recorded_at(&conn, "evt_source_1").expect("read time again");
        assert_eq!(again.as_deref(), Some(recorded.as_str()));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_caller_occurred_at() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-occurred-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let occurred = read_occurred_at(&conn, "evt_source_1")
            .expect("read event time")
            .expect("stored event time");
        assert_eq!(occurred, "2020-01-02T03:04:05Z");
        let recorded = read_recorded_at(&conn, "evt_source_1")
            .expect("read store time")
            .expect("stored store time");
        assert_ne!(recorded, occurred);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append again");
        assert_eq!(second, AppendReport::AlreadyStored);
        let again = read_occurred_at(&conn, "evt_source_1").expect("read event time again");
        assert_eq!(again.as_deref(), Some("2020-01-02T03:04:05Z"));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_caller_session_id() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-session-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let session = read_session_id(&conn, "evt_source_1")
            .expect("read session")
            .expect("stored session");
        assert_eq!(session, "ses_source_1");
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_other",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append again");
        assert_eq!(second, AppendReport::AlreadyStored);
        let again = read_session_id(&conn, "evt_source_1").expect("read session again");
        assert_eq!(again.as_deref(), Some("ses_source_1"));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_caller_task_id() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-task-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let task = read_task_id(&conn, "evt_source_1")
            .expect("read task")
            .expect("stored task");
        assert_eq!(task, "tsk_source_1");
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_source_1",
                "tsk_other",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append again");
        assert_eq!(second, AppendReport::AlreadyStored);
        let again = read_task_id(&conn, "evt_source_1").expect("read task again");
        assert_eq!(again.as_deref(), Some("tsk_source_1"));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_caller_trace_ids() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-trace-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                r#"["trace_before","trace_after"]"#,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let traces = read_trace_ids(&conn, "evt_source_1")
            .expect("read traces")
            .expect("stored traces");
        assert_eq!(traces, r#"["trace_before","trace_after"]"#);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_source_1",
                "tsk_source_1",
                r#"["trace_other"]"#,
                CONTRACT_VERSION,
            ),
        )
        .expect("append again");
        assert_eq!(second, AppendReport::AlreadyStored);
        let again = read_trace_ids(&conn, "evt_source_1").expect("read traces again");
        assert_eq!(again.as_deref(), Some(r#"["trace_before","trace_after"]"#));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_caller_contract_version() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-contract-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                "lh-fauna-0.1",
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let version = read_contract_version(&conn, "evt_source_1")
            .expect("read version")
            .expect("stored version");
        assert_eq!(version, "lh-fauna-0.1");
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                "lh-fauna-other",
            ),
        )
        .expect("append again");
        assert_eq!(second, AppendReport::AlreadyStored);
        let again = read_contract_version(&conn, "evt_source_1").expect("read version again");
        assert_eq!(again.as_deref(), Some("lh-fauna-0.1"));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn different_event_id_stores_its_own_row() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        let body_two = read_source_event(&conn, "evt_source_2").expect("read second");
        assert_eq!(body_two.as_deref(), Some("body two"));
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let still = read_source_event(&conn, "evt_source_2").expect("read second again");
        assert_eq!(still.as_deref(), Some("body two"));
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))
            .expect("count");
        assert_eq!(count, 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_event_keeps_its_own_envelope() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-envelope-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let trace_two = r#"["trace_two"]"#;
        let trace_repeat = r#"["trace_repeat"]"#;
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                trace_two,
                "lh-fauna-two",
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        assert_eq!(
            read_occurred_at(&conn, "evt_source_2")
                .expect("read second event time")
                .as_deref(),
            Some("2022-03-04T05:06:07Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_2")
                .expect("read second session")
                .as_deref(),
            Some("ses_source_2")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_2")
                .expect("read second task")
                .as_deref(),
            Some("tsk_source_2")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_2")
                .expect("read second trace")
                .as_deref(),
            Some(trace_two)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_2")
                .expect("read second version")
                .as_deref(),
            Some("lh-fauna-two")
        );
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                trace_repeat,
                "lh-fauna-repeat",
            ),
        )
        .expect("append again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        assert_eq!(
            read_occurred_at(&conn, "evt_source_2")
                .expect("read second event time again")
                .as_deref(),
            Some("2022-03-04T05:06:07Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_2")
                .expect("read second session again")
                .as_deref(),
            Some("ses_source_2")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_2")
                .expect("read second task again")
                .as_deref(),
            Some("tsk_source_2")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_2")
                .expect("read second trace again")
                .as_deref(),
            Some(trace_two)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_2")
                .expect("read second version again")
                .as_deref(),
            Some("lh-fauna-two")
        );
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_event_keeps_its_own_recorded_at() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-recorded-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                r#"["trace_two"]"#,
                "lh-fauna-two",
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        let recorded = read_recorded_at(&conn, "evt_source_2")
            .expect("read second store time")
            .expect("second store time");
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        let again =
            read_recorded_at(&conn, "evt_source_2").expect("read second store time again");
        assert_eq!(again.as_deref(), Some(recorded.as_str()));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeated_second_event_id_keeps_its_first_body() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-repeat-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                r#"["trace_two"]"#,
                "lh-fauna-two",
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        let body_two = read_source_event(&conn, "evt_source_2").expect("read second");
        assert_eq!(body_two.as_deref(), Some("body two"));
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append second again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        let still = read_source_event(&conn, "evt_source_2").expect("read second again");
        assert_eq!(still.as_deref(), Some("body two"));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))
            .expect("count");
        assert_eq!(count, 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeated_second_event_id_keeps_its_first_envelope() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-repeat-envelope-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let trace_two = r#"["trace_two"]"#;
        let trace_repeat = r#"["trace_repeat"]"#;
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                trace_two,
                "lh-fauna-two",
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                trace_repeat,
                "lh-fauna-repeat",
            ),
        )
        .expect("append second again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        assert_eq!(
            read_occurred_at(&conn, "evt_source_2")
                .expect("read second event time")
                .as_deref(),
            Some("2022-03-04T05:06:07Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_2")
                .expect("read second session")
                .as_deref(),
            Some("ses_source_2")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_2")
                .expect("read second task")
                .as_deref(),
            Some("tsk_source_2")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_2")
                .expect("read second trace")
                .as_deref(),
            Some(trace_two)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_2")
                .expect("read second version")
                .as_deref(),
            Some("lh-fauna-two")
        );
        assert_eq!(
            read_occurred_at(&conn, "evt_source_1")
                .expect("read first event time")
                .as_deref(),
            Some("2020-01-02T03:04:05Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_1")
                .expect("read first session")
                .as_deref(),
            Some("ses_source_1")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_1")
                .expect("read first task")
                .as_deref(),
            Some("tsk_source_1")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_1")
                .expect("read first trace")
                .as_deref(),
            Some(TRACE_TEXT)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_1")
                .expect("read first version")
                .as_deref(),
            Some(CONTRACT_VERSION)
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeated_second_event_id_keeps_its_first_recorded_at() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-repeat-recorded-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let first_recorded = read_recorded_at(&conn, "evt_source_1")
            .expect("read first store time")
            .expect("first store time");
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                r#"["trace_two"]"#,
                "lh-fauna-two",
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        let second_recorded = read_recorded_at(&conn, "evt_source_2")
            .expect("read second store time")
            .expect("second store time");
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append second again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        let again =
            read_recorded_at(&conn, "evt_source_2").expect("read second store time again");
        assert_eq!(again.as_deref(), Some(second_recorded.as_str()));
        let first_again =
            read_recorded_at(&conn, "evt_source_1").expect("read first store time again");
        assert_eq!(first_again.as_deref(), Some(first_recorded.as_str()));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeated_first_event_id_keeps_its_envelope_beside_second_row() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-first-repeat-envelope-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let trace_two = r#"["trace_two"]"#;
        let trace_repeat = r#"["trace_repeat"]"#;
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                trace_two,
                "lh-fauna-two",
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                trace_repeat,
                "lh-fauna-repeat",
            ),
        )
        .expect("append first again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        assert_eq!(
            read_occurred_at(&conn, "evt_source_1")
                .expect("read first event time")
                .as_deref(),
            Some("2020-01-02T03:04:05Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_1")
                .expect("read first session")
                .as_deref(),
            Some("ses_source_1")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_1")
                .expect("read first task")
                .as_deref(),
            Some("tsk_source_1")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_1")
                .expect("read first trace")
                .as_deref(),
            Some(TRACE_TEXT)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_1")
                .expect("read first version")
                .as_deref(),
            Some(CONTRACT_VERSION)
        );
        assert_eq!(
            read_occurred_at(&conn, "evt_source_2")
                .expect("read second event time")
                .as_deref(),
            Some("2022-03-04T05:06:07Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_2")
                .expect("read second session")
                .as_deref(),
            Some("ses_source_2")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_2")
                .expect("read second task")
                .as_deref(),
            Some("tsk_source_2")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_2")
                .expect("read second trace")
                .as_deref(),
            Some(trace_two)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_2")
                .expect("read second version")
                .as_deref(),
            Some("lh-fauna-two")
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeated_first_event_id_keeps_its_recorded_at_beside_second_row() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-first-repeat-recorded-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let first_recorded = read_recorded_at(&conn, "evt_source_1")
            .expect("read first store time")
            .expect("first store time");
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                r#"["trace_two"]"#,
                "lh-fauna-two",
            ),
        )
        .expect("append second");
        assert_eq!(second, AppendReport::Stored);
        let second_recorded = read_recorded_at(&conn, "evt_source_2")
            .expect("read second store time")
            .expect("second store time");
        let repeat = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append first again");
        assert_eq!(repeat, AppendReport::AlreadyStored);
        let again =
            read_recorded_at(&conn, "evt_source_1").expect("read first store time again");
        assert_eq!(again.as_deref(), Some(first_recorded.as_str()));
        let second_again =
            read_recorded_at(&conn, "evt_source_2").expect("read second store time again");
        assert_eq!(second_again.as_deref(), Some(second_recorded.as_str()));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn both_source_event_bodies_survive_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-two-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let body_two = read_source_event(&conn, "evt_source_2").expect("read second");
        assert_eq!(body_two.as_deref(), Some("body two"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn first_recorded_at_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-recorded-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let recorded = {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let recorded = read_recorded_at(&conn, "evt_source_1")
                .expect("read time")
                .expect("stored time");
            let roundtrip: String = conn
                .query_row(
                    "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
                    [&recorded],
                    |row| row.get(0),
                )
                .expect("roundtrip");
            assert_eq!(roundtrip, recorded);
            recorded
        };
        let conn = open(&path).expect("reopen");
        let again = read_recorded_at(&conn, "evt_source_1").expect("read time again");
        assert_eq!(again.as_deref(), Some(recorded.as_str()));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn first_occurred_at_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-occurred-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_occurred_at(&conn, "evt_source_1").expect("read event time again");
        assert_eq!(again.as_deref(), Some("2020-01-02T03:04:05Z"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn first_session_id_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-session-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_session_id(&conn, "evt_source_1").expect("read session again");
        assert_eq!(again.as_deref(), Some("ses_source_1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn first_task_id_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-task-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_task_id(&conn, "evt_source_1").expect("read task again");
        assert_eq!(again.as_deref(), Some("tsk_source_1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn first_trace_ids_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-trace-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_trace_ids(&conn, "evt_source_1").expect("read trace again");
        assert_eq!(again.as_deref(), Some(TRACE_TEXT));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn first_contract_version_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-contract-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_contract_version(&conn, "evt_source_1").expect("read version again");
        assert_eq!(again.as_deref(), Some(CONTRACT_VERSION));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_recorded_at_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-recorded-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let recorded = {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
            let recorded = read_recorded_at(&conn, "evt_source_2")
                .expect("read second store time")
                .expect("second store time");
            let roundtrip: String = conn
                .query_row(
                    "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
                    [&recorded],
                    |row| row.get(0),
                )
                .expect("roundtrip");
            assert_eq!(roundtrip, recorded);
            recorded
        };
        let conn = open(&path).expect("reopen");
        let again = read_recorded_at(&conn, "evt_source_2").expect("read second store time again");
        assert_eq!(again.as_deref(), Some(recorded.as_str()));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_occurred_at_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-occurred-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_occurred_at(&conn, "evt_source_2").expect("read second event time again");
        assert_eq!(again.as_deref(), Some("2022-03-04T05:06:07Z"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_session_id_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-session-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_session_id(&conn, "evt_source_2").expect("read second session again");
        assert_eq!(again.as_deref(), Some("ses_source_2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_task_id_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-task-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_task_id(&conn, "evt_source_2").expect("read second task again");
        assert_eq!(again.as_deref(), Some("tsk_source_2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_trace_ids_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-trace-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = read_trace_ids(&conn, "evt_source_2").expect("read second trace again");
        assert_eq!(again.as_deref(), Some(r#"["trace_two"]"#));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_contract_version_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-contract-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again =
            read_contract_version(&conn, "evt_source_2").expect("read second version again");
        assert_eq!(again.as_deref(), Some("lh-fauna-two"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_after_reopen_reports_already_stored() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-repeat-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append again");
        assert_eq!(again, AppendReport::AlreadyStored);
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_second_event_after_reopen_reports_already_stored() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-repeat-reopen-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append second again");
        assert_eq!(again, AppendReport::AlreadyStored);
        let still = read_source_event(&conn, "evt_source_2").expect("read second");
        assert_eq!(still.as_deref(), Some("body two"));
        let body = read_source_event(&conn, "evt_source_1").expect("read");
        assert_eq!(body.as_deref(), Some("worker started"));
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))
            .expect("count");
        assert_eq!(count, 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_second_event_after_reopen_keeps_its_first_envelope() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-repeat-reopen-envelope-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let trace_two = r#"["trace_two"]"#;
        let trace_repeat = r#"["trace_repeat"]"#;
        {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    trace_two,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
        }
        let conn = open(&path).expect("reopen");
        let again = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                trace_repeat,
                "lh-fauna-repeat",
            ),
        )
        .expect("append second again");
        assert_eq!(again, AppendReport::AlreadyStored);
        assert_eq!(
            read_occurred_at(&conn, "evt_source_2")
                .expect("read second event time")
                .as_deref(),
            Some("2022-03-04T05:06:07Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_2")
                .expect("read second session")
                .as_deref(),
            Some("ses_source_2")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_2")
                .expect("read second task")
                .as_deref(),
            Some("tsk_source_2")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_2")
                .expect("read second trace")
                .as_deref(),
            Some(trace_two)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_2")
                .expect("read second version")
                .as_deref(),
            Some("lh-fauna-two")
        );
        assert_eq!(
            read_occurred_at(&conn, "evt_source_1")
                .expect("read first event time")
                .as_deref(),
            Some("2020-01-02T03:04:05Z")
        );
        assert_eq!(
            read_session_id(&conn, "evt_source_1")
                .expect("read first session")
                .as_deref(),
            Some("ses_source_1")
        );
        assert_eq!(
            read_task_id(&conn, "evt_source_1")
                .expect("read first task")
                .as_deref(),
            Some("tsk_source_1")
        );
        assert_eq!(
            read_trace_ids(&conn, "evt_source_1")
                .expect("read first trace")
                .as_deref(),
            Some(TRACE_TEXT)
        );
        assert_eq!(
            read_contract_version(&conn, "evt_source_1")
                .expect("read first version")
                .as_deref(),
            Some(CONTRACT_VERSION)
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_second_event_after_reopen_keeps_its_first_recorded_at() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-second-repeat-reopen-recorded-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let (first_recorded, second_recorded) = {
            let conn = open(&path).expect("open");
            let first = append_source_event(
                &conn,
                &test_event(
                    "evt_source_1",
                    "worker started",
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(first, AppendReport::Stored);
            let first_recorded = read_recorded_at(&conn, "evt_source_1")
                .expect("read first store time")
                .expect("first store time");
            let second = append_source_event(
                &conn,
                &test_event(
                    "evt_source_2",
                    "body two",
                    "2022-03-04T05:06:07Z",
                    "ses_source_2",
                    "tsk_source_2",
                    r#"["trace_two"]"#,
                    "lh-fauna-two",
                ),
            )
            .expect("append second");
            assert_eq!(second, AppendReport::Stored);
            let second_recorded = read_recorded_at(&conn, "evt_source_2")
                .expect("read second store time")
                .expect("second store time");
            (first_recorded, second_recorded)
        };
        let conn = open(&path).expect("reopen");
        let again = append_source_event(
            &conn,
            &test_event(
                "evt_source_2",
                "body two again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append second again");
        assert_eq!(again, AppendReport::AlreadyStored);
        assert_eq!(
            read_recorded_at(&conn, "evt_source_2")
                .expect("read second store time again")
                .as_deref(),
            Some(second_recorded.as_str())
        );
        assert_eq!(
            read_recorded_at(&conn, "evt_source_1")
                .expect("read first store time again")
                .as_deref(),
            Some(first_recorded.as_str())
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_does_not_refresh_recorded_at() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-refresh-recorded-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let updated = conn
            .execute(
                "UPDATE source_event SET recorded_at = '2000-01-01T00:00:00Z' WHERE event_id = 'evt_source_1'",
                [],
            )
            .expect("set past store time");
        assert_eq!(updated, 1);
        let again = append_source_event(
            &conn,
            &test_event(
                "evt_source_1",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append again");
        assert_eq!(again, AppendReport::AlreadyStored);
        assert_eq!(
            read_recorded_at(&conn, "evt_source_1")
                .expect("read store time")
                .as_deref(),
            Some("2000-01-01T00:00:00Z")
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_first_kind_scope_and_trust() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-meta-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &NewSourceEvent {
                event_id: "evt_source_1",
                body: "worker started",
                occurred_at: "2020-01-02T03:04:05Z",
                session_id: "ses_source_1",
                task_id: "tsk_source_1",
                trace_ids: TRACE_TEXT,
                contract_version: CONTRACT_VERSION,
                kind: "lh.observation",
                principal_id: "prn_abhishek",
                audience: "light-harness",
                source_trust: SourceTrust::Observed,
            },
        )
        .expect("append");
        assert_eq!(first, AppendReport::Stored);
        let again = append_source_event(
            &conn,
            &NewSourceEvent {
                event_id: "evt_source_1",
                body: "worker started again",
                occurred_at: "2021-06-07T08:09:10Z",
                session_id: "ses_repeat",
                task_id: "tsk_repeat",
                trace_ids: r#"["trace_repeat"]"#,
                contract_version: "lh-fauna-repeat",
                kind: "other.kind",
                principal_id: "prn_other",
                audience: "claude-code",
                source_trust: SourceTrust::Untrusted,
            },
        )
        .expect("append again");
        assert_eq!(again, AppendReport::AlreadyStored);
        let meta = read_event_meta(&conn, "evt_source_1")
            .expect("read meta")
            .expect("meta");
        assert_eq!(meta.kind, "lh.observation");
        assert_eq!(meta.principal_id, "prn_abhishek");
        assert_eq!(meta.audience, "light-harness");
        assert_eq!(meta.source_trust, "observed");
        let _ = std::fs::remove_file(&path);
    }

    use super::{get_intention, intend, IntendReport, IntentionCue, IntentionError, IntentionRecord};

    /// A create request from `prn_abhishek` on `claude-code`, as F-46 uses it.
    fn create_event<'a>(
        event_id: &'a str,
        body: &'a str,
        source_trust: SourceTrust,
    ) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id,
            body,
            occurred_at: "2026-11-09T10:00:00Z",
            session_id: "ses_int",
            task_id: "tsk_int",
            trace_ids: "[]",
            contract_version: CONTRACT_VERSION,
            kind: "intention.create",
            principal_id: "prn_abhishek",
            audience: "claude-code",
            source_trust,
        }
    }

    fn intention_path(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-intention-{name}-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn intend_stores_a_dormant_word_intention() {
        let path = intention_path("create");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_int_1", "run the migration check", SourceTrust::Untrusted),
            &IntentionCue::Words {
                words: &["Deploy", "staging", "deploy"],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_int_1")
            .expect("get")
            .expect("record");
        assert_eq!(
            record,
            IntentionRecord {
                intention_id: "evt_int_1".to_string(),
                principal_id: "prn_abhishek".to_string(),
                audience: "claude-code".to_string(),
                task_scope: None,
                text: "run the migration check".to_string(),
                words: Some("deploy staging".to_string()),
                due_at: None,
                expires_at: None,
                created_trust: "untrusted".to_string(),
                created_occurred_at: "2026-11-09T10:00:00Z".to_string(),
                state: "dormant".to_string(),
                fired_by_event_id: None,
            }
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_intend_changes_nothing() {
        let path = intention_path("repeat");
        let conn = open(&path).expect("open");
        intend(
            &conn,
            &create_event("evt_int_1", "run the migration check", SourceTrust::Untrusted),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("first intend");
        let before = get_intention(&conn, "prn_abhishek", "claude-code", "evt_int_1")
            .expect("get before")
            .expect("record before");
        let again = intend(
            &conn,
            &create_event("evt_int_1", "a different reminder", SourceTrust::Verified),
            &IntentionCue::Words {
                words: &["rollback"],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("repeat intend");
        assert_eq!(again, IntendReport::AlreadyStored);
        let after = get_intention(&conn, "prn_abhishek", "claude-code", "evt_int_1")
            .expect("get after")
            .expect("record after");
        assert_eq!(after, before);
        assert_eq!(
            read_source_event(&conn, "evt_int_1").expect("read body").as_deref(),
            Some("run the migration check")
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn six_words_store_nothing() {
        let path = intention_path("six");
        let conn = open(&path).expect("open");
        let result = intend(
            &conn,
            &create_event("evt_int_6", "too many words", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(result, Err(IntentionError::Invalid(_))));
        assert_eq!(read_source_event(&conn, "evt_int_6").expect("read body"), None);
        assert_eq!(
            get_intention(&conn, "prn_abhishek", "claude-code", "evt_int_6").expect("get"),
            None
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_stores_a_time_intention() {
        let path = intention_path("time");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_int_t", "call the vendor back", SourceTrust::Observed),
            &IntentionCue::DueAt {
                due_at: "2026-11-10T09:00:00Z",
            },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_int_t")
            .expect("get")
            .expect("record");
        assert_eq!(record.due_at.as_deref(), Some("2026-11-10T09:00:00Z"));
        assert_eq!(record.words, None);
        assert_eq!(record.expires_at, None);
        assert_eq!(record.task_scope, None);
        assert_eq!(record.state, "dormant");
        assert_eq!(record.created_trust, "observed");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn other_pair_cannot_read_intention() {
        let path = intention_path("scope");
        let conn = open(&path).expect("open");
        intend(
            &conn,
            &create_event("evt_int_1", "run the migration check", SourceTrust::Untrusted),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("intend");
        assert!(get_intention(&conn, "prn_abhishek", "claude-code", "evt_int_1")
            .expect("own pair")
            .is_some());
        assert_eq!(
            get_intention(&conn, "prn_abhishek", "light-harness", "evt_int_1").expect("other audience"),
            None
        );
        assert_eq!(
            get_intention(&conn, "prn_other", "claude-code", "evt_int_1").expect("other principal"),
            None
        );
        let _ = std::fs::remove_file(&path);
    }

    /// `intend` refused `event_id`: no source event and no intention exist for it.
    fn assert_nothing_stored(conn: &rusqlite::Connection, event_id: &str) {
        assert_eq!(read_source_event(conn, event_id).expect("read body"), None);
        assert_eq!(
            get_intention(conn, "prn_abhishek", "claude-code", event_id).expect("get"),
            None
        );
    }

    #[test]
    fn intend_refuses_another_kind() {
        let path = intention_path("kind");
        let conn = open(&path).expect("open");
        let result = intend(
            &conn,
            &NewSourceEvent {
                kind: "lh.observation",
                ..create_event("evt_kind", "remind me", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid("kind: must be intention.create"))
        ));
        assert_nothing_stored(&conn, "evt_kind");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_checks_body_size() {
        let path = intention_path("body");
        let conn = open(&path).expect("open");
        let cue = IntentionCue::Words {
            words: &["deploy"],
            task_scope: None,
            expires_at: None,
        };
        let too_long = "x".repeat(4097);
        // 2049 two-byte characters: 4098 bytes, but far fewer than 4096 characters.
        let multibyte = "\u{e9}".repeat(2049);
        for (event_id, body) in [
            ("evt_body_0", ""),
            ("evt_body_4097", too_long.as_str()),
            ("evt_body_4098_bytes", multibyte.as_str()),
        ] {
            let result = intend(
                &conn,
                &create_event(event_id, body, SourceTrust::Observed),
                &cue,
            );
            assert!(
                matches!(
                    result,
                    Err(IntentionError::Invalid("body: must be 1 to 4096 bytes"))
                ),
                "{event_id}"
            );
            assert_nothing_stored(&conn, event_id);
        }
        let longest = "x".repeat(4096);
        let report = intend(
            &conn,
            &create_event("evt_body_4096", &longest, SourceTrust::Observed),
            &cue,
        )
        .expect("4096 bytes");
        assert_eq!(report, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_refuses_a_word_with_a_symbol() {
        let path = intention_path("symbol");
        let conn = open(&path).expect("open");
        let result = intend(
            &conn,
            &create_event("evt_symbol", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "stag-ing"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid(
                "words: each word must be 1 to 64 letters or digits"
            ))
        ));
        assert_nothing_stored(&conn, "evt_symbol");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_checks_word_length() {
        let path = intention_path("length");
        let conn = open(&path).expect("open");
        let over = "z".repeat(65);
        let result = intend(
            &conn,
            &create_event("evt_len_65", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &[over.as_str()],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid(
                "words: each word must be 1 to 64 letters or digits"
            ))
        ));
        assert_nothing_stored(&conn, "evt_len_65");
        let exact = "z".repeat(64);
        let report = intend(
            &conn,
            &create_event("evt_len_64", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &[exact.as_str()],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("64 characters");
        assert_eq!(report, IntendReport::Created);
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_len_64")
            .expect("get")
            .expect("record");
        assert_eq!(record.words.as_deref(), Some(exact.as_str()));
        // 64 two-byte letters: 128 bytes, but exactly 64 characters, so it is allowed.
        let accented = "\u{e9}".repeat(64);
        let report = intend(
            &conn,
            &create_event("evt_len_64_accented", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &[accented.as_str()],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("64 accented characters");
        assert_eq!(report, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_refuses_no_words() {
        let path = intention_path("nowords");
        let conn = open(&path).expect("open");
        let none = intend(
            &conn,
            &create_event("evt_words_none", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &[],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            none,
            Err(IntentionError::Invalid("words: give 1 to 5 distinct words"))
        ));
        assert_nothing_stored(&conn, "evt_words_none");
        let empty = intend(
            &conn,
            &create_event("evt_words_empty", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &[""],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            empty,
            Err(IntentionError::Invalid(
                "words: each word must be 1 to 64 letters or digits"
            ))
        ));
        assert_nothing_stored(&conn, "evt_words_empty");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_refuses_an_impossible_time() {
        let path = intention_path("badtime");
        let conn = open(&path).expect("open");
        let due = intend(
            &conn,
            &create_event("evt_due_bad", "remind me", SourceTrust::Observed),
            &IntentionCue::DueAt {
                due_at: "2026-02-30T09:00:00Z",
            },
        );
        assert!(matches!(
            due,
            Err(IntentionError::Invalid(
                "due_at: must be a UTC time like 2026-11-10T09:00:00Z"
            ))
        ));
        assert_nothing_stored(&conn, "evt_due_bad");
        let expiry = intend(
            &conn,
            &create_event("evt_expiry_bad", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: None,
                expires_at: Some("2026-11-10 09:00:00Z"),
            },
        );
        assert!(matches!(
            expiry,
            Err(IntentionError::Invalid(
                "expires_at: must be a UTC time like 2026-11-10T09:00:00Z"
            ))
        ));
        assert_nothing_stored(&conn, "evt_expiry_bad");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_stores_expires_at() {
        let path = intention_path("expiry");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_expiry", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: None,
                expires_at: Some("2026-11-17T09:00:00Z"),
            },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_expiry")
            .expect("get")
            .expect("record");
        assert_eq!(record.expires_at.as_deref(), Some("2026-11-17T09:00:00Z"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_stores_task_scope() {
        let path = intention_path("taskscope");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_task", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: Some("tsk_deploy"),
                expires_at: None,
            },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_task")
            .expect("get")
            .expect("record");
        assert_eq!(record.task_scope.as_deref(), Some("tsk_deploy"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn common_focal_word_stores_nothing() {
        let path = intention_path("common");
        let conn = open(&path).expect("open");
        let result = intend(
            &conn,
            &create_event("evt_common", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "The"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(result, Err(IntentionError::CommonWord("the"))));
        assert_nothing_stored(&conn, "evt_common");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn common_word_list_is_the_snowball_list() {
        use super::COMMON_WORDS;
        assert_eq!(COMMON_WORDS.len(), 124);
        assert_eq!(COMMON_WORDS.first(), Some(&"i"));
        assert_eq!(COMMON_WORDS.last(), Some(&"very"));
        let mut seen = std::collections::HashSet::new();
        for word in COMMON_WORDS {
            assert!(!word.is_empty(), "empty entry");
            assert!(
                word.chars().all(|c| c.is_ascii_lowercase()),
                "not lowercase letters: {word}"
            );
            assert!(seen.insert(*word), "duplicate entry: {word}");
        }
    }

    #[test]
    fn task_scope_must_be_1_to_256_bytes() {
        let path = intention_path("scopelen");
        let conn = open(&path).expect("open");
        let too_long = "t".repeat(257);
        for (event_id, scope) in [("evt_scope_0", ""), ("evt_scope_257", too_long.as_str())] {
            let result = intend(
                &conn,
                &create_event(event_id, "remind me", SourceTrust::Observed),
                &IntentionCue::Words {
                    words: &["deploy"],
                    task_scope: Some(scope),
                    expires_at: None,
                },
            );
            assert!(
                matches!(
                    result,
                    Err(IntentionError::Invalid(
                        "task_scope: must be 1 to 256 bytes"
                    ))
                ),
                "{event_id}"
            );
            assert_nothing_stored(&conn, event_id);
        }
        let longest = "t".repeat(256);
        let report = intend(
            &conn,
            &create_event("evt_scope_256", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: Some(longest.as_str()),
                expires_at: None,
            },
        )
        .expect("256 bytes");
        assert_eq!(report, IntendReport::Created);
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_scope_256")
            .expect("get")
            .expect("record");
        assert_eq!(record.task_scope.as_deref(), Some(longest.as_str()));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn another_pairs_event_id_is_refused() {
        let path = intention_path("otherpair");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                audience: "light-harness",
                ..create_event("evt_x", "check the logs", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let second = intend(
            &conn,
            &create_event("evt_x", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["rollback"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            second,
            Err(IntentionError::Invalid("event_id: already used"))
        ));
        assert_eq!(
            get_intention(&conn, "prn_abhishek", "claude-code", "evt_x").expect("get caller"),
            None
        );
        let kept = get_intention(&conn, "prn_other", "light-harness", "evt_x")
            .expect("get owner")
            .expect("owner record");
        assert_eq!(kept.words.as_deref(), Some("deploy"));
        assert_eq!(kept.text, "check the logs");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn event_id_of_another_kind_is_refused() {
        let path = intention_path("otherkind");
        let conn = open(&path).expect("open");
        let stored = append_source_event(
            &conn,
            &NewSourceEvent {
                kind: "lh.observation",
                ..create_event("evt_y", "saw the deploy", SourceTrust::Observed)
            },
        )
        .expect("append");
        assert_eq!(stored, AppendReport::Stored);
        let result = intend(
            &conn,
            &create_event("evt_y", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid("event_id: already used"))
        ));
        assert_eq!(
            get_intention(&conn, "prn_abhishek", "claude-code", "evt_y").expect("get"),
            None
        );
        let meta = read_event_meta(&conn, "evt_y")
            .expect("read meta")
            .expect("meta");
        assert_eq!(meta.kind, "lh.observation");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn append_refuses_reserved_kind() {
        use super::AppendError;
        let path = intention_path("reserved");
        let conn = open(&path).expect("open");
        let result = append_source_event(
            &conn,
            &create_event("evt_raw", "raw create", SourceTrust::Observed),
        );
        assert!(matches!(
            result,
            Err(AppendError::Invalid(
                "kind: the intention. prefix is reserved for intention calls"
            ))
        ));
        assert_eq!(read_source_event(&conn, "evt_raw").expect("read body"), None);
        let report = intend(
            &conn,
            &create_event("evt_raw", "raw create", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: None,
                expires_at: None,
            },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn sixth_distinct_word_stops_the_check() {
        let path = intention_path("sixth");
        let conn = open(&path).expect("open");
        let result = intend(
            &conn,
            &create_event("evt_sixth", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "stag-ing"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid("words: give 1 to 5 distinct words"))
        ));
        assert_nothing_stored(&conn, "evt_sixth");
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. Reads `outcome`, `reason`, and `existing_intention_id` for
    /// `event_id`, or `None` when no outcome row exists.
    fn read_outcome(
        conn: &rusqlite::Connection,
        event_id: &str,
    ) -> Option<(String, Option<String>, Option<String>)> {
        use rusqlite::OptionalExtension;
        conn.query_row(
            "SELECT outcome, reason, existing_intention_id
             FROM intention_outcome WHERE event_id = ?1",
            (event_id,),
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .expect("read outcome")
    }

    /// Not a test. A words cue with no `task_scope` and no `expires_at`.
    fn word_cue<'a>(words: &'a [&'a str]) -> IntentionCue<'a> {
        IntentionCue::Words {
            words,
            task_scope: None,
            expires_at: None,
        }
    }

    /// Not a test. Gives `prn_abhishek` on `claude-code` 200 active intentions
    /// `evt_cap_0` to `evt_cap_199`, each with body `check the queue` and the
    /// one word `w0` to `w199`.
    fn fill_to_cap(conn: &rusqlite::Connection) {
        for n in 0..200 {
            let event_id = format!("evt_cap_{n}");
            let word = format!("w{n}");
            let words = [word.as_str()];
            let report = intend(
                conn,
                &create_event(&event_id, "check the queue", SourceTrust::Observed),
                &word_cue(&words),
            )
            .expect("fill to cap");
            assert_eq!(report, IntendReport::Created);
        }
    }

    #[test]
    fn accepted_create_records_its_outcome() {
        let path = intention_path("outcome-ok");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_ok", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        assert_eq!(
            read_outcome(&conn, "evt_ok"),
            Some(("accepted".to_string(), None, None))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn duplicate_create_is_refused_and_stored() {
        use super::IntentionRefusal;
        let path = intention_path("duplicate");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_dup_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let second = intend(
            &conn,
            &create_event(
                "evt_dup_b",
                "  Run the Migration check ",
                SourceTrust::Untrusted,
            ),
            &word_cue(&["Staging", "deploy"]),
        )
        .expect("second intend");
        assert_eq!(
            second,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_dup_a".to_string()
            })
        );
        assert_eq!(
            read_source_event(&conn, "evt_dup_b").expect("read body").as_deref(),
            Some("  Run the Migration check ")
        );
        let words: String = conn
            .query_row(
                "SELECT words FROM intention_spec WHERE event_id = 'evt_dup_b'",
                (),
                |row| row.get(0),
            )
            .expect("read spec words");
        assert_eq!(words, "staging deploy");
        assert_eq!(
            get_intention(&conn, "prn_abhishek", "claude-code", "evt_dup_b").expect("get"),
            None
        );
        assert_eq!(
            read_outcome(&conn, "evt_dup_b"),
            Some((
                "refused".to_string(),
                Some("duplicate".to_string()),
                Some("evt_dup_a".to_string())
            ))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn near_duplicates_are_created() {
        let path = intention_path("near");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_near_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let other_scope = intend(
            &conn,
            &create_event(
                "evt_near_scope",
                "run the migration check",
                SourceTrust::Observed,
            ),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: Some("tsk_deploy"),
                expires_at: None,
            },
        )
        .expect("other scope");
        assert_eq!(other_scope, IntendReport::Created);
        let other_text = intend(
            &conn,
            &create_event("evt_near_text", "check the logs", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("other text");
        assert_eq!(other_text, IntendReport::Created);
        let other_words = intend(
            &conn,
            &create_event(
                "evt_near_words",
                "run the migration check",
                SourceTrust::Observed,
            ),
            &word_cue(&["deploy"]),
        )
        .expect("other words");
        assert_eq!(other_words, IntendReport::Created);
        let other_pair = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                audience: "light-harness",
                ..create_event(
                    "evt_near_pair",
                    "run the migration check",
                    SourceTrust::Observed,
                )
            },
            &word_cue(&["deploy", "staging"]),
        )
        .expect("other pair");
        assert_eq!(other_pair, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn duplicate_time_intention_is_refused() {
        use super::IntentionRefusal;
        let path = intention_path("duplicate-time");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_time_a", "call the vendor back", SourceTrust::Observed),
            &IntentionCue::DueAt {
                due_at: "2026-11-10T09:00:00Z",
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let same = intend(
            &conn,
            &create_event("evt_time_b", "call the vendor back", SourceTrust::Observed),
            &IntentionCue::DueAt {
                due_at: "2026-11-10T09:00:00Z",
            },
        )
        .expect("same time");
        assert_eq!(
            same,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_time_a".to_string()
            })
        );
        let later = intend(
            &conn,
            &create_event("evt_time_c", "call the vendor back", SourceTrust::Observed),
            &IntentionCue::DueAt {
                due_at: "2026-11-11T09:00:00Z",
            },
        )
        .expect("later time");
        assert_eq!(later, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn create_over_the_cap_is_refused_and_stored() {
        use super::IntentionRefusal;
        let path = intention_path("cap");
        let conn = open(&path).expect("open");
        fill_to_cap(&conn);
        let over = intend(
            &conn,
            &create_event("evt_cap_over", "check the queue", SourceTrust::Observed),
            &word_cue(&["overflow"]),
        )
        .expect("over the cap");
        assert_eq!(over, IntendReport::Refused(IntentionRefusal::OverCap));
        assert_eq!(
            read_source_event(&conn, "evt_cap_over").expect("read body").as_deref(),
            Some("check the queue")
        );
        assert_eq!(
            get_intention(&conn, "prn_abhishek", "claude-code", "evt_cap_over").expect("get"),
            None
        );
        assert_eq!(
            read_outcome(&conn, "evt_cap_over"),
            Some(("refused".to_string(), Some("over_cap".to_string()), None))
        );
        let other = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                audience: "light-harness",
                ..create_event("evt_cap_other", "check the queue", SourceTrust::Observed)
            },
            &word_cue(&["overflow"]),
        )
        .expect("other pair");
        assert_eq!(other, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn duplicate_is_named_before_the_cap() {
        use super::IntentionRefusal;
        let path = intention_path("duplicate-before-cap");
        let conn = open(&path).expect("open");
        fill_to_cap(&conn);
        let again = intend(
            &conn,
            &create_event("evt_cap_again", "check the queue", SourceTrust::Observed),
            &word_cue(&["w0"]),
        )
        .expect("duplicate at the cap");
        assert_eq!(
            again,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_cap_0".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_of_refused_create_returns_its_refusal() {
        use super::IntentionRefusal;
        let path = intention_path("repeat-refused");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_rep_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let refused = intend(
            &conn,
            &create_event("evt_rep_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("refused intend");
        let expected = IntendReport::Refused(IntentionRefusal::Duplicate {
            existing: "evt_rep_a".to_string(),
        });
        assert_eq!(refused, expected);
        let again = intend(
            &conn,
            &create_event("evt_rep_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["rollback"]),
        )
        .expect("repeat intend");
        assert_eq!(again, expected);
        assert_eq!(
            get_intention(&conn, "prn_abhishek", "claude-code", "evt_rep_b").expect("get"),
            None
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn contraction_piece_stores_nothing() {
        let path = intention_path("piece");
        let conn = open(&path).expect("open");
        let result = intend(
            &conn,
            &create_event("evt_piece", "remind me", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "S"],
                task_scope: None,
                expires_at: None,
            },
        );
        assert!(matches!(result, Err(IntentionError::CommonWord("s"))));
        assert_nothing_stored(&conn, "evt_piece");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn contraction_pieces_are_fauna_list() {
        use super::{COMMON_WORDS, CONTRACTION_PIECES};
        assert_eq!(CONTRACTION_PIECES.len(), 25);
        assert_eq!(CONTRACTION_PIECES.first(), Some(&"m"));
        assert_eq!(CONTRACTION_PIECES.last(), Some(&"let"));
        let mut seen = std::collections::HashSet::new();
        for word in CONTRACTION_PIECES {
            assert!(!word.is_empty(), "empty entry");
            assert!(
                word.chars().all(|c| c.is_ascii_lowercase()),
                "not lowercase letters: {word}"
            );
            assert!(seen.insert(*word), "duplicate entry: {word}");
            assert!(
                !COMMON_WORDS.contains(word),
                "already in COMMON_WORDS: {word}"
            );
        }
    }

    #[test]
    fn every_snowball_contraction_splits_into_listed_words() {
        use super::{COMMON_WORDS, CONTRACTION_PIECES};
        const CONTRACTIONS: &str = "i'm you're he's she's it's we're they're i've you've we've \
            they've i'd you'd he'd she'd we'd they'd i'll you'll he'll she'll we'll they'll \
            isn't aren't wasn't weren't hasn't haven't hadn't doesn't don't didn't won't \
            wouldn't shan't shouldn't can't couldn't mustn't let's that's who's what's here's \
            there's when's where's why's how's";
        let contractions: Vec<&str> = CONTRACTIONS.split_whitespace().collect();
        assert_eq!(contractions.len(), 50);
        for contraction in contractions {
            for piece in contraction.split(|c: char| !c.is_alphanumeric()) {
                if piece.is_empty() {
                    continue;
                }
                assert!(
                    COMMON_WORDS.contains(&piece) || CONTRACTION_PIECES.contains(&piece),
                    "piece {piece} of {contraction} is on neither list"
                );
            }
        }
    }

    /// Not a test. Sets `intention_id`'s state directly, because no call can
    /// fire, acknowledge, or cancel yet (F-47, F-49). A `fired` row also gets
    /// `fired_by_event_id` `evt_trigger`, as a real fire records one.
    fn set_state(conn: &rusqlite::Connection, intention_id: &str, state: &str) {
        let fired_by = (state == "fired").then_some("evt_trigger");
        let changed = conn
            .execute(
                "UPDATE intention SET state = ?1, fired_by_event_id = ?2
                 WHERE intention_id = ?3",
                (state, fired_by, intention_id),
            )
            .expect("set state");
        assert_eq!(changed, 1, "no intention {intention_id}");
    }

    #[test]
    fn duplicate_needs_the_same_principal_and_audience() {
        let path = intention_path("dup-half-pair");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_half_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let other_audience = intend(
            &conn,
            &NewSourceEvent {
                audience: "light-harness",
                ..create_event(
                    "evt_half_audience",
                    "run the migration check",
                    SourceTrust::Observed,
                )
            },
            &word_cue(&["deploy", "staging"]),
        )
        .expect("other audience");
        assert_eq!(other_audience, IntendReport::Created);
        let other_principal = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                ..create_event(
                    "evt_half_principal",
                    "run the migration check",
                    SourceTrust::Observed,
                )
            },
            &word_cue(&["deploy", "staging"]),
        )
        .expect("other principal");
        assert_eq!(other_principal, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn cap_counts_only_the_same_principal_and_audience() {
        let path = intention_path("cap-half-pair");
        let conn = open(&path).expect("open");
        fill_to_cap(&conn);
        let other_audience = intend(
            &conn,
            &NewSourceEvent {
                audience: "light-harness",
                ..create_event("evt_cap_audience", "check the queue", SourceTrust::Observed)
            },
            &word_cue(&["overflow"]),
        )
        .expect("other audience");
        assert_eq!(other_audience, IntendReport::Created);
        let other_principal = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                ..create_event("evt_cap_principal", "check the queue", SourceTrust::Observed)
            },
            &word_cue(&["overflow"]),
        )
        .expect("other principal");
        assert_eq!(other_principal, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn another_pair_cannot_replay_a_refused_create() {
        use super::IntentionRefusal;
        let path = intention_path("replay-refused-other");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_rr_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let refused = intend(
            &conn,
            &create_event("evt_rr_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("refused intend");
        assert_eq!(
            refused,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_rr_a".to_string()
            })
        );
        let replay = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                audience: "light-harness",
                ..create_event("evt_rr_b", "run the migration check", SourceTrust::Observed)
            },
            &word_cue(&["deploy", "staging"]),
        );
        assert!(matches!(
            replay,
            Err(IntentionError::Invalid("event_id: already used"))
        ));
        assert_eq!(
            read_outcome(&conn, "evt_rr_b"),
            Some((
                "refused".to_string(),
                Some("duplicate".to_string()),
                Some("evt_rr_a".to_string())
            ))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fired_intention_blocks_a_duplicate() {
        use super::IntentionRefusal;
        let path = intention_path("dup-fired");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_fired_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        set_state(&conn, "evt_fired_a", "fired");
        let again = intend(
            &conn,
            &create_event("evt_fired_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("second intend");
        assert_eq!(
            again,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_fired_a".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn cap_counts_fired_but_not_acked_or_cancelled() {
        use super::IntentionRefusal;
        let path = intention_path("cap-states");
        let conn = open(&path).expect("open");
        fill_to_cap(&conn);
        set_state(&conn, "evt_cap_0", "fired");
        let over = intend(
            &conn,
            &create_event("evt_cap_over", "check the queue", SourceTrust::Observed),
            &word_cue(&["overflow"]),
        )
        .expect("over the cap");
        assert_eq!(over, IntendReport::Refused(IntentionRefusal::OverCap));
        set_state(&conn, "evt_cap_1", "acked");
        let after_ack = intend(
            &conn,
            &create_event("evt_cap_after_ack", "check the queue", SourceTrust::Observed),
            &word_cue(&["spare"]),
        )
        .expect("after ack");
        assert_eq!(after_ack, IntendReport::Created);
        set_state(&conn, "evt_cap_2", "cancelled");
        let after_cancel = intend(
            &conn,
            &create_event("evt_cap_after_cancel", "check the queue", SourceTrust::Observed),
            &word_cue(&["extra"]),
        )
        .expect("after cancel");
        assert_eq!(after_cancel, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn expires_at_is_not_compared() {
        use super::IntentionRefusal;
        let path = intention_path("dup-expiry");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_exp_a", "run the migration check", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-12-01T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let expected = IntendReport::Refused(IntentionRefusal::Duplicate {
            existing: "evt_exp_a".to_string(),
        });
        let later_expiry = intend(
            &conn,
            &create_event("evt_exp_b", "run the migration check", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-12-31T00:00:00Z"),
            },
        )
        .expect("later expiry");
        assert_eq!(later_expiry, expected);
        let no_expiry = intend(
            &conn,
            &create_event("evt_exp_c", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("no expiry");
        assert_eq!(no_expiry, expected);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn stored_side_is_normalised_too() {
        use super::IntentionRefusal;
        let path = intention_path("dup-stored-side");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event(
                "evt_norm_a",
                "  Run the Migration check ",
                SourceTrust::Observed,
            ),
            &word_cue(&["Staging", "deploy"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let second = intend(
            &conn,
            &create_event("evt_norm_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("second intend");
        assert_eq!(
            second,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_norm_a".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn expired_reminder_does_not_block_its_renewal() {
        let path = intention_path("renew-expired");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_renew_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let renewal = intend(
            &conn,
            &create_event("evt_renew_b", "run the migration check", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-20T00:00:00Z"),
            },
        )
        .expect("renewal");
        assert_eq!(renewal, IntendReport::Created);
        assert_eq!(
            read_outcome(&conn, "evt_renew_b"),
            Some(("accepted".to_string(), None, None))
        );
        let old = get_intention(&conn, "prn_abhishek", "claude-code", "evt_renew_a")
            .expect("get")
            .expect("old record");
        assert_eq!(old.state, "dormant");
        assert_eq!(old.expires_at.as_deref(), Some("2026-11-05T00:00:00Z"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn reminder_expiring_at_the_request_time_does_not_block() {
        let path = intention_path("renew-boundary");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_edge_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-09T10:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let renewal = intend(
            &conn,
            &create_event("evt_edge_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("renewal");
        assert_eq!(renewal, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn unexpired_reminder_still_blocks() {
        use super::IntentionRefusal;
        let path = intention_path("renew-unexpired");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_live_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-09T10:00:01Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let again = intend(
            &conn,
            &create_event("evt_live_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("second intend");
        assert_eq!(
            again,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_live_a".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn expired_reminder_still_counts_toward_the_cap() {
        use super::IntentionRefusal;
        let path = intention_path("cap-expired");
        let conn = open(&path).expect("open");
        for n in 0..200 {
            let event_id = format!("evt_old_{n}");
            let word = format!("w{n}");
            let words = [word.as_str()];
            let report = intend(
                &conn,
                &NewSourceEvent {
                    occurred_at: "2026-11-01T10:00:00Z",
                    ..create_event(&event_id, "check the queue", SourceTrust::Observed)
                },
                &IntentionCue::Words {
                    words: &words,
                    task_scope: None,
                    expires_at: Some("2026-11-05T00:00:00Z"),
                },
            )
            .expect("fill with expired");
            assert_eq!(report, IntendReport::Created);
        }
        let renewal = intend(
            &conn,
            &create_event("evt_cap_renew", "check the queue", SourceTrust::Observed),
            &word_cue(&["w0"]),
        )
        .expect("renewal at the cap");
        assert_eq!(renewal, IntendReport::Refused(IntentionRefusal::OverCap));
        assert_eq!(
            read_outcome(&conn, "evt_cap_renew"),
            Some(("refused".to_string(), Some("over_cap".to_string()), None))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn request_time_in_another_form_skips_nothing() {
        use super::IntentionRefusal;
        let path = intention_path("renew-other-form");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_form_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let again = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-09T10:00:00+00:00",
                ..create_event("evt_form_b", "run the migration check", SourceTrust::Observed)
            },
            &word_cue(&["deploy", "staging"]),
        )
        .expect("second intend");
        assert_eq!(
            again,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_form_a".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fired_reminder_past_its_expiry_still_blocks() {
        use super::IntentionRefusal;
        let path = intention_path("renew-fired");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_fx_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        set_state(&conn, "evt_fx_a", "fired");
        let again = intend(
            &conn,
            &create_event("evt_fx_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("second intend");
        assert_eq!(
            again,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_fx_a".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn live_renewal_blocks_a_second_renewal() {
        use super::IntentionRefusal;
        let path = intention_path("renew-chain");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_chain_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let renewal = intend(
            &conn,
            &create_event("evt_chain_b", "run the migration check", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-20T00:00:00Z"),
            },
        )
        .expect("renewal");
        assert_eq!(renewal, IntendReport::Created);
        let third = intend(
            &conn,
            &create_event("evt_chain_c", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("third intend");
        assert_eq!(
            third,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_chain_b".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn request_time_one_character_off_the_form_skips_nothing() {
        use super::IntentionRefusal;
        let path = intention_path("renew-near-form");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_near_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        for (event_id, occurred_at) in [
            ("evt_near_space", "2026-11-09 10:00:00Z"),
            ("evt_near_lower", "2026-11-09T10:00:00z"),
            ("evt_near_trail", "2026-11-09T10:00:00Z "),
        ] {
            let again = intend(
                &conn,
                &NewSourceEvent {
                    occurred_at,
                    ..create_event(event_id, "run the migration check", SourceTrust::Observed)
                },
                &word_cue(&["deploy", "staging"]),
            )
            .expect("second intend");
            assert_eq!(
                again,
                IntendReport::Refused(IntentionRefusal::Duplicate {
                    existing: "evt_near_a".to_string()
                }),
                "occurred_at {occurred_at:?} must skip nothing"
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn duplicate_names_the_lowest_of_two_live_matches() {
        use super::IntentionRefusal;
        let path = intention_path("renew-lowest");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_low_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let renewal = intend(
            &conn,
            &create_event("evt_low_b", "run the migration check", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-20T00:00:00Z"),
            },
        )
        .expect("renewal");
        assert_eq!(renewal, IntendReport::Created);
        // Dated before the old expiry, so neither row has expired for this
        // request: both match, and the lower id is the one named.
        let early = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-03T10:00:00Z",
                ..create_event("evt_low_c", "run the migration check", SourceTrust::Observed)
            },
            &word_cue(&["deploy", "staging"]),
        )
        .expect("early intend");
        assert_eq!(
            early,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_low_a".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn duplicate_names_the_lowest_id_even_when_a_higher_one_was_stored_first() {
        use super::IntentionRefusal;
        let path = intention_path("renew-lowest-reversed");
        let conn = open(&path).expect("open");
        // The higher id goes in first, so row order and id order disagree.
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_rev_z", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let renewal = intend(
            &conn,
            &create_event("evt_rev_a", "run the migration check", SourceTrust::Observed),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-20T00:00:00Z"),
            },
        )
        .expect("renewal");
        assert_eq!(renewal, IntendReport::Created);
        // Dated before the old expiry, so both rows match. `evt_rev_a` was
        // stored second but has the lower id, and it is the one named.
        let early = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-03T10:00:00Z",
                ..create_event("evt_rev_c", "run the migration check", SourceTrust::Observed)
            },
            &word_cue(&["deploy", "staging"]),
        )
        .expect("early intend");
        assert_eq!(
            early,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_rev_a".to_string()
            })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn request_time_in_the_form_but_not_a_real_date_skips_nothing() {
        use super::IntentionRefusal;
        let path = intention_path("renew-not-a-date");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T10:00:00Z",
                ..create_event("evt_nd_a", "run the migration check", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-05T00:00:00Z"),
            },
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        // Each time has the exact shape `YYYY-MM-DDTHH:MM:SSZ` and is after the
        // old expiry, but SQLite turns it into a different date, so it is not
        // trusted and the old reminder still blocks.
        for (event_id, occurred_at) in [
            ("evt_nd_day", "2026-11-31T10:00:00Z"),
            ("evt_nd_feb", "2027-02-30T10:00:00Z"),
            ("evt_nd_month", "2026-13-01T10:00:00Z"),
        ] {
            let again = intend(
                &conn,
                &NewSourceEvent {
                    occurred_at,
                    ..create_event(event_id, "run the migration check", SourceTrust::Observed)
                },
                &word_cue(&["deploy", "staging"]),
            )
            .expect("second intend");
            assert_eq!(
                again,
                IntendReport::Refused(IntentionRefusal::Duplicate {
                    existing: "evt_nd_a".to_string()
                }),
                "occurred_at {occurred_at:?} must skip nothing"
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_keeps_its_seq_and_append_order() {
        use super::read_event_seq;
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-seq-order-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        let first = append_source_event(
            &conn,
            &test_event(
                "evt_seq_a",
                "worker started",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append a");
        assert_eq!(first, AppendReport::Stored);
        let seq_a = read_event_seq(&conn, "evt_seq_a")
            .expect("read seq a")
            .expect("seq a stored");
        let second = append_source_event(
            &conn,
            &test_event(
                "evt_seq_b",
                "body two",
                "2022-03-04T05:06:07Z",
                "ses_source_2",
                "tsk_source_2",
                r#"["trace_two"]"#,
                "lh-fauna-two",
            ),
        )
        .expect("append b");
        assert_eq!(second, AppendReport::Stored);
        let again = append_source_event(
            &conn,
            &test_event(
                "evt_seq_a",
                "worker started again",
                "2021-06-07T08:09:10Z",
                "ses_repeat",
                "tsk_repeat",
                r#"["trace_repeat"]"#,
                "lh-fauna-repeat",
            ),
        )
        .expect("append a again");
        assert_eq!(again, AppendReport::AlreadyStored);
        let seq_b = read_event_seq(&conn, "evt_seq_b")
            .expect("read seq b")
            .expect("seq b stored");
        assert_eq!(
            read_event_seq(&conn, "evt_seq_a").expect("read seq a again"),
            Some(seq_a)
        );
        assert!(seq_a < seq_b, "seq_a {seq_a} must be less than seq_b {seq_b}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn deleted_last_seq_is_not_reused() {
        use super::read_event_seq;
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-seq-reuse-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        for (event_id, body) in [("evt_seq_a", "worker started"), ("evt_seq_b", "body two")] {
            let report = append_source_event(
                &conn,
                &test_event(
                    event_id,
                    body,
                    "2020-01-02T03:04:05Z",
                    "ses_source_1",
                    "tsk_source_1",
                    TRACE_TEXT,
                    CONTRACT_VERSION,
                ),
            )
            .expect("append");
            assert_eq!(report, AppendReport::Stored);
        }
        let seq_b = read_event_seq(&conn, "evt_seq_b")
            .expect("read seq b")
            .expect("seq b stored");
        let deleted = conn
            .execute("DELETE FROM source_event WHERE event_id = 'evt_seq_b'", [])
            .expect("delete the last row");
        assert_eq!(deleted, 1);
        let third = append_source_event(
            &conn,
            &test_event(
                "evt_seq_c",
                "body three",
                "2020-01-02T03:04:05Z",
                "ses_source_1",
                "tsk_source_1",
                TRACE_TEXT,
                CONTRACT_VERSION,
            ),
        )
        .expect("append c");
        assert_eq!(third, AppendReport::Stored);
        let seq_c = read_event_seq(&conn, "evt_seq_c")
            .expect("read seq c")
            .expect("seq c stored");
        assert!(
            seq_c > seq_b,
            "seq_c {seq_c} must be greater than the deleted seq_b {seq_b}"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn same_principal_other_audience_cannot_replay_a_refused_create() {
        use super::IntentionRefusal;
        let path = intention_path("replay-refused-audience");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_ra_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let refused = intend(
            &conn,
            &create_event("evt_ra_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("refused intend");
        assert_eq!(
            refused,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_ra_a".to_string()
            })
        );
        let replay = intend(
            &conn,
            &NewSourceEvent {
                audience: "light-harness",
                ..create_event("evt_ra_b", "run the migration check", SourceTrust::Observed)
            },
            &word_cue(&["deploy", "staging"]),
        );
        assert!(matches!(
            replay,
            Err(IntentionError::Invalid("event_id: already used"))
        ));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn same_audience_other_principal_cannot_replay_a_refused_create() {
        use super::IntentionRefusal;
        let path = intention_path("replay-refused-principal");
        let conn = open(&path).expect("open");
        let first = intend(
            &conn,
            &create_event("evt_rp_a", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("first intend");
        assert_eq!(first, IntendReport::Created);
        let refused = intend(
            &conn,
            &create_event("evt_rp_b", "run the migration check", SourceTrust::Observed),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("refused intend");
        assert_eq!(
            refused,
            IntendReport::Refused(IntentionRefusal::Duplicate {
                existing: "evt_rp_a".to_string()
            })
        );
        let replay = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                ..create_event("evt_rp_b", "run the migration check", SourceTrust::Observed)
            },
            &word_cue(&["deploy", "staging"]),
        );
        assert!(matches!(
            replay,
            Err(IntentionError::Invalid("event_id: already used"))
        ));
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. A consumer event of `prn_abhishek` on `claude-code`, the
    /// pair `create_event` uses, on task `tsk_int` at `2026-11-10T10:00:00Z`,
    /// observed.
    fn cue_event<'a>(event_id: &'a str, body: &'a str) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id,
            body,
            occurred_at: "2026-11-10T10:00:00Z",
            session_id: "ses_int",
            task_id: "tsk_int",
            trace_ids: "[]",
            contract_version: CONTRACT_VERSION,
            kind: "lh.observation",
            principal_id: "prn_abhishek",
            audience: "claude-code",
            source_trust: SourceTrust::Observed,
        }
    }

    /// Not a test. Appends `event` and checks that this call stored it.
    fn append_new(conn: &rusqlite::Connection, event: &NewSourceEvent<'_>) {
        let report = append_source_event(conn, event).expect("append");
        assert_eq!(report, AppendReport::Stored);
    }

    /// Not a test. Creates a word intention of `prn_abhishek` on `claude-code`
    /// and checks that it was created.
    fn create_words(
        conn: &rusqlite::Connection,
        event_id: &str,
        body: &str,
        cue: &IntentionCue<'_>,
    ) {
        let report = intend(conn, &create_event(event_id, body, SourceTrust::Observed), cue)
            .expect("intend");
        assert_eq!(report, IntendReport::Created);
    }

    /// Not a test. The state and `fired_by_event_id` of an intention of
    /// `prn_abhishek` on `claude-code`.
    fn fire_state(conn: &rusqlite::Connection, intention_id: &str) -> (String, Option<String>) {
        let record = get_intention(conn, "prn_abhishek", "claude-code", intention_id)
            .expect("get")
            .expect("record");
        (record.state, record.fired_by_event_id)
    }

    /// Not a test. `("dormant", None)`.
    fn dormant() -> (String, Option<String>) {
        ("dormant".to_string(), None)
    }

    /// Not a test. `("fired", Some(event_id))`.
    fn fired_by(event_id: &str) -> (String, Option<String>) {
        ("fired".to_string(), Some(event_id.to_string()))
    }

    #[test]
    fn later_event_with_every_word_fires_once() {
        let path = intention_path("cue-fires-once");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_cue_1", "check the migration", &word_cue(&["deploy", "staging"]));
        assert_eq!(fire_state(&conn, "evt_cue_1"), dormant());
        append_new(
            &conn,
            &NewSourceEvent {
                source_trust: SourceTrust::Untrusted,
                ..cue_event("evt_cue_e1", "Deploying? No: DEPLOY to Staging, now.")
            },
        );
        assert_eq!(fire_state(&conn, "evt_cue_1"), fired_by("evt_cue_e1"));
        let trigger = read_event_meta(&conn, "evt_cue_e1")
            .expect("meta")
            .expect("trigger stored");
        assert_eq!(trigger.source_trust, "untrusted");
        append_new(&conn, &cue_event("evt_cue_e2", "deploy staging again"));
        assert_eq!(fire_state(&conn, "evt_cue_1"), fired_by("evt_cue_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn event_missing_a_word_does_not_fire() {
        let path = intention_path("cue-all-words");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_all_1", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_all_e1", "deploy to production"));
        append_new(&conn, &cue_event("evt_all_e2", "deployment of staging"));
        assert_eq!(fire_state(&conn, "evt_all_1"), dormant());
        append_new(&conn, &cue_event("evt_all_e3", "staging, then deploy"));
        assert_eq!(fire_state(&conn, "evt_all_1"), fired_by("evt_all_e3"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn other_audience_event_does_not_fire() {
        let path = intention_path("cue-other-audience");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_aud_1", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(
            &conn,
            &NewSourceEvent {
                audience: "light-harness",
                ..cue_event("evt_aud_e1", "deploy staging")
            },
        );
        assert_eq!(fire_state(&conn, "evt_aud_1"), dormant());
        append_new(&conn, &cue_event("evt_aud_e2", "deploy staging"));
        assert_eq!(fire_state(&conn, "evt_aud_1"), fired_by("evt_aud_e2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn other_principal_event_does_not_fire() {
        let path = intention_path("cue-other-principal");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_prn_1", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                ..cue_event("evt_prn_e1", "deploy staging")
            },
        );
        assert_eq!(fire_state(&conn, "evt_prn_1"), dormant());
        append_new(&conn, &cue_event("evt_prn_e2", "deploy staging"));
        assert_eq!(fire_state(&conn, "evt_prn_1"), fired_by("evt_prn_e2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn scoped_intention_fires_only_on_its_task() {
        let path = intention_path("cue-task");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_task_1",
            "run the migration check",
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: Some("tsk_deploy"),
                expires_at: None,
            },
        );
        append_new(&conn, &cue_event("evt_task_e1", "deploy staging"));
        assert_eq!(fire_state(&conn, "evt_task_1"), dormant());
        append_new(
            &conn,
            &NewSourceEvent {
                task_id: "tsk_deploy",
                ..cue_event("evt_task_e2", "deploy staging")
            },
        );
        assert_eq!(fire_state(&conn, "evt_task_1"), fired_by("evt_task_e2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn event_at_or_after_expiry_does_not_fire() {
        let path = intention_path("cue-expiry");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_exp_1",
            "run the migration check",
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-10T12:00:00Z"),
            },
        );
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-10T12:00:00Z",
                ..cue_event("evt_exp_e1", "deploy staging")
            },
        );
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-10T12:00:01Z",
                ..cue_event("evt_exp_e2", "deploy staging")
            },
        );
        assert_eq!(fire_state(&conn, "evt_exp_1"), dormant());
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-10T11:59:59Z",
                ..cue_event("evt_exp_e3", "deploy staging")
            },
        );
        assert_eq!(fire_state(&conn, "evt_exp_1"), fired_by("evt_exp_e3"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn event_time_in_another_form_fires_nothing_that_expires() {
        let path = intention_path("cue-expiry-form");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_form_1",
            "run the migration check",
            &IntentionCue::Words {
                words: &["deploy"],
                task_scope: None,
                expires_at: Some("2026-11-10T12:00:00Z"),
            },
        );
        create_words(&conn, "evt_form_2", "check the dashboards", &word_cue(&["staging"]));
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-10T11:00:00+00:00",
                ..cue_event("evt_form_e1", "deploy staging")
            },
        );
        assert_eq!(fire_state(&conn, "evt_form_1"), dormant());
        assert_eq!(fire_state(&conn, "evt_form_2"), fired_by("evt_form_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn earlier_event_does_not_fire_a_later_intention() {
        use super::fire_word_cues;
        let path = intention_path("cue-seq");
        let conn = open(&path).expect("open");
        let early = cue_event("evt_seq_early", "deploy staging");
        append_new(&conn, &early);
        create_words(&conn, "evt_seq_1", "check the migration", &word_cue(&["deploy", "staging"]));
        assert_eq!(fire_state(&conn, "evt_seq_1"), dormant());
        fire_word_cues(&conn, &early).expect("match the earlier event again");
        assert_eq!(fire_state(&conn, "evt_seq_1"), dormant());
        append_new(&conn, &cue_event("evt_seq_late", "deploy staging"));
        assert_eq!(fire_state(&conn, "evt_seq_1"), fired_by("evt_seq_late"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn create_text_never_cues() {
        let path = intention_path("cue-create-text");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_own_1", "check the migration", &word_cue(&["deploy", "staging"]));
        create_words(&conn, "evt_own_2", "deploy staging went out", &word_cue(&["release"]));
        assert_eq!(fire_state(&conn, "evt_own_1"), dormant());
        assert_eq!(fire_state(&conn, "evt_own_2"), dormant());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn only_a_dormant_intention_fires() {
        let path = intention_path("cue-states");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_st_acked", "check the queue", &word_cue(&["deploy"]));
        create_words(&conn, "evt_st_cancelled", "check the logs", &word_cue(&["deploy"]));
        create_words(&conn, "evt_st_fired", "check the alerts", &word_cue(&["deploy"]));
        create_words(&conn, "evt_st_dormant", "check the disk", &word_cue(&["deploy"]));
        set_state(&conn, "evt_st_acked", "acked");
        set_state(&conn, "evt_st_cancelled", "cancelled");
        set_state(&conn, "evt_st_fired", "fired");
        append_new(&conn, &cue_event("evt_st_e1", "deploy"));
        assert_eq!(fire_state(&conn, "evt_st_acked"), ("acked".to_string(), None));
        assert_eq!(fire_state(&conn, "evt_st_cancelled"), ("cancelled".to_string(), None));
        assert_eq!(fire_state(&conn, "evt_st_fired"), fired_by("evt_trigger"));
        assert_eq!(fire_state(&conn, "evt_st_dormant"), fired_by("evt_st_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fired_intention_leaves_the_word_index() {
        let path = intention_path("cue-index");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_idx_1", "check the migration", &word_cue(&["deploy", "staging"]));
        create_words(&conn, "evt_idx_2", "check the graphs", &word_cue(&["deploy", "rollback"]));
        let index_rows = |intention_id: &str| -> i64 {
            conn.query_row(
                "SELECT COUNT(*) FROM intention_word WHERE intention_id = ?1",
                (intention_id,),
                |row| row.get(0),
            )
            .expect("count index rows")
        };
        assert_eq!(index_rows("evt_idx_1"), 2);
        assert_eq!(index_rows("evt_idx_2"), 2);
        append_new(&conn, &cue_event("evt_idx_e1", "deploy staging"));
        assert_eq!(fire_state(&conn, "evt_idx_1"), fired_by("evt_idx_e1"));
        assert_eq!(index_rows("evt_idx_1"), 0);
        assert_eq!(index_rows("evt_idx_2"), 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeated_event_fires_nothing() {
        let path = intention_path("cue-repeat");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_rep_1", "check the migration", &word_cue(&["deploy"]));
        append_new(&conn, &cue_event("evt_rep_e1", "worker started"));
        let again = append_source_event(&conn, &cue_event("evt_rep_e1", "deploy staging"))
            .expect("append again");
        assert_eq!(again, AppendReport::AlreadyStored);
        assert_eq!(fire_state(&conn, "evt_rep_1"), dormant());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn one_event_fires_several_intentions() {
        let path = intention_path("cue-several");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_sev_1", "check the queue", &word_cue(&["deploy"]));
        create_words(&conn, "evt_sev_2", "check the logs", &word_cue(&["staging"]));
        create_words(&conn, "evt_sev_3", "check the alerts", &word_cue(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_sev_e1", "deploy staging"));
        assert_eq!(fire_state(&conn, "evt_sev_1"), fired_by("evt_sev_e1"));
        assert_eq!(fire_state(&conn, "evt_sev_2"), fired_by("evt_sev_e1"));
        assert_eq!(fire_state(&conn, "evt_sev_3"), fired_by("evt_sev_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn matcher_reads_the_same_index_rows_from_10_to_10000_held() {
        use super::{fire_word_cues, WORD_LOOKUP_SQL};
        let path = intention_path("cue-flat");
        let conn = open(&path).expect("open");
        conn.execute_batch("PRAGMA synchronous = OFF; PRAGMA journal_mode = MEMORY;")
            .expect("faster test writes");
        create_words(
            &conn,
            "evt_flat_target",
            "run the migration check",
            &word_cue(&["deploy", "staging"]),
        );
        let mut held = 1;
        let mut index_rows_read = Vec::new();
        for (round, size) in [10, 100, 1_000, 10_000].into_iter().enumerate() {
            while held < size {
                // The cap is 200 per pair: the target's pair takes 199 more,
                // and the rest go to other audiences, 200 each.
                let audience = if held < 200 {
                    "claude-code".to_string()
                } else {
                    format!("aud_flat_{}", held / 200)
                };
                let event_id = format!("evt_flat_{held}");
                let word = format!("f{held}");
                let words = [word.as_str()];
                let report = intend(
                    &conn,
                    &NewSourceEvent {
                        audience: &audience,
                        ..create_event(&event_id, "check the queue", SourceTrust::Observed)
                    },
                    &word_cue(&words),
                )
                .expect("filler");
                assert_eq!(report, IntendReport::Created);
                held += 1;
            }
            let event_id = format!("evt_flat_probe_{round}");
            let probe = cue_event(&event_id, "deploy to production");
            append_new(&conn, &probe);
            index_rows_read.push(fire_word_cues(&conn, &probe).expect("match"));
        }
        assert_eq!(index_rows_read, vec![1, 1, 1, 1]);
        assert_eq!(fire_state(&conn, "evt_flat_target"), dormant());
        let mut plan = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {WORD_LOOKUP_SQL}"))
            .expect("plan");
        let details: Vec<String> = plan
            .query_map(("prn_abhishek", "claude-code", "deploy"), |row| row.get(3))
            .expect("plan rows")
            .collect::<Result<_, _>>()
            .expect("plan details");
        assert!(
            !details.is_empty() && details.iter().all(|detail| detail.starts_with("SEARCH")),
            "the word lookup must search the index, not scan: {details:?}"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn every_snowball_contraction_splits_through_event_words() {
        use super::{event_words, COMMON_WORDS, CONTRACTION_PIECES};
        const CONTRACTIONS: &str = "i'm you're he's she's it's we're they're i've you've we've \
            they've i'd you'd he'd she'd we'd they'd i'll you'll he'll she'll we'll they'll \
            isn't aren't wasn't weren't hasn't haven't hadn't doesn't don't didn't won't \
            wouldn't shan't shouldn't can't couldn't mustn't let's that's who's what's here's \
            there's when's where's why's how's";
        let contractions: Vec<&str> = CONTRACTIONS.split_whitespace().collect();
        assert_eq!(contractions.len(), 50);
        for contraction in contractions {
            let curly = contraction.replace('\'', "\u{2019}");
            for form in [contraction.to_string(), curly] {
                let pieces = event_words(&form);
                assert_eq!(pieces.len(), 2, "{form} must split into two pieces: {pieces:?}");
                for piece in &pieces {
                    assert!(
                        COMMON_WORDS.contains(&piece.as_str())
                            || CONTRACTION_PIECES.contains(&piece.as_str()),
                        "piece {piece} of {form} is on neither list"
                    );
                }
            }
        }
    }

    /// Not a test. One event of a miss or lure set (spec §12 refinement 5): a
    /// reminder's words, an event body, and whether FAUNA's rule ("all words")
    /// and the rival rule ("any one word") fire on it today.
    struct SetCase {
        label: &'static str,
        words: &'static [&'static str],
        body: &'static str,
        all_fires: bool,
        any_fires: bool,
    }

    /// Not a test. Runs each case in its own file: creates the reminder with
    /// `create_words`, appends the event with `cue_event`, and compares FAUNA's
    /// fire with `all_fires`. The rival rule is computed here on the same
    /// `event_words` pieces and compared with `any_fires`. Prints one line per
    /// case (seen with `--nocapture`) and returns how many cases fired under
    /// each rule: (all words, any one word).
    fn run_set(set: &str, cases: &[SetCase]) -> (usize, usize) {
        use super::event_words;
        let (mut all_count, mut any_count) = (0, 0);
        for (n, case) in cases.iter().enumerate() {
            let path = intention_path(&format!("set-{set}-{n}"));
            let conn = open(&path).expect("open");
            create_words(&conn, "evt_set_r", "check the set reminder", &word_cue(case.words));
            append_new(&conn, &cue_event("evt_set_e", case.body));
            let all_fired = fire_state(&conn, "evt_set_r") == fired_by("evt_set_e");
            let pieces = event_words(case.body);
            let any_fired = case.words.iter().any(|word| pieces.contains(*word));
            println!("{set} | {} | all words: {all_fired} | any one word: {any_fired}", case.label);
            assert_eq!(all_fired, case.all_fires, "{set} / {}: all words", case.label);
            assert_eq!(any_fired, case.any_fires, "{set} / {}: any one word", case.label);
            all_count += usize::from(all_fired);
            any_count += usize::from(any_fired);
            drop(conn);
            let _ = std::fs::remove_file(&path);
        }
        (all_count, any_count)
    }

    #[test]
    fn exact_cues_fire_under_both_rules() {
        let cases = [
            SetCase { label: "same word", words: &["invoice"], body: "send the invoice today", all_fires: true, any_fires: true },
            SetCase { label: "capitals and punctuation", words: &["deploy", "staging"], body: "DEPLOY to Staging, now.", all_fires: true, any_fires: true },
            SetCase { label: "other order", words: &["deploy", "staging"], body: "staging first, then deploy", all_fires: true, any_fires: true },
            SetCase { label: "symbols around the words", words: &["deploy", "staging"], body: "(deploy)/[staging]", all_fires: true, any_fires: true },
            SetCase { label: "accented word in the same form", words: &["caf\u{e9}"], body: "meet at the caf\u{e9}", all_fires: true, any_fires: true },
        ];
        assert_eq!(run_set("exact", &cases), (5, 5));
    }

    #[test]
    fn miss_set_rates_for_both_rules() {
        let cases = [
            SetCase { label: "plural", words: &["invoice"], body: "the invoices are ready", all_fires: false, any_fires: false },
            SetCase { label: "past tense", words: &["invoice"], body: "we invoiced the client", all_fires: false, any_fires: false },
            SetCase { label: "paraphrase", words: &["invoice"], body: "send the client their bill", all_fires: false, any_fires: false },
            SetCase { label: "first word inflected", words: &["deploy", "staging"], body: "deployed to staging", all_fires: false, any_fires: true },
            SetCase { label: "both words inflected", words: &["deploy", "staging"], body: "deploying the staged build", all_fires: false, any_fires: false },
            SetCase { label: "first word paraphrased", words: &["deploy", "staging"], body: "ship it to staging", all_fires: false, any_fires: true },
            SetCase { label: "both words paraphrased", words: &["deploy", "staging"], body: "push the release to pre-prod", all_fires: false, any_fires: false },
            SetCase { label: "dotted capital I (memo O-031)", words: &["istanbul"], body: "DEPLOY \u{130}STANBUL", all_fires: true, any_fires: true },
            SetCase { label: "decomposed accent (memo O-031)", words: &["caf\u{e9}"], body: "meet at the cafe\u{301}", all_fires: true, any_fires: true },
        ];
        assert_eq!(run_set("miss", &cases), (2, 4));
    }

    #[test]
    fn lure_set_rates_for_both_rules() {
        let cases = [
            SetCase { label: "one word, other sense", words: &["deploy", "staging"], body: "the theatre is staging a new play", all_fires: false, any_fires: true },
            SetCase { label: "both words, other sense", words: &["deploy", "staging"], body: "the army will deploy troops from the staging area", all_fires: true, any_fires: true },
            SetCase { label: "after don't", words: &["deploy", "staging"], body: "don't deploy to staging yet", all_fires: true, any_fires: true },
            SetCase { label: "after don't, curly apostrophe", words: &["invoice"], body: "don\u{2019}t send the invoice", all_fires: true, any_fires: true },
            SetCase { label: "inside quoted text", words: &["deploy", "staging"], body: "the old guide says \"deploy to staging\"", all_fires: true, any_fires: true },
            SetCase { label: "quoted word", words: &["invoice"], body: "the word \"invoice\" comes from the French \"envoyer\"", all_fires: true, any_fires: true },
            SetCase { label: "one word only", words: &["deploy", "staging"], body: "deploy to production", all_fires: false, any_fires: true },
            SetCase { label: "one word, other sense (bank)", words: &["bank", "transfer"], body: "we walked along the river bank", all_fires: false, any_fires: true },
            SetCase { label: "both words, other senses", words: &["bank", "transfer"], body: "the transfer window shuts on the bank holiday", all_fires: true, any_fires: true },
        ];
        assert_eq!(run_set("lure", &cases), (6, 9));
    }

    #[test]
    fn failing_fire_rolls_back_the_append() {
        let path = intention_path("cue-rollback");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_rb_1", "check the migration", &word_cue(&["deploy", "staging"]));
        conn.execute_batch(
            "CREATE TRIGGER fail_fire BEFORE DELETE ON intention_word
             BEGIN SELECT RAISE(ABORT, 'fire refused by test'); END;",
        )
        .expect("trigger");
        let result = append_source_event(&conn, &cue_event("evt_rb_e1", "deploy to staging"));
        assert!(result.is_err(), "the append must fail when its fire fails");
        assert_eq!(read_source_event(&conn, "evt_rb_e1").expect("read"), None);
        assert_eq!(fire_state(&conn, "evt_rb_1"), dormant());
        let index_rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM intention_word WHERE intention_id = 'evt_rb_1'",
                [],
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(index_rows, 2);
        conn.execute_batch("DROP TRIGGER fail_fire;").expect("drop trigger");
        append_new(&conn, &cue_event("evt_rb_e1", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_rb_1"), fired_by("evt_rb_e1"));
        let _ = std::fs::remove_file(&path);
    }

    use super::{
        list_due_intentions, next_due_at, DueItem, DuePage, DueReason, DUE_DEFAULT_MAX_ITEMS,
        DUE_DEFAULT_PREVIEW_BYTES,
    };

    /// Not a test. Creates a time intention of `prn_abhishek` on `claude-code`
    /// and checks that it was created.
    fn create_time(conn: &rusqlite::Connection, event_id: &str, body: &str, due_at: &str) {
        let report = intend(
            conn,
            &create_event(event_id, body, SourceTrust::Observed),
            &IntentionCue::DueAt { due_at },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
    }

    /// Not a test. The due page of `prn_abhishek` on `claude-code` at `now`,
    /// with the default budget.
    fn due_page(conn: &rusqlite::Connection, now: &str) -> DuePage {
        list_due_intentions(
            conn,
            "prn_abhishek",
            "claude-code",
            now,
            DUE_DEFAULT_MAX_ITEMS,
            DUE_DEFAULT_PREVIEW_BYTES,
        )
        .expect("list")
    }

    /// Not a test. The `(intention_id, reason)` of each item, in page order.
    fn due_order(page: &DuePage) -> Vec<(&str, DueReason)> {
        page.items
            .iter()
            .map(|item| (item.intention_id.as_str(), item.reason))
            .collect()
    }

    #[test]
    fn due_list_is_empty_when_nothing_is_due() {
        let path = intention_path("due-empty");
        let conn = open(&path).expect("open");
        assert_eq!(
            due_page(&conn, "2026-11-11T09:00:00Z"),
            DuePage { items: vec![], left_out: 0 }
        );
        create_words(&conn, "evt_de_w", "check the migration", &word_cue(&["deploy", "staging"]));
        create_time(&conn, "evt_de_t", "call the vendor back", "2026-11-12T09:00:00Z");
        assert_eq!(
            due_page(&conn, "2026-11-11T09:00:00Z"),
            DuePage { items: vec![], left_out: 0 }
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fired_word_reminder_is_listed_on_every_call_until_it_leaves_fired() {
        let path = intention_path("due-fired");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_df_1", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_df_e1", "deploy to staging"));
        let first = due_page(&conn, "2026-11-11T09:00:00Z");
        assert_eq!(due_order(&first), vec![("evt_df_1", DueReason::Fired)]);
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z"), first);
        assert_eq!(due_page(&conn, "2026-11-30T09:00:00Z"), first);
        // Any `now`, even one before the trigger's `occurred_at`.
        assert_eq!(due_page(&conn, "2026-11-01T00:00:00Z"), first);
        set_state(&conn, "evt_df_1", "acked");
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
        set_state(&conn, "evt_df_1", "cancelled");
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn time_reminder_is_due_at_its_time_and_after() {
        let path = intention_path("due-time");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_dt_1", "call the vendor back", "2026-11-11T09:00:00Z");
        assert_eq!(due_page(&conn, "2026-11-11T08:59:59Z").items, vec![]);
        let at = due_page(&conn, "2026-11-11T09:00:00Z");
        assert_eq!(due_order(&at), vec![("evt_dt_1", DueReason::TimeDue)]);
        let after = due_page(&conn, "2026-11-12T00:00:00Z");
        assert_eq!(due_order(&after), vec![("evt_dt_1", DueReason::TimeDue)]);
        assert_eq!(due_page(&conn, "2026-11-11T08:59:59Z").items, vec![]);
        assert_eq!(fire_state(&conn, "evt_dt_1"), dormant());
        set_state(&conn, "evt_dt_1", "acked");
        assert_eq!(due_page(&conn, "2026-11-12T00:00:00Z").items, vec![]);
        set_state(&conn, "evt_dt_1", "cancelled");
        assert_eq!(due_page(&conn, "2026-11-12T00:00:00Z").items, vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn expired_word_reminder_is_flagged_and_a_fired_one_is_not() {
        let path = intention_path("due-expired");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_dx_1",
            "check the migration",
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-10T12:00:00Z"),
            },
        );
        create_words(
            &conn,
            "evt_dx_2",
            "check the invoice",
            &IntentionCue::Words {
                words: &["invoice"],
                task_scope: None,
                expires_at: Some("2026-11-10T12:00:00Z"),
            },
        );
        append_new(&conn, &cue_event("evt_dx_e1", "send the invoice"));
        assert_eq!(due_page(&conn, "2026-11-10T11:59:59Z").items.len(), 1);
        let page = due_page(&conn, "2026-11-10T12:00:00Z");
        assert_eq!(
            due_order(&page),
            vec![("evt_dx_2", DueReason::Fired), ("evt_dx_1", DueReason::ExpiredUnfired)]
        );
        assert_eq!(fire_state(&conn, "evt_dx_1"), dormant());
        assert_eq!(due_page(&conn, "2026-11-30T00:00:00Z"), page);
        set_state(&conn, "evt_dx_1", "acked");
        assert_eq!(due_order(&due_page(&conn, "2026-11-30T00:00:00Z")), vec![("evt_dx_2", DueReason::Fired)]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_list_is_oldest_due_first_then_by_id() {
        let path = intention_path("due-order");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_do_c", "third reminder", "2026-11-11T08:00:00Z");
        create_time(&conn, "evt_do_b", "second reminder", "2026-11-11T08:00:00Z");
        create_time(&conn, "evt_do_a", "fourth reminder", "2026-11-11T09:00:00Z");
        create_words(
            &conn,
            "evt_do_x",
            "check the invoice",
            &IntentionCue::Words {
                words: &["invoice"],
                task_scope: None,
                expires_at: Some("2026-11-10T07:00:00Z"),
            },
        );
        create_words(&conn, "evt_do_f", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_do_e1", "deploy to staging"));
        let page = due_page(&conn, "2026-11-12T00:00:00Z");
        assert_eq!(
            due_order(&page),
            vec![
                ("evt_do_x", DueReason::ExpiredUnfired),
                ("evt_do_f", DueReason::Fired),
                ("evt_do_b", DueReason::TimeDue),
                ("evt_do_c", DueReason::TimeDue),
                ("evt_do_a", DueReason::TimeDue),
            ]
        );
        // A fired reminder whose trigger event is not in the log (`set_state`
        // points at `evt_trigger`, which was never appended) has no trigger
        // time, so it sorts first, and it has no trigger trust.
        set_state(&conn, "evt_do_a", "fired");
        let page = due_page(&conn, "2026-11-12T00:00:00Z");
        assert_eq!(
            due_order(&page)[0],
            ("evt_do_a", DueReason::Fired)
        );
        assert_eq!(page.items[0].fired_by_event_id.as_deref(), Some("evt_trigger"));
        assert_eq!(page.items[0].fired_by_trust, None);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_page_holds_max_items_and_counts_the_rest() {
        let path = intention_path("due-page");
        let conn = open(&path).expect("open");
        for n in 1..=7 {
            create_time(
                &conn,
                &format!("evt_dp_{n}"),
                &format!("reminder number {n}"),
                &format!("2026-11-11T0{n}:00:00Z"),
            );
        }
        let ask = |max_items: usize| {
            list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", max_items, 200)
                .expect("list")
        };
        let three = ask(3);
        assert_eq!(
            three.items.iter().map(|item| item.intention_id.as_str()).collect::<Vec<_>>(),
            vec!["evt_dp_1", "evt_dp_2", "evt_dp_3"]
        );
        assert_eq!(three.left_out, 4);
        let none = ask(0);
        assert_eq!((none.items.len(), none.left_out), (0, 7));
        let all = ask(7);
        assert_eq!((all.items.len(), all.left_out), (7, 0));
        let more = ask(100);
        assert_eq!((more.items.len(), more.left_out), (7, 0));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn preview_is_cut_at_a_character_boundary() {
        let path = intention_path("due-preview");
        let conn = open(&path).expect("open");
        // a is 1 byte, \u{e9} is 2, \u{1f600} is 4, b is 1: 8 bytes in all.
        create_time(&conn, "evt_dv_1", "a\u{e9}\u{1f600}b", "2026-11-11T09:00:00Z");
        let cut = |preview_bytes: usize| {
            let page = list_due_intentions(
                &conn, "prn_abhishek", "claude-code", "2026-11-11T09:00:00Z", 5, preview_bytes,
            )
            .expect("list");
            (page.items[0].preview.clone(), page.items[0].truncated)
        };
        assert_eq!(cut(0), (String::new(), true));
        assert_eq!(cut(2), ("a".to_string(), true));
        assert_eq!(cut(3), ("a\u{e9}".to_string(), true));
        assert_eq!(cut(6), ("a\u{e9}".to_string(), true));
        assert_eq!(cut(7), ("a\u{e9}\u{1f600}".to_string(), true));
        assert_eq!(cut(8), ("a\u{e9}\u{1f600}b".to_string(), false));
        assert_eq!(cut(200), ("a\u{e9}\u{1f600}b".to_string(), false));
        // Every budget from 0 to one past the length: the preview is the
        // longest prefix that ends on a character boundary and fits.
        let text = "a\u{e9}\u{1f600}b";
        for preview_bytes in 0..=text.len() + 1 {
            let (preview, truncated) = cut(preview_bytes);
            let end = (0..=preview_bytes.min(text.len()))
                .rev()
                .find(|&end| text.is_char_boundary(end))
                .expect("0 is a boundary");
            assert_eq!(preview, &text[..end], "preview_bytes {preview_bytes}");
            assert!(preview.len() <= preview_bytes, "preview_bytes {preview_bytes}");
            assert_eq!(truncated, preview.len() < text.len(), "preview_bytes {preview_bytes}");
        }
        let full = get_intention(&conn, "prn_abhishek", "claude-code", "evt_dv_1")
            .expect("get")
            .expect("record");
        assert_eq!(full.text, "a\u{e9}\u{1f600}b");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_item_carries_its_cue_and_provenance() {
        let path = intention_path("due-fields");
        let conn = open(&path).expect("open");
        intend(
            &conn,
            &create_event("evt_dm_w", "check the migration", SourceTrust::Verified),
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: Some("tsk_int"),
                expires_at: None,
            },
        )
        .expect("intend");
        create_time(&conn, "evt_dm_t", "call the vendor back", "2026-11-11T09:00:00Z");
        append_new(
            &conn,
            &NewSourceEvent {
                source_trust: SourceTrust::Untrusted,
                ..cue_event("evt_dm_e1", "deploy to staging")
            },
        );
        let page = due_page(&conn, "2026-11-11T09:00:00Z");
        assert_eq!(
            page.items,
            vec![
                DueItem {
                    intention_id: "evt_dm_w".to_string(),
                    reason: DueReason::Fired,
                    preview: "check the migration".to_string(),
                    truncated: false,
                    words: Some("deploy staging".to_string()),
                    due_at: None,
                    fired_by_event_id: Some("evt_dm_e1".to_string()),
                    fired_by_trust: Some("untrusted".to_string()),
                    created_occurred_at: "2026-11-09T10:00:00Z".to_string(),
                    created_trust: "verified".to_string(),
                    principal_id: "prn_abhishek".to_string(),
                    audience: "claude-code".to_string(),
                    task_scope: Some("tsk_int".to_string()),
                },
                DueItem {
                    intention_id: "evt_dm_t".to_string(),
                    reason: DueReason::TimeDue,
                    preview: "call the vendor back".to_string(),
                    truncated: false,
                    words: None,
                    due_at: Some("2026-11-11T09:00:00Z".to_string()),
                    fired_by_event_id: None,
                    fired_by_trust: None,
                    created_occurred_at: "2026-11-09T10:00:00Z".to_string(),
                    created_trust: "observed".to_string(),
                    principal_id: "prn_abhishek".to_string(),
                    audience: "claude-code".to_string(),
                    task_scope: None,
                },
            ]
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_item_has_no_lease_approval_action_or_command_field() {
        // Naming every field makes this fail to compile when one is added
        // (FR-30, contract case 9).
        let item = DueItem {
            intention_id: String::new(),
            reason: DueReason::Fired,
            preview: String::new(),
            truncated: false,
            words: None,
            due_at: None,
            fired_by_event_id: None,
            fired_by_trust: None,
            created_occurred_at: String::new(),
            created_trust: String::new(),
            principal_id: String::new(),
            audience: String::new(),
            task_scope: None,
        };
        let DueItem {
            intention_id: _,
            reason: _,
            preview: _,
            truncated: _,
            words: _,
            due_at: _,
            fired_by_event_id: _,
            fired_by_trust: _,
            created_occurred_at: _,
            created_trust: _,
            principal_id: _,
            audience: _,
            task_scope: _,
        } = item;
    }

    #[test]
    fn due_list_keeps_pairs_apart() {
        // Each pair holds a due time reminder, a fired word reminder (cued by
        // an event of that pair), and an expired word reminder.
        let path = intention_path("due-pairs");
        let conn = open(&path).expect("open");
        for (n, principal_id, audience) in [
            (1, "prn_abhishek", "claude-code"),
            (2, "prn_abhishek", "light-harness"),
            (3, "prn_other", "claude-code"),
        ] {
            let time_id = format!("evt_dq_t{n}");
            let fired_id = format!("evt_dq_f{n}");
            let expired_id = format!("evt_dq_x{n}");
            let cue_id = format!("evt_dq_e{n}");
            for (event, cue) in [
                (
                    create_event(&time_id, "call the vendor back", SourceTrust::Observed),
                    IntentionCue::DueAt { due_at: "2026-11-11T09:00:00Z" },
                ),
                (
                    create_event(&fired_id, "check the migration", SourceTrust::Observed),
                    IntentionCue::Words {
                        words: &["deploy", "staging"],
                        task_scope: None,
                        expires_at: None,
                    },
                ),
                (
                    create_event(&expired_id, "check the invoice", SourceTrust::Observed),
                    IntentionCue::Words {
                        words: &["invoice"],
                        task_scope: None,
                        expires_at: Some("2026-11-10T12:00:00Z"),
                    },
                ),
            ] {
                let report = intend(&conn, &NewSourceEvent { principal_id, audience, ..event }, &cue)
                    .expect("intend");
                assert_eq!(report, IntendReport::Created);
            }
            append_new(
                &conn,
                &NewSourceEvent {
                    principal_id,
                    audience,
                    ..cue_event(&cue_id, "deploy to staging")
                },
            );
        }
        let now = "2026-11-11T09:00:00Z";
        let ids = |principal_id: &str, audience: &str| {
            let mut ids = list_due_intentions(&conn, principal_id, audience, now, 5, 200)
                .expect("list")
                .items
                .into_iter()
                .map(|item| item.intention_id)
                .collect::<Vec<_>>();
            ids.sort();
            ids
        };
        assert_eq!(ids("prn_abhishek", "claude-code"), vec!["evt_dq_f1", "evt_dq_t1", "evt_dq_x1"]);
        assert_eq!(ids("prn_abhishek", "light-harness"), vec!["evt_dq_f2", "evt_dq_t2", "evt_dq_x2"]);
        assert_eq!(ids("prn_other", "claude-code"), vec!["evt_dq_f3", "evt_dq_t3", "evt_dq_x3"]);
        assert_eq!(ids("prn_other", "light-harness"), Vec::<String>::new());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_list_refuses_a_now_that_is_not_a_utc_time() {
        let path = intention_path("due-now");
        let conn = open(&path).expect("open");
        for now in ["", "2026-11-11 09:00:00Z", "2026-02-30T09:00:00Z", "2026-11-11T09:00:00"] {
            let result = list_due_intentions(&conn, "prn_abhishek", "claude-code", now, 5, 200);
            assert!(
                matches!(
                    result,
                    Err(IntentionError::Invalid("now: must be a UTC time like 2026-11-10T09:00:00Z"))
                ),
                "now {now:?}"
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn reading_the_due_list_and_next_due_at_writes_nothing() {
        let path = intention_path("due-readonly");
        {
            let conn = open(&path).expect("open");
            create_time(&conn, "evt_dw_1", "call the vendor back", "2026-11-11T09:00:00Z");
            create_words(&conn, "evt_dw_2", "check the migration", &word_cue(&["deploy", "staging"]));
            append_new(&conn, &cue_event("evt_dw_e1", "deploy to staging"));
            create_words(
                &conn,
                "evt_dw_3",
                "check the invoice",
                &IntentionCue::Words {
                    words: &["invoice"],
                    task_scope: None,
                    expires_at: Some("2026-11-10T12:00:00Z"),
                },
            );
        }
        let conn = rusqlite::Connection::open_with_flags(
            &path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("open read-only");
        let page = list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", 5, 200)
            .expect("list on a read-only file");
        assert_eq!(page.items.len(), 3);
        // A full page, a cut preview, and items left out.
        let page = list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", 1, 3)
            .expect("short page on a read-only file");
        assert_eq!((page.items.len(), page.left_out, page.items[0].truncated), (1, 2, true));
        assert!(list_due_intentions(&conn, "prn_abhishek", "claude-code", "not a time", 5, 200).is_err());
        assert_eq!(
            next_due_at(&conn, "prn_abhishek", "claude-code", "2026-11-01T00:00:00Z")
                .expect("next on a read-only file")
                .as_deref(),
            Some("2026-11-10T12:00:00Z")
        );
        assert!(next_due_at(&conn, "prn_abhishek", "claude-code", "not a time").is_err());
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn next_due_at_is_the_earliest_time_after_the_one_given() {
        let path = intention_path("due-next");
        let conn = open(&path).expect("open");
        let next = |after: &str| next_due_at(&conn, "prn_abhishek", "claude-code", after).expect("next");
        let early = "2026-11-01T00:00:00Z";
        assert_eq!(next(early), None);
        create_words(&conn, "evt_dn_1", "check the migration", &word_cue(&["deploy", "staging"]));
        assert_eq!(next(early), None);
        create_time(&conn, "evt_dn_2", "call the vendor back", "2026-11-12T09:00:00Z");
        assert_eq!(next(early).as_deref(), Some("2026-11-12T09:00:00Z"));
        create_words(
            &conn,
            "evt_dn_3",
            "check the invoice",
            &IntentionCue::Words {
                words: &["invoice"],
                task_scope: None,
                expires_at: Some("2026-11-11T12:00:00Z"),
            },
        );
        assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
        // A reminder that fired is no longer pending, whatever its expiry.
        create_words(
            &conn,
            "evt_dn_4",
            "check the release",
            &IntentionCue::Words {
                words: &["release"],
                task_scope: None,
                expires_at: Some("2026-11-10T11:00:00Z"),
            },
        );
        assert_eq!(next(early).as_deref(), Some("2026-11-10T11:00:00Z"));
        append_new(&conn, &cue_event("evt_dn_e1", "ship the release"));
        assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
        // Another pair's earlier time does not count, whether the pair differs
        // in audience or in principal.
        for (event_id, principal_id, audience) in [
            ("evt_dn_5", "prn_abhishek", "light-harness"),
            ("evt_dn_7", "prn_other", "claude-code"),
        ] {
            let report = intend(
                &conn,
                &NewSourceEvent {
                    principal_id,
                    audience,
                    ..create_event(event_id, "call the vendor back", SourceTrust::Observed)
                },
                &IntentionCue::DueAt { due_at: "2026-11-02T09:00:00Z" },
            )
            .expect("intend");
            assert_eq!(report, IntendReport::Created);
        }
        assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
        // Only a time strictly after `after` counts: a time at or before it is
        // already due, and is on the due list instead.
        assert_eq!(next("2026-11-11T11:59:59Z").as_deref(), Some("2026-11-11T12:00:00Z"));
        assert_eq!(next("2026-11-11T12:00:00Z").as_deref(), Some("2026-11-12T09:00:00Z"));
        assert_eq!(next("2026-11-12T09:00:00Z"), None);
        // A time long past is due and never acknowledged, yet the host still
        // learns the next time to come.
        create_time(&conn, "evt_dn_6", "water the plants", "2020-01-01T00:00:00Z");
        assert_eq!(next(early).as_deref(), Some("2026-11-11T12:00:00Z"));
        assert_eq!(next("2019-12-31T00:00:00Z").as_deref(), Some("2020-01-01T00:00:00Z"));
        set_state(&conn, "evt_dn_3", "acked");
        assert_eq!(next(early).as_deref(), Some("2026-11-12T09:00:00Z"));
        set_state(&conn, "evt_dn_2", "cancelled");
        assert_eq!(next(early), None);
        for after in ["", "2026-11-11 09:00:00Z", "2026-02-30T09:00:00Z", "2026-11-11T09:00:00"] {
            let result = next_due_at(&conn, "prn_abhishek", "claude-code", after);
            assert!(
                matches!(
                    result,
                    Err(IntentionError::Invalid("after: must be a UTC time like 2026-11-10T09:00:00Z"))
                ),
                "after {after:?}"
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_list_bytes_stay_within_the_budget_as_holdings_grow() {
        // P01 section 7: the rival puts every due reminder in the prompt. FAUNA
        // hands over at most max_items x preview_bytes of reminder text.
        // 200 is the most active reminders one pair may hold.
        let path = intention_path("due-budget");
        let conn = open(&path).expect("open");
        let mut held = 0;
        for target in [10, 100, 200] {
            while held < target {
                held += 1;
                let text = format!("{held:03} {}", "x".repeat(296));
                create_time(&conn, &format!("evt_db_{held:03}"), &text, "2026-11-11T09:00:00Z");
            }
            let page = due_page(&conn, "2026-11-12T00:00:00Z");
            let handed: usize = page.items.iter().map(|item| item.preview.len()).sum();
            let rival = held * 300;
            println!("held {held} | FAUNA hands over {handed} bytes | every reminder would be {rival} bytes");
            assert_eq!(handed, DUE_DEFAULT_MAX_ITEMS * DUE_DEFAULT_PREVIEW_BYTES);
            assert_eq!(page.items.len() + page.left_out, held);
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_item_never_reads_another_pairs_trigger() {
        // If erasure (P08) ever frees a trigger's event_id, another pair's
        // event could take it. Each case stores `evt_trigger` under another
        // pair and points a fired reminder at it, as `set_state` does.
        for (case, principal_id, audience) in [
            ("principal", "prn_other", "claude-code"),
            ("audience", "prn_abhishek", "light-harness"),
        ] {
            let path = intention_path(&format!("due-foreign-trigger-{case}"));
            let conn = open(&path).expect("open");
            create_words(&conn, "evt_ft_1", "check the migration", &word_cue(&["deploy", "staging"]));
            create_time(&conn, "evt_ft_2", "call the vendor back", "2026-11-11T09:00:00Z");
            append_new(
                &conn,
                &NewSourceEvent {
                    occurred_at: "2026-11-12T09:00:00Z",
                    principal_id,
                    audience,
                    source_trust: SourceTrust::Untrusted,
                    ..cue_event("evt_trigger", "worker started")
                },
            );
            set_state(&conn, "evt_ft_1", "fired");
            let page = due_page(&conn, "2026-11-13T00:00:00Z");
            assert_eq!(
                due_order(&page),
                vec![("evt_ft_1", DueReason::Fired), ("evt_ft_2", DueReason::TimeDue)],
                "case {case}"
            );
            assert_eq!(page.items[0].fired_by_event_id.as_deref(), Some("evt_trigger"), "case {case}");
            assert_eq!(page.items[0].fired_by_trust, None, "case {case}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn refused_and_empty_reads_on_a_read_only_file_write_nothing() {
        let path = intention_path("due-readonly-edges");
        {
            let conn = open(&path).expect("open");
            create_time(&conn, "evt_dr_1", "call the vendor back", "2026-11-11T09:00:00Z");
        }
        let conn = rusqlite::Connection::open_with_flags(
            &path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("open read-only");
        assert!(matches!(
            list_due_intentions(&conn, "prn_abhishek", "claude-code", "not a time", 5, 200),
            Err(IntentionError::Invalid("now: must be a UTC time like 2026-11-10T09:00:00Z"))
        ));
        assert!(matches!(
            next_due_at(&conn, "prn_abhishek", "claude-code", "not a time"),
            Err(IntentionError::Invalid("after: must be a UTC time like 2026-11-10T09:00:00Z"))
        ));
        assert_eq!(
            list_due_intentions(&conn, "prn_abhishek", "claude-code", "2026-11-12T00:00:00Z", 0, 200)
                .expect("an empty page on a read-only file"),
            DuePage { items: vec![], left_out: 1 }
        );
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_reason_has_exactly_three_kinds() {
        // No wildcard arm: a new reason fails to compile here, so whoever adds
        // one must decide whether it may carry an action (FR-30, case 9).
        let names: Vec<&str> = [DueReason::Fired, DueReason::TimeDue, DueReason::ExpiredUnfired]
            .into_iter()
            .map(|reason| match reason {
                DueReason::Fired => "fired",
                DueReason::TimeDue => "time_due",
                DueReason::ExpiredUnfired => "expired_unfired",
            })
            .collect();
        assert_eq!(names, vec!["fired", "time_due", "expired_unfired"]);
    }

    #[test]
    fn waiting_scoped_reminders_are_never_listed() {
        // P01 section 3 rule 9: the waiting list never enters a prompt.
        let path = intention_path("due-scoped-waiting");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_dsw_1",
            "check the migration",
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: Some("tsk_int"),
                expires_at: None,
            },
        );
        create_words(
            &conn,
            "evt_dsw_2",
            "check the invoice",
            &IntentionCue::Words {
                words: &["invoice"],
                task_scope: Some("tsk_int"),
                expires_at: Some("2026-11-20T09:00:00Z"),
            },
        );
        assert_eq!(
            due_page(&conn, "2026-11-11T09:00:00Z"),
            DuePage { items: vec![], left_out: 0 }
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn dotted_capital_i_folds_to_i_at_create_and_at_fire() {
        let path = intention_path("fold-dotted-i");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_fold_1", "book the flight", &word_cue(&["\u{130}STANBUL"]));
        create_words(&conn, "evt_fold_2", "check the hotel", &word_cue(&["istanbul"]));
        create_words(&conn, "evt_fold_3", "meet on the avenue", &word_cue(&["\u{130}ST\u{130}KLAL"]));
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_fold_1")
            .expect("get")
            .expect("record");
        assert_eq!(record.words.as_deref(), Some("istanbul"));
        let two_dots = get_intention(&conn, "prn_abhishek", "claude-code", "evt_fold_3")
            .expect("get")
            .expect("record");
        assert_eq!(two_dots.words.as_deref(), Some("istiklal"));
        append_new(&conn, &cue_event("evt_fold_e1", "DEPLOY \u{130}STANBUL"));
        assert_eq!(fire_state(&conn, "evt_fold_1"), fired_by("evt_fold_e1"));
        assert_eq!(fire_state(&conn, "evt_fold_2"), fired_by("evt_fold_e1"));
        assert_eq!(fire_state(&conn, "evt_fold_3"), dormant());
        append_new(&conn, &cue_event("evt_fold_e2", "walk down \u{130}ST\u{130}KLAL"));
        assert_eq!(fire_state(&conn, "evt_fold_3"), fired_by("evt_fold_e2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn dotted_capital_i_common_words_are_refused() {
        use super::event_words;
        let path = intention_path("fold-common");
        let conn = open(&path).expect("open");
        for (n, (word, entry)) in [("\u{130}T", "it"), ("D\u{130}DN", "didn"), ("\u{130}", "i")]
            .into_iter()
            .enumerate()
        {
            let event_id = format!("evt_fold_c{n}");
            let result = intend(
                &conn,
                &create_event(&event_id, "remind me", SourceTrust::Observed),
                &word_cue(&[word]),
            );
            assert!(
                matches!(result, Err(IntentionError::CommonWord(found)) if found == entry),
                "{word:?} must be refused as the common word {entry:?}, got {result:?}"
            );
            assert_nothing_stored(&conn, &event_id);
        }
        let pieces: Vec<String> = event_words("\u{130}T'S").into_iter().collect();
        assert_eq!(pieces, ["it", "s"]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn small_i_with_a_separate_dot_is_refused_and_splits() {
        use super::event_words;
        let path = intention_path("fold-separate-dot");
        let conn = open(&path).expect("open");
        let result = intend(
            &conn,
            &create_event("evt_fold_dot", "remind me", SourceTrust::Observed),
            &word_cue(&["i\u{307}stanbul"]),
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid(
                "words: each word must be 1 to 64 letters or digits"
            ))
        ));
        assert_nothing_stored(&conn, "evt_fold_dot");
        let pieces: Vec<String> = event_words("deploy i\u{307}stanbul").into_iter().collect();
        assert_eq!(pieces, ["deploy", "i", "stanbul"]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn cue_words_and_event_words_fold_the_same_way() {
        use super::{check_words, event_words, fold_word};
        let mut checked = 0;
        for code in 0..=0x10FFFF_u32 {
            let Some(letter) = char::from_u32(code) else { continue };
            if !letter.is_alphanumeric() {
                continue;
            }
            let word = format!("{letter}zz");
            let pieces: Vec<String> = event_words(&word).into_iter().collect();
            match check_words(&[word.as_str()]) {
                Ok(stored) => {
                    assert!(stored.chars().all(char::is_alphanumeric), "U+{code:04X}: {stored:?}");
                    assert_eq!(fold_word(&stored), stored, "U+{code:04X}: fold twice");
                    assert_eq!(pieces, std::slice::from_ref(&stored), "U+{code:04X}: event side");
                }
                Err(IntentionError::Invalid(
                    "words: each word must be 1 to 64 letters or digits",
                )) => {
                    assert!(pieces.len() > 1, "U+{code:04X}: refused, yet one piece {pieces:?}");
                }
                Err(error) => panic!("U+{code:04X}: {error:?}"),
            }
            checked += 1;
        }
        assert!(checked > 100_000, "only {checked} letters and digits checked");
    }

    #[test]
    fn fold_leaves_every_word_stored_before_unchanged() {
        use super::fold_word;
        let mut refused_before = Vec::new();
        for code in 0..=0x10FFFF_u32 {
            let Some(letter) = char::from_u32(code) else { continue };
            if !letter.is_alphanumeric() {
                continue;
            }
            let lower = letter.to_lowercase().to_string();
            if lower.chars().all(char::is_alphanumeric) {
                assert_eq!(fold_word(&lower), lower, "U+{code:04X}");
            } else {
                refused_before.push(code);
            }
        }
        assert_eq!(refused_before, [0x130]);
    }

    /// Not a test. One of `ack_intention`, `cancel_intention`, `rearm_intention`.
    type RequestCall = fn(
        &rusqlite::Connection,
        &NewSourceEvent<'_>,
        &str,
    ) -> Result<super::RequestReport, IntentionError>;

    /// Not a test. An ack, cancel, or re-arm request of `prn_abhishek` on
    /// `claude-code` at `2026-11-11T09:00:00Z`, with body `done`.
    fn request_event<'a>(
        event_id: &'a str,
        kind: &'a str,
        source_trust: SourceTrust,
    ) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id,
            body: "done",
            occurred_at: "2026-11-11T09:00:00Z",
            session_id: "ses_int",
            task_id: "tsk_int",
            trace_ids: "[]",
            contract_version: CONTRACT_VERSION,
            kind,
            principal_id: "prn_abhishek",
            audience: "claude-code",
            source_trust,
        }
    }

    /// Not a test. The `intention_id` a request's `intention_ref` row names.
    fn ref_target(conn: &rusqlite::Connection, event_id: &str) -> Option<String> {
        use rusqlite::OptionalExtension;
        conn.query_row(
            "SELECT intention_id FROM intention_ref WHERE event_id = ?1",
            (event_id,),
            |row| row.get(0),
        )
        .optional()
        .expect("read ref")
    }

    /// Not a test. The `(principal_id, audience, word)` index rows of one
    /// intention, sorted.
    fn index_words(conn: &rusqlite::Connection, intention_id: &str) -> Vec<(String, String, String)> {
        let mut statement = conn
            .prepare(
                "SELECT principal_id, audience, word FROM intention_word
                 WHERE intention_id = ?1 ORDER BY principal_id, audience, word",
            )
            .expect("prepare");
        let rows = statement
            .query_map((intention_id,), |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("query");
        rows.map(|row| row.expect("row")).collect()
    }

    /// Not a test. `index_words` of a reminder of `prn_abhishek` on
    /// `claude-code` that waits on `words`.
    fn indexed(words: &[&str]) -> Vec<(String, String, String)> {
        words
            .iter()
            .map(|word| ("prn_abhishek".to_string(), "claude-code".to_string(), word.to_string()))
            .collect()
    }

    /// Not a test. How many source events are stored.
    fn event_count(conn: &rusqlite::Connection) -> i64 {
        conn.query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))
            .expect("count events")
    }

    /// Not a test. A word reminder `intention_id` on `deploy` and `staging`,
    /// fired by `trigger_id` (body `deploy to staging`).
    fn create_fired(conn: &rusqlite::Connection, intention_id: &str, body: &str, trigger_id: &str) {
        create_words(conn, intention_id, body, &word_cue(&["deploy", "staging"]));
        append_new(conn, &cue_event(trigger_id, "deploy to staging"));
        assert_eq!(fire_state(conn, intention_id), fired_by(trigger_id));
    }

    /// Not a test. Turns a stored, refused request into an accepted one that
    /// names `target`, as no call can (another pair's request is refused).
    /// Erasure (P08) or a bug could leave such rows; the joins must not trust
    /// them.
    fn accept_as_ref(conn: &rusqlite::Connection, event_id: &str, target: &str) {
        conn.execute(
            "UPDATE intention_outcome SET outcome = 'accepted', reason = NULL WHERE event_id = ?1",
            (event_id,),
        )
        .expect("accept");
        conn.execute(
            "UPDATE intention_ref SET intention_id = ?2 WHERE event_id = ?1",
            (event_id, target),
        )
        .expect("retarget");
    }

    #[test]
    fn untrusted_ack_cancel_and_rearm_are_stored_and_refused() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-untrusted");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_ut_1", "check the migration", "evt_ut_e1");
        create_time(&conn, "evt_ut_2", "call the vendor back", "2026-11-10T09:00:00Z");
        let before = due_page(&conn, "2026-11-11T09:00:00Z");
        assert_eq!(before.items.len(), 2);
        let calls: [(RequestCall, &str, &str, &str); 4] = [
            (ack_intention, "intention.ack", "evt_ut_a", "evt_ut_1"),
            (cancel_intention, "intention.cancel", "evt_ut_c1", "evt_ut_1"),
            (cancel_intention, "intention.cancel", "evt_ut_c2", "evt_ut_2"),
            (rearm_intention, "intention.rearm", "evt_ut_r", "evt_ut_1"),
        ];
        for (call, kind, event_id, target) in calls {
            let report = call(&conn, &request_event(event_id, kind, SourceTrust::Untrusted), target)
                .expect("request");
            assert_eq!(report, RequestReport::Refused(RequestRefusal::Untrusted), "{event_id}");
            let meta = read_event_meta(&conn, event_id).expect("meta").expect("stored");
            assert_eq!((meta.kind.as_str(), meta.source_trust.as_str()), (kind, "untrusted"));
            assert_eq!(ref_target(&conn, event_id).as_deref(), Some(target));
            assert_eq!(
                read_outcome(&conn, event_id),
                Some(("refused".to_string(), Some("untrusted".to_string()), None))
            );
        }
        // A missing id and another pair's id get the same answer.
        let other = intend(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                ..create_event("evt_ut_o", "call the vendor back", SourceTrust::Observed)
            },
            &IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" },
        )
        .expect("other pair's intend");
        assert_eq!(other, IntendReport::Created);
        let calls: [(RequestCall, &str, &str, &str); 3] = [
            (ack_intention, "intention.ack", "evt_ut_m1", "evt_ut_missing"),
            (cancel_intention, "intention.cancel", "evt_ut_m2", "evt_ut_o"),
            (rearm_intention, "intention.rearm", "evt_ut_m3", "evt_ut_missing"),
        ];
        for (call, kind, event_id, target) in calls {
            let report = call(&conn, &request_event(event_id, kind, SourceTrust::Untrusted), target)
                .expect("request");
            assert_eq!(report, RequestReport::Refused(RequestRefusal::Untrusted), "{event_id}");
            assert_eq!(
                read_outcome(&conn, event_id),
                Some(("refused".to_string(), Some("untrusted".to_string()), None))
            );
        }
        assert_eq!(fire_state(&conn, "evt_ut_1"), fired_by("evt_ut_e1"));
        assert_eq!(fire_state(&conn, "evt_ut_2"), dormant());
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z"), before);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn trusted_ack_takes_effect_once() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-ack");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_ta_1", "check the migration", "evt_ta_e1");
        let events = event_count(&conn);
        let report = ack_intention(
            &conn,
            &request_event("evt_ta_a", "intention.ack", SourceTrust::Verified),
            "evt_ta_1",
        )
        .expect("ack");
        assert_eq!(report, RequestReport::Accepted);
        assert_eq!(event_count(&conn), events + 1);
        assert_eq!(
            fire_state(&conn, "evt_ta_1"),
            ("acked".to_string(), Some("evt_ta_e1".to_string()))
        );
        assert_eq!(read_outcome(&conn, "evt_ta_a"), Some(("accepted".to_string(), None, None)));
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
        let again = ack_intention(
            &conn,
            &request_event("evt_ta_a", "intention.ack", SourceTrust::Verified),
            "evt_ta_1",
        )
        .expect("repeat");
        assert_eq!(again, RequestReport::AlreadyStored);
        assert_eq!(event_count(&conn), events + 1);
        let calls: [(RequestCall, &str, &str); 3] = [
            (ack_intention, "intention.ack", "evt_ta_b"),
            (cancel_intention, "intention.cancel", "evt_ta_c"),
            (rearm_intention, "intention.rearm", "evt_ta_r"),
        ];
        for (call, kind, event_id) in calls {
            let report = call(&conn, &request_event(event_id, kind, SourceTrust::Observed), "evt_ta_1")
                .expect("request");
            assert_eq!(report, RequestReport::Refused(RequestRefusal::Closed), "{event_id}");
            assert_eq!(
                read_outcome(&conn, event_id),
                Some(("refused".to_string(), Some("closed".to_string()), None))
            );
        }
        assert_eq!(
            fire_state(&conn, "evt_ta_1"),
            ("acked".to_string(), Some("evt_ta_e1".to_string()))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn ack_of_a_dormant_reminder_waits_until_it_is_due() {
        use super::{ack_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-ack-due");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_ad_t", "call the vendor back", "2026-11-11T09:00:00Z");
        create_words(&conn, "evt_ad_w", "check the migration", &word_cue(&["deploy", "staging"]));
        create_words(
            &conn,
            "evt_ad_x",
            "check the invoice",
            &IntentionCue::Words {
                words: &["invoice"],
                task_scope: None,
                expires_at: Some("2026-11-11T09:00:00Z"),
            },
        );
        let ack = |event_id: &str, occurred_at: &str, target: &str| {
            ack_intention(
                &conn,
                &NewSourceEvent {
                    occurred_at,
                    ..request_event(event_id, "intention.ack", SourceTrust::Observed)
                },
                target,
            )
            .expect("ack")
        };
        let not_due = RequestReport::Refused(RequestRefusal::NotDue);
        assert_eq!(ack("evt_ad_a1", "2026-11-11T08:59:59Z", "evt_ad_t"), not_due);
        assert_eq!(ack("evt_ad_a2", "2026-11-11T09:00:00Z", "evt_ad_t"), RequestReport::Accepted);
        assert_eq!(ack("evt_ad_a3", "2026-12-01T00:00:00Z", "evt_ad_w"), not_due);
        assert_eq!(index_words(&conn, "evt_ad_w"), indexed(&["deploy", "staging"]));
        assert_eq!(ack("evt_ad_a4", "2026-11-11T08:59:59Z", "evt_ad_x"), not_due);
        assert_eq!(ack("evt_ad_a5", "2026-11-12T09:00:00+00:00", "evt_ad_x"), not_due);
        assert_eq!(index_words(&conn, "evt_ad_x"), indexed(&["invoice"]));
        assert_eq!(ack("evt_ad_a6", "2026-11-11T09:00:00Z", "evt_ad_x"), RequestReport::Accepted);
        assert_eq!(
            read_outcome(&conn, "evt_ad_a1"),
            Some(("refused".to_string(), Some("not_due".to_string()), None))
        );
        assert_eq!(fire_state(&conn, "evt_ad_t"), ("acked".to_string(), None));
        assert_eq!(fire_state(&conn, "evt_ad_w"), dormant());
        assert_eq!(fire_state(&conn, "evt_ad_x"), ("acked".to_string(), None));
        assert_eq!(index_words(&conn, "evt_ad_x"), vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn cancel_works_from_dormant_and_fired() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-cancel");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_cn_1", "check the invoice", &word_cue(&["invoice", "audit"]));
        create_words(&conn, "evt_cn_4", "pay the invoice", &word_cue(&["invoice", "review"]));
        create_fired(&conn, "evt_cn_2", "check the migration", "evt_cn_e1");
        create_time(&conn, "evt_cn_3", "call the vendor back", "2026-11-20T09:00:00Z");
        let cancel = |event_id: &str, target: &str| {
            cancel_intention(
                &conn,
                &request_event(event_id, "intention.cancel", SourceTrust::Verified),
                target,
            )
            .expect("cancel")
        };
        assert_eq!(cancel("evt_cn_c1", "evt_cn_1"), RequestReport::Accepted);
        assert_eq!(fire_state(&conn, "evt_cn_1"), ("cancelled".to_string(), None));
        assert_eq!(index_words(&conn, "evt_cn_1"), vec![]);
        // A live reminder that shares the word `invoice` keeps its rows.
        assert_eq!(index_words(&conn, "evt_cn_4"), indexed(&["invoice", "review"]));
        assert_eq!(cancel("evt_cn_c2", "evt_cn_2"), RequestReport::Accepted);
        assert_eq!(
            fire_state(&conn, "evt_cn_2"),
            ("cancelled".to_string(), Some("evt_cn_e1".to_string()))
        );
        assert_eq!(
            next_due_at(&conn, "prn_abhishek", "claude-code", "2026-11-11T09:00:00Z")
                .expect("next")
                .as_deref(),
            Some("2026-11-20T09:00:00Z")
        );
        assert_eq!(cancel("evt_cn_c3", "evt_cn_3"), RequestReport::Accepted);
        assert_eq!(fire_state(&conn, "evt_cn_3"), ("cancelled".to_string(), None));
        assert_eq!(
            next_due_at(&conn, "prn_abhishek", "claude-code", "2026-11-11T09:00:00Z").expect("next"),
            None
        );
        assert_eq!(
            cancel("evt_cn_c4", "evt_cn_1"),
            RequestReport::Refused(RequestRefusal::Closed)
        );
        // A cancelled reminder stays closed: no trusted re-arm or ack opens it.
        let rearm = request_event("evt_cn_r1", "intention.rearm", SourceTrust::Verified);
        assert_eq!(
            rearm_intention(&conn, &rearm, "evt_cn_2").expect("rearm"),
            RequestReport::Refused(RequestRefusal::Closed)
        );
        let ack = request_event("evt_cn_a1", "intention.ack", SourceTrust::Verified);
        assert_eq!(
            ack_intention(&conn, &ack, "evt_cn_2").expect("ack"),
            RequestReport::Refused(RequestRefusal::Closed)
        );
        assert_eq!(
            fire_state(&conn, "evt_cn_2"),
            ("cancelled".to_string(), Some("evt_cn_e1".to_string()))
        );
        assert_eq!(due_page(&conn, "2026-11-30T09:00:00Z").items, vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rearm_returns_only_a_fired_reminder_to_dormant() {
        use super::{rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-rearm");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_ra_1", "check the invoice", &word_cue(&["invoice", "audit"]));
        create_fired(&conn, "evt_ra_2", "check the migration", "evt_ra_e1");
        let rearm = |event_id: &str, target: &str| {
            rearm_intention(
                &conn,
                &request_event(event_id, "intention.rearm", SourceTrust::Observed),
                target,
            )
            .expect("rearm")
        };
        assert_eq!(
            rearm("evt_ra_r1", "evt_ra_1"),
            RequestReport::Refused(RequestRefusal::NotFired)
        );
        assert_eq!(
            read_outcome(&conn, "evt_ra_r1"),
            Some(("refused".to_string(), Some("not_fired".to_string()), None))
        );
        assert_eq!(fire_state(&conn, "evt_ra_1"), dormant());
        create_time(&conn, "evt_ra_3", "call the vendor back", "2026-11-20T09:00:00Z");
        create_words(
            &conn,
            "evt_ra_4",
            "pay the bill",
            &IntentionCue::Words {
                words: &["bill", "payment"],
                task_scope: None,
                expires_at: Some("2026-11-20T09:00:00Z"),
            },
        );
        for (event_id, target) in [("evt_ra_r3", "evt_ra_3"), ("evt_ra_r4", "evt_ra_4")] {
            assert_eq!(rearm(event_id, target), RequestReport::Refused(RequestRefusal::NotFired));
            assert_eq!(fire_state(&conn, target), dormant());
        }
        assert_eq!(index_words(&conn, "evt_ra_2"), vec![]);
        assert_eq!(rearm("evt_ra_r2", "evt_ra_2"), RequestReport::Accepted);
        assert_eq!(fire_state(&conn, "evt_ra_2"), dormant());
        assert_eq!(index_words(&conn, "evt_ra_2"), indexed(&["deploy", "staging"]));
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
        // The rows it wrote belong to the reminder's own pair.
        for (principal_id, audience) in [("prn_other", "claude-code"), ("prn_abhishek", "light-harness")] {
            append_new(
                &conn,
                &NewSourceEvent {
                    principal_id,
                    audience,
                    ..cue_event(&format!("evt_ra_x_{principal_id}_{audience}"), "deploy to staging")
                },
            );
        }
        assert_eq!(fire_state(&conn, "evt_ra_2"), dormant());
        append_new(&conn, &cue_event("evt_ra_e2", "deploy to staging again"));
        assert_eq!(fire_state(&conn, "evt_ra_2"), fired_by("evt_ra_e2"));
        assert_eq!(index_words(&conn, "evt_ra_2"), vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rearmed_reminder_fires_only_on_events_after_the_rearm() {
        use super::{fire_word_cues, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-rearm-seq");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_rs_1", "check the migration", "evt_rs_e1");
        append_new(&conn, &cue_event("evt_rs_e2", "worker started"));
        let rearm = |event_id: &str, source_trust: SourceTrust| {
            rearm_intention(
                &conn,
                &request_event(event_id, "intention.rearm", source_trust),
                "evt_rs_1",
            )
            .expect("rearm")
        };
        assert_eq!(rearm("evt_rs_r1", SourceTrust::Verified), RequestReport::Accepted);
        // Events stored before the re-arm, matched again as F-50's rebuild
        // would, fire nothing.
        fire_word_cues(&conn, &cue_event("evt_rs_e1", "deploy to staging")).expect("match e1");
        fire_word_cues(&conn, &cue_event("evt_rs_e2", "deploy to staging")).expect("match e2");
        assert_eq!(fire_state(&conn, "evt_rs_1"), dormant());
        // A refused re-arm does not move the point after which events count.
        append_new(&conn, &cue_event("evt_rs_e3", "worker stopped"));
        assert_eq!(
            rearm("evt_rs_r2", SourceTrust::Untrusted),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        fire_word_cues(&conn, &cue_event("evt_rs_e3", "deploy to staging")).expect("match e3");
        assert_eq!(fire_state(&conn, "evt_rs_1"), fired_by("evt_rs_e3"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn requests_about_another_pairs_intention_look_like_a_missing_one() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-pairs");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_rp_1", "check the migration", "evt_rp_e1");
        let calls: [(RequestCall, &str); 3] = [
            (ack_intention, "intention.ack"),
            (cancel_intention, "intention.cancel"),
            (rearm_intention, "intention.rearm"),
        ];
        let mut n = 0;
        for (principal_id, audience, target) in [
            ("prn_other", "claude-code", "evt_rp_1"),
            ("prn_abhishek", "light-harness", "evt_rp_1"),
            ("prn_abhishek", "claude-code", "evt_rp_missing"),
        ] {
            for (call, kind) in calls {
                n += 1;
                let event_id = format!("evt_rp_q{n}");
                let report = call(
                    &conn,
                    &NewSourceEvent {
                        principal_id,
                        audience,
                        ..request_event(&event_id, kind, SourceTrust::Verified)
                    },
                    target,
                )
                .expect("request");
                assert_eq!(
                    report,
                    RequestReport::Refused(RequestRefusal::NotFound),
                    "{principal_id} {audience} {kind}"
                );
                assert_eq!(
                    read_outcome(&conn, &event_id),
                    Some(("refused".to_string(), Some("not_found".to_string()), None))
                );
            }
        }
        assert_eq!(fire_state(&conn, "evt_rp_1"), fired_by("evt_rp_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn malformed_requests_store_nothing() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-malformed");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_rm_1", "check the migration", "evt_rm_e1");
        let assert_absent = |event_id: &str| {
            assert_eq!(read_source_event(&conn, event_id).expect("read"), None, "{event_id}");
            assert_eq!(ref_target(&conn, event_id), None, "{event_id}");
            assert_eq!(read_outcome(&conn, event_id), None, "{event_id}");
        };
        let wrong_kind: [(RequestCall, &str, &'static str); 3] = [
            (ack_intention, "intention.cancel", "kind: must be intention.ack"),
            (cancel_intention, "intention.rearm", "kind: must be intention.cancel"),
            (rearm_intention, "intention.ack", "kind: must be intention.rearm"),
        ];
        for (call, kind, message) in wrong_kind {
            let result = call(&conn, &request_event("evt_rm_k", kind, SourceTrust::Verified), "evt_rm_1");
            assert!(matches!(result, Err(IntentionError::Invalid(m)) if m == message), "{message}");
            assert_absent("evt_rm_k");
        }
        let long = "x".repeat(4097);
        let result = cancel_intention(
            &conn,
            &NewSourceEvent {
                body: &long,
                ..request_event("evt_rm_b", "intention.cancel", SourceTrust::Verified)
            },
            "evt_rm_1",
        );
        assert!(matches!(result, Err(IntentionError::Invalid("body: must be at most 4096 bytes"))));
        assert_absent("evt_rm_b");
        // 4096 characters but 4097 bytes: the limit counts bytes.
        let wide = format!("{}\u{e9}", "x".repeat(4095));
        assert_eq!((wide.chars().count(), wide.len()), (4096, 4097));
        let result = cancel_intention(
            &conn,
            &NewSourceEvent {
                body: &wide,
                ..request_event("evt_rm_w", "intention.cancel", SourceTrust::Verified)
            },
            "evt_rm_1",
        );
        assert!(matches!(result, Err(IntentionError::Invalid("body: must be at most 4096 bytes"))));
        assert_absent("evt_rm_w");
        // Taken ids: the reminder's own create, a consumer event, this pair's
        // ack sent again as a cancel, and another pair's cancel.
        assert_eq!(
            ack_intention(&conn, &request_event("evt_rm_a", "intention.ack", SourceTrust::Untrusted), "evt_rm_1")
                .expect("ack"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        cancel_intention(
            &conn,
            &NewSourceEvent {
                principal_id: "prn_other",
                ..request_event("evt_rm_o", "intention.cancel", SourceTrust::Verified)
            },
            "evt_rm_x",
        )
        .expect("other pair's cancel");
        for (event_id, kind, principal_id) in [
            ("evt_rm_1", "intention.cancel", "prn_abhishek"),
            ("evt_rm_e1", "intention.cancel", "prn_abhishek"),
            ("evt_rm_a", "intention.cancel", "prn_abhishek"),
            ("evt_rm_o", "intention.cancel", "prn_abhishek"),
        ] {
            let result = cancel_intention(
                &conn,
                &NewSourceEvent {
                    principal_id,
                    ..request_event(event_id, kind, SourceTrust::Verified)
                },
                "evt_rm_1",
            );
            assert!(
                matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                "{event_id}"
            );
        }
        assert_eq!(ref_target(&conn, "evt_rm_1"), None);
        assert_eq!(ref_target(&conn, "evt_rm_e1"), None);
        assert_eq!(ref_target(&conn, "evt_rm_o").as_deref(), Some("evt_rm_x"));
        assert_eq!(fire_state(&conn, "evt_rm_1"), fired_by("evt_rm_e1"));
        // A body of exactly 4096 bytes, or an empty one, is well formed.
        let full = "x".repeat(4096);
        assert_eq!(
            rearm_intention(
                &conn,
                &NewSourceEvent {
                    body: &full,
                    ..request_event("evt_rm_full", "intention.rearm", SourceTrust::Untrusted)
                },
                "evt_rm_1",
            )
            .expect("full body"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        assert_eq!(
            ack_intention(
                &conn,
                &NewSourceEvent {
                    body: "",
                    ..request_event("evt_rm_empty", "intention.ack", SourceTrust::Verified)
                },
                "evt_rm_1",
            )
            .expect("empty body"),
            RequestReport::Accepted
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_of_a_request_returns_its_first_answer() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-repeat");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_rr_1", "call the vendor back", "2026-11-11T09:00:00Z");
        create_time(&conn, "evt_rr_2", "renew the domain", "2026-11-11T09:00:00Z");
        let early = NewSourceEvent {
            occurred_at: "2026-11-11T08:00:00Z",
            ..request_event("evt_rr_a1", "intention.ack", SourceTrust::Observed)
        };
        let not_due = RequestReport::Refused(RequestRefusal::NotDue);
        assert_eq!(ack_intention(&conn, &early, "evt_rr_1").expect("ack"), not_due);
        // The same id again, now dated after the due time: the first answer.
        let events = event_count(&conn);
        let late = NewSourceEvent {
            occurred_at: "2026-11-11T10:00:00Z",
            ..request_event("evt_rr_a1", "intention.ack", SourceTrust::Observed)
        };
        assert_eq!(ack_intention(&conn, &late, "evt_rr_1").expect("repeat"), not_due);
        assert_eq!(event_count(&conn), events);
        assert_eq!(fire_state(&conn, "evt_rr_1"), dormant());
        let accepted = request_event("evt_rr_a2", "intention.ack", SourceTrust::Observed);
        assert_eq!(ack_intention(&conn, &accepted, "evt_rr_1").expect("ack"), RequestReport::Accepted);
        assert_eq!(
            ack_intention(&conn, &accepted, "evt_rr_1").expect("repeat"),
            RequestReport::AlreadyStored
        );
        // A repeat naming another target is still the first request: the
        // other reminder is not touched.
        assert_eq!(
            ack_intention(&conn, &accepted, "evt_rr_2").expect("repeat, other target"),
            RequestReport::AlreadyStored
        );
        assert_eq!(fire_state(&conn, "evt_rr_2"), dormant());
        assert_eq!(ref_target(&conn, "evt_rr_a2").as_deref(), Some("evt_rr_1"));
        let missing = request_event("evt_rr_n", "intention.cancel", SourceTrust::Verified);
        assert_eq!(
            cancel_intention(&conn, &missing, "evt_rr_missing").expect("cancel"),
            RequestReport::Refused(RequestRefusal::NotFound)
        );
        let untrusted = request_event("evt_rr_u", "intention.ack", SourceTrust::Untrusted);
        assert_eq!(
            ack_intention(&conn, &untrusted, "evt_rr_1").expect("ack"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        let events = event_count(&conn);
        // Another pair, the same pair with another kind, or the same request
        // with another trust cannot replay it: an untrusted replay of a
        // trusted request learns nothing about what it named.
        for (principal_id, audience) in [("prn_other", "claude-code"), ("prn_abhishek", "light-harness")] {
            let result = ack_intention(
                &conn,
                &NewSourceEvent {
                    principal_id,
                    audience,
                    ..request_event("evt_rr_a1", "intention.ack", SourceTrust::Observed)
                },
                "evt_rr_1",
            );
            assert!(matches!(result, Err(IntentionError::Invalid("event_id: already used"))));
        }
        let result = rearm_intention(
            &conn,
            &request_event("evt_rr_a1", "intention.rearm", SourceTrust::Observed),
            "evt_rr_1",
        );
        assert!(matches!(result, Err(IntentionError::Invalid("event_id: already used"))));
        for (event_id, source_trust) in [
            ("evt_rr_a2", SourceTrust::Untrusted),
            ("evt_rr_a2", SourceTrust::Verified),
            ("evt_rr_a1", SourceTrust::Untrusted),
        ] {
            let result = ack_intention(
                &conn,
                &request_event(event_id, "intention.ack", source_trust),
                "evt_rr_1",
            );
            assert!(
                matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                "{event_id} {source_trust:?}"
            );
        }
        for source_trust in [SourceTrust::Untrusted, SourceTrust::Observed] {
            let result = cancel_intention(
                &conn,
                &request_event("evt_rr_n", "intention.cancel", source_trust),
                "evt_rr_missing",
            );
            assert!(
                matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                "{source_trust:?}"
            );
        }
        for source_trust in [SourceTrust::Verified, SourceTrust::Observed] {
            let result = ack_intention(
                &conn,
                &request_event("evt_rr_u", "intention.ack", source_trust),
                "evt_rr_1",
            );
            assert!(
                matches!(result, Err(IntentionError::Invalid("event_id: already used"))),
                "{source_trust:?}"
            );
        }
        assert_eq!(event_count(&conn), events);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn request_report_carries_no_action() {
        use super::{RequestRefusal, RequestReport};
        // No wildcard arm: a new variant, or one that carries data such as a
        // lease or a command, fails to compile here (FR-30, contract case 9).
        let reports = [
            RequestReport::Accepted,
            RequestReport::AlreadyStored,
            RequestReport::Refused(RequestRefusal::Untrusted),
            RequestReport::Refused(RequestRefusal::NotFound),
            RequestReport::Refused(RequestRefusal::Closed),
            RequestReport::Refused(RequestRefusal::NotDue),
            RequestReport::Refused(RequestRefusal::NotFired),
        ];
        let names: Vec<&str> = reports
            .into_iter()
            .map(|report| match report {
                RequestReport::Accepted => "accepted",
                RequestReport::AlreadyStored => "already_stored",
                RequestReport::Refused(RequestRefusal::Untrusted) => "untrusted",
                RequestReport::Refused(RequestRefusal::NotFound) => "not_found",
                RequestReport::Refused(RequestRefusal::Closed) => "closed",
                RequestReport::Refused(RequestRefusal::NotDue) => "not_due",
                RequestReport::Refused(RequestRefusal::NotFired) => "not_fired",
            })
            .collect();
        assert_eq!(
            names,
            vec!["accepted", "already_stored", "untrusted", "not_found", "closed", "not_due", "not_fired"]
        );
    }

    #[test]
    fn commission_trigger_replayed_after_ack_fires_nothing() {
        use super::{ack_intention, fire_word_cues, RequestReport};
        let path = intention_path("com-ack");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_ca_1", "check the migration", "evt_ca_e1");
        let ack = request_event("evt_ca_a", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_ca_1").expect("ack"), RequestReport::Accepted);
        let trigger = cue_event("evt_ca_e1", "deploy to staging");
        assert_eq!(
            append_source_event(&conn, &trigger).expect("replay"),
            AppendReport::AlreadyStored
        );
        fire_word_cues(&conn, &trigger).expect("match the trigger again");
        append_new(&conn, &cue_event("evt_ca_e2", "deploy to staging"));
        assert_eq!(
            fire_state(&conn, "evt_ca_1"),
            ("acked".to_string(), Some("evt_ca_e1".to_string()))
        );
        assert_eq!(due_page(&conn, "2026-11-12T09:00:00Z").items, vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn commission_trigger_replayed_after_cancel_fires_nothing() {
        use super::{cancel_intention, fire_word_cues, RequestReport};
        let path = intention_path("com-cancel");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_cc_1", "check the migration", "evt_cc_e1");
        let cancel = request_event("evt_cc_c", "intention.cancel", SourceTrust::Verified);
        assert_eq!(cancel_intention(&conn, &cancel, "evt_cc_1").expect("cancel"), RequestReport::Accepted);
        let trigger = cue_event("evt_cc_e1", "deploy to staging");
        assert_eq!(
            append_source_event(&conn, &trigger).expect("replay"),
            AppendReport::AlreadyStored
        );
        fire_word_cues(&conn, &trigger).expect("match the trigger again");
        append_new(&conn, &cue_event("evt_cc_e2", "deploy to staging"));
        assert_eq!(
            fire_state(&conn, "evt_cc_1"),
            ("cancelled".to_string(), Some("evt_cc_e1".to_string()))
        );
        assert_eq!(due_page(&conn, "2026-11-12T09:00:00Z").items, vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn commission_trigger_after_an_unfired_expiry_fires_nothing() {
        use super::{ack_intention, RequestReport};
        let path = intention_path("com-expiry");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_ce_1",
            "check the invoice",
            &IntentionCue::Words {
                words: &["invoice", "audit"],
                task_scope: None,
                expires_at: Some("2026-11-10T12:00:00Z"),
            },
        );
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-10T12:00:00Z",
                ..cue_event("evt_ce_e1", "invoice audit")
            },
        );
        assert_eq!(fire_state(&conn, "evt_ce_1"), dormant());
        assert_eq!(
            due_order(&due_page(&conn, "2026-11-11T09:00:00Z")),
            vec![("evt_ce_1", DueReason::ExpiredUnfired)]
        );
        let ack = request_event("evt_ce_a", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_ce_1").expect("ack"), RequestReport::Accepted);
        // Delivered late, dated before the expiry: the ack has closed it.
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-10T11:00:00Z",
                ..cue_event("evt_ce_e2", "invoice audit")
            },
        );
        assert_eq!(fire_state(&conn, "evt_ce_1"), ("acked".to_string(), None));
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn late_dated_cue_fires_an_expired_reminder_until_it_is_acked() {
        use super::{ack_intention, RequestReport};
        // Memo D-057 Q3 and spec section 5: "late" is the event's own
        // occurred_at. An event dated before the expiry fires the reminder
        // even after the due list showed it as expired; the ack ends that.
        let path = intention_path("com-late-cue");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_cl_1",
            "check the invoice",
            &IntentionCue::Words {
                words: &["invoice", "audit"],
                task_scope: None,
                expires_at: Some("2026-11-10T12:00:00Z"),
            },
        );
        assert_eq!(
            due_order(&due_page(&conn, "2026-11-11T09:00:00Z")),
            vec![("evt_cl_1", DueReason::ExpiredUnfired)]
        );
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-10T11:00:00Z",
                ..cue_event("evt_cl_e1", "invoice audit")
            },
        );
        assert_eq!(fire_state(&conn, "evt_cl_1"), fired_by("evt_cl_e1"));
        assert_eq!(
            due_order(&due_page(&conn, "2026-11-11T09:00:00Z")),
            vec![("evt_cl_1", DueReason::Fired)]
        );
        let ack = request_event("evt_cl_a", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_cl_1").expect("ack"), RequestReport::Accepted);
        assert_eq!(due_page(&conn, "2026-11-11T09:00:00Z").items, vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn commission_cancel_and_cue_in_either_order_give_one_outcome() {
        use super::{cancel_intention, RequestReport};
        let path = intention_path("com-order");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_co_1", "check the migration", &word_cue(&["deploy", "staging"]));
        create_words(&conn, "evt_co_2", "check the invoice", &word_cue(&["invoice", "audit"]));
        // Cancel first, then the cue: cancelled, never fired.
        let cancel = request_event("evt_co_c1", "intention.cancel", SourceTrust::Verified);
        assert_eq!(cancel_intention(&conn, &cancel, "evt_co_1").expect("cancel"), RequestReport::Accepted);
        append_new(&conn, &cue_event("evt_co_e1", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_co_1"), ("cancelled".to_string(), None));
        // The cue first, then the cancel: fired once, then cancelled.
        append_new(&conn, &cue_event("evt_co_e2", "invoice audit"));
        assert_eq!(fire_state(&conn, "evt_co_2"), fired_by("evt_co_e2"));
        let cancel = request_event("evt_co_c2", "intention.cancel", SourceTrust::Verified);
        assert_eq!(cancel_intention(&conn, &cancel, "evt_co_2").expect("cancel"), RequestReport::Accepted);
        append_new(&conn, &cue_event("evt_co_e3", "invoice audit"));
        assert_eq!(
            fire_state(&conn, "evt_co_2"),
            ("cancelled".to_string(), Some("evt_co_e2".to_string()))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn commission_same_create_after_completion_is_a_duplicate() {
        use super::{ack_intention, cancel_intention, RequestReport};
        use super::IntentionRefusal;
        let path = intention_path("com-window");
        let conn = open(&path).expect("open");
        // One reminder closed by an ack, one by a cancel, both at
        // 2026-11-01T10:00:00Z.
        for (event_id, body, due_at) in [
            ("evt_cw_1", "call the vendor back", "2026-11-01T09:00:00Z"),
            ("evt_cw_2", "renew the domain", "2026-11-02T09:00:00Z"),
        ] {
            let report = intend(
                &conn,
                &NewSourceEvent {
                    occurred_at: "2026-10-31T10:00:00Z",
                    ..create_event(event_id, body, SourceTrust::Observed)
                },
                &IntentionCue::DueAt { due_at },
            )
            .expect("intend");
            assert_eq!(report, IntendReport::Created);
        }
        let closed_at = "2026-11-01T10:00:00Z";
        let ack = NewSourceEvent {
            occurred_at: closed_at,
            ..request_event("evt_cw_a", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &ack, "evt_cw_1").expect("ack"), RequestReport::Accepted);
        let cancel = NewSourceEvent {
            occurred_at: closed_at,
            ..request_event("evt_cw_c", "intention.cancel", SourceTrust::Verified)
        };
        assert_eq!(cancel_intention(&conn, &cancel, "evt_cw_2").expect("cancel"), RequestReport::Accepted);
        let again = |event_id: &str, body: &str, due_at: &str, occurred_at: &str| {
            intend(
                &conn,
                &NewSourceEvent {
                    occurred_at,
                    ..create_event(event_id, body, SourceTrust::Observed)
                },
                &IntentionCue::DueAt { due_at },
            )
            .expect("intend again")
        };
        for (n, existing, body, due_at) in [
            (1, "evt_cw_1", "call the vendor back", "2026-11-01T09:00:00Z"),
            (2, "evt_cw_2", "renew the domain", "2026-11-02T09:00:00Z"),
        ] {
            assert_eq!(
                again(&format!("evt_cw_{n}_in"), body, due_at, "2026-11-08T09:59:59Z"),
                IntendReport::Refused(IntentionRefusal::Duplicate { existing: existing.to_string() })
            );
            assert_eq!(
                again(&format!("evt_cw_{n}_out"), body, due_at, "2026-11-08T10:00:00Z"),
                IntendReport::Created
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn duplicate_window_needs_both_times_in_the_utc_form() {
        use super::{ack_intention, RequestReport};
        use super::IntentionRefusal;
        let path = intention_path("com-window-form");
        let conn = open(&path).expect("open");
        // Closed in the form, re-sent with a request time in another form.
        create_time(&conn, "evt_wf_1", "call the vendor back", "2026-11-10T09:00:00Z");
        let ack = request_event("evt_wf_a1", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_wf_1").expect("ack"), RequestReport::Accepted);
        // Closed with a time in another form, re-sent in the form.
        create_fired(&conn, "evt_wf_2", "check the migration", "evt_wf_e1");
        let odd = NewSourceEvent {
            occurred_at: "2026-11-11T09:00:00+00:00",
            ..request_event("evt_wf_a2", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &odd, "evt_wf_2").expect("ack"), RequestReport::Accepted);
        let time_cue = IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" };
        let words_cue = word_cue(&["deploy", "staging"]);
        for (event_id, body, cue, occurred_at, existing) in [
            ("evt_wf_3", "call the vendor back", &time_cue, "2026-12-30T09:00:00+00:00", "evt_wf_1"),
            ("evt_wf_4", "check the migration", &words_cue, "2026-12-30T09:00:00Z", "evt_wf_2"),
        ] {
            let report = intend(
                &conn,
                &NewSourceEvent { occurred_at, ..create_event(event_id, body, SourceTrust::Observed) },
                cue,
            )
            .expect("intend");
            assert_eq!(
                report,
                IntendReport::Refused(IntentionRefusal::Duplicate { existing: existing.to_string() }),
                "{event_id}"
            );
        }
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-12-30T09:00:00Z",
                ..create_event("evt_wf_5", "call the vendor back", SourceTrust::Observed)
            },
            &time_cue,
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn duplicate_window_starts_at_the_ack_not_a_rearm() {
        use super::{ack_intention, rearm_intention, RequestRefusal, RequestReport};
        use super::IntentionRefusal;
        let path = intention_path("com-window-rearm");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_wr_1", "check the migration", "evt_wr_e1");
        let rearm = NewSourceEvent {
            occurred_at: "2026-11-01T10:00:00Z",
            ..request_event("evt_wr_r", "intention.rearm", SourceTrust::Verified)
        };
        assert_eq!(rearm_intention(&conn, &rearm, "evt_wr_1").expect("rearm"), RequestReport::Accepted);
        append_new(&conn, &cue_event("evt_wr_e2", "deploy to staging"));
        let ack = NewSourceEvent {
            occurred_at: "2026-11-12T10:00:00Z",
            ..request_event("evt_wr_a", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &ack, "evt_wr_1").expect("ack"), RequestReport::Accepted);
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-15T10:00:00Z",
                ..create_event("evt_wr_2", "check the migration", SourceTrust::Observed)
            },
            &word_cue(&["deploy", "staging"]),
        )
        .expect("intend");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wr_1".to_string() })
        );
        // A refused ack, however old, does not close a reminder.
        create_words(&conn, "evt_wr_3", "check the rollback", &word_cue(&["rollback"]));
        append_new(&conn, &cue_event("evt_wr_e3", "rollback"));
        let refused = NewSourceEvent {
            occurred_at: "2026-11-01T10:00:00Z",
            ..request_event("evt_wr_a3", "intention.ack", SourceTrust::Untrusted)
        };
        assert_eq!(
            ack_intention(&conn, &refused, "evt_wr_3").expect("ack"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-15T10:00:00Z",
                ..create_event("evt_wr_4", "check the rollback", SourceTrust::Observed)
            },
            &word_cue(&["rollback"]),
        )
        .expect("intend");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wr_3".to_string() })
        );
        // Closed now by a trusted ack: the old refused ack still does not
        // start its window.
        let close = NewSourceEvent {
            occurred_at: "2026-11-12T10:00:00Z",
            ..request_event("evt_wr_a4", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &close, "evt_wr_3").expect("ack"), RequestReport::Accepted);
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-15T10:00:00Z",
                ..create_event("evt_wr_5", "check the rollback", SourceTrust::Observed)
            },
            &word_cue(&["rollback"]),
        )
        .expect("intend");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wr_3".to_string() })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn second_rearm_moves_the_point_again() {
        use super::{fire_word_cues, rearm_intention, RequestReport};
        let path = intention_path("req-rearm-twice");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_r2_1", "check the migration", "evt_r2_e1");
        let rearm = |event_id: &str| {
            rearm_intention(
                &conn,
                &request_event(event_id, "intention.rearm", SourceTrust::Verified),
                "evt_r2_1",
            )
            .expect("rearm")
        };
        assert_eq!(rearm("evt_r2_r1"), RequestReport::Accepted);
        append_new(&conn, &cue_event("evt_r2_e2", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_r2_1"), fired_by("evt_r2_e2"));
        append_new(&conn, &cue_event("evt_r2_e3", "worker started"));
        assert_eq!(rearm("evt_r2_r2"), RequestReport::Accepted);
        // Stored after the first re-arm but before the second: still too old.
        fire_word_cues(&conn, &cue_event("evt_r2_e3", "deploy to staging")).expect("match e3");
        fire_word_cues(&conn, &cue_event("evt_r2_e2", "deploy to staging")).expect("match e2");
        assert_eq!(fire_state(&conn, "evt_r2_1"), dormant());
        append_new(&conn, &cue_event("evt_r2_e4", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_r2_1"), fired_by("evt_r2_e4"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn another_reminders_rearm_does_not_move_this_ones_point() {
        use super::{fire_word_cues, rearm_intention, RequestReport};
        let path = intention_path("req-rearm-own");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_ro_1", "check the invoice", &word_cue(&["invoice", "audit"]));
        create_fired(&conn, "evt_ro_2", "check the migration", "evt_ro_e1");
        append_new(&conn, &cue_event("evt_ro_e2", "worker started"));
        let rearm = request_event("evt_ro_r", "intention.rearm", SourceTrust::Verified);
        assert_eq!(rearm_intention(&conn, &rearm, "evt_ro_2").expect("rearm"), RequestReport::Accepted);
        // evt_ro_e2 is after evt_ro_1's create; evt_ro_2's re-arm is not
        // evt_ro_1's.
        fire_word_cues(&conn, &cue_event("evt_ro_e2", "invoice audit")).expect("match e2");
        assert_eq!(fire_state(&conn, "evt_ro_1"), fired_by("evt_ro_e2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn foreign_rearm_row_never_moves_the_matchers_point() {
        use super::{fire_word_cues, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-rearm-foreign");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_fr_1", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_fr_e1", "worker started"));
        for (event_id, principal_id, audience) in [
            ("evt_fr_r1", "prn_other", "claude-code"),
            ("evt_fr_r2", "prn_abhishek", "light-harness"),
        ] {
            let report = rearm_intention(
                &conn,
                &NewSourceEvent {
                    principal_id,
                    audience,
                    ..request_event(event_id, "intention.rearm", SourceTrust::Verified)
                },
                "evt_fr_missing",
            )
            .expect("foreign rearm");
            assert_eq!(report, RequestReport::Refused(RequestRefusal::NotFound));
            accept_as_ref(&conn, event_id, "evt_fr_1");
        }
        fire_word_cues(&conn, &cue_event("evt_fr_e1", "deploy to staging")).expect("match e1");
        assert_eq!(fire_state(&conn, "evt_fr_1"), fired_by("evt_fr_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn foreign_ack_row_never_opens_the_duplicate_window() {
        use super::{ack_intention, RequestRefusal, RequestReport};
        use super::IntentionRefusal;
        let path = intention_path("req-window-foreign");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_fw_1", "call the vendor back", "2026-11-10T09:00:00Z");
        let ack = request_event("evt_fw_a", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_fw_1").expect("ack"), RequestReport::Accepted);
        for (event_id, principal_id, audience) in [
            ("evt_fw_f1", "prn_other", "claude-code"),
            ("evt_fw_f2", "prn_abhishek", "light-harness"),
        ] {
            let report = ack_intention(
                &conn,
                &NewSourceEvent {
                    occurred_at: "2026-10-01T09:00:00Z",
                    principal_id,
                    audience,
                    ..request_event(event_id, "intention.ack", SourceTrust::Verified)
                },
                "evt_fw_missing",
            )
            .expect("foreign ack");
            assert_eq!(report, RequestReport::Refused(RequestRefusal::NotFound));
            accept_as_ref(&conn, event_id, "evt_fw_1");
        }
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-12T09:00:00Z",
                ..create_event("evt_fw_2", "call the vendor back", SourceTrust::Observed)
            },
            &IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" },
        )
        .expect("intend");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_fw_1".to_string() })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_replays_a_recorded_fire_then_its_later_ack() {
        use super::{ack_intention, rebuild_intentions, RequestReport};
        // The rebuild replays the recorded fire while the reminder is dormant
        // again, with its later ack already in the log, then the ack: the
        // reminder ends acknowledged with the trigger it had live (ADR-016
        // addendum; this test replaced a direct `fire_word_cues` call).
        let path = intention_path("req-replay-ack");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_rp2_1", "check the migration", "evt_rp2_e1");
        let ack = request_event("evt_rp2_a", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_rp2_1").expect("ack"), RequestReport::Accepted);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(
            fire_state(&conn, "evt_rp2_1"),
            ("acked".to_string(), Some("evt_rp2_e1".to_string()))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn closed_expired_reminder_does_not_block_its_renewal() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestReport};
        // Owner, 2026-11-12 (F-49 ticket, the second review's question):
        // acknowledging or cancelling a reminder that expired with no
        // fired_by_event_id does not make it block its renewal again, as F-58
        // decided for an unacknowledged one. One that still has a
        // fired_by_event_id (it fired and was not re-armed) still blocks.
        use super::IntentionRefusal;
        let path = intention_path("req-renew-expired");
        let conn = open(&path).expect("open");
        let old = |words| IntentionCue::Words {
            words,
            task_scope: None,
            expires_at: Some("2026-11-10T12:00:00Z"),
        };
        create_words(&conn, "evt_rn_1", "check the invoice", &old(&["invoice", "audit"]));
        create_words(&conn, "evt_rn_2", "renew the domain", &old(&["domain", "renewal"]));
        create_words(&conn, "evt_rn_3", "check the migration", &old(&["deploy", "staging"]));
        create_words(&conn, "evt_rn_4", "pay the bill", &old(&["bill", "payment"]));
        append_new(&conn, &cue_event("evt_rn_e1", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_rn_3"), fired_by("evt_rn_e1"));
        let calls: [(RequestCall, &str, &str, &str); 4] = [
            (ack_intention, "intention.ack", "evt_rn_a1", "evt_rn_1"),
            (cancel_intention, "intention.cancel", "evt_rn_c2", "evt_rn_2"),
            (ack_intention, "intention.ack", "evt_rn_a3", "evt_rn_3"),
            (cancel_intention, "intention.cancel", "evt_rn_c4", "evt_rn_4"),
        ];
        for (call, kind, event_id, target) in calls {
            let report = call(&conn, &request_event(event_id, kind, SourceTrust::Verified), target)
                .expect("close");
            assert_eq!(report, RequestReport::Accepted, "{event_id}");
        }
        let renew = |event_id: &str, body: &str, words: &[&str], occurred_at: &str| {
            intend(
                &conn,
                &NewSourceEvent { occurred_at, ..create_event(event_id, body, SourceTrust::Observed) },
                &IntentionCue::Words {
                    words,
                    task_scope: None,
                    expires_at: Some("2026-11-20T12:00:00Z"),
                },
            )
            .expect("renew")
        };
        let at = "2026-11-11T10:00:00Z";
        assert_eq!(renew("evt_rn_1b", "check the invoice", &["invoice", "audit"], at), IntendReport::Created);
        assert_eq!(renew("evt_rn_2b", "renew the domain", &["domain", "renewal"], at), IntendReport::Created);
        assert_eq!(
            renew("evt_rn_3b", "check the migration", &["deploy", "staging"], at),
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rn_3".to_string() })
        );
        // A request time in another form skips nothing.
        assert_eq!(
            renew("evt_rn_4b", "pay the bill", &["bill", "payment"], "2026-11-11T10:00:00+00:00"),
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rn_4".to_string() })
        );
        // Expiry is judged at the new create's time, not at the cancel's:
        // cancelled before its expiry, renewed after it, within 7 days.
        create_words(&conn, "evt_rn_5", "send the weekly report", &old(&["weekly", "report"]));
        let early_cancel = NewSourceEvent {
            occurred_at: "2026-11-10T11:00:00Z",
            ..request_event("evt_rn_c5", "intention.cancel", SourceTrust::Verified)
        };
        assert_eq!(
            cancel_intention(&conn, &early_cancel, "evt_rn_5").expect("cancel"),
            RequestReport::Accepted
        );
        assert_eq!(renew("evt_rn_5b", "send the weekly report", &["weekly", "report"], at), IntendReport::Created);
        // Fired, re-armed, then expired and acknowledged: the re-arm cleared
        // fired_by_event_id, so it counts as expired without its cue.
        create_words(&conn, "evt_rn_6", "check the backup", &old(&["backup", "restore"]));
        append_new(&conn, &cue_event("evt_rn_e6", "backup restore"));
        assert_eq!(fire_state(&conn, "evt_rn_6"), fired_by("evt_rn_e6"));
        let rearm = request_event("evt_rn_r6", "intention.rearm", SourceTrust::Verified);
        assert_eq!(rearm_intention(&conn, &rearm, "evt_rn_6").expect("rearm"), RequestReport::Accepted);
        let ack = NewSourceEvent {
            occurred_at: "2026-11-11T09:30:00Z",
            ..request_event("evt_rn_a6", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &ack, "evt_rn_6").expect("ack"), RequestReport::Accepted);
        assert_eq!(renew("evt_rn_6b", "check the backup", &["backup", "restore"], at), IntendReport::Created);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fired_then_cancelled_reminder_past_its_expiry_still_blocks() {
        // Choice 14 skips only a closed reminder with no fired_by_event_id. One
        // that fired, and was cancelled after its expiry, still has one, so
        // its renewal within 7 days is a duplicate (fourth review, M7).
        use super::{cancel_intention, RequestReport};
        use super::IntentionRefusal;
        let path = intention_path("req-renew-fired-cancelled");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_fc_1",
            "check the migration",
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-10T12:00:00Z"),
            },
        );
        append_new(&conn, &cue_event("evt_fc_e1", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_fc_1"), fired_by("evt_fc_e1"));
        let cancel = request_event("evt_fc_c", "intention.cancel", SourceTrust::Verified);
        assert_eq!(cancel_intention(&conn, &cancel, "evt_fc_1").expect("cancel"), RequestReport::Accepted);
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-11T10:00:00Z",
                ..create_event("evt_fc_2", "check the migration", SourceTrust::Observed)
            },
            &IntentionCue::Words {
                words: &["deploy", "staging"],
                task_scope: None,
                expires_at: Some("2026-11-20T12:00:00Z"),
            },
        )
        .expect("renew");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_fc_1".to_string() })
        );
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. Every column of every row a query returns.
    type TableRows = Vec<Vec<rusqlite::types::Value>>;

    /// Not a test. Every row `sql` returns, each column as SQLite stored it.
    fn table_rows(conn: &rusqlite::Connection, sql: &str) -> TableRows {
        let mut statement = conn.prepare(sql).expect("prepare");
        let columns = statement.column_count();
        let rows = statement
            .query_map([], |row| {
                (0..columns)
                    .map(|column| row.get::<_, rusqlite::types::Value>(column))
                    .collect::<Result<Vec<_>, _>>()
            })
            .expect("query");
        rows.map(|row| row.expect("row")).collect()
    }

    /// Not a test. The two projections, every column of every row:
    /// `intention` by `intention_id`, then `intention_word` by its key.
    fn projection(conn: &rusqlite::Connection) -> Vec<TableRows> {
        vec![
            table_rows(conn, "SELECT * FROM intention ORDER BY intention_id"),
            table_rows(
                conn,
                "SELECT * FROM intention_word ORDER BY principal_id, audience, word, intention_id",
            ),
        ]
    }

    /// Not a test. The log tables and `sqlite_sequence` (the next `seq`),
    /// every column of every row; a rebuild must leave all of them as they are.
    fn log_record(conn: &rusqlite::Connection) -> Vec<TableRows> {
        vec![
            table_rows(conn, "SELECT * FROM source_event ORDER BY seq"),
            table_rows(conn, "SELECT * FROM intention_spec ORDER BY event_id"),
            table_rows(conn, "SELECT * FROM intention_ref ORDER BY event_id"),
            table_rows(conn, "SELECT * FROM intention_outcome ORDER BY event_id"),
            table_rows(conn, "SELECT * FROM sqlite_sequence ORDER BY name"),
        ]
    }

    /// Not a test. `intention_id state fired_by_event_id` (`-` for none) of
    /// every intention outside the pair `prn_cap`, by `intention_id`.
    fn state_lines(conn: &rusqlite::Connection) -> Vec<String> {
        let mut statement = conn
            .prepare(
                "SELECT intention_id || ' ' || state || ' ' || IFNULL(fired_by_event_id, '-')
                 FROM intention WHERE principal_id <> 'prn_cap' ORDER BY intention_id",
            )
            .expect("prepare");
        let rows = statement.query_map([], |row| row.get(0)).expect("query");
        rows.map(|row| row.expect("row")).collect()
    }

    /// Not a test. Spoils both projections, so only a real rebuild brings them
    /// back: every intention becomes `cancelled` with a made-up trigger, and
    /// the word index holds one made-up row.
    fn spoil_projection(conn: &rusqlite::Connection) {
        conn.execute_batch(
            "UPDATE intention SET state = 'cancelled', fired_by_event_id = 'evt_spoiled';
             DELETE FROM intention_word;
             INSERT INTO intention_word (principal_id, audience, word, intention_id)
             VALUES ('prn_abhishek', 'claude-code', 'spoiled', 'evt_spoiled');",
        )
        .expect("spoil");
    }

    #[test]
    fn rebuild_equals_live_after_a_scripted_sequence() {
        use super::{
            ack_intention, cancel_intention, rearm_intention, rebuild_intentions, IntentionRefusal,
            RequestRefusal, RequestReport,
        };
        let path = intention_path("rebuild-live");
        let conn = open(&path).expect("open");
        // 1. Fired, then acknowledged; a trusted re-arm after the ack is
        //    refused, and a refused re-arm never moves the matcher's point.
        create_fired(&conn, "evt_rb_c1", "check the migration", "evt_rb_e1");
        let ack = request_event("evt_rb_a1", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_rb_c1").expect("ack"), RequestReport::Accepted);
        let rearm = request_event("evt_rb_r1", "intention.rearm", SourceTrust::Verified);
        assert_eq!(
            rearm_intention(&conn, &rearm, "evt_rb_c1").expect("rearm"),
            RequestReport::Refused(RequestRefusal::Closed)
        );
        // 2. Fired, then cancelled; a cancel never moves the point either.
        create_words(&conn, "evt_rb_c2", "check the invoice", &word_cue(&["invoice", "audit"]));
        append_new(&conn, &cue_event("evt_rb_e2", "invoice audit done"));
        let cancel = request_event("evt_rb_x2", "intention.cancel", SourceTrust::Observed);
        assert_eq!(cancel_intention(&conn, &cancel, "evt_rb_c2").expect("cancel"), RequestReport::Accepted);
        // 3. Fired, re-armed, then fired again by a later cue.
        create_words(&conn, "evt_rb_c3", "write the rollback plan", &word_cue(&["rollback", "plan"]));
        append_new(&conn, &cue_event("evt_rb_e3", "rollback plan ready"));
        let rearm = request_event("evt_rb_r3", "intention.rearm", SourceTrust::Verified);
        assert_eq!(rearm_intention(&conn, &rearm, "evt_rb_c3").expect("rearm"), RequestReport::Accepted);
        append_new(&conn, &cue_event("evt_rb_e4", "rollback plan again"));
        // 4. Never fires. An untrusted cancel of it, whose body holds its
        //    words, and a duplicate of it are refused.
        create_words(&conn, "evt_rb_c4", "verify the backup", &word_cue(&["backup", "restore"]));
        let cancel = NewSourceEvent {
            body: "backup restore",
            ..request_event("evt_rb_u4", "intention.cancel", SourceTrust::Untrusted)
        };
        assert_eq!(
            cancel_intention(&conn, &cancel, "evt_rb_c4").expect("cancel"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        let report = intend(
            &conn,
            &create_event("evt_rb_d4", " Verify the backup", SourceTrust::Observed),
            &word_cue(&["restore", "backup"]),
        )
        .expect("duplicate");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rb_c4".to_string() })
        );
        // 5. A create's text, a refused re-arm's body, and an ack's body hold
        //    evt_rb_c4's words; none cues it. The scoped reminder sees only an
        //    event of another task.
        let report = intend(
            &conn,
            &create_event("evt_rb_c5", "backup restore drill", SourceTrust::Untrusted),
            &IntentionCue::Words {
                words: &["drill", "schedule"],
                task_scope: Some("tsk_drill"),
                expires_at: None,
            },
        )
        .expect("scoped");
        assert_eq!(report, IntendReport::Created);
        append_new(&conn, &cue_event("evt_rb_e5", "drill schedule set"));
        create_time(&conn, "evt_rb_c6", "call the vendor back", "2026-11-10T09:00:00Z");
        let rearm = NewSourceEvent {
            body: "backup restore",
            ..request_event("evt_rb_n6", "intention.rearm", SourceTrust::Verified)
        };
        assert_eq!(
            rearm_intention(&conn, &rearm, "evt_rb_c6").expect("rearm"),
            RequestReport::Refused(RequestRefusal::NotFired)
        );
        let ack = NewSourceEvent {
            body: "backup restore done",
            ..request_event("evt_rb_a6", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &ack, "evt_rb_c6").expect("ack"), RequestReport::Accepted);
        // 6. Expired before its cue: the cue is dated after the expiry.
        create_words(
            &conn,
            "evt_rb_c7",
            "send the quarterly report",
            &IntentionCue::Words {
                words: &["quarterly", "report"],
                task_scope: None,
                expires_at: Some("2026-11-10T00:00:00Z"),
            },
        );
        append_new(&conn, &cue_event("evt_rb_e7", "quarterly report sent"));
        // 7. Cancelled while dormant: its words leave the index, and a later
        //    cue fires nothing.
        create_words(&conn, "evt_rb_c9", "archive the logs", &word_cue(&["archive", "logs"]));
        let cancel = request_event("evt_rb_x9", "intention.cancel", SourceTrust::Verified);
        assert_eq!(cancel_intention(&conn, &cancel, "evt_rb_c9").expect("cancel"), RequestReport::Accepted);
        append_new(&conn, &cue_event("evt_rb_e10", "archive logs now"));
        // 8. A cue appended after the create but dated before it, whose
        //    event_id sorts before the create's: log order is `seq`.
        create_words(&conn, "evt_rb_c8", "renew the cert", &word_cue(&["cert", "renewal"]));
        append_new(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-01T00:00:00Z",
                ..cue_event("evt_rb_b8", "cert renewal due")
            },
        );
        // 9. Two other pairs wait on evt_rb_c1's words; each fires only from
        //    its own pair's event.
        for (event_id, principal_id, audience) in [
            ("evt_rb_h1", "prn_abhishek", "light-harness"),
            ("evt_rb_p1", "prn_other", "claude-code"),
        ] {
            let report = intend(
                &conn,
                &NewSourceEvent {
                    principal_id,
                    audience,
                    ..create_event(event_id, "check the migration", SourceTrust::Observed)
                },
                &word_cue(&["deploy", "staging"]),
            )
            .expect("other pair");
            assert_eq!(report, IntendReport::Created);
        }
        append_new(&conn, &cue_event("evt_rb_e9", "deploy to staging"));
        append_new(
            &conn,
            &NewSourceEvent {
                audience: "light-harness",
                ..cue_event("evt_rb_h2", "deploy to staging")
            },
        );
        // 10. A pair at the cap of 200: the next create is refused.
        for n in 0..=200 {
            let event_id = format!("evt_rb_cap_{n}");
            let word = format!("w{n}");
            let words = [word.as_str()];
            let report = intend(
                &conn,
                &NewSourceEvent {
                    principal_id: "prn_cap",
                    ..create_event(&event_id, "check the queue", SourceTrust::Observed)
                },
                &word_cue(&words),
            )
            .expect("cap");
            let expected = if n < 200 {
                IntendReport::Created
            } else {
                IntendReport::Refused(IntentionRefusal::OverCap)
            };
            assert_eq!(report, expected, "{event_id}");
        }
        let expected = [
            "evt_rb_c1 acked evt_rb_e1",
            "evt_rb_c2 cancelled evt_rb_e2",
            "evt_rb_c3 fired evt_rb_e4",
            "evt_rb_c4 dormant -",
            "evt_rb_c5 dormant -",
            "evt_rb_c6 acked -",
            "evt_rb_c7 dormant -",
            "evt_rb_c8 fired evt_rb_b8",
            "evt_rb_c9 cancelled -",
            "evt_rb_h1 fired evt_rb_h2",
            "evt_rb_p1 dormant -",
        ];
        assert_eq!(state_lines(&conn), expected);
        let live = projection(&conn);
        let record = log_record(&conn);
        let page = due_page(&conn, "2026-11-12T09:00:00Z");
        spoil_projection(&conn);
        assert_ne!(projection(&conn), live);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(state_lines(&conn), expected);
        assert_eq!(projection(&conn), live);
        assert_eq!(log_record(&conn), record);
        assert_eq!(due_page(&conn, "2026-11-12T09:00:00Z"), page);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_twice_equals_rebuild_once_and_the_rebuilt_index_fires() {
        use super::{rearm_intention, rebuild_intentions, RequestReport};
        let path = intention_path("rebuild-twice");
        let conn = open(&path).expect("open");
        rebuild_intentions(&conn).expect("rebuild an empty log");
        assert!(projection(&conn).iter().all(Vec::is_empty));
        // The re-arm of a reminder the replay leaves dormant: no event before
        // the re-arm fires it again, and its words are indexed only once.
        create_fired(&conn, "evt_rt_1", "check the migration", "evt_rt_e1");
        let rearm = request_event("evt_rt_r", "intention.rearm", SourceTrust::Verified);
        assert_eq!(rearm_intention(&conn, &rearm, "evt_rt_1").expect("rearm"), RequestReport::Accepted);
        let live = projection(&conn);
        let record = log_record(&conn);
        rebuild_intentions(&conn).expect("rebuild once");
        assert_eq!(projection(&conn), live);
        rebuild_intentions(&conn).expect("rebuild twice");
        assert_eq!(projection(&conn), live);
        assert_eq!(log_record(&conn), record);
        drop(conn);
        let conn = open(&path).expect("reopen");
        conn.execute_batch("DELETE FROM intention_word; DELETE FROM intention;")
            .expect("empty both projections");
        rebuild_intentions(&conn).expect("rebuild after reopen");
        assert_eq!(projection(&conn), live);
        assert_eq!(fire_state(&conn, "evt_rt_1"), dormant());
        assert_eq!(index_words(&conn, "evt_rt_1"), indexed(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_rt_e2", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_rt_1"), fired_by("evt_rt_e2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_follows_the_recorded_outcome_and_decides_nothing() {
        use super::{ack_intention, rebuild_intentions, IntentionRefusal, RequestRefusal, RequestReport};
        // Each outcome below is changed by hand to the one the policy would not
        // give now. The rebuild follows the record, not the policy (ADR-016).
        let path = intention_path("rebuild-recorded");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_rr_x", "check the invoice", &word_cue(&["invoice", "audit"]));
        let report = intend(
            &conn,
            &create_event("evt_rr_y", "check the invoice", SourceTrust::Observed),
            &word_cue(&["audit", "invoice"]),
        )
        .expect("duplicate");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_rr_x".to_string() })
        );
        create_time(&conn, "evt_rr_t", "call the vendor back", "2026-11-20T09:00:00Z");
        let ack = request_event("evt_rr_a", "intention.ack", SourceTrust::Verified);
        assert_eq!(
            ack_intention(&conn, &ack, "evt_rr_t").expect("ack"),
            RequestReport::Refused(RequestRefusal::NotDue)
        );
        conn.execute_batch(
            "UPDATE intention_outcome SET outcome = 'refused', reason = 'over_cap'
             WHERE event_id = 'evt_rr_x';
             UPDATE intention_outcome
             SET outcome = 'accepted', reason = NULL, existing_intention_id = NULL
             WHERE event_id IN ('evt_rr_y', 'evt_rr_a');",
        )
        .expect("change the record");
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(state_lines(&conn), ["evt_rr_t acked -", "evt_rr_y dormant -"]);
        assert_eq!(index_words(&conn, "evt_rr_x"), vec![]);
        assert_eq!(index_words(&conn, "evt_rr_y"), indexed(&["audit", "invoice"]));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_names_a_row_it_cannot_replay_and_keeps_the_old_rows() {
        use super::{
            ack_intention, cancel_intention, insert_source_event, rebuild_intentions, RebuildError,
            RequestRefusal, RequestReport,
        };
        let cases = [
            ("create-outcome", "evt_rf_2", "create: no outcome row"),
            ("create-spec", "evt_rf_2", "create: no intention_spec row"),
            ("request-outcome", "evt_rf_a", "request: no outcome row"),
            ("request-ref", "evt_rf_a", "request: no intention_ref row"),
            ("missing", "evt_rf_c", "request: no open intention of its pair has that id"),
            ("other-principal", "evt_rf_f", "request: no open intention of its pair has that id"),
            ("other-audience", "evt_rf_f", "request: no open intention of its pair has that id"),
            ("closed", "evt_rf_a2", "request: no open intention of its pair has that id"),
            ("kind", "evt_rf_s", "kind: not an intention request kind"),
        ];
        for (name, bad_event, reason) in cases {
            let path = intention_path(&format!("rebuild-fail-{name}"));
            let conn = open(&path).expect("open");
            create_fired(&conn, "evt_rf_1", "check the migration", "evt_rf_e1");
            let ack = request_event("evt_rf_a", "intention.ack", SourceTrust::Verified);
            assert_eq!(ack_intention(&conn, &ack, "evt_rf_1").expect("ack"), RequestReport::Accepted);
            create_time(&conn, "evt_rf_2", "call the vendor back", "2026-11-10T09:00:00Z");
            let cancel = request_event("evt_rf_c", "intention.cancel", SourceTrust::Untrusted);
            assert_eq!(
                cancel_intention(&conn, &cancel, "evt_rf_2").expect("cancel"),
                RequestReport::Refused(RequestRefusal::Untrusted)
            );
            append_new(&conn, &cue_event("evt_rf_e2", "worker started"));
            match name {
                "create-outcome" => {
                    conn.execute("DELETE FROM intention_outcome WHERE event_id = 'evt_rf_2'", [])
                        .expect("tamper");
                }
                "create-spec" => {
                    conn.execute("DELETE FROM intention_spec WHERE event_id = 'evt_rf_2'", [])
                        .expect("tamper");
                }
                "request-outcome" => {
                    conn.execute("DELETE FROM intention_outcome WHERE event_id = 'evt_rf_a'", [])
                        .expect("tamper");
                }
                "request-ref" => {
                    conn.execute("DELETE FROM intention_ref WHERE event_id = 'evt_rf_a'", [])
                        .expect("tamper");
                }
                "missing" => accept_as_ref(&conn, "evt_rf_c", "evt_rf_missing"),
                "other-principal" | "other-audience" => {
                    let (principal_id, audience) = if name == "other-principal" {
                        ("prn_other", "claude-code")
                    } else {
                        ("prn_abhishek", "light-harness")
                    };
                    let foreign = NewSourceEvent {
                        principal_id,
                        audience,
                        ..request_event("evt_rf_f", "intention.cancel", SourceTrust::Verified)
                    };
                    assert_eq!(
                        cancel_intention(&conn, &foreign, "evt_rf_2").expect("foreign cancel"),
                        RequestReport::Refused(RequestRefusal::NotFound)
                    );
                    accept_as_ref(&conn, "evt_rf_f", "evt_rf_2");
                }
                "closed" => {
                    let again = request_event("evt_rf_a2", "intention.ack", SourceTrust::Verified);
                    assert_eq!(
                        ack_intention(&conn, &again, "evt_rf_1").expect("second ack"),
                        RequestReport::Refused(RequestRefusal::Closed)
                    );
                    accept_as_ref(&conn, "evt_rf_a2", "evt_rf_1");
                }
                _ => {
                    let snooze = request_event("evt_rf_s", "intention.snooze", SourceTrust::Verified);
                    assert_eq!(insert_source_event(&conn, &snooze).expect("insert"), AppendReport::Stored);
                }
            }
            let before = projection(&conn);
            let record = log_record(&conn);
            match rebuild_intentions(&conn) {
                Err(RebuildError::Unreplayable { event_id, reason: why }) => {
                    assert_eq!((event_id.as_str(), why), (bad_event, reason), "{name}");
                }
                other => panic!("{name}: {other:?}"),
            }
            assert_eq!(projection(&conn), before, "{name}");
            assert_eq!(log_record(&conn), record, "{name}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn decomposed_accent_composes_at_create_and_at_fire() {
        let path = intention_path("compose-accent");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_nfc_1", "book a table", &word_cue(&["cafe\u{301}"]));
        create_words(&conn, "evt_nfc_2", "check the menu", &word_cue(&["caf\u{e9}"]));
        create_words(&conn, "evt_nfc_3", "book the flight", &word_cue(&["istanbul"]));
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_nfc_1")
            .expect("get")
            .expect("record");
        assert_eq!(record.words.as_deref(), Some("caf\u{e9}"));
        append_new(&conn, &cue_event("evt_nfc_e1", "meet at the CAFE\u{301}"));
        assert_eq!(fire_state(&conn, "evt_nfc_1"), fired_by("evt_nfc_e1"));
        assert_eq!(fire_state(&conn, "evt_nfc_2"), fired_by("evt_nfc_e1"));
        assert_eq!(fire_state(&conn, "evt_nfc_3"), dormant());
        append_new(&conn, &cue_event("evt_nfc_e2", "DEPLOY I\u{307}STANBUL"));
        assert_eq!(fire_state(&conn, "evt_nfc_3"), fired_by("evt_nfc_e2"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn cue_words_are_stored_in_composed_form() {
        use super::check_words;
        assert_eq!(check_words(&["\u{f900}"]).expect("compatibility ideograph"), "\u{8c48}");
        assert_eq!(check_words(&["\u{1f71}"]).expect("alpha with oxia"), "\u{3ac}");
        assert_eq!(
            check_words(&["\u{ff24}\u{ff25}\u{ff30}"]).expect("full-width letters"),
            "\u{ff44}\u{ff45}\u{ff50}"
        );
        let mut refused = Vec::new();
        for code in 0..=0x10FFFF_u32 {
            let Some(letter) = char::from_u32(code) else { continue };
            if !letter.is_alphanumeric() {
                continue;
            }
            match check_words(&[format!("{letter}zz").as_str()]) {
                Ok(_) => {}
                Err(IntentionError::Invalid(
                    "words: each word must be 1 to 64 letters or digits",
                )) => refused.push(code),
                Err(error) => panic!("U+{code:04X}: {error:?}"),
            }
        }
        let mut expected: Vec<u32> = (0x958..=0x95F).collect();
        expected.extend([0x9DC, 0x9DD, 0x9DF, 0xA33, 0xA36, 0xA59, 0xA5A, 0xA5B, 0xA5E, 0xB5C, 0xB5D]);
        assert_eq!(refused, expected);
    }

    #[test]
    fn refused_due_reads_on_a_writable_file_change_nothing() {
        let path = intention_path("due-refused-writable");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_dw_1", "call the vendor back", "2026-11-11T09:00:00Z");
        create_words(&conn, "evt_dw_2", "check the migration", &word_cue(&["deploy", "staging"]));
        let page = due_page(&conn, "2026-11-12T00:00:00Z");
        let changes = conn.total_changes();
        assert!(matches!(
            list_due_intentions(&conn, "prn_abhishek", "claude-code", "not a time", 5, 200),
            Err(IntentionError::Invalid("now: must be a UTC time like 2026-11-10T09:00:00Z"))
        ));
        assert!(matches!(
            next_due_at(&conn, "prn_abhishek", "claude-code", "not a time"),
            Err(IntentionError::Invalid("after: must be a UTC time like 2026-11-10T09:00:00Z"))
        ));
        assert_eq!(conn.total_changes(), changes);
        assert_eq!(due_page(&conn, "2026-11-12T00:00:00Z"), page);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn dotted_capital_i_word_length_is_counted_after_folding() {
        let path = intention_path("fold-length");
        let conn = open(&path).expect("open");
        let longest = "\u{130}".repeat(64);
        create_words(&conn, "evt_fl_64", "check the long word", &word_cue(&[longest.as_str()]));
        let record = get_intention(&conn, "prn_abhishek", "claude-code", "evt_fl_64")
            .expect("get")
            .expect("record");
        assert_eq!(record.words, Some("i".repeat(64)));
        let too_long = "\u{130}".repeat(65);
        let result = intend(
            &conn,
            &create_event("evt_fl_65", "check the long word", SourceTrust::Observed),
            &word_cue(&[too_long.as_str()]),
        );
        assert!(matches!(
            result,
            Err(IntentionError::Invalid(
                "words: each word must be 1 to 64 letters or digits"
            ))
        ));
        assert_nothing_stored(&conn, "evt_fl_65");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn repeat_of_each_refusal_kind_returns_that_refusal() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-repeat-kinds");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_rk_1", "call the vendor back", "2026-11-20T09:00:00Z");
        create_words(&conn, "evt_rk_2", "check the migration", &word_cue(&["deploy", "staging"]));
        create_time(&conn, "evt_rk_3", "renew the domain", "2026-11-10T09:00:00Z");
        let close = request_event("evt_rk_x", "intention.cancel", SourceTrust::Verified);
        assert_eq!(
            cancel_intention(&conn, &close, "evt_rk_3").expect("cancel"),
            RequestReport::Accepted
        );
        let calls: [(RequestCall, &str, &str, SourceTrust, &str, RequestRefusal); 5] = [
            (ack_intention, "intention.ack", "evt_rk_u", SourceTrust::Untrusted, "evt_rk_1", RequestRefusal::Untrusted),
            (cancel_intention, "intention.cancel", "evt_rk_n", SourceTrust::Verified, "evt_rk_missing", RequestRefusal::NotFound),
            (ack_intention, "intention.ack", "evt_rk_c", SourceTrust::Observed, "evt_rk_3", RequestRefusal::Closed),
            (ack_intention, "intention.ack", "evt_rk_d", SourceTrust::Observed, "evt_rk_1", RequestRefusal::NotDue),
            (rearm_intention, "intention.rearm", "evt_rk_f", SourceTrust::Observed, "evt_rk_2", RequestRefusal::NotFired),
        ];
        for (call, kind, event_id, source_trust, target, refusal) in calls {
            let request = request_event(event_id, kind, source_trust);
            let first = call(&conn, &request, target).expect("request");
            assert_eq!(first, RequestReport::Refused(refusal), "{event_id}");
            let events = event_count(&conn);
            let again = call(&conn, &request, target).expect("repeat");
            assert_eq!(again, RequestReport::Refused(refusal), "{event_id} repeated");
            assert_eq!(event_count(&conn), events, "{event_id} repeated");
        }
        assert_eq!(fire_state(&conn, "evt_rk_1"), dormant());
        assert_eq!(fire_state(&conn, "evt_rk_2"), dormant());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn old_refused_ack_does_not_end_the_duplicate_window() {
        use super::{ack_intention, RequestRefusal, RequestReport};
        use super::IntentionRefusal;
        let path = intention_path("com-window-refused-trusted");
        let conn = open(&path).expect("open");
        create_time(&conn, "evt_wt_1", "call the vendor back", "2026-11-10T09:00:00Z");
        let early = NewSourceEvent {
            occurred_at: "2026-10-01T09:00:00Z",
            ..request_event("evt_wt_a1", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(
            ack_intention(&conn, &early, "evt_wt_1").expect("ack"),
            RequestReport::Refused(RequestRefusal::NotDue)
        );
        let close = NewSourceEvent {
            occurred_at: "2026-11-12T10:00:00Z",
            ..request_event("evt_wt_a2", "intention.ack", SourceTrust::Verified)
        };
        assert_eq!(ack_intention(&conn, &close, "evt_wt_1").expect("ack"), RequestReport::Accepted);
        let report = intend(
            &conn,
            &NewSourceEvent {
                occurred_at: "2026-11-15T10:00:00Z",
                ..create_event("evt_wt_2", "call the vendor back", SourceTrust::Observed)
            },
            &IntentionCue::DueAt { due_at: "2026-11-10T09:00:00Z" },
        )
        .expect("intend");
        assert_eq!(
            report,
            IntendReport::Refused(IntentionRefusal::Duplicate { existing: "evt_wt_1".to_string() })
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn untrusted_requests_leave_a_dormant_word_reminder_armed() {
        use super::{ack_intention, cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-untrusted-word");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_uw_1", "check the migration", &word_cue(&["deploy", "staging"]));
        let calls: [(RequestCall, &str, &str); 3] = [
            (ack_intention, "intention.ack", "evt_uw_a"),
            (cancel_intention, "intention.cancel", "evt_uw_c"),
            (rearm_intention, "intention.rearm", "evt_uw_r"),
        ];
        for (call, kind, event_id) in calls {
            let report = call(&conn, &request_event(event_id, kind, SourceTrust::Untrusted), "evt_uw_1")
                .expect("request");
            assert_eq!(report, RequestReport::Refused(RequestRefusal::Untrusted), "{event_id}");
            assert_eq!(fire_state(&conn, "evt_uw_1"), dormant(), "{event_id}");
            assert_eq!(index_words(&conn, "evt_uw_1"), indexed(&["deploy", "staging"]), "{event_id}");
        }
        append_new(&conn, &cue_event("evt_uw_e1", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_uw_1"), fired_by("evt_uw_e1"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rearm_and_cancel_with_a_request_time_not_in_utc_form() {
        use super::{cancel_intention, rearm_intention, RequestRefusal, RequestReport};
        let path = intention_path("req-odd-time");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_ot_1", "check the migration", &word_cue(&["deploy", "staging"]));
        let rearm = NewSourceEvent {
            occurred_at: "2026-11-11 09:00:00",
            ..request_event("evt_ot_r", "intention.rearm", SourceTrust::Verified)
        };
        assert_eq!(
            rearm_intention(&conn, &rearm, "evt_ot_1").expect("rearm"),
            RequestReport::Refused(RequestRefusal::NotFired)
        );
        assert_eq!(fire_state(&conn, "evt_ot_1"), dormant());
        let cancel = NewSourceEvent {
            occurred_at: "2026-11-11 09:00:00",
            ..request_event("evt_ot_c", "intention.cancel", SourceTrust::Verified)
        };
        assert_eq!(
            cancel_intention(&conn, &cancel, "evt_ot_1").expect("cancel"),
            RequestReport::Accepted
        );
        assert_eq!(fire_state(&conn, "evt_ot_1"), ("cancelled".to_string(), None));
        assert_eq!(index_words(&conn, "evt_ot_1"), vec![]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_of_an_empty_log_empties_both_projections() {
        use super::rebuild_intentions;
        let path = intention_path("rebuild-empty-log");
        let conn = open(&path).expect("open");
        conn.execute_batch(
            "INSERT INTO intention (intention_id, principal_id, audience, text, words,
                                    created_trust, created_occurred_at, state)
             VALUES ('evt_hand_1', 'prn_abhishek', 'claude-code', 'check the migration',
                     'deploy staging', 'observed', '2026-11-09T10:00:00Z', 'dormant');
             INSERT INTO intention_word (principal_id, audience, word, intention_id) VALUES
             ('prn_abhishek', 'claude-code', 'deploy', 'evt_hand_1'),
             ('prn_abhishek', 'claude-code', 'staging', 'evt_hand_1');",
        )
        .expect("hand-made rows");
        assert_eq!(event_count(&conn), 0);
        assert!(projection(&conn).iter().all(|rows| !rows.is_empty()));
        rebuild_intentions(&conn).expect("rebuild an empty log");
        assert!(projection(&conn).iter().all(Vec::is_empty));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_keeps_the_old_rows_when_the_database_fails_mid_replay() {
        use super::{rebuild_intentions, RebuildError};
        let path = intention_path("rebuild-sql-error");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_rs_1", "check the migration", "evt_rs_e1");
        create_words(&conn, "evt_rs_2", "check the invoice", &word_cue(&["invoice", "audit"]));
        create_time(&conn, "evt_rs_3", "call the vendor back", "2026-11-10T09:00:00Z");
        spoil_projection(&conn);
        let before = projection(&conn);
        let record = log_record(&conn);
        conn.execute_batch(
            "CREATE TEMP TRIGGER fail_second_intention BEFORE INSERT ON intention
             WHEN (SELECT COUNT(*) FROM intention) >= 1
             BEGIN SELECT RAISE(ABORT, 'test: the second intention insert fails'); END;",
        )
        .expect("temp trigger");
        let result = rebuild_intentions(&conn);
        assert!(matches!(result, Err(RebuildError::Sql(_))), "{result:?}");
        assert!(conn.is_autocommit());
        conn.execute_batch("DROP TRIGGER fail_second_intention").expect("drop trigger");
        assert_eq!(projection(&conn), before);
        assert_eq!(log_record(&conn), record);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_inside_an_open_transaction_fails_and_changes_nothing() {
        use super::{rebuild_intentions, RebuildError};
        let path = intention_path("rebuild-open-tx");
        let conn = open(&path).expect("open");
        create_fired(&conn, "evt_ro_1", "check the migration", "evt_ro_e1");
        spoil_projection(&conn);
        let before = projection(&conn);
        conn.execute_batch("BEGIN").expect("begin");
        let result = rebuild_intentions(&conn);
        assert!(matches!(result, Err(RebuildError::Sql(_))), "{result:?}");
        assert!(!conn.is_autocommit());
        assert_eq!(projection(&conn), before);
        conn.execute_batch("ROLLBACK").expect("rollback");
        assert_eq!(projection(&conn), before);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_equals_live_for_text_with_a_separate_accent() {
        use super::rebuild_intentions;
        let path = intention_path("rebuild-accent");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_ra_1", "book a table", &word_cue(&["caf\u{e9}"]));
        create_words(&conn, "evt_ra_2", "check the menu", &word_cue(&["cafe\u{301}", "menu"]));
        append_new(&conn, &cue_event("evt_ra_e1", "meet at the cafe\u{301}"));
        assert_eq!(fire_state(&conn, "evt_ra_1"), fired_by("evt_ra_e1"));
        assert_eq!(fire_state(&conn, "evt_ra_2"), dormant());
        assert_eq!(index_words(&conn, "evt_ra_2"), indexed(&["caf\u{e9}", "menu"]));
        let live = projection(&conn);
        spoil_projection(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(projection(&conn), live);
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. A fresh file path for a shared (WAL) database, with any
    /// old file and its `-wal` and `-shm` companions removed.
    fn shared_path(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-shared-{name}-{}.sqlite",
            std::process::id()
        ));
        remove_shared(&path);
        path
    }

    /// Not a test. Removes a shared database file and its `-wal` and `-shm`
    /// companions. Drop every connection first.
    fn remove_shared(path: &std::path::Path) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    /// Not a test. The value `PRAGMA <name>` returns on this connection.
    fn pragma<T: rusqlite::types::FromSql>(conn: &rusqlite::Connection, name: &str) -> T {
        conn.pragma_query_value(None, name, |row| row.get(0))
            .expect("pragma")
    }

    #[test]
    fn open_shared_puts_the_file_in_wal_mode_and_keeps_foreign_keys() {
        use super::open_shared;
        let path = shared_path("wal");
        {
            let conn = open(&path).expect("open");
            assert_eq!(pragma::<String>(&conn, "journal_mode"), "delete");
        }
        let conn = open_shared(&path, 250).expect("open_shared");
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(pragma::<i64>(&conn, "foreign_keys"), 1);
        assert_eq!(pragma::<i64>(&conn, "synchronous"), 2);
        append_new(&conn, &cue_event("evt_sh_1", "deploy to staging"));
        drop(conn);
        // WAL mode is stored in the file: a plain open sees it, and the row.
        let conn = open(&path).expect("reopen");
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(
            read_source_event(&conn, "evt_sh_1").expect("read").as_deref(),
            Some("deploy to staging")
        );
        // The WAL-reset bug is fixed from SQLite 3.51.3 (sqlite.org/wal.html, section 11).
        assert!(rusqlite::version_number() >= 3_051_003, "{}", rusqlite::version());
        drop(conn);
        remove_shared(&path);
    }

    #[test]
    fn open_shared_sets_the_busy_timeout_it_is_given() {
        use super::{open_shared, AppendError};
        use std::time::{Duration, Instant};
        let path = shared_path("busy");
        let holder = open_shared(&path, 250).expect("holder");
        let waiter = open_shared(&path, 250).expect("waiter");
        assert_eq!(pragma::<i64>(&waiter, "busy_timeout"), 250);
        assert_eq!(pragma::<i64>(&open_shared(&path, 0).expect("no wait"), "busy_timeout"), 0);
        assert_eq!(
            pragma::<i64>(&open_shared(&path, 2_147_483_647).expect("longest wait"), "busy_timeout"),
            2_147_483_647
        );
        assert_eq!(pragma::<i64>(&open(&path).expect("open"), "busy_timeout"), 5000);
        holder.execute_batch("BEGIN IMMEDIATE").expect("take the write lock");
        // On a WAL file, opening does not wait for the writer.
        drop(open_shared(&path, 250).expect("open while another connection writes"));
        let started = Instant::now();
        let result = append_source_event(&waiter, &cue_event("evt_bz_1", "deploy to staging"));
        let waited = started.elapsed();
        assert!(
            matches!(
                &result,
                Err(AppendError::Sql(rusqlite::Error::SqliteFailure(error, _)))
                    if error.code == rusqlite::ErrorCode::DatabaseBusy
            ),
            "{result:?}"
        );
        // About 250 ms: clearly a wait, and clearly not rusqlite's 5000.
        assert!(waited >= Duration::from_millis(200), "{waited:?}");
        assert!(waited < Duration::from_millis(2500), "{waited:?}");
        holder.execute_batch("ROLLBACK").expect("release the write lock");
        append_new(&waiter, &cue_event("evt_bz_1", "deploy to staging"));
        drop((holder, waiter));
        remove_shared(&path);
    }

    #[test]
    fn two_shared_connections_in_two_threads_lose_no_write() {
        use super::{open_shared, rebuild_intentions};
        let path = shared_path("threads");
        drop(open_shared(&path, 5000).expect("create"));
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        // Writer 0 creates 150 word reminders; writer 1 appends the 150 events
        // that cue them. Each is one transaction on its own connection.
        let writers: Vec<_> = (0..2)
            .map(|writer| {
                let path = path.clone();
                let barrier = std::sync::Arc::clone(&barrier);
                std::thread::spawn(move || {
                    let conn = open_shared(&path, 5000).expect("open_shared");
                    let mut failed = 0;
                    for n in 0..150 {
                        // Both writers start each round together, so their
                        // transactions really interleave. One barrier at the
                        // start only lets one writer win the lock round after
                        // round (a waiting writer sleeps and loses it again).
                        barrier.wait();
                        let event_id = format!("evt_th_{writer}_{n}");
                        let word = format!("w{n}");
                        // A panic inside a round is counted, not propagated, so
                        // the other writer is never left waiting at the barrier.
                        let round = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            if writer == 0 {
                                let body = format!("check item {n}");
                                create_words(&conn, &event_id, &body, &word_cue(&["deploy", &word]));
                            } else {
                                let body = format!("deploy {word}");
                                append_new(&conn, &cue_event(&event_id, &body));
                            }
                        }));
                        failed += usize::from(round.is_err());
                    }
                    failed
                })
            })
            .collect();
        let failed: Vec<usize> = writers.into_iter().map(|w| w.join().expect("writer")).collect();
        assert_eq!(failed, [0, 0], "failed calls per writer");
        let conn = open_shared(&path, 5000).expect("reader");
        // No write was lost, and each writer's rows keep their order in `seq`.
        assert_eq!(event_count(&conn), 300);
        for writer in 0..2 {
            let mut by_seq = conn
                .prepare("SELECT event_id FROM source_event WHERE event_id GLOB ?1 ORDER BY seq")
                .expect("prepare");
            let stored: Vec<String> = by_seq
                .query_map((format!("evt_th_{writer}_*"),), |row| row.get(0))
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("rows");
            let sent: Vec<String> = (0..150).map(|n| format!("evt_th_{writer}_{n}")).collect();
            assert_eq!(stored, sent, "writer {writer}");
        }
        // `seq` order is commit order: a replay of the log in `seq` order gives
        // the rows the two writers left (ADR-016's revisit check).
        let live = projection(&conn);
        spoil_projection(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(projection(&conn), live);
        drop(conn);
        remove_shared(&path);
    }

    #[test]
    fn open_shared_refuses_what_no_other_process_can_open() {
        use super::{open_shared, OpenSharedError};
        let result = open_shared(std::path::Path::new(":memory:"), 250);
        assert!(
            matches!(&result, Err(OpenSharedError::NotWal(mode)) if mode == "memory"),
            "{result:?}"
        );
        let result = open_shared(std::path::Path::new(""), 250);
        assert!(
            matches!(&result, Err(OpenSharedError::NotWal(mode)) if mode == "delete"),
            "{result:?}"
        );
        let path = shared_path("too-long");
        let result = open_shared(&path, u32::MAX);
        assert!(
            matches!(
                result,
                Err(OpenSharedError::Invalid("busy_ms: must be at most 2147483647"))
            ),
            "{result:?}"
        );
        assert!(!path.exists());
    }

    #[test]
    fn append_refuses_a_body_over_8192_bytes_and_stores_nothing() {
        use super::{AppendError, EVENT_BODY_MAX_BYTES};
        let path = intention_path("body-cap");
        let conn = open(&path).expect("open");
        assert_eq!(EVENT_BODY_MAX_BYTES, 8192);
        create_words(&conn, "evt_bc_1", "check the migration", &word_cue(&["deploy", "staging"]));
        append_new(&conn, &cue_event("evt_bc_small", "nothing to see"));
        let events = event_count(&conn);
        let over = format!("deploy staging {}", "x".repeat(8178));
        assert_eq!(over.len(), 8193);
        // 4097 characters but 8194 bytes: the limit counts bytes.
        let wide = "\u{e9}".repeat(4097);
        assert_eq!((wide.chars().count(), wide.len()), (4097, 8194));
        // A new id, a wide body, and a repeat of a stored id are all refused.
        for (event_id, body) in [
            ("evt_bc_over", over.as_str()),
            ("evt_bc_wide", wide.as_str()),
            ("evt_bc_small", over.as_str()),
        ] {
            let result = append_source_event(&conn, &cue_event(event_id, body));
            assert!(
                matches!(result, Err(AppendError::Invalid("body: must be at most 8192 bytes"))),
                "{event_id}: {result:?}"
            );
        }
        assert_eq!(event_count(&conn), events);
        assert_eq!(read_source_event(&conn, "evt_bc_over").expect("read"), None);
        assert_eq!(
            read_source_event(&conn, "evt_bc_small").expect("read").as_deref(),
            Some("nothing to see")
        );
        assert_eq!(fire_state(&conn, "evt_bc_1"), dormant());
        // The kind is checked first.
        let reserved = NewSourceEvent {
            kind: "intention.create",
            ..cue_event("evt_bc_kind", &over)
        };
        assert!(matches!(
            append_source_event(&conn, &reserved),
            Err(AppendError::Invalid(
                "kind: the intention. prefix is reserved for intention calls"
            ))
        ));
        // Exactly 8192 bytes is stored whole, not cut, and cues as usual.
        let full = format!("deploy staging {}", "x".repeat(8177));
        assert_eq!(full.len(), 8192);
        append_new(&conn, &cue_event("evt_bc_full", &full));
        assert_eq!(
            read_source_event(&conn, "evt_bc_full").expect("read").as_deref(),
            Some(full.as_str())
        );
        assert_eq!(fire_state(&conn, "evt_bc_1"), fired_by("evt_bc_full"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_reads_a_body_over_8192_bytes_and_fires_nothing_unrecorded() {
        use super::{insert_source_event, rebuild_intentions};
        let path = intention_path("body-cap-rebuild");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_bcr_1", "check the migration", &word_cue(&["deploy", "staging"]));
        // A row as a file written before the limit could hold it: the insert
        // behind the append, which has no limit and fires nothing.
        let over = format!("deploy staging {}", "x".repeat(8178));
        assert_eq!(
            insert_source_event(&conn, &cue_event("evt_bcr_e1", &over)).expect("insert"),
            AppendReport::Stored
        );
        assert_eq!(fire_state(&conn, "evt_bcr_1"), dormant());
        rebuild_intentions(&conn).expect("rebuild");
        // No fire is recorded for the row, so the rebuild fires nothing
        // (ADR-016 addendum); before it, the rebuild matched the body again.
        assert_eq!(fire_state(&conn, "evt_bcr_1"), dormant());
        assert_eq!(
            read_source_event(&conn, "evt_bcr_e1").expect("read").map(|body| body.len()),
            Some(8193)
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn due_page_lists_trusted_reminders_before_untrusted_ones() {
        let path = intention_path("trusted-first");
        let conn = open(&path).expect("open");
        let untrusted_time = |event_id: &str, due_at: &str| {
            let report = intend(
                &conn,
                &create_event(event_id, "pay the invoice", SourceTrust::Untrusted),
                &IntentionCue::DueAt { due_at },
            )
            .expect("intend");
            assert_eq!(report, IntendReport::Created);
        };
        untrusted_time("evt_tf_u1", "2026-01-01T00:00:00Z");
        untrusted_time("evt_tf_u2", "2026-01-02T00:00:00Z");
        // An untrusted fired reminder whose trigger is not in the log: no
        // trigger time, so it sorted first of all before F-51.10.
        let report = intend(
            &conn,
            &create_event("evt_tf_u3", "rotate the keys", SourceTrust::Untrusted),
            &word_cue(&["invoice", "quarterly"]),
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        set_state(&conn, "evt_tf_u3", "fired");
        // Two trusted reminders, due later than every untrusted one: verified
        // and observed rank the same, so the older one comes first.
        let report = intend(
            &conn,
            &create_event("evt_tf_t1", "call the vendor", SourceTrust::Verified),
            &IntentionCue::DueAt { due_at: "2026-11-12T00:00:00Z" },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        create_fired(&conn, "evt_tf_t2", "run the migration check", "evt_tf_cue");
        let page = due_page(&conn, "2026-11-13T00:00:00Z");
        assert_eq!(
            due_order(&page),
            vec![
                ("evt_tf_t2", DueReason::Fired),
                ("evt_tf_t1", DueReason::TimeDue),
                ("evt_tf_u3", DueReason::Fired),
                ("evt_tf_u1", DueReason::TimeDue),
                ("evt_tf_u2", DueReason::TimeDue),
            ]
        );
        assert_eq!(page.left_out, 0);
        // A short page keeps the trusted ones and counts the rest.
        let page = list_due_intentions(
            &conn,
            "prn_abhishek",
            "claude-code",
            "2026-11-13T00:00:00Z",
            2,
            DUE_DEFAULT_PREVIEW_BYTES,
        )
        .expect("list");
        assert_eq!(
            due_order(&page),
            vec![("evt_tf_t2", DueReason::Fired), ("evt_tf_t1", DueReason::TimeDue)]
        );
        assert_eq!(page.left_out, 3);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_trusted_reminder_is_not_crowded_out_by_199_untrusted_ones() {
        use super::IntentionRefusal;
        let path = intention_path("trusted-flood");
        let conn = open(&path).expect("open");
        for n in 0..199 {
            let event_id = format!("evt_tc_u{n:03}");
            let body = format!("check item {n}");
            let report = intend(
                &conn,
                &create_event(&event_id, &body, SourceTrust::Untrusted),
                &IntentionCue::DueAt { due_at: "2020-01-01T00:00:00Z" },
            )
            .expect("intend");
            assert_eq!(report, IntendReport::Created);
        }
        let long = format!("call the vendor {}", "x".repeat(284));
        assert_eq!(long.len(), 300);
        create_time(&conn, "evt_tc_trusted", &long, "2026-11-12T00:00:00Z");
        let page = due_page(&conn, "2026-11-13T00:00:00Z");
        assert_eq!(page.items.len(), 5);
        assert_eq!(page.items[0].intention_id, "evt_tc_trusted");
        assert_eq!(page.items[0].created_trust, "observed");
        assert!(page.items[1..].iter().all(|item| item.created_trust == "untrusted"));
        assert_eq!(page.items[1].intention_id, "evt_tc_u000");
        assert_eq!(page.left_out, 195);
        // The byte budget is the same: at most 5 previews of 200 bytes.
        assert_eq!((page.items[0].preview.len(), page.items[0].truncated), (200, true));
        assert!(page.items.iter().map(|item| item.preview.len()).sum::<usize>() <= 1000);
        // Not guaranteed: the cap counts untrusted reminders too, so with 200
        // active a trusted create is refused (no sub-cap, D-060 item 5).
        let report = intend(
            &conn,
            &create_event("evt_tc_late", "renew the domain", SourceTrust::Verified),
            &IntentionCue::DueAt { due_at: "2026-11-12T00:00:00Z" },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Refused(IntentionRefusal::OverCap));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn adopt_is_recorded_in_the_log_and_changes_no_projection_row() {
        use super::{adopt_intention, ack_intention, intention_adopted, RequestRefusal, RequestReport};
        let path = intention_path("adopt");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_ad_1", "run the migration check", SourceTrust::Untrusted),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let adopted = |id: &str| intention_adopted(&conn, "prn_abhishek", "claude-code", id).expect("adopted");
        assert!(!adopted("evt_ad_1"));
        // The model's call is untrusted: stored, refused, not adopted.
        let untrusted = request_event("evt_ad_u", "intention.adopt", SourceTrust::Untrusted);
        assert_eq!(
            adopt_intention(&conn, &untrusted, "evt_ad_1").expect("adopt"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        assert!(!adopted("evt_ad_1"));
        // The owner's: accepted, and no projection row changes.
        let before = projection(&conn);
        let owner = request_event("evt_ad_v", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &owner, "evt_ad_1").expect("adopt"), RequestReport::Accepted);
        assert_eq!(projection(&conn), before);
        assert!(adopted("evt_ad_1"));
        assert_eq!(
            adopt_intention(&conn, &owner, "evt_ad_1").expect("repeat"),
            RequestReport::AlreadyStored
        );
        // Another pair cannot see the adoption, and cannot adopt.
        assert!(!intention_adopted(&conn, "prn_other", "claude-code", "evt_ad_1").expect("adopted"));
        let other = NewSourceEvent {
            principal_id: "prn_other",
            ..request_event("evt_ad_other", "intention.adopt", SourceTrust::Verified)
        };
        assert_eq!(
            adopt_intention(&conn, &other, "evt_ad_1").expect("adopt"),
            RequestReport::Refused(RequestRefusal::NotFound)
        );
        // An adopted reminder fires as before, and can be adopted again when fired.
        append_new(&conn, &cue_event("evt_ad_cue", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_ad_1"), fired_by("evt_ad_cue"));
        let again = request_event("evt_ad_v2", "intention.adopt", SourceTrust::Observed);
        assert_eq!(adopt_intention(&conn, &again, "evt_ad_1").expect("adopt"), RequestReport::Accepted);
        assert_eq!(fire_state(&conn, "evt_ad_1"), fired_by("evt_ad_cue"));
        // A closed reminder, a missing id, and the wrong kind.
        let ack = request_event("evt_ad_ack", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_ad_1").expect("ack"), RequestReport::Accepted);
        let late = request_event("evt_ad_late", "intention.adopt", SourceTrust::Verified);
        assert_eq!(
            adopt_intention(&conn, &late, "evt_ad_1").expect("adopt"),
            RequestReport::Refused(RequestRefusal::Closed)
        );
        let missing = request_event("evt_ad_missing", "intention.adopt", SourceTrust::Verified);
        assert_eq!(
            adopt_intention(&conn, &missing, "evt_ad_none").expect("adopt"),
            RequestReport::Refused(RequestRefusal::NotFound)
        );
        let events = event_count(&conn);
        let wrong = request_event("evt_ad_wrong", "intention.ack", SourceTrust::Verified);
        assert!(matches!(
            adopt_intention(&conn, &wrong, "evt_ad_1"),
            Err(IntentionError::Invalid("kind: must be intention.adopt"))
        ));
        assert_eq!(event_count(&conn), events);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_replays_adopt_requests_and_keeps_adoption() {
        use super::{adopt_intention, intention_adopted, rearm_intention, rebuild_intentions, RebuildError, RequestReport};
        let path = intention_path("adopt-rebuild");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_ar_1", "rotate the keys", SourceTrust::Untrusted),
            &IntentionCue::DueAt { due_at: "2026-11-10T00:00:00Z" },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let owner = request_event("evt_ar_v", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &owner, "evt_ar_1").expect("adopt"), RequestReport::Accepted);
        let untrusted = request_event("evt_ar_u", "intention.adopt", SourceTrust::Untrusted);
        assert!(matches!(
            adopt_intention(&conn, &untrusted, "evt_ar_1").expect("adopt"),
            RequestReport::Refused(_)
        ));
        // An accepted re-arm is not an adoption.
        create_fired(&conn, "evt_ar_2", "check the queue", "evt_ar_cue");
        let rearm = request_event("evt_ar_rearm", "intention.rearm", SourceTrust::Verified);
        assert_eq!(rearm_intention(&conn, &rearm, "evt_ar_2").expect("rearm"), RequestReport::Accepted);
        let adopted = |id: &str| intention_adopted(&conn, "prn_abhishek", "claude-code", id).expect("adopted");
        assert_eq!((adopted("evt_ar_1"), adopted("evt_ar_2")), (true, false));
        let live = projection(&conn);
        spoil_projection(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(projection(&conn), live);
        assert_eq!((adopted("evt_ar_1"), adopted("evt_ar_2")), (true, false));
        // An accepted adopt that names no open intention of its pair cannot be
        // replayed, and the rebuild changes nothing.
        accept_as_ref(&conn, "evt_ar_u", "evt_ar_none");
        let result = rebuild_intentions(&conn);
        assert!(
            matches!(
                &result,
                Err(RebuildError::Unreplayable { event_id, reason })
                    if event_id == "evt_ar_u"
                        && *reason == "request: no open intention of its pair has that id"
            ),
            "{result:?}"
        );
        assert_eq!(projection(&conn), live);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn an_adopted_reminder_ranks_with_the_trusted_ones() {
        use super::{adopt_intention, intention_adopted, RequestReport};
        let path = intention_path("adopt-rank");
        let conn = open(&path).expect("open");
        for (event_id, due_at) in [
            ("evt_rk_u1", "2026-01-01T00:00:00Z"),
            ("evt_rk_u2", "2026-01-02T00:00:00Z"),
            ("evt_rk_u3", "2026-01-03T00:00:00Z"),
        ] {
            let report = intend(
                &conn,
                &create_event(event_id, "pay the invoice", SourceTrust::Untrusted),
                &IntentionCue::DueAt { due_at },
            )
            .expect("intend");
            assert_eq!(report, IntendReport::Created);
        }
        create_time(&conn, "evt_rk_t1", "call the vendor", "2026-11-12T00:00:00Z");
        // Accepted: u3. None of these may count, each made to look accepted or
        // refused by hand as no call can: an untrusted adopt of u2 marked
        // accepted; another pair's adopt of u1 marked accepted; and a verified
        // adopt of u1 of the pair, marked refused.
        let owner = request_event("evt_rk_v", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &owner, "evt_rk_u3").expect("adopt"), RequestReport::Accepted);
        let untrusted = request_event("evt_rk_u", "intention.adopt", SourceTrust::Untrusted);
        assert!(matches!(
            adopt_intention(&conn, &untrusted, "evt_rk_u2").expect("adopt"),
            RequestReport::Refused(_)
        ));
        accept_as_ref(&conn, "evt_rk_u", "evt_rk_u2");
        let other = NewSourceEvent {
            principal_id: "prn_other",
            ..request_event("evt_rk_other", "intention.adopt", SourceTrust::Verified)
        };
        assert!(matches!(
            adopt_intention(&conn, &other, "evt_rk_u1").expect("adopt"),
            RequestReport::Refused(_)
        ));
        accept_as_ref(&conn, "evt_rk_other", "evt_rk_u1");
        let own = request_event("evt_rk_v1", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &own, "evt_rk_u1").expect("adopt"), RequestReport::Accepted);
        conn.execute(
            "UPDATE intention_outcome SET outcome = 'refused', reason = 'closed' WHERE event_id = 'evt_rk_v1'",
            [],
        )
        .expect("mark refused");
        for id in ["evt_rk_u1", "evt_rk_u2"] {
            assert!(!intention_adopted(&conn, "prn_abhishek", "claude-code", id).expect("adopted"), "{id}");
        }
        let page = due_page(&conn, "2026-11-13T00:00:00Z");
        assert_eq!(
            due_order(&page),
            vec![
                ("evt_rk_u3", DueReason::TimeDue),
                ("evt_rk_t1", DueReason::TimeDue),
                ("evt_rk_u1", DueReason::TimeDue),
                ("evt_rk_u2", DueReason::TimeDue),
            ]
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn unadopt_hides_the_text_again_until_the_next_adopt() {
        use super::{
            ack_intention, adopt_intention, intention_adopted, rearm_intention, unadopt_intention,
            RequestRefusal, RequestReport,
        };
        let path = intention_path("unadopt");
        let conn = open(&path).expect("open");
        let report = intend(
            &conn,
            &create_event("evt_ua_u1", "pay the invoice", SourceTrust::Untrusted),
            &IntentionCue::DueAt { due_at: "2026-01-01T00:00:00Z" },
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        create_time(&conn, "evt_ua_t1", "call the vendor", "2026-11-12T00:00:00Z");
        let report = intend(
            &conn,
            &create_event("evt_ua_w", "run the migration check", SourceTrust::Untrusted),
            &word_cue(&["deploy", "staging"]),
        )
        .expect("intend");
        assert_eq!(report, IntendReport::Created);
        let adopted = |id: &str| intention_adopted(&conn, "prn_abhishek", "claude-code", id).expect("adopted");
        // Whether u1 is adopted, and which reminder heads the due page: u1
        // ranks before the trusted t1 only while it is adopted.
        let state = || {
            let page = due_page(&conn, "2026-11-13T00:00:00Z");
            (adopted("evt_ua_u1"), page.items[0].intention_id.clone())
        };
        let shown = (true, "evt_ua_u1".to_string());
        let hidden = (false, "evt_ua_t1".to_string());
        assert_eq!(state(), hidden);
        // The model's unadopt is stored and refused.
        let untrusted = request_event("evt_ua_x1", "intention.unadopt", SourceTrust::Untrusted);
        assert_eq!(
            unadopt_intention(&conn, &untrusted, "evt_ua_u1").expect("unadopt"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        assert_eq!(state(), hidden);
        // Unadopting a reminder never adopted, or one created trusted, is
        // accepted and changes nothing.
        let never = request_event("evt_ua_n1", "intention.unadopt", SourceTrust::Verified);
        assert_eq!(unadopt_intention(&conn, &never, "evt_ua_u1").expect("unadopt"), RequestReport::Accepted);
        let trusted = request_event("evt_ua_n2", "intention.unadopt", SourceTrust::Verified);
        assert_eq!(unadopt_intention(&conn, &trusted, "evt_ua_t1").expect("unadopt"), RequestReport::Accepted);
        assert_eq!(state(), hidden);
        assert!(!adopted("evt_ua_t1"));
        // Adopt, unadopt, adopt: the latest one decides, each time.
        let first = request_event("evt_ua_a1", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &first, "evt_ua_u1").expect("adopt"), RequestReport::Accepted);
        assert_eq!(state(), shown);
        let undo = request_event("evt_ua_n3", "intention.unadopt", SourceTrust::Observed);
        assert_eq!(unadopt_intention(&conn, &undo, "evt_ua_u1").expect("unadopt"), RequestReport::Accepted);
        assert_eq!(state(), hidden);
        let again = request_event("evt_ua_a2", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &again, "evt_ua_u1").expect("adopt"), RequestReport::Accepted);
        assert_eq!(state(), shown);
        // A later untrusted unadopt is refused, and hides nothing even when a
        // hand-edited log marks it accepted.
        let late_untrusted = request_event("evt_ua_x2", "intention.unadopt", SourceTrust::Untrusted);
        assert_eq!(
            unadopt_intention(&conn, &late_untrusted, "evt_ua_u1").expect("unadopt"),
            RequestReport::Refused(RequestRefusal::Untrusted)
        );
        assert_eq!(state(), shown);
        accept_as_ref(&conn, "evt_ua_x2", "evt_ua_u1");
        assert_eq!(state(), shown);
        // Another pair cannot unadopt, even when its row is marked accepted.
        let other = NewSourceEvent {
            principal_id: "prn_other",
            ..request_event("evt_ua_other", "intention.unadopt", SourceTrust::Verified)
        };
        assert_eq!(
            unadopt_intention(&conn, &other, "evt_ua_u1").expect("unadopt"),
            RequestReport::Refused(RequestRefusal::NotFound)
        );
        assert_eq!(state(), shown);
        accept_as_ref(&conn, "evt_ua_other", "evt_ua_u1");
        assert_eq!(state(), shown);
        // An unadopt changes no projection row, dormant or fired, and a re-arm
        // is not an unadopt.
        let before = projection(&conn);
        let adopt_w = request_event("evt_ua_aw", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &adopt_w, "evt_ua_w").expect("adopt"), RequestReport::Accepted);
        let unadopt_w = request_event("evt_ua_nw", "intention.unadopt", SourceTrust::Verified);
        assert_eq!(unadopt_intention(&conn, &unadopt_w, "evt_ua_w").expect("unadopt"), RequestReport::Accepted);
        assert_eq!(projection(&conn), before);
        assert!(!adopted("evt_ua_w"));
        append_new(&conn, &cue_event("evt_ua_cue", "deploy to staging"));
        assert_eq!(fire_state(&conn, "evt_ua_w"), fired_by("evt_ua_cue"));
        let unadopt_fired = request_event("evt_ua_nf", "intention.unadopt", SourceTrust::Verified);
        assert_eq!(
            unadopt_intention(&conn, &unadopt_fired, "evt_ua_w").expect("unadopt"),
            RequestReport::Accepted
        );
        assert_eq!(fire_state(&conn, "evt_ua_w"), fired_by("evt_ua_cue"));
        let adopt_fired = request_event("evt_ua_af", "intention.adopt", SourceTrust::Verified);
        assert_eq!(adopt_intention(&conn, &adopt_fired, "evt_ua_w").expect("adopt"), RequestReport::Accepted);
        let rearm = request_event("evt_ua_rw", "intention.rearm", SourceTrust::Verified);
        assert_eq!(rearm_intention(&conn, &rearm, "evt_ua_w").expect("rearm"), RequestReport::Accepted);
        assert!(adopted("evt_ua_w"));
        // A closed reminder, a missing id, and the wrong kind; a refused
        // unadopt takes nothing back.
        let ack = request_event("evt_ua_ack", "intention.ack", SourceTrust::Verified);
        assert_eq!(ack_intention(&conn, &ack, "evt_ua_u1").expect("ack"), RequestReport::Accepted);
        let closed = request_event("evt_ua_late", "intention.unadopt", SourceTrust::Verified);
        assert_eq!(
            unadopt_intention(&conn, &closed, "evt_ua_u1").expect("unadopt"),
            RequestReport::Refused(RequestRefusal::Closed)
        );
        assert!(adopted("evt_ua_u1"));
        let missing = request_event("evt_ua_missing", "intention.unadopt", SourceTrust::Verified);
        assert_eq!(
            unadopt_intention(&conn, &missing, "evt_ua_none").expect("unadopt"),
            RequestReport::Refused(RequestRefusal::NotFound)
        );
        let events = event_count(&conn);
        let wrong = request_event("evt_ua_wrong", "intention.adopt", SourceTrust::Verified);
        assert!(matches!(
            unadopt_intention(&conn, &wrong, "evt_ua_u1"),
            Err(IntentionError::Invalid("kind: must be intention.unadopt"))
        ));
        assert_eq!(event_count(&conn), events);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_replays_unadopt_requests_and_keeps_the_latest_answer() {
        use super::{adopt_intention, intention_adopted, rebuild_intentions, unadopt_intention, RebuildError, RequestReport};
        let path = intention_path("unadopt-rebuild");
        let conn = open(&path).expect("open");
        for (event_id, due_at) in [("evt_ub_1", "2026-01-01T00:00:00Z"), ("evt_ub_2", "2026-01-02T00:00:00Z")] {
            let report = intend(
                &conn,
                &create_event(event_id, "rotate the keys", SourceTrust::Untrusted),
                &IntentionCue::DueAt { due_at },
            )
            .expect("intend");
            assert_eq!(report, IntendReport::Created);
        }
        create_time(&conn, "evt_ub_t", "call the vendor", "2026-11-12T00:00:00Z");
        create_fired(&conn, "evt_ub_w", "check the queue", "evt_ub_cue");
        // 1: adopt, unadopt, adopt. 2: adopt, unadopt. w: unadopted after it fired.
        for (event_id, kind, target) in [
            ("evt_ub_a1", "intention.adopt", "evt_ub_1"),
            ("evt_ub_a2", "intention.adopt", "evt_ub_2"),
            ("evt_ub_n1", "intention.unadopt", "evt_ub_1"),
            ("evt_ub_n2", "intention.unadopt", "evt_ub_2"),
            ("evt_ub_a3", "intention.adopt", "evt_ub_1"),
            ("evt_ub_nw", "intention.unadopt", "evt_ub_w"),
        ] {
            let request = request_event(event_id, kind, SourceTrust::Verified);
            let report = if kind == "intention.adopt" {
                adopt_intention(&conn, &request, target)
            } else {
                unadopt_intention(&conn, &request, target)
            };
            assert_eq!(report.expect("request"), RequestReport::Accepted, "{event_id}");
        }
        let untrusted = request_event("evt_ub_u", "intention.unadopt", SourceTrust::Untrusted);
        assert!(matches!(
            unadopt_intention(&conn, &untrusted, "evt_ub_1").expect("unadopt"),
            RequestReport::Refused(_)
        ));
        let answers = || {
            let adopted = |id: &str| intention_adopted(&conn, "prn_abhishek", "claude-code", id).expect("adopted");
            let page = due_page(&conn, "2026-11-13T00:00:00Z");
            let order: Vec<String> = page.items.iter().map(|item| item.intention_id.clone()).collect();
            ((adopted("evt_ub_1"), adopted("evt_ub_2"), adopted("evt_ub_w")), order)
        };
        let live_answers = answers();
        assert_eq!(live_answers.0, (true, false, false));
        assert_eq!(live_answers.1, ["evt_ub_1", "evt_ub_w", "evt_ub_t", "evt_ub_2"]);
        let live = projection(&conn);
        spoil_projection(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(projection(&conn), live);
        assert_eq!(answers(), live_answers);
        // An accepted unadopt that names no open intention of its pair cannot
        // be replayed, and the rebuild changes nothing.
        accept_as_ref(&conn, "evt_ub_u", "evt_ub_none");
        let result = rebuild_intentions(&conn);
        assert!(
            matches!(
                &result,
                Err(RebuildError::Unreplayable { event_id, reason })
                    if event_id == "evt_ub_u"
                        && *reason == "request: no open intention of its pair has that id"
            ),
            "{result:?}"
        );
        assert_eq!(projection(&conn), live);
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. Every `intention_fire` row as `(event_id, intention_id)`,
    /// sorted.
    fn fire_rows(conn: &rusqlite::Connection) -> Vec<(String, String)> {
        let mut statement = conn
            .prepare("SELECT event_id, intention_id FROM intention_fire ORDER BY event_id, intention_id")
            .expect("prepare");
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("query");
        rows.map(|row| row.expect("row")).collect()
    }

    /// Not a test. `(event_id, intention_id)` pairs as owned strings.
    fn fires(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(e, i)| (e.to_string(), i.to_string())).collect()
    }

    #[test]
    fn a_fire_is_written_to_the_log_with_its_event_and_reminder() {
        use super::rebuild_intentions;
        let path = intention_path("fire-log-written");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_fl_1", "check the migration", &word_cue(&["deploy", "staging"]));
        create_words(&conn, "evt_fl_2", "ping the reviewer", &word_cue(&["staging"]));
        create_words(&conn, "evt_fl_3", "check the invoice", &word_cue(&["invoice", "audit"]));
        append_new(&conn, &cue_event("evt_fl_e0", "worker started"));
        assert_eq!(fire_rows(&conn), fires(&[]));
        append_new(&conn, &cue_event("evt_fl_e1", "deploy to staging"));
        let expected = fires(&[("evt_fl_e1", "evt_fl_1"), ("evt_fl_e1", "evt_fl_2")]);
        assert_eq!(fire_rows(&conn), expected);
        assert_eq!(
            append_source_event(&conn, &cue_event("evt_fl_e1", "deploy to staging")).expect("repeat"),
            AppendReport::AlreadyStored
        );
        append_new(&conn, &cue_event("evt_fl_e2", "deploy to staging again"));
        assert_eq!(fire_rows(&conn), expected);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(fire_rows(&conn), expected);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_follows_the_recorded_fires_and_matches_no_event_again() {
        use super::{insert_source_event, rebuild_intentions};
        let path = intention_path("fire-log-replayed");
        let conn = open(&path).expect("open");
        // 1. Fired live; then its stored key is changed by hand, as a later
        //    change to the text rules could change it. The fire stays.
        create_fired(&conn, "evt_fp_1", "check the migration", "evt_fp_e1");
        conn.execute(
            "UPDATE intention_spec SET words = 'deploy stagging' WHERE event_id = 'evt_fp_1'",
            [],
        )
        .expect("change the key");
        // 2. An event that holds the words but has no recorded fire, as a file
        //    written before the fire log holds it: it fires nothing.
        create_words(&conn, "evt_fp_2", "check the invoice", &word_cue(&["invoice", "audit"]));
        assert_eq!(
            insert_source_event(&conn, &cue_event("evt_fp_e2", "invoice audit done")).expect("insert"),
            AppendReport::Stored
        );
        // 3. A recorded fire whose event does not hold the words: the record
        //    decides, not the match.
        create_words(&conn, "evt_fp_3", "write the rollback plan", &word_cue(&["rollback", "plan"]));
        append_new(&conn, &cue_event("evt_fp_e3", "worker started"));
        conn.execute(
            "INSERT INTO intention_fire (event_id, intention_id) VALUES ('evt_fp_e3', 'evt_fp_3')",
            [],
        )
        .expect("record a fire by hand");
        let record = fire_rows(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(fire_state(&conn, "evt_fp_1"), fired_by("evt_fp_e1"));
        assert_eq!(fire_state(&conn, "evt_fp_2"), dormant());
        assert_eq!(fire_state(&conn, "evt_fp_3"), fired_by("evt_fp_e3"));
        assert_eq!(index_words(&conn, "evt_fp_1"), vec![]);
        assert_eq!(index_words(&conn, "evt_fp_2"), indexed(&["audit", "invoice"]));
        assert_eq!(index_words(&conn, "evt_fp_3"), vec![]);
        assert_eq!(fire_rows(&conn), record);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_stops_at_a_fire_it_cannot_replay_and_keeps_the_old_rows() {
        use super::{ack_intention, rebuild_intentions, RebuildError, RequestReport};
        let cases = [
            ("missing", "evt_fx_missing"),
            ("other-principal", "evt_fx_p"),
            ("other-audience", "evt_fx_h"),
            ("closed", "evt_fx_1"),
            ("fired-not-closed", "evt_fx_f"),
            ("time-reminder", "evt_fx_t"),
            ("not-yet-made", "evt_fx_late"),
        ];
        for (name, target) in cases {
            let path = intention_path(&format!("fire-log-fail-{name}"));
            let conn = open(&path).expect("open");
            create_fired(&conn, "evt_fx_1", "check the migration", "evt_fx_e1");
            let ack = request_event("evt_fx_a", "intention.ack", SourceTrust::Verified);
            assert_eq!(ack_intention(&conn, &ack, "evt_fx_1").expect("ack"), RequestReport::Accepted);
            let own = cue_event("evt_fx_e2", "").principal_id;
            for (event_id, principal_id, audience) in [
                ("evt_fx_p", "prn_other", "claude-code"),
                ("evt_fx_h", own, "light-harness"),
            ] {
                let report = intend(
                    &conn,
                    &NewSourceEvent {
                        principal_id,
                        audience,
                        ..create_event(event_id, "check the worker", SourceTrust::Observed)
                    },
                    &word_cue(&["worker"]),
                )
                .expect("other pair");
                assert_eq!(report, IntendReport::Created);
            }
            create_words(&conn, "evt_fx_f", "check the queue", &word_cue(&["queue", "drained"]));
            append_new(&conn, &cue_event("evt_fx_ef", "queue drained"));
            create_time(&conn, "evt_fx_t", "call the vendor back", "2026-12-31T09:00:00Z");
            append_new(&conn, &cue_event("evt_fx_e2", "worker started"));
            create_words(&conn, "evt_fx_late", "check the worker", &word_cue(&["worker"]));
            conn.execute(
                "INSERT INTO intention_fire (event_id, intention_id) VALUES ('evt_fx_e2', ?1)",
                (target,),
            )
            .expect("record a fire by hand");
            let before = projection(&conn);
            let record = log_record(&conn);
            let fire_record = fire_rows(&conn);
            match rebuild_intentions(&conn) {
                Err(RebuildError::Unreplayable { event_id, reason }) => assert_eq!(
                    (event_id.as_str(), reason),
                    ("evt_fx_e2", "fire: no dormant word intention of its pair has that id"),
                    "{name}"
                ),
                other => panic!("{name}: {other:?}"),
            }
            assert_eq!(projection(&conn), before, "{name}");
            assert_eq!(log_record(&conn), record, "{name}");
            assert_eq!(fire_rows(&conn), fire_record, "{name}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn a_fire_that_cannot_be_recorded_stores_nothing() {
        use super::AppendError;
        let path = intention_path("fire-log-atomic");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_fa_1", "check the migration", &word_cue(&["deploy", "staging"]));
        conn.execute(
            "INSERT INTO intention_fire (event_id, intention_id) VALUES ('evt_fa_e1', 'evt_fa_1')",
            [],
        )
        .expect("a row left by hand");
        let before = projection(&conn);
        let result = append_source_event(&conn, &cue_event("evt_fa_e1", "deploy to staging"));
        match &result {
            Err(AppendError::Sql(error)) => assert_eq!(
                error.to_string(),
                "UNIQUE constraint failed: intention_fire.event_id, intention_fire.intention_id"
            ),
            other => panic!("{other:?}"),
        }
        assert_eq!(read_source_event(&conn, "evt_fa_e1").expect("read"), None);
        assert_eq!(projection(&conn), before);
        assert_eq!(fire_state(&conn, "evt_fa_1"), dormant());
        assert_eq!(fire_rows(&conn), fires(&[("evt_fa_e1", "evt_fa_1")]));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rebuild_refuses_a_live_fire_the_log_does_not_hold_and_keeps_the_old_rows() {
        use super::{ack_intention, rearm_intention, rebuild_intentions, RebuildError, RequestReport};
        // A file written, or an event appended, by a build before F-64: the
        // live rows hold a fire and the log has no row for it. A rebuild would
        // take the fire back, so it refuses and changes nothing. The event
        // fires two reminders, `evt_gd_1` and `evt_gd_2`.
        for name in ["fired", "acked", "partial", "refired"] {
            let path = intention_path(&format!("fire-log-guard-{name}"));
            let conn = open(&path).expect("open");
            create_words(&conn, "evt_gd_0", "check the invoice", &word_cue(&["invoice", "audit"]));
            append_new(&conn, &cue_event("evt_gd_e0", "invoice audit done"));
            create_words(&conn, "evt_gd_2", "ping the reviewer", &word_cue(&["staging"]));
            create_fired(&conn, "evt_gd_1", "check the migration", "evt_gd_e1");
            assert_eq!(fire_state(&conn, "evt_gd_2"), fired_by("evt_gd_e1"));
            if name == "acked" {
                let ack = request_event("evt_gd_a", "intention.ack", SourceTrust::Verified);
                assert_eq!(ack_intention(&conn, &ack, "evt_gd_1").expect("ack"), RequestReport::Accepted);
            }
            if name == "refired" {
                let rearm = request_event("evt_gd_r", "intention.rearm", SourceTrust::Verified);
                assert_eq!(rearm_intention(&conn, &rearm, "evt_gd_1").expect("rearm"), RequestReport::Accepted);
                append_new(&conn, &cue_event("evt_gd_e2", "deploy to staging"));
                assert_eq!(fire_state(&conn, "evt_gd_1"), fired_by("evt_gd_e2"));
            }
            // "fired": both fires of the event lack a row. "acked" and
            // "partial": only `evt_gd_1`'s row is missing, so the guard must
            // look at closed reminders and at each reminder, not each event.
            // "refired": `evt_gd_1` keeps its row for `evt_gd_e1` and lacks the
            // one for `evt_gd_e2`, so the guard must match the event too.
            let (missing, named) = match name {
                "fired" => ("DELETE FROM intention_fire WHERE event_id = 'evt_gd_e1'", "evt_gd_e1"),
                "refired" => ("DELETE FROM intention_fire WHERE event_id = 'evt_gd_e2'", "evt_gd_e2"),
                _ => (
                    "DELETE FROM intention_fire WHERE event_id = 'evt_gd_e1' AND intention_id = 'evt_gd_1'",
                    "evt_gd_e1",
                ),
            };
            conn.execute(missing, []).expect("a fire stored by an older build");
            let before = projection(&conn);
            let record = log_record(&conn);
            let fire_record = fire_rows(&conn);
            match rebuild_intentions(&conn) {
                Err(RebuildError::Unreplayable { event_id, reason }) => assert_eq!(
                    (event_id.as_str(), reason),
                    (named, "fire: the live rows hold a fire the log does not"),
                    "{name}"
                ),
                other => panic!("{name}: {other:?}"),
            }
            assert_eq!(projection(&conn), before, "{name}");
            assert_eq!(log_record(&conn), record, "{name}");
            assert_eq!(fire_rows(&conn), fire_record, "{name}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn an_event_removed_with_its_fire_rows_can_come_back_and_rebuild_equals_live() {
        use super::rebuild_intentions;
        // An event and its fire rows leave the log together (the delete step's
        // rule). The same id can then be stored again, with the same text or
        // another, and the rebuild still equals the live rows.
        for (name, body) in [("same", "deploy to staging"), ("other", "lunch break")] {
            let path = intention_path(&format!("fire-log-comeback-{name}"));
            let conn = open(&path).expect("open");
            create_fired(&conn, "evt_cb_1", "check the migration", "evt_cb_e1");
            conn.execute_batch(
                "DELETE FROM intention_fire WHERE event_id = 'evt_cb_e1';
                 DELETE FROM source_event WHERE event_id = 'evt_cb_e1';",
            )
            .expect("remove the event with its fire rows");
            rebuild_intentions(&conn).expect("rebuild after the removal");
            assert_eq!(fire_state(&conn, "evt_cb_1"), dormant(), "{name}");
            append_new(&conn, &cue_event("evt_cb_e1", body));
            let live = projection(&conn);
            let fire_record = fire_rows(&conn);
            rebuild_intentions(&conn).expect("rebuild");
            assert_eq!(projection(&conn), live, "{name}");
            assert_eq!(fire_rows(&conn), fire_record, "{name}");
            let expected = if name == "same" { fired_by("evt_cb_e1") } else { dormant() };
            assert_eq!(fire_state(&conn, "evt_cb_1"), expected, "{name}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn rebuild_waits_for_another_writer_because_it_starts_with_a_write() {
        use super::{open_shared, rebuild_intentions};
        // ADR-016, addendum of 2026-11-13: every writing call starts its
        // transaction with a write, so it waits for another writer instead of
        // failing at once. Connection B holds the write lock and commits after
        // 300 ms; the rebuild on connection A, started meanwhile, waits for it
        // and succeeds. A rebuild that reads first (the guard before any write)
        // fails at once with "database is locked".
        let path = shared_path("rebuild-waits");
        let a = open_shared(&path, 5000).expect("a");
        create_fired(&a, "evt_bw_1", "check the migration", "evt_bw_e1");
        let b = open_shared(&path, 5000).expect("b");
        b.execute_batch("BEGIN IMMEDIATE").expect("b holds the write lock");
        let (started, wait) = std::sync::mpsc::channel();
        let rebuild = std::thread::spawn(move || {
            started.send(()).expect("send");
            let result = rebuild_intentions(&a);
            (result, fire_state(&a, "evt_bw_1"))
        });
        wait.recv().expect("started");
        std::thread::sleep(std::time::Duration::from_millis(300));
        b.execute(
            "INSERT INTO intention_word (principal_id, audience, word, intention_id)
             VALUES ('prn_other', 'claude-code', 'deploy', 'evt_bw_none')",
            [],
        )
        .expect("b writes");
        b.execute_batch("COMMIT").expect("b commits");
        let (result, state) = rebuild.join().expect("rebuild thread");
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(state, fired_by("evt_bw_e1"));
        drop(b);
        remove_shared(&path);
    }

    #[test]
    fn rebuild_equals_live_and_keeps_every_fire_over_random_sequences() {
        use super::{
            ack_intention, adopt_intention, cancel_intention, rearm_intention, rebuild_intentions,
            unadopt_intention,
        };
        // The property behind "a rebuild never takes back a fire" (ADR-016
        // addendum of 2026-12-05): over 100 fixed random sequences of creates,
        // events, acks, cancels, re-arms, adopts and unadopts, a rebuild after
        // every step leaves the projections and the fire rows as they were live,
        // under one build. That a rebuild matches no event again is pinned by
        // `rebuild_follows_the_recorded_fires_and_matches_no_event_again`.
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = |n: usize| -> usize {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let words = ["deploy", "staging", "invoice", "audit", "queue"];
        let trusts = [SourceTrust::Verified, SourceTrust::Observed, SourceTrust::Untrusted];
        let mut fires_seen = 0;
        for run in 0..100 {
            let path = intention_path(&format!("fire-log-random-{run}"));
            let conn = open(&path).expect("open");
            let mut made: Vec<String> = Vec::new();
            for step in 0..16 {
                let id = format!("evt_rn_{run}_{step}");
                let pick = next(4);
                if pick == 0 {
                    let (first, second) = (words[next(5)], words[next(5)]);
                    let cue: Vec<&str> = if first == second { vec![first] } else { vec![first, second] };
                    let body = format!("check {first} {second}");
                    let create = create_event(&id, &body, SourceTrust::Observed);
                    if intend(&conn, &create, &word_cue(&cue)).expect("intend") == IntendReport::Created {
                        made.push(id.clone());
                    }
                } else if pick == 1 || made.is_empty() {
                    let body = format!("{} {} {}", words[next(5)], words[next(5)], words[next(5)]);
                    append_new(&conn, &cue_event(&id, &body));
                } else {
                    let target = made[next(made.len())].clone();
                    let kinds = [
                        "intention.ack",
                        "intention.cancel",
                        "intention.rearm",
                        "intention.adopt",
                        "intention.unadopt",
                    ];
                    let kind = next(kinds.len());
                    let request = request_event(&id, kinds[kind], trusts[next(3)]);
                    let report = match kind {
                        0 => ack_intention(&conn, &request, &target),
                        1 => cancel_intention(&conn, &request, &target),
                        2 => rearm_intention(&conn, &request, &target),
                        3 => adopt_intention(&conn, &request, &target),
                        _ => unadopt_intention(&conn, &request, &target),
                    };
                    report.expect("request");
                }
                let live = projection(&conn);
                let fire_record = fire_rows(&conn);
                if let Err(error) = rebuild_intentions(&conn) {
                    panic!("run {run} step {step}: {error:?}");
                }
                assert_eq!(projection(&conn), live, "run {run} step {step}");
                assert_eq!(fire_rows(&conn), fire_record, "run {run} step {step}");
            }
            fires_seen += fire_rows(&conn).len();
            let _ = std::fs::remove_file(&path);
        }
        // The sequences fire reminders, so the property is not empty.
        assert!(fires_seen >= 100, "{fires_seen}");
    }

    /// Not a test. The character with code point `code`.
    fn cp(code: u32) -> char {
        char::from_u32(code).expect("a character")
    }

    /// Not a test. The `intention_words_given` row of one create, or `None`.
    fn words_given(conn: &rusqlite::Connection, event_id: &str) -> Option<String> {
        use rusqlite::OptionalExtension;
        conn.query_row(
            "SELECT words FROM intention_words_given WHERE event_id = ?1",
            (event_id,),
            |row| row.get(0),
        )
        .optional()
        .expect("read words as given")
    }

    /// Not a test. The folded words `intention_spec` holds for one create.
    fn spec_words(conn: &rusqlite::Connection, event_id: &str) -> String {
        conn.query_row(
            "SELECT words FROM intention_spec WHERE event_id = ?1",
            (event_id,),
            |row| row.get(0),
        )
        .expect("spec words")
    }

    /// Not a test. How many rows `intention_words_given` holds.
    fn given_rows(conn: &rusqlite::Connection) -> i64 {
        conn.query_row("SELECT COUNT(*) FROM intention_words_given", [], |row| row.get(0))
            .expect("count")
    }

    #[test]
    fn cue_words_are_kept_as_given_beside_the_folded_words() {
        use super::rebuild_intentions;
        let path = intention_path("words-given");
        let conn = open(&path).expect("open");
        create_words(
            &conn,
            "evt_wg_1",
            "check the release",
            &word_cue(&["Staging", "DEPLOY", "staging", "OAuth2Token"]),
        );
        // `cafe` and a separate acute accent; `CAF` and a precomposed capital
        // E with acute; a capital I with dot above, then `STANBUL`.
        let decomposed = format!("cafe{}", cp(0x301));
        let precomposed = format!("CAF{}", cp(0xc9));
        let dotted = format!("{}STANBUL", cp(0x130));
        create_words(
            &conn,
            "evt_wg_2",
            "book a table",
            &word_cue(&[decomposed.as_str(), precomposed.as_str(), dotted.as_str()]),
        );
        assert_eq!(spec_words(&conn, "evt_wg_1"), "staging deploy oauth2token");
        assert_eq!(
            words_given(&conn, "evt_wg_1").as_deref(),
            Some("Staging DEPLOY staging OAuth2Token")
        );
        assert_eq!(spec_words(&conn, "evt_wg_2"), format!("caf{} istanbul", cp(0xe9)));
        assert_eq!(
            words_given(&conn, "evt_wg_2"),
            Some(format!("{decomposed} {precomposed} {dotted}"))
        );
        // An agent-made (`untrusted`) create keeps its words as given too.
        let untrusted = intend(
            &conn,
            &create_event("evt_wg_3", "write the release notes", SourceTrust::Untrusted),
            &word_cue(&["Release", "NOTES"]),
        )
        .expect("untrusted create");
        assert_eq!(untrusted, IntendReport::Created);
        assert_eq!(words_given(&conn, "evt_wg_3").as_deref(), Some("Release NOTES"));
        let live = words_given(&conn, "evt_wg_1");
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(words_given(&conn, "evt_wg_1"), live);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn every_word_as_given_is_kept_in_order_and_folds_to_the_stored_words() {
        use super::{compose, fold_word};
        // Every list is accepted, so every word in it is letters or digits once
        // composed, and each lists at most five words.
        let lists: Vec<Vec<String>> = vec![
            ["Deploy", "deploy", "DEPLOY", "dEpLoY", "deploy"].iter().map(|w| w.to_string()).collect(),
            ["a1", "A1", "b2", "B2", "c3"].iter().map(|w| w.to_string()).collect(),
            ["e1", "d2", "c3", "b4", "a5"].iter().map(|w| w.to_string()).collect(),
            vec![format!("{0}T{0}M", cp(0x130)), "itim".into(), format!("I{}TIM", cp(0x307))],
            vec![format!("e{}cole", cp(0x301)), format!("{}cole", cp(0xc9)), format!("{}COLE", cp(0xe9))],
            vec![format!("{}lpha", cp(0x1f71)), format!("{}{}lpha", cp(0x3b1), cp(0x301))],
            vec!["x".to_string(); 5],
        ];
        let path = intention_path("words-given-in-order");
        let conn = open(&path).expect("open");
        for (n, list) in lists.iter().enumerate() {
            let words: Vec<&str> = list.iter().map(String::as_str).collect();
            let event_id = format!("evt_wl_{n}");
            let report = intend(
                &conn,
                &create_event(&event_id, "check the list", SourceTrust::Observed),
                &word_cue(&words),
            )
            .expect("intend");
            assert_eq!(report, IntendReport::Created, "{event_id}");
            let given = words_given(&conn, &event_id).expect("words as given");
            assert_eq!(given, words.join(" "), "{event_id}: not every word, in order");
            // Folding each word as given, and keeping each folded word once in
            // first-seen order, gives the folded words `intention_spec` holds.
            let mut refolded: Vec<String> = Vec::new();
            for word in given.split(' ') {
                let key = fold_word(&compose(word));
                if !refolded.contains(&key) {
                    refolded.push(key);
                }
            }
            assert_eq!(refolded.join(" "), spec_words(&conn, &event_id), "{event_id}");
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_refused_create_keeps_its_words_as_given_and_nothing_else_does() {
        use super::IntentionError;
        let path = intention_path("words-given-refused");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_wr_1", "check the invoice", &word_cue(&["Invoice", "audit"]));
        let report = intend(
            &conn,
            &create_event("evt_wr_2", "check the invoice", SourceTrust::Observed),
            &word_cue(&["AUDIT", "invoice"]),
        )
        .expect("duplicate");
        assert!(matches!(report, IntendReport::Refused(_)), "{report:?}");
        assert_eq!(words_given(&conn, "evt_wr_2").as_deref(), Some("AUDIT invoice"));
        create_time(&conn, "evt_wr_3", "call the vendor back", "2026-11-10T09:00:00Z");
        assert_eq!(words_given(&conn, "evt_wr_3"), None);
        let refused = intend(
            &conn,
            &create_event("evt_wr_4", "check the invoice", SourceTrust::Observed),
            &word_cue(&["Invoice", "The"]),
        );
        assert!(matches!(refused, Err(IntentionError::CommonWord("the"))), "{refused:?}");
        assert_eq!(words_given(&conn, "evt_wr_4"), None);
        let repeat = intend(
            &conn,
            &create_event("evt_wr_1", "check the invoice", SourceTrust::Observed),
            &word_cue(&["INVOICE", "Audit"]),
        )
        .expect("repeat");
        assert_eq!(repeat, IntendReport::AlreadyStored);
        assert_eq!(words_given(&conn, "evt_wr_1").as_deref(), Some("Invoice audit"));
        assert_eq!(given_rows(&conn), 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_create_listing_more_than_five_cue_words_is_refused_and_stores_nothing() {
        use super::IntentionError;
        let path = intention_path("words-given-limit");
        let conn = open(&path).expect("open");
        // Five words, one folded word: accepted, and all five are kept.
        create_words(
            &conn,
            "evt_wn_5",
            "check the deploy",
            &word_cue(&["Deploy", "deploy", "DEPLOY", "dEpLoY", "deploy"]),
        );
        let six = intend(
            &conn,
            &create_event("evt_wn_6", "check the deploy", SourceTrust::Observed),
            &word_cue(&["Deploy", "deploy", "DEPLOY", "dEpLoY", "deploy", "Deploy"]),
        );
        assert!(
            matches!(six, Err(IntentionError::Invalid("words: list at most 5 words"))),
            "{six:?}"
        );
        assert_nothing_stored(&conn, "evt_wn_6");
        assert_eq!(words_given(&conn, "evt_wn_6"), None);
        // The distinct-word check runs first, so six distinct words keep its
        // message.
        let distinct = intend(
            &conn,
            &create_event("evt_wn_7", "check the deploy", SourceTrust::Observed),
            &word_cue(&["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"]),
        );
        assert!(
            matches!(distinct, Err(IntentionError::Invalid("words: give 1 to 5 distinct words"))),
            "{distinct:?}"
        );
        assert_eq!(given_rows(&conn), 1);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_refuses_a_cue_word_redact_changes_and_stores_nothing() {
        use super::IntentionError;
        let path = intention_path("words-given-secret");
        let conn = open(&path).expect("open");
        // Made-up values of the two listed shapes a word of letters and digits
        // can take: an AWS access key id and a Google API key.
        let aws = format!("AKIA{}", "Z".repeat(16));
        let google = format!("AIza{}", "z".repeat(35));
        for (n, secret) in [aws.as_str(), google.as_str()].into_iter().enumerate() {
            let event_id = format!("evt_ws_{n}");
            let refused = intend(
                &conn,
                &create_event(&event_id, "check the keys", SourceTrust::Observed),
                &word_cue(&["deploy", secret]),
            );
            assert!(
                matches!(
                    refused,
                    Err(IntentionError::Invalid(
                        "words: a word has the form of a secret or could not be checked"
                    ))
                ),
                "{event_id}: {refused:?}"
            );
            assert_nothing_stored(&conn, &event_id);
            assert_eq!(words_given(&conn, &event_id), None);
        }
        // The word checks and the limit come first.
        let common = intend(
            &conn,
            &create_event("evt_ws_c", "check the keys", SourceTrust::Observed),
            &word_cue(&[aws.as_str(), "the"]),
        );
        assert!(matches!(common, Err(IntentionError::CommonWord("the"))), "{common:?}");
        let listed = intend(
            &conn,
            &create_event("evt_ws_l", "check the keys", SourceTrust::Observed),
            &word_cue(&[aws.as_str(); 6]),
        );
        assert!(
            matches!(listed, Err(IntentionError::Invalid("words: list at most 5 words"))),
            "{listed:?}"
        );
        // A word `redact` leaves unchanged is stored as given.
        create_words(&conn, "evt_ws_ok", "check the keys", &word_cue(&["Deploy", "AKIA"]));
        assert_eq!(words_given(&conn, "evt_ws_ok").as_deref(), Some("Deploy AKIA"));
        let specs: i64 = conn
            .query_row("SELECT COUNT(*) FROM intention_spec", [], |row| row.get(0))
            .expect("count");
        assert_eq!(specs, 1);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intend_refuses_a_key_id_in_any_letter_case_or_with_a_dotted_capital_i() {
        use super::IntentionError;
        let path = intention_path("words-given-secret-folded");
        let conn = open(&path).expect("open");
        // Made-up AWS access key ids that `redact` does not change as given:
        // lower case, mixed case, a capital I with dot above, and a capital I
        // followed by a combining dot above. Each folds and upper-cases to a
        // listed shape.
        let tail = "Z".repeat(16);
        let forms = [
            format!("akia{}", "z".repeat(16)),
            format!("AkIa{tail}"),
            format!("AK{}A{tail}", cp(0x130)),
            format!("AKI{}A{tail}", cp(0x307)),
        ];
        for (n, form) in forms.iter().enumerate() {
            let event_id = format!("evt_wf_{n}");
            let refused = intend(
                &conn,
                &create_event(&event_id, "check the keys", SourceTrust::Observed),
                &word_cue(&["deploy", form.as_str()]),
            );
            assert!(
                matches!(
                    refused,
                    Err(IntentionError::Invalid(
                        "words: a word has the form of a secret or could not be checked"
                    ))
                ),
                "{event_id}: {refused:?}"
            );
            assert_nothing_stored(&conn, &event_id);
            assert_eq!(words_given(&conn, &event_id), None);
        }
        assert_eq!(given_rows(&conn), 0);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn f_b9_a_word_only_in_the_cue_text_fires_and_rebuilds_the_same() {
        use super::{append_source_event_cued, rebuild_intentions};
        let path = intention_path("f-b9-cued");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_b9_r", "check the herd", &word_cue(&["zebra"]));
        let event = cue_event("evt_b9_e", "alpha");
        let report = append_source_event_cued(&conn, &event, "alpha zebra").expect("append");
        assert_eq!(report, AppendReport::Stored);
        let fired = ("fired".to_string(), Some("evt_b9_e".to_string()));
        assert_eq!(fire_state(&conn, "evt_b9_r"), fired);
        assert_eq!(read_source_event(&conn, "evt_b9_e").expect("read"), Some("alpha".to_string()));
        let fires: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM intention_fire WHERE event_id = 'evt_b9_e' AND intention_id = 'evt_b9_r'",
                [],
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(fires, 1);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(fire_state(&conn, "evt_b9_r"), fired);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn f_b9_a_body_with_a_word_the_cue_text_lacks_is_refused_and_stores_nothing() {
        use super::{append_source_event_cued, AppendError};
        let path = intention_path("f-b9-refused");
        let conn = open(&path).expect("open");
        create_words(&conn, "evt_b9_r", "check the herd", &word_cue(&["zebra"]));
        for (body, cue_text) in [("alpha zebra", "zebra"), ("alpha", ""), ("Alpha beta", "alpha")] {
            let refused = append_source_event_cued(&conn, &cue_event("evt_b9_e", body), cue_text);
            assert!(
                matches!(
                    refused,
                    Err(AppendError::Invalid("cue text: the body holds a word the cue text does not"))
                ),
                "{body:?} {cue_text:?}: {refused:?}"
            );
            assert_eq!(read_source_event(&conn, "evt_b9_e").expect("read"), None);
            assert_eq!(fire_state(&conn, "evt_b9_r"), dormant());
        }
        let _ = std::fs::remove_file(&path);
    }
}
