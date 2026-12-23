//! The owner's minimal delete of recorded events (F-51.8f; memo D-086). It is
//! not FR-25 subject erasure: no tamper-evident receipt is stored, and only
//! the recorder's two kinds are removed. Reminders, their requests, their
//! outcomes, and their cue words as given (F-65) stay. What a removed event
//! fired is taken back: its `intention_fire` rows (F-64) go with it, and the
//! reminders are worked out again from the remaining log, as FR-25 asks of a
//! derived record, by the rebuild's own replay, in the same transaction.

use crate::scan::{IndexBuilder, ScanError, TextKind, WindowIndex, MIN_BASE, WINDOW};
use crate::{intention_adopted, replay_log, RebuildError};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, ErrorCode, OptionalExtension, Transaction, TransactionBehavior};
use std::collections::{BTreeMap, BTreeSet};

/// The kinds the recorder writes (F-51.8b): a typed prompt and a tool's
/// result. Only these are ever deleted here.
pub const RECORDED_KINDS: [&str; 2] = ["coding.prompt", "coding.tool_output"];

/// What `delete_recorded_events` removed and what it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteReport {
    /// `coding.prompt` events removed.
    pub prompts: usize,
    /// `coding.tool_output` events removed.
    pub tool_results: usize,
    /// Every reminder whose state or trigger is not what it was, in id order.
    pub changed: Vec<ReminderChange>,
    /// Every kept reminder, then every kept fact, of the pair whose own rows
    /// hold at least one window of a deleted body, each in id order (P13
    /// feature 2, step 1).
    pub kept_copies: Vec<KeptCopy>,
    /// Recorded events the age limit of `delete_older_and_index` reached but
    /// kept, because a reminder still `fired` has a fire row of them (P13
    /// feature 3); 0 for a delete with no age limit.
    pub kept_for_open_reminders: usize,
}

/// A kept reminder or fact that holds at least one 16-byte window of a
/// deleted body (P13 feature 2, step 1). Ids and states only: it carries no
/// text, cue word, subject or value, and no id of a deleted event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeptCopy {
    Reminder {
        intention_id: String,
        /// The reminder's state after the replay.
        state: String,
        /// The trust its create request was stored with: `verified`,
        /// `observed` or `untrusted` (the agent's).
        created_trust: String,
        /// `intention_adopted` for it.
        adopted: bool,
    },
    Fact {
        fact_id: String,
        /// No newer fact replaced it (`replaced_by` is empty).
        current: bool,
    },
}

/// One reminder whose `(state, fired_by_event_id)` changed. `None` is a
/// reminder row that was not there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReminderChange {
    pub intention_id: String,
    pub before: Option<(String, Option<String>)>,
    pub after: Option<(String, Option<String>)>,
}

/// Why nothing was deleted.
#[derive(Debug)]
pub enum DeleteError {
    /// The one id named is not an event of this principal and audience.
    NotFound,
    /// The one id named is an event of this pair, but not a recorded one.
    NotRecorded,
    /// The remaining log cannot be replayed (`rebuild_intentions` would fail
    /// the same way); nothing was deleted.
    Rebuild(RebuildError),
    /// The deleted text could not be indexed for the scan (a text over 4 GiB,
    /// or more than 2^32 texts); nothing was deleted.
    Scan(ScanError),
    /// The age limit is not a UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`;
    /// nothing was deleted.
    BadCutoff,
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for DeleteError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// How many recorded events of the pair `delete_recorded_events` would remove
/// now: `(prompts, tool_results)`. `only` limits it to that one id. Writes
/// nothing.
pub fn recorded_counts(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    only: Option<&str>,
) -> Result<(usize, usize), rusqlite::Error> {
    taken_counts(conn, principal_id, audience, only, None)
}

/// The events of a reminder still `fired` that has a fire row of them: the
/// age-limited delete keeps these (P13 feature 3). Every such event, the
/// first fire of a reminder re-armed and fired again included.
const OPEN_FIRES: &str = "SELECT f.event_id FROM intention_fire f
     JOIN intention i ON i.intention_id = f.intention_id WHERE i.state = 'fired'";

/// The rows of `source_event` a delete takes: of the pair (?1, ?2), of kind
/// ?3 or ?4, and every one, or the one ?5 names, or with ?6 those stored
/// (`recorded_at`) before ?6 that `OPEN_FIRES` does not hold. The count, the
/// read of the text and the delete all use it, so they take the same rows.
fn taken() -> String {
    format!(
        "principal_id = ?1 AND audience = ?2 AND kind IN (?3, ?4)
           AND (?5 IS NULL OR event_id = ?5)
           AND (?6 IS NULL OR (recorded_at < ?6 AND event_id NOT IN ({OPEN_FIRES})))"
    )
}

/// `(prompts, tool_results)` the rows `taken` names.
fn taken_counts(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    only: Option<&str>,
    before: Option<&str>,
) -> Result<(usize, usize), rusqlite::Error> {
    let sql = format!("SELECT COUNT(*) FROM source_event WHERE {}", taken());
    let count = |kind: &str| {
        conn.query_row(&sql, (principal_id, audience, kind, kind, only, before), |row| row.get::<_, i64>(0))
            .map(|n| n as usize)
    };
    Ok((count(RECORDED_KINDS[0])?, count(RECORDED_KINDS[1])?))
}

/// Recorded events of the pair stored before `before` that `OPEN_FIRES`
/// holds: the ones the age-limited delete keeps.
fn kept_for_open(conn: &Connection, principal_id: &str, audience: &str, before: &str) -> Result<usize, rusqlite::Error> {
    conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM source_event
             WHERE principal_id = ?1 AND audience = ?2 AND kind IN (?3, ?4)
               AND recorded_at < ?5 AND event_id IN ({OPEN_FIRES})"
        ),
        (principal_id, audience, RECORDED_KINDS[0], RECORDED_KINDS[1], before),
        |row| row.get::<_, i64>(0),
    )
    .map(|n| n as usize)
}

/// `before` is a UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`: SQLite's
/// `strftime` gives back the same text, the form `recorded_at` is stored in,
/// so the text comparison of `taken` orders by time.
fn check_before(conn: &Connection, before: &str) -> Result<(), DeleteError> {
    let normal: Option<String> =
        conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)", [before], |row| row.get(0))?;
    if normal.as_deref() == Some(before) {
        Ok(())
    } else {
        Err(DeleteError::BadCutoff)
    }
}

/// What `delete_older_and_index` with the same `before` would do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OlderCounts {
    /// `coding.prompt` events it would remove.
    pub prompts: usize,
    /// `coding.tool_output` events it would remove.
    pub tool_results: usize,
    /// Events stored before `before` that it would keep, because a reminder
    /// still `fired` has a fire row of them.
    pub kept_for_open_reminders: usize,
}

/// How many recorded events of the pair `delete_older_and_index` with the
/// same `before` would remove now, and how many stored before it it would
/// keep. `before` must be a UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`, or
/// `BadCutoff`. Writes nothing; reads no clock.
pub fn older_counts(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    before: &str,
) -> Result<OlderCounts, DeleteError> {
    check_before(conn, before)?;
    let (prompts, tool_results) = taken_counts(conn, principal_id, audience, None, Some(before))?;
    let kept_for_open_reminders = kept_for_open(conn, principal_id, audience, before)?;
    Ok(OlderCounts { prompts, tool_results, kept_for_open_reminders })
}

/// `delete_and_index` for the recorded events of the pair stored
/// (`recorded_at`) before `before`, a UTC time in the form
/// `YYYY-MM-DDTHH:MM:SSZ` the caller reads from the clock (P13 feature 3).
/// An event that fired a reminder still `fired` (one that has a fire row of
/// it) is kept, so that reminder keeps its fire and stays due, and the kept
/// ones are counted in `DeleteReport::kept_for_open_reminders`. Every other
/// step is `delete_and_index`'s, in the same one transaction: an event that
/// fired a reminder now acknowledged, cancelled or re-armed goes, and the
/// reminder keeps its state; a kept event's text is a kept value, so a
/// window it holds is dropped, not searched for. Not a time in that form is
/// `BadCutoff`, and nothing is deleted.
pub fn delete_older_and_index(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    before: &str,
) -> Result<(DeleteReport, WindowIndex), DeleteError> {
    check_before(conn, before)?;
    delete_taken(conn, principal_id, audience, None, Some(before))
}

/// Each reminder's `(state, fired_by_event_id)`, by id.
fn reminder_states(
    conn: &Connection,
) -> Result<BTreeMap<String, (String, Option<String>)>, rusqlite::Error> {
    let mut statement = conn.prepare("SELECT intention_id, state, fired_by_event_id FROM intention")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?))))?;
    rows.collect()
}

/// Delete the recorded events (`RECORDED_KINDS`) of one principal and
/// audience, or only the one `only` names, and work out the reminders again
/// from what remains, in one transaction:
///
/// 1. `PRAGMA secure_delete = ON` is set on `conn` (and left on), so SQLite
///    writes zeros over each deleted cell and over the pages the delete frees
///    (sqlite.org/pragma.html). It does not clear stale copies a page can keep
///    in its unused gap (P13 section 2, correction of 2026-12-21), so the
///    `VACUUM` in `scrub_file` is still needed;
/// 2. with `only`, an id that is not an event of the pair is `NotFound`, and
///    one of another kind is `NotRecorded`; nothing is deleted;
/// 3. the events' `intention_fire` rows, then the events, are deleted; no
///    other row of the log is touched, so the event ids can be stored again;
/// 4. when at least one was deleted, the rebuild's replay runs
///    (`replay_log`, the body of `rebuild_intentions`), so a reminder a
///    deleted event fired loses that fire: an open one is `dormant` again,
///    an acknowledged or cancelled one stays closed. The replay matches no text (F-64): a later remaining
///    event fires it only if that event has its own fire row, which it
///    cannot have, since the reminder was already fired when it was stored.
///    Its next new cue fires it live. A replay error rolls everything back
///    (`Rebuild`);
/// 5. every reminder whose state or trigger changed is reported, whether or
///    not a deleted event caused it.
///
/// Nothing deleted changes nothing. It reads no clock and stores no event.
/// The transaction starts with `BEGIN IMMEDIATE` (`Transaction::new_unchecked`),
/// so it takes the write lock before it reads, and another writer makes it
/// wait for the busy timeout instead of failing at once (ADR-016, addendum of
/// 2026-11-13); it fails with `Sql` inside a caller's transaction. The
/// deleted text can still be in the database file and the write-ahead log
/// after the commit: `scrub_file` is the second half, and the scan of
/// `delete_and_index`'s index shows whether it worked.
pub fn delete_recorded_events(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    only: Option<&str>,
) -> Result<DeleteReport, DeleteError> {
    delete_and_index(conn, principal_id, audience, only).map(|(report, _)| report)
}

/// The bytes of a TEXT or BLOB value; `None` for any other type.
fn text_or_blob(value: ValueRef<'_>) -> Option<&[u8]> {
    match value {
        ValueRef::Text(bytes) | ValueRef::Blob(bytes) => Some(bytes),
        _ => None,
    }
}

/// `delete_recorded_events`, and the index of the deleted text that the
/// self-scan after the scrub needs (P13 feature 1, steps 1 to 4). Everything
/// it reads is read inside the same `BEGIN IMMEDIATE` transaction and held in
/// memory only (P13 rule 2):
///
/// - before the `DELETE`: the stored `body` of each event about to go (a body
///   text), and its `trace_ids`, `session_id` and `task_id` (metadata texts);
///   the hash base, from SQLite's `randomblob(8)` mapped into the range
///   `IndexBuilder::new` accepts; and the negative control, a `randomblob(16)`
///   window that is never written;
/// - after the `DELETE`: the first 16 bytes of the oldest kept body of at
///   least 16 bytes, if one exists, as the kept-body control;
/// - after the replay, just before the commit: every TEXT and BLOB value of
///   every table, and every column of `sqlite_master`, through
///   `WindowIndex::drop_kept`, so a window a kept row also holds cannot count
///   as a find; and, just before that drop, the texts of the pair's kept
///   reminders and facts, to name each one that holds a window of a deleted
///   body (`DeleteReport::kept_copies`, P13 feature 2, step 1).
///
/// When nothing was deleted the index holds no window of deleted text.
pub fn delete_and_index(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    only: Option<&str>,
) -> Result<(DeleteReport, WindowIndex), DeleteError> {
    delete_taken(conn, principal_id, audience, only, None)
}

/// `delete_and_index` of the rows `taken` names, with `limit` as its ?6.
fn delete_taken(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    only: Option<&str>,
    limit: Option<&str>,
) -> Result<(DeleteReport, WindowIndex), DeleteError> {
    conn.execute_batch("PRAGMA secure_delete = ON")?;
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    if let Some(event_id) = only {
        let kind: Option<String> = tx
            .query_row(
                "SELECT kind FROM source_event WHERE event_id = ?1 AND principal_id = ?2 AND audience = ?3",
                (event_id, principal_id, audience),
                |row| row.get(0),
            )
            .optional()?;
        match kind {
            None => return Err(DeleteError::NotFound),
            Some(kind) if !RECORDED_KINDS.contains(&kind.as_str()) => return Err(DeleteError::NotRecorded),
            Some(_) => {}
        }
    }
    let before = reminder_states(&tx)?;
    let mut builder = index_builder(&tx)?;
    {
        let mut statement =
            tx.prepare(&format!("SELECT body, trace_ids, session_id, task_id FROM source_event WHERE {}", taken()))?;
        let mut rows = statement.query((principal_id, audience, RECORDED_KINDS[0], RECORDED_KINDS[1], only, limit))?;
        while let Some(row) = rows.next()? {
            for (column, kind) in [(0, TextKind::Body), (1, TextKind::Metadata), (2, TextKind::Metadata), (3, TextKind::Metadata)] {
                if let Some(bytes) = text_or_blob(row.get_ref(column)?) {
                    builder.add_text(kind, bytes).map_err(DeleteError::Scan)?;
                }
            }
        }
    }
    // Read before the delete; the delete changes no reminder's state, so the
    // same rows stay out of `taken` until the replay.
    let kept_for_open_reminders = match limit {
        Some(limit) => kept_for_open(&tx, principal_id, audience, limit)?,
        None => 0,
    };
    let mut removed = [0usize; 2];
    for (n, kind) in RECORDED_KINDS.iter().enumerate() {
        // An event `taken` names has no fire row of a reminder still `fired`,
        // so removing its fire rows changes which rows `taken` names for none.
        tx.execute(
            &format!("DELETE FROM intention_fire WHERE event_id IN (SELECT event_id FROM source_event WHERE {})", taken()),
            (principal_id, audience, kind, kind, only, limit),
        )?;
        removed[n] = tx.execute(
            &format!("DELETE FROM source_event WHERE {}", taken()),
            (principal_id, audience, kind, kind, only, limit),
        )?;
    }
    let kept: Option<Vec<u8>> = tx
        .query_row(
            "SELECT substr(CAST(body AS BLOB), 1, ?1) FROM source_event
             WHERE length(CAST(body AS BLOB)) >= ?1 ORDER BY seq LIMIT 1",
            [WINDOW as i64],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(window) = kept.and_then(|kept| <[u8; WINDOW]>::try_from(kept).ok()) {
        builder.add_kept_control(window);
    }
    let mut index = builder.build();
    if removed == [0, 0] {
        return Ok((
            DeleteReport { prompts: 0, tool_results: 0, changed: Vec::new(), kept_copies: Vec::new(), kept_for_open_reminders },
            index,
        ));
    }
    replay_log(&tx).map_err(DeleteError::Rebuild)?;
    let after = reminder_states(&tx)?;
    // Before the drop: it removes a window at the first kept value that holds
    // it, so asked after it, no kept copy would be named.
    let kept_copies = kept_copies(&tx, principal_id, audience, &index)?;
    drop_kept_values(&tx, &mut index)?;
    tx.commit()?;
    let mut ids: Vec<&String> = before.keys().chain(after.keys()).collect();
    ids.sort();
    ids.dedup();
    let changed = ids
        .into_iter()
        .filter(|id| before.get(*id) != after.get(*id))
        .map(|id| ReminderChange {
            intention_id: id.clone(),
            before: before.get(id).cloned(),
            after: after.get(id).cloned(),
        })
        .collect();
    Ok((DeleteReport { prompts: removed[0], tool_results: removed[1], changed, kept_copies, kept_for_open_reminders }, index))
}

/// A builder with this run's hash base and its negative control, both drawn
/// from SQLite's `randomblob` (no new crate).
fn index_builder(tx: &Transaction<'_>) -> Result<IndexBuilder, DeleteError> {
    let random: Vec<u8> = tx.query_row("SELECT randomblob(8)", [], |row| row.get(0))?;
    let base = hash_base(u64::from_le_bytes(random.try_into().unwrap_or_default()));
    let mut builder = IndexBuilder::new(base).map_err(DeleteError::Scan)?;
    let negative: Vec<u8> = tx.query_row("SELECT randomblob(?1)", [WINDOW as i64], |row| row.get(0))?;
    builder.add_negative_control(negative.try_into().unwrap_or_default());
    Ok(builder)
}

/// A random number mapped onto every base `IndexBuilder::new` accepts, 256 to
/// 2^61 - 3 (2^61 - 1 is the hash's modulus).
fn hash_base(random: u64) -> u64 {
    MIN_BASE + random % ((1u64 << 61) - 2 - MIN_BASE)
}

/// Runs every TEXT and BLOB value of every table, and every column of
/// `sqlite_master` (the schema's text and the names), through `drop_kept`.
fn drop_kept_values(tx: &Transaction<'_>, index: &mut WindowIndex) -> Result<(), rusqlite::Error> {
    let mut tables: Vec<String> = vec![String::from("sqlite_master")];
    let mut statement = tx.prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
    for name in statement.query_map([], |row| row.get(0))? {
        tables.push(name?);
    }
    for table in tables {
        let mut statement = tx.prepare(&format!("SELECT * FROM \"{}\"", table.replace('"', "\"\"")))?;
        let width = statement.column_count();
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            for column in 0..width {
                if let Some(bytes) = text_or_blob(row.get_ref(column)?) {
                    index.drop_kept(bytes);
                }
            }
        }
    }
    Ok(())
}

/// Every text a reminder of the pair keeps in its own rows, as `(id, text)`:
/// the create body and its projection copy, the cue words (as given, as
/// stored, and each indexed word), the `task_scope` copies, and the bodies of
/// the requests of its own pair that name it (the owner's notes). Another
/// pair's request can name it too (refused, but stored with its reference);
/// that note is not the reminder's copy, and is only in the dropped count.
const REMINDER_TEXTS: &str = "SELECT i.intention_id, v.text FROM intention i JOIN (
         SELECT intention_id AS id, text FROM intention
         UNION ALL SELECT intention_id, words FROM intention
         UNION ALL SELECT intention_id, task_scope FROM intention
         UNION ALL SELECT event_id, body FROM source_event WHERE kind = 'intention.create'
         UNION ALL SELECT event_id, words FROM intention_spec
         UNION ALL SELECT event_id, task_scope FROM intention_spec
         UNION ALL SELECT event_id, words FROM intention_words_given
         UNION ALL SELECT intention_id, word FROM intention_word
         UNION ALL SELECT r.intention_id, e.body FROM intention_ref r
             JOIN source_event e ON e.event_id = r.event_id
             JOIN intention j ON j.intention_id = r.intention_id
                 AND j.principal_id = e.principal_id AND j.audience = e.audience
     ) v ON v.id = i.intention_id
     WHERE i.principal_id = ?1 AND i.audience = ?2";

/// Every text a fact of the pair keeps in its own rows, as `(id, text)`: its
/// subject (in the projection and the log) and its subject words, and its
/// value (in the projection and the event body).
const FACT_TEXTS: &str = "SELECT f.fact_id, v.text FROM fact f JOIN (
         SELECT fact_id AS id, subject AS text FROM fact
         UNION ALL SELECT fact_id, value FROM fact
         UNION ALL SELECT event_id, subject FROM fact_spec
         UNION ALL SELECT fact_id, word FROM fact_cue
         UNION ALL SELECT event_id, body FROM source_event WHERE kind = 'fact.record'
     ) v ON v.id = f.fact_id
     WHERE f.principal_id = ?1 AND f.audience = ?2";

/// The kept reminders and facts of the pair whose own rows hold at least one
/// window of a deleted body (P13 feature 2, step 1): reminders, then facts,
/// each in id order. Asked with `holds_body_window`, which drops nothing, so
/// every kept value that holds a window is found, not only the first. A
/// metadata window (a session, folder or trace value) does not name one. It
/// reads the texts inside the transaction and keeps none of them.
fn kept_copies(
    tx: &Transaction<'_>,
    principal_id: &str,
    audience: &str,
    index: &WindowIndex,
) -> Result<Vec<KeptCopy>, rusqlite::Error> {
    let holding = |sql: &str| -> Result<BTreeSet<String>, rusqlite::Error> {
        let mut statement = tx.prepare(sql)?;
        let mut rows = statement.query((principal_id, audience))?;
        let mut ids = BTreeSet::new();
        while let Some(row) = rows.next()? {
            if text_or_blob(row.get_ref(1)?).is_some_and(|text| index.holds_body_window(text)) {
                ids.insert(row.get(0)?);
            }
        }
        Ok(ids)
    };
    let mut copies = Vec::new();
    for intention_id in holding(REMINDER_TEXTS)? {
        let (state, created_trust) = tx.query_row(
            "SELECT state, created_trust FROM intention WHERE intention_id = ?1",
            [&intention_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let adopted = intention_adopted(tx, principal_id, audience, &intention_id)?;
        copies.push(KeptCopy::Reminder { intention_id, state, created_trust, adopted });
    }
    for fact_id in holding(FACT_TEXTS)? {
        let current = tx.query_row("SELECT replaced_by IS NULL FROM fact WHERE fact_id = ?1", [&fact_id], |row| row.get(0))?;
        copies.push(KeptCopy::Fact { fact_id, current });
    }
    Ok(copies)
}

/// Why `VACUUM` did not rebuild the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrubFailure {
    /// Another connection held a lock (`SQLITE_BUSY` or `SQLITE_LOCKED`).
    Busy,
    /// The disk is full (`SQLITE_FULL`); `VACUUM` can need up to twice the
    /// file's size in free space (sqlite.org/lang_vacuum.html).
    DiskFull,
    /// Any other error.
    Other,
}

/// What `scrub_file` managed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scrub {
    /// Why `VACUUM` failed, or `None` when it rebuilt the file.
    pub vacuum_failed: Option<ScrubFailure>,
    /// `PRAGMA wal_checkpoint(TRUNCATE)` completed, so the write-ahead log is
    /// zero bytes long and every page is in the database file. False when
    /// another connection was reading; deleted text can then still be in
    /// the database file and in the log.
    pub wal_emptied: bool,
}

impl Scrub {
    /// `VACUUM` rebuilt the file and the log is empty. Whether deleted text
    /// is gone from the three files is a fact about bytes, which only the
    /// scan shows (P13 feature 1).
    pub fn clean(&self) -> bool {
        self.vacuum_failed.is_none() && self.wal_emptied
    }
}

/// Why a `VACUUM` failed, from SQLite's error code.
fn failure_of(error: &rusqlite::Error) -> ScrubFailure {
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => ScrubFailure::Busy,
        Some(ErrorCode::DiskFull) => ScrubFailure::DiskFull,
        _ => ScrubFailure::Other,
    }
}

/// After a delete: `VACUUM`, then `PRAGMA wal_checkpoint(TRUNCATE)`. A
/// `VACUUM` that fails (another connection holds a lock, or the disk is full)
/// is reported, not returned; the checkpoint still runs. Old frames stay in the
/// write-ahead log until it is emptied (sqlite.org/fileformat2.html), and a
/// reader of another connection keeps the checkpoint from completing
/// (sqlite.org/wal.html, "Checkpoint starvation"). It deletes no row.
pub fn scrub_file(conn: &Connection) -> Result<Scrub, rusqlite::Error> {
    let vacuum_failed = conn.execute_batch("VACUUM").err().map(|error| failure_of(&error));
    // The first column is 1 when the checkpoint could not complete
    // (sqlite.org/pragma.html#pragma_wal_checkpoint); a completed TRUNCATE
    // leaves the log zero bytes long (sqlite.org/c3ref/wal_checkpoint_v2.html).
    let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
    Ok(Scrub { vacuum_failed, wal_emptied: busy == 0 })
}

/// `scrub_file`, tried up to `tries` times in all while another connection
/// holds the file (P13 feature 1, the bounded retry); `pause` runs before
/// each try after the first. A try after a `VACUUM` that completed runs only
/// the checkpoint: the rebuilt file is already in the log, and the checkpoint
/// copies it into the database file and empties the log. A full disk, or any
/// other failure, is not tried again: waiting does not free space. The caller
/// keeps what it scans for in memory meanwhile; nothing here reads it. The
/// first try always runs, so `tries` 0 is one try.
pub fn scrub_file_retrying(conn: &Connection, tries: u32, pause: &mut dyn FnMut()) -> Result<Scrub, rusqlite::Error> {
    let mut scrub = scrub_file(conn)?;
    for _ in 1..tries {
        if !worth_another_try(&scrub) {
            break;
        }
        pause();
        if scrub.vacuum_failed.is_some() {
            scrub.vacuum_failed = conn.execute_batch("VACUUM").err().map(|error| failure_of(&error));
        }
        let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
        scrub.wal_emptied = busy == 0;
    }
    Ok(scrub)
}

/// Whether another try can help: only while another connection holds the
/// file (a busy `VACUUM`, or a checkpoint a reader keeps from completing).
fn worth_another_try(scrub: &Scrub) -> bool {
    !scrub.clean() && matches!(scrub.vacuum_failed, None | Some(ScrubFailure::Busy))
}

#[cfg(test)]
mod tests {
    use super::{
        delete_recorded_events, recorded_counts, scrub_file, DeleteError, ReminderChange, Scrub, ScrubFailure,
        RECORDED_KINDS,
    };
    use crate::recorder::{prepare, record, Channel, Prepared};
    use crate::{
        ack_intention, intend, open, open_shared, rebuild_intentions, rearm_intention, IntendReport,
        IntentionCue, NewSourceEvent, RebuildError, SourceTrust,
    };
    use std::path::{Path, PathBuf};

    const P: &str = "prn_owner";
    const A: &str = "claude-code";
    /// A made-up value the redaction rules do not know, so it is stored.
    const CANARY: &str = "zqxjcanary9931";

    fn path(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("fieldjay-delete-{name}-{}.db", std::process::id()));
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
        path
    }

    fn remove(path: &Path) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    fn request<'a>(event_id: &'a str, kind: &'a str, body: &'a str, trust: SourceTrust) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id,
            body,
            occurred_at: "2026-12-01T09:00:00Z",
            session_id: "terminal",
            task_id: "",
            trace_ids: "[]",
            contract_version: "fieldjay-coding-0.1",
            kind,
            principal_id: P,
            audience: A,
            source_trust: trust,
        }
    }

    /// Not a test. A verified word reminder `id` on `words`.
    fn remind(conn: &rusqlite::Connection, id: &str, text: &str, words: &[&str]) {
        let cue = IntentionCue::Words { words, task_scope: None, expires_at: None };
        let event = request(id, "intention.create", text, SourceTrust::Verified);
        assert_eq!(intend(conn, &event, &cue).expect("intend"), IntendReport::Created);
    }

    /// Not a test. Records a prompt (`cc-prompt-<id>`) or a tool result
    /// (`cc-tool-<id>`) through the recorder, for `principal` and the coding
    /// audience.
    fn recorded(conn: &rusqlite::Connection, channel: Channel, id: &str, text: &str, principal: &str) {
        recorded_in(conn, channel, id, text, principal, A);
    }

    /// Not a test. `recorded`, for `principal` and `audience`.
    fn recorded_in(conn: &rusqlite::Connection, channel: Channel, id: &str, text: &str, principal: &str, audience: &str) {
        let input = match channel {
            Channel::Prompt => serde_json::json!({
                "hook_event_name": "UserPromptSubmit", "session_id": "ses_fake", "cwd": "/work/fake",
                "prompt_id": id, "prompt": text,
            }),
            Channel::Tool => serde_json::json!({
                "hook_event_name": "PostToolUse", "session_id": "ses_fake", "cwd": "/work/fake",
                "tool_name": "Bash", "tool_use_id": id, "tool_input": {"command": "cat notes"},
                "tool_response": {"stdout": text},
            }),
        };
        let prepared = prepare(input.to_string().as_bytes(), channel).expect("prepare");
        record(conn, &prepared, principal, audience, "2026-12-01T10:00:00Z").expect("record").expect("stored");
    }

    fn state(conn: &rusqlite::Connection, id: &str) -> (String, Option<String>) {
        conn.query_row(
            "SELECT state, fired_by_event_id FROM intention WHERE intention_id = ?1",
            (id,),
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("state")
    }

    fn ids(conn: &rusqlite::Connection) -> Vec<String> {
        let mut statement = conn.prepare("SELECT event_id FROM source_event ORDER BY seq").expect("prepare");
        statement.query_map([], |row| row.get(0)).expect("query").collect::<Result<_, _>>().expect("rows")
    }

    /// Every row of a projection or a log table, as text.
    fn rows(conn: &rusqlite::Connection, table: &str) -> Vec<String> {
        let sql = format!("SELECT * FROM {table}");
        let mut statement = conn.prepare(&sql).expect("prepare");
        let width = statement.column_count();
        let mut out: Vec<String> = statement
            .query_map([], |row| {
                Ok((0..width).map(|n| format!("{:?}", row.get_ref(n).expect("cell"))).collect::<Vec<_>>().join("|"))
            })
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows");
        out.sort();
        out
    }

    /// Every `intention_fire` row as `(event_id, intention_id)`, sorted.
    fn fires(conn: &rusqlite::Connection) -> Vec<(String, String)> {
        let mut statement = conn
            .prepare("SELECT event_id, intention_id FROM intention_fire ORDER BY event_id, intention_id")
            .expect("prepare");
        statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).expect("query").collect::<Result<_, _>>().expect("rows")
    }

    /// How often `CANARY` is in the database file, its `-wal`, and its
    /// `-shm`, counted by a child process. This process never opens the files
    /// itself: its `close()` would drop every POSIX lock its own connections
    /// hold on them (sqlite.org/howtocorrupt.html, section 2.2), and SQLite
    /// would then act as if those connections were gone.
    fn hits(path: &Path) -> [usize; 3] {
        ["", "-wal", "-shm"].map(|suffix| {
            let file = format!("{}{suffix}", path.display());
            let out = std::process::Command::new("sh")
                .args(["-c", r#"if [ -f "$1" ]; then grep -a -o "$2" "$1" | wc -l; else echo 0; fi"#, "sh", &file, CANARY])
                .output()
                .expect("run sh");
            String::from_utf8_lossy(&out.stdout).trim().parse().expect("a count")
        })
    }

    #[test]
    fn the_recorder_writes_only_the_two_recorded_kinds() {
        let prompt = serde_json::json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt_id": "p", "prompt": "x"});
        let tool = serde_json::json!({"hook_event_name": "PostToolUse", "session_id": "s", "tool_name": "Bash", "tool_use_id": "t", "tool_response": "x"});
        for (input, channel, kind) in [(prompt, Channel::Prompt, RECORDED_KINDS[0]), (tool, Channel::Tool, RECORDED_KINDS[1])] {
            match prepare(input.to_string().as_bytes(), channel).expect("prepare") {
                Prepared::Event { kind: stored, .. } => assert_eq!(stored, kind),
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn deleting_the_recorded_events_keeps_every_other_row_of_the_log() {
        let path = path("keeps");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_r1", "check the migration", &["deploy", "staging"]);
        remind(&conn, "evt_r2", "renew the cert", &["renew"]);
        // Another principal's reminder, fired by that principal's recorded prompt.
        let other = NewSourceEvent { principal_id: "prn_other", ..request("evt_ro", "intention.create", "elsewhere", SourceTrust::Verified) };
        let cue = IntentionCue::Words { words: &["principal"], task_scope: None, expires_at: None };
        assert_eq!(intend(&conn, &other, &cue).expect("intend"), IntendReport::Created);
        // The same principal's reminder in another audience, fired by a
        // recorded prompt of that audience.
        let elsewhere = NewSourceEvent { audience: "light-harness", ..request("evt_ra", "intention.create", "elsewhere", SourceTrust::Verified) };
        let cue = IntentionCue::Words { words: &["audience"], task_scope: None, expires_at: None };
        assert_eq!(intend(&conn, &elsewhere, &cue).expect("intend"), IntendReport::Created);
        let ack = request("evt_ack", "intention.ack", "", SourceTrust::Verified);
        recorded(&conn, Channel::Prompt, "p1", "renew it", P);
        ack_intention(&conn, &ack, "evt_r2").expect("ack");
        recorded(&conn, Channel::Tool, "t1", "nothing here", P);
        recorded(&conn, Channel::Prompt, "p9", "another principal", "prn_other");
        recorded_in(&conn, Channel::Prompt, "p8", "another audience", P, "light-harness");
        crate::append_source_event(&conn, &request("evt_note", "test.event", "a note", SourceTrust::Observed))
            .expect("append");
        // A note of another kind fires `evt_r1`; that fire is not recorded data.
        crate::append_source_event(&conn, &request("evt_note2", "test.event", "deploy staging", SourceTrust::Observed))
            .expect("append");
        // An event of another kind whose id looks recorded, and a fire row
        // whose event is not in the log (a hand edit): both stay.
        crate::append_source_event(&conn, &request("cc-prompt-zz", "test.event", "a note", SourceTrust::Observed))
            .expect("append");
        conn.execute("INSERT INTO intention_fire (event_id, intention_id) VALUES ('evt_gone', 'evt_r2')", []).expect("orphan");
        // The log tables a delete never touches, F-65's words as given
        // included (a row of it is removed only with its create).
        let log_tables = ["intention_spec", "intention_outcome", "intention_ref", "intention_words_given"];
        let kept = log_tables.map(|table| rows(&conn, table));
        assert_eq!(kept[3].len(), 4);
        assert_eq!(recorded_counts(&conn, P, A, None).expect("counts"), (1, 1));
        let report = delete_recorded_events(&conn, P, A, None).expect("delete");
        assert_eq!((report.prompts, report.tool_results), (1, 1));
        assert_eq!(
            ids(&conn),
            ["evt_r1", "evt_r2", "evt_ro", "evt_ra", "evt_ack", "cc-prompt-p9", "cc-prompt-p8", "evt_note", "evt_note2", "cc-prompt-zz"]
        );
        // Only the deleted events' fire rows went: the note's, the other
        // principal's, the other audience's, and the orphan stay.
        let pair = |event: &str, intention: &str| (event.to_string(), intention.to_string());
        assert_eq!(
            fires(&conn),
            [
                pair("cc-prompt-p8", "evt_ra"),
                pair("cc-prompt-p9", "evt_ro"),
                pair("evt_gone", "evt_r2"),
                pair("evt_note2", "evt_r1"),
            ]
        );
        assert_eq!(state(&conn, "evt_ra"), ("fired".to_string(), Some("cc-prompt-p8".to_string())));
        assert_eq!(state(&conn, "evt_r1"), ("fired".to_string(), Some("evt_note2".to_string())));
        assert_eq!(log_tables.map(|table| rows(&conn, table)), kept);
        // The acked reminder stays acked; its trigger is gone.
        assert_eq!(state(&conn, "evt_r2"), ("acked".to_string(), None));
        assert_eq!(
            report.changed,
            [ReminderChange {
                intention_id: "evt_r2".into(),
                before: Some(("acked".into(), Some("cc-prompt-p1".into()))),
                after: Some(("acked".into(), None)),
            }]
        );
        assert_eq!(recorded_counts(&conn, P, A, None).expect("counts"), (0, 0));
        remove(&path);
    }

    #[test]
    fn a_reminder_a_deleted_event_fired_waits_for_its_cue_again() {
        let path = path("unfire");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_r1", "check the migration", &["deploy", "staging"]);
        recorded(&conn, Channel::Prompt, "p1", "deploy staging now", P);
        assert_eq!(state(&conn, "evt_r1"), ("fired".to_string(), Some("cc-prompt-p1".to_string())));
        let report = delete_recorded_events(&conn, P, A, None).expect("delete");
        assert_eq!(
            report.changed,
            [ReminderChange {
                intention_id: "evt_r1".into(),
                before: Some(("fired".into(), Some("cc-prompt-p1".into()))),
                after: Some(("dormant".into(), None)),
            }]
        );
        assert_eq!(state(&conn, "evt_r1"), ("dormant".to_string(), None));
        assert!(fires(&conn).is_empty());
        let live = [rows(&conn, "intention"), rows(&conn, "intention_word")];
        assert_eq!(live[1].len(), 2);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!([rows(&conn, "intention"), rows(&conn, "intention_word")], live);
        // Its cue fires it again.
        recorded(&conn, Channel::Tool, "t2", "deploy to staging", P);
        assert_eq!(state(&conn, "evt_r1"), ("fired".to_string(), Some("cc-tool-t2".to_string())));
        remove(&path);
    }

    #[test]
    fn one_event_is_deleted_alone_with_its_fire_and_a_later_event_does_not_fire_its_reminder_again() {
        let path = path("one");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_r1", "check the migration", &["deploy", "staging"]);
        remind(&conn, "evt_r2", "renew the cert", &["renew"]);
        recorded(&conn, Channel::Prompt, "p1", "deploy staging now", P);
        recorded(&conn, Channel::Prompt, "p2", "renew it", P);
        recorded(&conn, Channel::Tool, "t1", "deploy staging done", P);
        recorded(&conn, Channel::Prompt, "p9", "elsewhere", "prn_other");
        // Not an event of this pair, an event of another pair, and an event
        // that is not recorded delete nothing.
        let before = rows(&conn, "source_event");
        assert!(matches!(delete_recorded_events(&conn, P, A, Some("cc-prompt-none")), Err(DeleteError::NotFound)));
        assert!(matches!(delete_recorded_events(&conn, P, A, Some("cc-prompt-p9")), Err(DeleteError::NotFound)));
        assert!(matches!(delete_recorded_events(&conn, P, A, Some("evt_r1")), Err(DeleteError::NotRecorded)));
        assert_eq!(rows(&conn, "source_event"), before);
        assert_eq!(recorded_counts(&conn, P, A, Some("cc-prompt-p1")).expect("counts"), (1, 0));
        let report = delete_recorded_events(&conn, P, A, Some("cc-prompt-p1")).expect("delete");
        assert_eq!((report.prompts, report.tool_results), (1, 0));
        assert_eq!(ids(&conn), ["evt_r1", "evt_r2", "cc-prompt-p2", "cc-tool-t1", "cc-prompt-p9"]);
        // `cc-tool-t1` holds the cue words but fired nothing when stored (the
        // reminder was already fired), so the replay does not fire it now.
        assert_eq!(state(&conn, "evt_r1"), ("dormant".to_string(), None));
        // The other prompt's fire stays.
        assert_eq!(state(&conn, "evt_r2"), ("fired".to_string(), Some("cc-prompt-p2".to_string())));
        assert_eq!(fires(&conn), [("cc-prompt-p2".to_string(), "evt_r2".to_string())]);
        assert_eq!(report.changed.len(), 1);
        let live = [rows(&conn, "intention"), rows(&conn, "intention_word")];
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!([rows(&conn, "intention"), rows(&conn, "intention_word")], live);
        remove(&path);
    }

    #[test]
    fn nothing_to_delete_changes_nothing() {
        let path = path("nothing");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_r1", "check the migration", &["deploy", "staging"]);
        // A hand-made row a replay would undo: no replay runs.
        conn.execute("UPDATE intention SET state = 'fired', fired_by_event_id = 'cc-x'", []).expect("edit");
        let report = delete_recorded_events(&conn, P, A, None).expect("delete");
        assert_eq!((report.prompts, report.tool_results, report.changed.len()), (0, 0, 0));
        assert_eq!(state(&conn, "evt_r1"), ("fired".to_string(), Some("cc-x".to_string())));
        remove(&path);
    }

    #[test]
    fn a_log_that_cannot_be_replayed_deletes_nothing() {
        let path = path("unreplayable");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_r1", "check the migration", &["deploy", "staging"]);
        recorded(&conn, Channel::Prompt, "p1", "deploy staging now", P);
        conn.execute("DELETE FROM intention_outcome WHERE event_id = 'evt_r1'", []).expect("edit");
        let before = (rows(&conn, "source_event"), rows(&conn, "intention"), fires(&conn));
        match delete_recorded_events(&conn, P, A, None) {
            Err(DeleteError::Rebuild(RebuildError::Unreplayable { event_id, .. })) => assert_eq!(event_id, "evt_r1"),
            other => panic!("{other:?}"),
        }
        assert_eq!((rows(&conn, "source_event"), rows(&conn, "intention"), fires(&conn)), before);
        remove(&path);
        // F-64's guard: a live fire by a stored event of another kind whose
        // fire row is gone (a hand edit) stops the replay; nothing is deleted.
        let path = self::path("unreplayable-guard");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_r1", "check the migration", &["deploy", "staging"]);
        crate::append_source_event(&conn, &request("evt_note", "test.event", "deploy staging", SourceTrust::Observed))
            .expect("append");
        recorded(&conn, Channel::Prompt, "p1", "nothing here", P);
        conn.execute("DELETE FROM intention_fire WHERE event_id = 'evt_note'", []).expect("edit");
        let before = (rows(&conn, "source_event"), rows(&conn, "intention"), fires(&conn));
        match delete_recorded_events(&conn, P, A, None) {
            Err(DeleteError::Rebuild(RebuildError::Unreplayable { event_id, .. })) => assert_eq!(event_id, "evt_note"),
            other => panic!("{other:?}"),
        }
        assert_eq!((rows(&conn, "source_event"), rows(&conn, "intention"), fires(&conn)), before);
        remove(&path);
    }

    #[test]
    fn secure_delete_zeroes_the_deleted_text_when_every_row_on_its_pages_goes() {
        let path = path("zeros");
        let conn = open_shared(&path, 2000).expect("open_shared");
        // Prompts of about 7 KB: each row runs onto overflow pages (4096-byte
        // pages), with the value on the first page and on the overflow pages.
        let filler = "word ".repeat(700);
        for n in 0..6 {
            recorded(&conn, Channel::Prompt, &format!("p{n}"), &format!("{CANARY} {filler} {CANARY} {filler} {CANARY}"), P);
        }
        recorded(&conn, Channel::Tool, "t1", &format!("the value is {CANARY}"), P);
        let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0)).expect("checkpoint");
        assert_eq!(busy, 0);
        assert!(hits(&path)[0] >= 18, "{:?}", hits(&path));
        delete_recorded_events(&conn, P, A, None).expect("delete");
        // Only a checkpoint, no VACUUM. Every row of the table is deleted, so no
        // page keeps a live row next to an old copy, and the file holds none.
        // This is what this layout shows, not a rule: when some rows of a page
        // stay, a stale copy can remain in the page's unused gap (P13 section 2),
        // which is why `scrub_file` runs VACUUM.
        let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0)).expect("checkpoint");
        assert_eq!(busy, 0);
        assert_eq!(hits(&path), [0, 0, 0]);
        remove(&path);
    }

    #[test]
    fn scrub_removes_the_deleted_text_from_every_file_unless_another_connection_reads() {
        let path = path("scrub");
        let conn = open_shared(&path, 2000).expect("open_shared");
        let other = open_shared(&path, 2000).expect("open_shared");
        // Enough text that whole pages are freed.
        for n in 0..40 {
            let text = format!("{CANARY} {}", "word ".repeat(300));
            recorded(&conn, Channel::Prompt, &format!("p{n}"), &text, P);
            recorded(&conn, Channel::Tool, &format!("t{n}"), &format!("{CANARY} tool{n}"), P);
        }
        assert!(hits(&path)[1] > 0);
        delete_recorded_events(&conn, P, A, None).expect("delete");
        other.execute_batch("BEGIN; SELECT COUNT(*) FROM source_event;").expect("read");
        let scrub = scrub_file(&conn).expect("scrub");
        assert!(scrub.vacuum_failed.is_none() && !scrub.wal_emptied, "{scrub:?}");
        assert!(hits(&path)[1] > 0, "{:?}", hits(&path));
        other.execute_batch("COMMIT").expect("end read");
        let scrub = scrub_file(&conn).expect("scrub");
        assert!(scrub.clean(), "{scrub:?}");
        assert_eq!(hits(&path), [0, 0, 0]);
        assert_eq!(std::fs::metadata(format!("{}-wal", path.display())).expect("wal").len(), 0);
        drop(other);
        remove(&path);
    }

    #[test]
    fn scrub_also_removes_text_deleted_earlier_without_secure_delete() {
        let path = path("earlier");
        let conn = open_shared(&path, 2000).expect("open_shared");
        for n in 0..40 {
            recorded(&conn, Channel::Prompt, &format!("p{n}"), &format!("{CANARY} {}", "word ".repeat(300)), P);
        }
        // A delete by another tool, with SQLite's default (secure_delete off).
        conn.execute("DELETE FROM source_event", []).expect("hand delete");
        let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0)).expect("checkpoint");
        assert_eq!(busy, 0);
        assert!(hits(&path)[0] > 0, "{:?}", hits(&path));
        let scrub = scrub_file(&conn).expect("scrub");
        assert!(scrub.clean(), "{scrub:?}");
        assert_eq!(hits(&path), [0, 0, 0]);
        remove(&path);
    }

    #[test]
    fn a_deleted_event_id_can_be_recorded_again_with_the_same_text_or_another() {
        let path = path("again");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_r1", "check the migration", &["deploy", "staging"]);
        for (text, fired) in [("deploy staging now", true), ("nothing here", false)] {
            recorded(&conn, Channel::Prompt, "p1", "deploy staging now", P);
            delete_recorded_events(&conn, P, A, None).expect("delete");
            // The same id again: no UNIQUE error, the event is stored once.
            recorded(&conn, Channel::Prompt, "p1", text, P);
            let stored: i64 = conn
                .query_row("SELECT COUNT(*) FROM source_event WHERE event_id = 'cc-prompt-p1'", [], |row| row.get(0))
                .expect("count");
            assert_eq!(stored, 1, "{text}");
            let expected = if fired {
                ("fired".to_string(), Some("cc-prompt-p1".to_string()))
            } else {
                ("dormant".to_string(), None)
            };
            assert_eq!(state(&conn, "evt_r1"), expected, "{text}");
            // One fire row when the text fires it again, none otherwise.
            let fire_row = vec![("cc-prompt-p1".to_string(), "evt_r1".to_string())];
            assert_eq!(fires(&conn), if fired { fire_row } else { Vec::new() }, "{text}");
            let live = [rows(&conn, "intention"), rows(&conn, "intention_word")];
            rebuild_intentions(&conn).expect("rebuild");
            assert_eq!([rows(&conn, "intention"), rows(&conn, "intention_word")], live, "{text}");
            delete_recorded_events(&conn, P, A, None).expect("delete");
        }
        remove(&path);
    }

    #[test]
    fn scrub_is_clean_only_when_vacuum_ran_and_the_log_was_emptied() {
        let scrub = |vacuum_failed, wal_emptied| Scrub { vacuum_failed, wal_emptied };
        assert!(scrub(None, true).clean());
        assert!(!scrub(None, false).clean());
        for failure in [ScrubFailure::Busy, ScrubFailure::DiskFull, ScrubFailure::Other] {
            assert!(!scrub(Some(failure), true).clean(), "{failure:?}");
            assert!(!scrub(Some(failure), false).clean(), "{failure:?}");
        }
    }

    #[test]
    fn a_failed_vacuum_is_named_by_its_error_code() {
        use super::failure_of;
        for (code, failure) in [
            (5, ScrubFailure::Busy),
            (5 | (2 << 8), ScrubFailure::Busy),
            (6, ScrubFailure::Busy),
            (13, ScrubFailure::DiskFull),
            (1, ScrubFailure::Other),
            (10, ScrubFailure::Other),
            (14, ScrubFailure::Other),
        ] {
            let error = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None);
            assert_eq!(failure_of(&error), failure, "{code}");
        }
        assert_eq!(failure_of(&rusqlite::Error::QueryReturnedNoRows), ScrubFailure::Other);
    }

    /// A small fixed-seed generator, so a failure repeats.
    struct Rng(u64);
    impl Rng {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    #[test]
    fn after_any_delete_no_recorded_event_is_left_no_trigger_is_missing_and_a_rebuild_changes_nothing() {
        const WORDS: [&str; 4] = ["deploy", "staging", "renew", "cert"];
        for seed in 1..=60u64 {
            let path = path(&format!("prop-{seed}"));
            let conn = open(&path).expect("open");
            let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let mut reminders = Vec::new();
            let mut recorded_ids = Vec::new();
            for step in 0..30 {
                let id = format!("x{step}");
                match rng.below(6) {
                    0 => {
                        let a = WORDS[rng.below(4) as usize];
                        let b = WORDS[rng.below(4) as usize];
                        let cue = IntentionCue::Words { words: &[a, b], task_scope: None, expires_at: None };
                        let rid = format!("evt_r{step}");
                        let event = request(&rid, "intention.create", &rid, SourceTrust::Verified);
                        if intend(&conn, &event, &cue).expect("intend") == IntendReport::Created {
                            reminders.push(rid);
                        }
                    }
                    1 | 2 if !reminders.is_empty() => {
                        let target = reminders[rng.below(reminders.len() as u64) as usize].clone();
                        let rid = format!("evt_q{step}");
                        let event = |kind| request(&rid, kind, "", SourceTrust::Verified);
                        if rng.below(2) == 0 {
                            ack_intention(&conn, &event("intention.ack"), &target).expect("ack");
                        } else {
                            rearm_intention(&conn, &event("intention.rearm"), &target).expect("rearm");
                        }
                    }
                    _ => {
                        let text = format!("{} {}", WORDS[rng.below(4) as usize], WORDS[rng.below(4) as usize]);
                        let channel = if rng.below(2) == 0 { Channel::Prompt } else { Channel::Tool };
                        let principal = if rng.below(5) == 0 { "prn_other" } else { P };
                        recorded(&conn, channel, &id, &text, principal);
                        if principal == P {
                            recorded_ids.push(match channel {
                                Channel::Prompt => format!("cc-prompt-{id}"),
                                Channel::Tool => format!("cc-tool-{id}"),
                            });
                        }
                    }
                }
            }
            let others_before: Vec<String> =
                ids(&conn).into_iter().filter(|id| !recorded_ids.contains(id)).collect();
            let only = if seed % 2 == 0 && !recorded_ids.is_empty() {
                Some(recorded_ids[rng.below(recorded_ids.len() as u64) as usize].clone())
            } else {
                None
            };
            let report = delete_recorded_events(&conn, P, A, only.as_deref()).expect("delete");
            let left = ids(&conn);
            match &only {
                None => {
                    assert_eq!(report.prompts + report.tool_results, recorded_ids.len(), "seed {seed}");
                    assert_eq!(left, others_before, "seed {seed}");
                }
                Some(one) => {
                    assert_eq!(report.prompts + report.tool_results, 1, "seed {seed}");
                    assert!(!left.contains(one), "seed {seed}");
                    assert_eq!(left.len(), others_before.len() + recorded_ids.len() - 1, "seed {seed}");
                }
            }
            let missing: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM intention WHERE fired_by_event_id IS NOT NULL
                       AND fired_by_event_id NOT IN (SELECT event_id FROM source_event)",
                    [],
                    |row| row.get(0),
                )
                .expect("missing");
            assert_eq!(missing, 0, "seed {seed}");
            let orphans: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM intention_fire WHERE event_id NOT IN (SELECT event_id FROM source_event)",
                    [],
                    |row| row.get(0),
                )
                .expect("orphans");
            assert_eq!(orphans, 0, "seed {seed}");
            let live = [rows(&conn, "intention"), rows(&conn, "intention_word")];
            rebuild_intentions(&conn).expect("rebuild");
            assert_eq!([rows(&conn, "intention"), rows(&conn, "intention_word")], live, "seed {seed}");
            remove(&path);
        }
    }

    #[test]
    fn delete_waits_for_another_writer_because_it_takes_the_write_lock_first() {
        // ADR-016, addendum of 2026-11-13: a writing call takes the write lock
        // before it reads, so it waits for another writer instead of failing at
        // once. Connection B holds the write lock and commits after 300 ms; the
        // delete on connection A, started meanwhile, waits for it and succeeds,
        // in both forms. A delete that reads first fails at once with "database
        // is locked".
        for only in [None, Some("cc-prompt-p1")] {
            let path = path(&format!("waits-{}", only.is_some()));
            let a = open_shared(&path, 5000).expect("a");
            remind(&a, "evt_r1", "check the migration", &["deploy", "staging"]);
            recorded(&a, Channel::Prompt, "p1", "deploy staging now", P);
            let b = open_shared(&path, 5000).expect("b");
            b.execute_batch("BEGIN IMMEDIATE").expect("b holds the write lock");
            let (started, wait) = std::sync::mpsc::channel();
            let one = only.map(str::to_string);
            let delete = std::thread::spawn(move || {
                started.send(()).expect("send");
                let result = delete_recorded_events(&a, P, A, one.as_deref()).map(|report| report.prompts);
                (result, state(&a, "evt_r1"))
            });
            wait.recv().expect("started");
            std::thread::sleep(std::time::Duration::from_millis(300));
            b.execute(
                "INSERT INTO intention_word (principal_id, audience, word, intention_id)
                 VALUES ('prn_other', 'claude-code', 'deploy', 'evt_none')",
                [],
            )
            .expect("b writes");
            b.execute_batch("COMMIT").expect("b commits");
            let (result, after) = delete.join().expect("delete thread");
            assert_eq!(result.ok(), Some(1), "{only:?}");
            assert_eq!(after, ("dormant".to_string(), None), "{only:?}");
            drop(b);
            remove(&path);
        }
    }

    #[test]
    fn the_hash_base_covers_every_base_the_index_accepts_and_no_other() {
        use super::hash_base;
        use crate::scan::IndexBuilder;
        let top = (1u64 << 61) - 3;
        let span = top - 256 + 1;
        for (random, base) in [(0, 256), (1000, 1256), (span - 1, top), (span, 256), (u64::MAX, 256 + u64::MAX % span)] {
            assert_eq!(hash_base(random), base, "{random}");
            assert!(IndexBuilder::new(base).is_ok(), "{base}");
        }
        assert!(IndexBuilder::new(top + 1).is_err() && IndexBuilder::new(255).is_err());
    }

    // ---- IP-6: the bounded retry of the scrub (P13 feature 1) ----

    #[test]
    fn the_scrub_is_tried_again_only_while_a_reader_holds_and_at_most_the_given_number_of_times() {
        use super::scrub_file_retrying;
        let path = path("retry");
        // A short busy wait, so each try's checkpoint gives up quickly.
        let conn = open_shared(&path, 50).expect("open_shared");
        let other = open_shared(&path, 50).expect("open_shared");
        for n in 0..40 {
            recorded(&conn, Channel::Prompt, &format!("p{n}"), &format!("{CANARY} {}", "word ".repeat(300)), P);
        }
        delete_recorded_events(&conn, P, A, None).expect("delete");
        let wal = || std::fs::metadata(format!("{}-wal", path.display())).expect("wal").len();
        other.execute_batch("BEGIN; SELECT COUNT(*) FROM source_event;").expect("read");
        // Held through every try: the last try's result, one pause fewer than
        // tries, and the text still in the files.
        for tries in [0, 1, 2, 3] {
            let mut pauses = 0;
            let scrub = scrub_file_retrying(&conn, tries, &mut || pauses += 1).expect("scrub");
            assert_eq!(scrub, Scrub { vacuum_failed: None, wal_emptied: false }, "{tries}");
            assert_eq!(pauses, tries.saturating_sub(1), "{tries}");
        }
        assert!(hits(&path)[1] > 0, "{:?}", hits(&path));
        // A try after a VACUUM that completed runs only the checkpoint: three
        // tries add the frames of about one VACUUM to the log, not three.
        let before = wal();
        scrub_file_retrying(&conn, 3, &mut || {}).expect("scrub");
        let three = wal() - before;
        let before = wal();
        scrub_file_retrying(&conn, 1, &mut || {}).expect("scrub");
        let one = wal() - before;
        assert!(one > 0 && three < 2 * one, "three tries {three}, one try {one}");
        // The read ends at the first pause: the second try completes and no
        // third is made.
        let mut pauses = 0;
        let scrub = scrub_file_retrying(&conn, 3, &mut || {
            pauses += 1;
            other.execute_batch("COMMIT").expect("end read");
        })
        .expect("scrub");
        assert!(scrub.clean(), "{scrub:?}");
        assert_eq!(pauses, 1);
        assert_eq!(hits(&path), [0, 0, 0]);
        // Nothing holds the file: one try, no pause.
        let mut pauses = 0;
        assert!(scrub_file_retrying(&conn, 3, &mut || pauses += 1).expect("scrub").clean());
        assert_eq!(pauses, 0);
        drop(other);
        remove(&path);
    }

    #[test]
    fn a_vacuum_that_another_writer_kept_busy_is_run_again_on_the_next_try() {
        use super::scrub_file_retrying;
        let path = path("retry-writer");
        // A short busy wait, so a try the writer blocks gives up quickly.
        let conn = open_shared(&path, 50).expect("open_shared");
        let other = open_shared(&path, 50).expect("open_shared");
        for n in 0..40 {
            recorded(&conn, Channel::Prompt, &format!("p{n}"), &format!("{CANARY} {}", "word ".repeat(300)), P);
        }
        delete_recorded_events(&conn, P, A, None).expect("delete");
        other.execute_batch("BEGIN IMMEDIATE").expect("write lock");
        // One try while the other connection holds the write lock: VACUUM is
        // busy.
        let scrub = scrub_file_retrying(&conn, 1, &mut || {}).expect("scrub");
        assert_eq!(scrub.vacuum_failed, Some(ScrubFailure::Busy), "{scrub:?}");
        // The lock ends at the first pause: the second try runs VACUUM again,
        // and the scrub completes.
        let mut pauses = 0;
        let scrub = scrub_file_retrying(&conn, 3, &mut || {
            pauses += 1;
            other.execute_batch("COMMIT").expect("end write lock");
        })
        .expect("scrub");
        assert!(scrub.clean(), "{scrub:?}");
        assert_eq!(pauses, 1);
        assert_eq!(hits(&path), [0, 0, 0]);
        drop(other);
        remove(&path);
    }

    #[test]
    fn only_a_scrub_another_connection_kept_from_completing_is_tried_again() {
        use super::worth_another_try;
        let busy = Some(ScrubFailure::Busy);
        let full = Some(ScrubFailure::DiskFull);
        let other = Some(ScrubFailure::Other);
        for (vacuum_failed, wal_emptied, again) in [
            (None, true, false),
            (None, false, true),
            (busy, true, true),
            (busy, false, true),
            (full, true, false),
            (full, false, false),
            (other, true, false),
            (other, false, false),
        ] {
            let scrub = Scrub { vacuum_failed, wal_emptied };
            assert_eq!(worth_another_try(&scrub), again, "{scrub:?}");
        }
    }

    // ---- IP-8: kept reminders and facts that hold a window of the deleted text ----

    /// The deleted prompt of the IP-8 tests: made-up words, every byte of it
    /// stored as typed. Its first 16 bytes are one long word, so a cue word
    /// can be exactly its first window.
    const COPIED: &str = "zqxjledgerexport moves to the night batch before friday, after the audit";

    /// Not a test. A word reminder `id` of `principal`, created with `trust`.
    fn remind_as(conn: &rusqlite::Connection, id: &str, text: &str, words: &[&str], trust: SourceTrust, principal: &str) {
        let cue = IntentionCue::Words { words, task_scope: None, expires_at: None };
        let event = NewSourceEvent { principal_id: principal, ..request(id, "intention.create", text, trust) };
        assert_eq!(intend(conn, &event, &cue).expect("intend"), IntendReport::Created);
    }

    /// Not a test. A fact `id` of the pair with `subject` and `value`.
    fn fact(conn: &rusqlite::Connection, id: &str, subject: &str, value: &str) {
        fact_as(conn, id, subject, value, P);
    }

    /// Not a test. A fact `id` of `principal` and the coding audience.
    fn fact_as(conn: &rusqlite::Connection, id: &str, subject: &str, value: &str, principal: &str) {
        use crate::fact::{record_fact, FactReport, NewFact};
        let event = NewSourceEvent { principal_id: principal, ..request(id, "fact.record", value, SourceTrust::Verified) };
        let fact = NewFact { event: &event, subject, as_of: "2026-12-01T08:00:00Z" };
        assert_eq!(record_fact(conn, &fact).expect("record_fact"), FactReport::Recorded);
    }

    #[test]
    fn the_report_names_each_kept_reminder_and_fact_that_holds_a_window_of_a_deleted_body_and_no_other() {
        use super::KeptCopy;
        let path = path("kept-copies");
        let conn = open(&path).expect("open");
        recorded(&conn, Channel::Prompt, "p1", COPIED, P);
        // Bytes 16 to 40 hold the window at 16; bytes 32 to 56 the one at 32.
        let (piece, other_piece) = (&COPIED[16..40], &COPIED[32..56]);
        // Two agent reminders quote the same window; the owner adopts the second.
        remind_as(&conn, "evt_copy_1", &format!("remember:{piece} please"), &["ledger"], SourceTrust::Untrusted, P);
        remind_as(&conn, "evt_copy_2", &format!("also{piece}"), &["audit"], SourceTrust::Untrusted, P);
        let adopt = request("evt_adopt_2", "intention.adopt", "ok", SourceTrust::Verified);
        crate::adopt_intention(&conn, &adopt, "evt_copy_2").expect("adopt");
        // An owner reminder whose only copy is a cue word: the first window.
        remind_as(&conn, "evt_cue", "check the run", &[&COPIED[..16], "nightly"], SourceTrust::Verified, P);
        // Not listed: a reminder with none of the text, one with a piece that
        // is not a window, and one of another principal.
        remind_as(&conn, "evt_other", "rotate the staging keys", &["rotate"], SourceTrust::Verified, P);
        remind_as(&conn, "evt_offset", &COPIED[4..20], &["offset"], SourceTrust::Untrusted, P);
        remind_as(&conn, "evt_elsewhere", &format!("x{piece}"), &["elsewhere"], SourceTrust::Untrusted, "another_owner");
        // A fact whose value holds the window, replaced by one whose value does
        // not; and a current fact whose subject holds another window.
        fact(&conn, "fct_old", "ledger export plan", &format!("plan:{piece}"));
        fact(&conn, "fct_new", "ledger export plan", "ship after the freeze ends");
        fact(&conn, "fct_subj", &format!("when{other_piece}"), "yes");
        // Another principal's facts holding the text, current and replaced: not listed.
        fact_as(&conn, "fct_away_1", "away plan", &format!("plan:{piece}"), "another_owner");
        fact_as(&conn, "fct_away_2", "away plan", &format!("again:{piece}"), "another_owner");
        let report = delete_recorded_events(&conn, P, A, None).expect("delete");
        assert_eq!(report.prompts, 1);
        let reminder = |id: &str, trust: &str, adopted: bool| KeptCopy::Reminder {
            intention_id: id.to_string(),
            state: "dormant".to_string(),
            created_trust: trust.to_string(),
            adopted,
        };
        assert_eq!(
            report.kept_copies,
            vec![
                reminder("evt_copy_1", "untrusted", false),
                reminder("evt_copy_2", "untrusted", true),
                reminder("evt_cue", "verified", false),
                KeptCopy::Fact { fact_id: "fct_old".to_string(), current: false },
                KeptCopy::Fact { fact_id: "fct_subj".to_string(), current: true },
            ]
        );
        drop(conn);
        remove(&path);
    }

    #[test]
    fn nothing_deleted_lists_no_kept_copy() {
        let path = path("kept-none");
        let conn = open(&path).expect("open");
        remind_as(&conn, "evt_copy_1", COPIED, &["ledger"], SourceTrust::Untrusted, P);
        let report = delete_recorded_events(&conn, P, A, None).expect("delete");
        assert_eq!((report.prompts, report.kept_copies.len()), (0, 0));
        drop(conn);
        remove(&path);
    }

    #[test]
    fn every_verbatim_copy_of_23_bytes_of_a_stored_body_is_named_at_any_offset() {
        // Windows start every 8 bytes (and one ends at the last byte), so a
        // copy of 23 bytes holds a whole window wherever it starts; a copy of
        // 22 bytes that starts one byte after a window does not.
        use super::KeptCopy;
        let path = path("kept-23");
        let conn = open(&path).expect("open");
        recorded(&conn, Channel::Prompt, "p1", COPIED, P);
        let mut expected = Vec::new();
        for offset in 0..=COPIED.len() - 23 {
            let id = format!("evt_g_{offset:02}");
            remind_as(&conn, &id, &format!("<{}>", &COPIED[offset..offset + 23]), &["slice"], SourceTrust::Untrusted, P);
            expected.push(id);
        }
        remind_as(&conn, "evt_short", &format!("<{}>", &COPIED[1..23]), &["short"], SourceTrust::Untrusted, P);
        let report = delete_recorded_events(&conn, P, A, None).expect("delete");
        let named: Vec<String> = report
            .kept_copies
            .iter()
            .map(|copy| match copy {
                KeptCopy::Reminder { intention_id, .. } => intention_id.clone(),
                KeptCopy::Fact { fact_id, .. } => fact_id.clone(),
            })
            .collect();
        assert_eq!(named, expected);
        drop(conn);
        remove(&path);
    }

    #[test]
    fn a_request_note_names_its_reminder_only_when_the_request_is_of_the_reminders_own_pair() {
        use super::KeptCopy;
        let path = path("kept-notes");
        let conn = open(&path).expect("open");
        recorded(&conn, Channel::Prompt, "p1", COPIED, P);
        let piece = &COPIED[16..40];
        remind(&conn, "evt_note_own", "check the night run", &["night"]);
        remind(&conn, "evt_note_away", "check the day run", &["day"]);
        // The owner's own note on a request quotes the text: the reminder holds a copy.
        let adopt = request("evt_note_adopt", "intention.adopt", piece, SourceTrust::Verified);
        crate::adopt_intention(&conn, &adopt, "evt_note_own").expect("adopt");
        // Another principal's ack names our reminder and quotes the text: it is
        // refused, but stored with its reference; it is not our reminder's copy.
        let ack = NewSourceEvent { principal_id: "another_owner", ..request("evt_note_ack", "intention.ack", piece, SourceTrust::Verified) };
        assert!(matches!(
            ack_intention(&conn, &ack, "evt_note_away").expect("ack"),
            crate::RequestReport::Refused(crate::RequestRefusal::NotFound)
        ));
        let report = delete_recorded_events(&conn, P, A, None).expect("delete");
        assert_eq!(
            report.kept_copies,
            vec![KeptCopy::Reminder {
                intention_id: "evt_note_own".to_string(),
                state: "dormant".to_string(),
                created_trust: "verified".to_string(),
                adopted: true,
            }]
        );
        drop(conn);
        remove(&path);
    }

    // ---- IP-12: delete recorded events older than a limit, never one an open reminder needs ----

    /// The age limit of the IP-12 tests, and a store time well before it.
    const LIMIT: &str = "2026-06-01T00:00:00Z";
    const OLD: &str = "2026-01-01T00:00:00Z";

    /// Not a test. Sets the store time of event `id`, as if SQLite had stored it then.
    fn stored_at(conn: &rusqlite::Connection, id: &str, at: &str) {
        let changed = conn.execute("UPDATE source_event SET recorded_at = ?1 WHERE event_id = ?2", (at, id)).expect("update");
        assert_eq!(changed, 1, "{id}");
    }

    /// Not a test. A verified request of `kind` on reminder `target`.
    fn requested(conn: &rusqlite::Connection, id: &str, kind: &str, target: &str) {
        let event = request(id, kind, "", SourceTrust::Verified);
        let call = match kind {
            "intention.ack" => crate::ack_intention,
            "intention.cancel" => crate::cancel_intention,
            _ => crate::rearm_intention,
        };
        assert_eq!(call(conn, &event, target).expect(kind), crate::RequestReport::Accepted, "{kind} {target}");
    }

    #[test]
    fn an_old_event_that_fired_an_open_reminder_is_kept_and_the_reminder_stays_due() {
        use super::{delete_older_and_index, older_counts, OlderCounts};
        let path = path("older-open");
        let conn = open(&path).expect("open");
        remind(&conn, "evt_open", "check the migration", &["deploy", "staging"]);
        remind(&conn, "evt_acked", "renew the cert", &["renew"]);
        remind(&conn, "evt_cancelled", "rotate the keys", &["rotate"]);
        recorded(&conn, Channel::Prompt, "p_open", "deploy staging now", P);
        recorded(&conn, Channel::Prompt, "p_ack", "renew it", P);
        requested(&conn, "evt_ack", "intention.ack", "evt_acked");
        recorded(&conn, Channel::Tool, "t_cancel", "rotate them", P);
        requested(&conn, "evt_cancel", "intention.cancel", "evt_cancelled");
        recorded(&conn, Channel::Tool, "t_plain", "nothing here", P);
        recorded(&conn, Channel::Prompt, "p_edge", "stored at the limit", P);
        recorded(&conn, Channel::Prompt, "p_young", "stored after the limit", P);
        for id in ["cc-prompt-p_open", "cc-prompt-p_ack", "cc-tool-t_cancel", "cc-tool-t_plain"] {
            stored_at(&conn, id, OLD);
        }
        // "Older than" is strict: an event stored at the limit stays.
        stored_at(&conn, "cc-prompt-p_edge", LIMIT);
        stored_at(&conn, "cc-prompt-p_young", "2026-06-01T00:00:01Z");
        assert_eq!(state(&conn, "evt_open"), ("fired".to_string(), Some("cc-prompt-p_open".to_string())));
        let counts = older_counts(&conn, P, A, LIMIT).expect("counts");
        assert_eq!(counts, OlderCounts { prompts: 1, tool_results: 2, kept_for_open_reminders: 1 });
        let (report, _index) = delete_older_and_index(&conn, P, A, LIMIT).expect("delete");
        assert_eq!((report.prompts, report.tool_results, report.kept_for_open_reminders), (1, 2, 1));
        assert_eq!(
            ids(&conn),
            ["evt_open", "evt_acked", "evt_cancelled", "cc-prompt-p_open", "evt_ack", "evt_cancel", "cc-prompt-p_edge", "cc-prompt-p_young"]
        );
        // The open reminder keeps its fire and stays on the due list.
        assert_eq!(state(&conn, "evt_open"), ("fired".to_string(), Some("cc-prompt-p_open".to_string())));
        assert_eq!(fires(&conn), [("cc-prompt-p_open".to_string(), "evt_open".to_string())]);
        let due = crate::list_due_intentions(&conn, P, A, "2026-12-23T00:00:00Z", 10, 100).expect("due");
        let open: Vec<_> = due.items.iter().map(|item| (item.intention_id.as_str(), item.reason)).collect();
        assert_eq!(open, [("evt_open", crate::DueReason::Fired)]);
        // The closed ones stay closed; only their trigger is gone.
        assert_eq!(state(&conn, "evt_acked"), ("acked".to_string(), None));
        assert_eq!(state(&conn, "evt_cancelled"), ("cancelled".to_string(), None));
        assert_eq!(report.changed.len(), 2);
        let live = [rows(&conn, "intention"), rows(&conn, "intention_word")];
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!([rows(&conn, "intention"), rows(&conn, "intention_word")], live);
        // Nothing older is left but the one the open reminder needs.
        assert_eq!(older_counts(&conn, P, A, LIMIT).expect("counts"), OlderCounts { prompts: 0, tool_results: 0, kept_for_open_reminders: 1 });
        remove(&path);
    }

    #[test]
    fn an_old_event_of_a_rearmed_reminder_goes_unless_the_reminder_fired_again() {
        use super::delete_older_and_index;
        let path = path("older-rearm");
        let conn = open(&path).expect("open");
        // Fired, then re-armed: dormant, so its old trigger can go.
        remind(&conn, "evt_quiet", "check the migration", &["deploy"]);
        recorded(&conn, Channel::Prompt, "p1", "deploy one", P);
        requested(&conn, "evt_rearm_1", "intention.rearm", "evt_quiet");
        // Fired, re-armed and fired again: every event with a fire row of it
        // stays while it is fired, the first one too.
        remind(&conn, "evt_again", "renew the cert", &["renew"]);
        recorded(&conn, Channel::Prompt, "p2", "renew one", P);
        requested(&conn, "evt_rearm_2", "intention.rearm", "evt_again");
        recorded(&conn, Channel::Tool, "t3", "renew two", P);
        for id in ["cc-prompt-p1", "cc-prompt-p2", "cc-tool-t3"] {
            stored_at(&conn, id, OLD);
        }
        let (report, _index) = delete_older_and_index(&conn, P, A, LIMIT).expect("delete");
        assert_eq!((report.prompts, report.tool_results, report.kept_for_open_reminders), (1, 0, 2));
        assert!(!ids(&conn).contains(&"cc-prompt-p1".to_string()));
        assert_eq!(state(&conn, "evt_quiet"), ("dormant".to_string(), None));
        assert_eq!(state(&conn, "evt_again"), ("fired".to_string(), Some("cc-tool-t3".to_string())));
        assert!(report.changed.is_empty(), "{:?}", report.changed);
        remove(&path);
    }

    #[test]
    fn an_age_limit_deletes_only_the_pairs_own_old_events() {
        use super::{delete_older_and_index, older_counts, OlderCounts};
        let path = path("older-pair");
        let conn = open(&path).expect("open");
        recorded(&conn, Channel::Prompt, "p_mine", "old and mine", P);
        // Same audience, another principal; same principal, another audience.
        recorded(&conn, Channel::Prompt, "p_principal", "old of another principal", "another_owner");
        recorded_in(&conn, Channel::Tool, "t_audience", "old of another audience", P, "light-harness");
        // Another principal's open reminder, fired by its own old event: not
        // counted as kept for this pair.
        let other = NewSourceEvent { principal_id: "another_owner", ..request("evt_ro", "intention.create", "elsewhere", SourceTrust::Verified) };
        let cue = IntentionCue::Words { words: &["principal"], task_scope: None, expires_at: None };
        assert_eq!(intend(&conn, &other, &cue).expect("intend"), IntendReport::Created);
        recorded(&conn, Channel::Tool, "t_principal", "a principal note", "another_owner");
        for id in ["cc-prompt-p_mine", "cc-prompt-p_principal", "cc-tool-t_audience", "cc-tool-t_principal"] {
            stored_at(&conn, id, OLD);
        }
        assert_eq!(older_counts(&conn, P, A, LIMIT).expect("counts"), OlderCounts { prompts: 1, tool_results: 0, kept_for_open_reminders: 0 });
        let (report, _index) = delete_older_and_index(&conn, P, A, LIMIT).expect("delete");
        assert_eq!((report.prompts, report.tool_results, report.kept_for_open_reminders), (1, 0, 0));
        assert_eq!(ids(&conn), ["cc-prompt-p_principal", "cc-tool-t_audience", "evt_ro", "cc-tool-t_principal"]);
        remove(&path);
    }

    #[test]
    fn an_age_limit_that_is_not_a_utc_time_deletes_nothing() {
        use super::{delete_older_and_index, older_counts};
        let path = path("older-bad");
        let conn = open(&path).expect("open");
        recorded(&conn, Channel::Prompt, "p1", "old enough", P);
        stored_at(&conn, "cc-prompt-p1", OLD);
        for bad in ["", "yesterday", "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", "2026-06-01 00:00:00Z", "2026-06-01T00:00:00"] {
            assert!(matches!(older_counts(&conn, P, A, bad), Err(DeleteError::BadCutoff)), "{bad:?}");
            assert!(matches!(delete_older_and_index(&conn, P, A, bad), Err(DeleteError::BadCutoff)), "{bad:?}");
        }
        assert_eq!(ids(&conn), ["cc-prompt-p1"]);
        remove(&path);
    }

    #[test]
    fn the_counts_before_an_age_limited_delete_are_what_it_deletes_and_no_open_reminder_loses_its_fire() {
        use super::{delete_older_and_index, older_counts};
        const WORDS: [&str; 4] = ["deploy", "staging", "renew", "cert"];
        for seed in 1..=40u64 {
            let path = path(&format!("older-prop-{seed}"));
            let conn = open(&path).expect("open");
            let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let mut reminders = Vec::new();
            let mut recorded_ids = Vec::new();
            for step in 0..30 {
                match rng.below(6) {
                    0 => {
                        let word = WORDS[rng.below(4) as usize];
                        let cue = IntentionCue::Words { words: &[word], task_scope: None, expires_at: None };
                        let rid = format!("evt_r{step}");
                        let event = request(&rid, "intention.create", &rid, SourceTrust::Verified);
                        if intend(&conn, &event, &cue).expect("intend") == IntendReport::Created {
                            reminders.push(rid);
                        }
                    }
                    1 if !reminders.is_empty() => {
                        let target = reminders[rng.below(reminders.len() as u64) as usize].clone();
                        let rid = format!("evt_q{step}");
                        let kind = ["intention.ack", "intention.cancel", "intention.rearm"][rng.below(3) as usize];
                        let event = request(&rid, kind, "", SourceTrust::Verified);
                        let call = match kind {
                            "intention.ack" => crate::ack_intention,
                            "intention.cancel" => crate::cancel_intention,
                            _ => crate::rearm_intention,
                        };
                        call(&conn, &event, &target).expect(kind);
                    }
                    _ => {
                        let id = format!("x{step}");
                        let text = format!("{} {}", WORDS[rng.below(4) as usize], WORDS[rng.below(4) as usize]);
                        let channel = if rng.below(2) == 0 { Channel::Prompt } else { Channel::Tool };
                        recorded(&conn, channel, &id, &text, P);
                        let event_id = match channel {
                            Channel::Prompt => format!("cc-prompt-{id}"),
                            Channel::Tool => format!("cc-tool-{id}"),
                        };
                        stored_at(&conn, &event_id, if rng.below(3) == 0 { "2026-09-01T00:00:00Z" } else { OLD });
                        recorded_ids.push(event_id);
                    }
                }
            }
            let open_reminders = || -> Vec<(String, Option<String>)> {
                let mut statement = conn
                    .prepare("SELECT intention_id, fired_by_event_id FROM intention WHERE state = 'fired' ORDER BY intention_id")
                    .expect("prepare");
                statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).expect("query").collect::<Result<_, _>>().expect("rows")
            };
            let fired_before = open_reminders();
            let counts = older_counts(&conn, P, A, LIMIT).expect("counts");
            let (report, _index) = delete_older_and_index(&conn, P, A, LIMIT).expect("delete");
            assert_eq!(
                (report.prompts, report.tool_results, report.kept_for_open_reminders),
                (counts.prompts, counts.tool_results, counts.kept_for_open_reminders),
                "seed {seed}"
            );
            // Every open reminder is as it was: same state, same trigger.
            let fired_after = open_reminders();
            assert_eq!(fired_after, fired_before, "seed {seed}");
            // What is left older than the limit is exactly what an open reminder needs.
            let old_left: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM source_event WHERE kind IN ('coding.prompt', 'coding.tool_output') AND recorded_at < ?1",
                    [LIMIT],
                    |row| row.get(0),
                )
                .expect("old left");
            assert_eq!(old_left as usize, report.kept_for_open_reminders, "seed {seed}");
            let removed = recorded_ids.iter().filter(|id| !ids(&conn).contains(id)).count();
            assert_eq!(removed, report.prompts + report.tool_results, "seed {seed}");
            let live = [rows(&conn, "intention"), rows(&conn, "intention_word")];
            rebuild_intentions(&conn).expect("rebuild");
            assert_eq!([rows(&conn, "intention"), rows(&conn, "intention_word")], live, "seed {seed}");
            remove(&path);
        }
    }
}
