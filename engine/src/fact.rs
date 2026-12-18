//! One current value for a subject, with the older value kept.
//!
//! The source-event log is the source of truth. `fact_spec` is the log of
//! what was recorded. `fact` is a projection: `rebuild_facts` deletes it and
//! writes it again from the log. A newer fact for the same principal,
//! audience, and subject sets the older row's `replaced_by` to the new id
//! and leaves the older value in place. `read_current_fact` returns the row
//! whose `replaced_by` is empty.
//!
//! This is an exact subject read. It is not a word cue, not a search, and
//! not a model call. Recording a fact does not fire a reminder.

use rusqlite::{Connection, OptionalExtension};

use crate::{
    event_words, insert_source_event, read_event_meta, AppendReport, NewSourceEvent, COMMON_WORDS,
    CONTRACTION_PIECES,
};

/// The most bytes of a fact's value (`NewSourceEvent::body`).
pub const FACT_VALUE_MAX_BYTES: usize = 4096;

/// The most bytes of a fact's subject, stored as given.
pub const FACT_SUBJECT_MAX_BYTES: usize = 256;

/// A cue word already on more than half of this many current facts is not
/// indexed on a newer fact. Below this, a shared word such as a client name
/// still matches every current fact that has it.
const CUE_WIDTH_FLOOR: i64 = 8;

/// How many lines `open_word` returns. The count can be higher.
pub const FACT_OPEN_LIMIT: usize = 20;

/// The fact to record. `event.body` is the value. `event.kind` must be
/// `fact.record`. `as_of` is when the value became true, as a UTC time
/// `YYYY-MM-DDTHH:MM:SSZ`, not the store time.
pub struct NewFact<'a> {
    pub event: &'a NewSourceEvent<'a>,
    pub subject: &'a str,
    pub as_of: &'a str,
}

/// One stored fact, current or replaced.
///
/// `replaced_by` is empty while this row is the current value. When a newer
/// fact for the same subject is recorded, this field is that newer fact's id
/// and `value` stays as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRow {
    pub fact_id: String,
    pub principal_id: String,
    pub audience: String,
    pub subject: String,
    pub value: String,
    pub as_of: String,
    pub replaced_by: Option<String>,
}

/// Whether `record_fact` wrote a new fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactReport {
    Recorded,
    AlreadyStored,
}

/// Why `record_fact` or a current read failed. `Invalid` names the field and
/// means nothing was stored. `Sql` is a database error.
#[derive(Debug)]
pub enum FactError {
    Invalid(&'static str),
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for FactError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// Why `rebuild_facts` stopped. `Unreplayable` names the first event, in
/// `seq` order, that the log cannot turn back into a fact row. Nothing is
/// changed. `Sql` is a database error.
#[derive(Debug)]
pub enum FactRebuildError {
    Unreplayable {
        event_id: String,
        reason: &'static str,
    },
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for FactRebuildError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// Record one fact. A second fact for the same principal, audience, and
/// subject links the current row and becomes the current one. The older
/// value stays. A repeat of the same `event_id` for that same pair returns
/// `AlreadyStored` and writes nothing. A bad field, or an `event_id` already
/// used by someone else, stores nothing.
pub fn record_fact(conn: &Connection, fact: &NewFact<'_>) -> Result<FactReport, FactError> {
    let event = fact.event;
    if event.kind != "fact.record" {
        return Err(FactError::Invalid("kind: must be fact.record"));
    }
    if event.event_id.is_empty() {
        return Err(FactError::Invalid("event_id: must not be empty"));
    }
    if event.body.is_empty() || event.body.len() > FACT_VALUE_MAX_BYTES {
        return Err(FactError::Invalid("body: must be 1 to 4096 bytes"));
    }
    if fact.subject.is_empty() || fact.subject.len() > FACT_SUBJECT_MAX_BYTES {
        return Err(FactError::Invalid("subject: must be 1 to 256 bytes"));
    }
    check_as_of(conn, fact.as_of)?;
    let tx = conn.unchecked_transaction()?;
    let report = write_fact(&tx, event, fact.subject, fact.as_of)?;
    tx.commit()?;
    Ok(report)
}

/// The fact `fact_id` for this principal and audience, or `None` when the id
/// is absent or belongs to another pair.
pub fn read_fact(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    fact_id: &str,
) -> Result<Option<FactRow>, FactError> {
    conn.query_row(
        "SELECT fact_id, principal_id, audience, subject, value, as_of, replaced_by
         FROM fact
         WHERE fact_id = ?1 AND principal_id = ?2 AND audience = ?3",
        (fact_id, principal_id, audience),
        map_fact,
    )
    .optional()
    .map_err(FactError::from)
}

/// The current fact for this principal, audience, and exact subject.
///
/// A row whose `replaced_by` is set is not returned. `None` means this pair
/// has no current fact for that subject. Two current rows for one subject is
/// `Invalid` and nothing is chosen.
pub fn read_current_fact(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    subject: &str,
) -> Result<Option<FactRow>, FactError> {
    let mut stmt = conn.prepare(
        "SELECT fact_id, principal_id, audience, subject, value, as_of, replaced_by
         FROM fact
         WHERE principal_id = ?1 AND audience = ?2 AND subject = ?3
           AND replaced_by IS NULL
         ORDER BY fact_id
         LIMIT 2",
    )?;
    let rows = stmt.query_map((principal_id, audience, subject), map_fact)?;
    let found: Vec<FactRow> = rows.collect::<Result<_, _>>()?;
    match found.len() {
        0 => Ok(None),
        1 => Ok(found.into_iter().next()),
        _ => Err(FactError::Invalid("subject: more than one current fact")),
    }
}

/// Delete `fact` and write it again from `fact.record` events and
/// `fact_spec`, in `seq` order. `fact_spec` and the log are not changed.
/// The first event that cannot be replayed returns `Unreplayable` and leaves
/// the projection as it was.
pub fn rebuild_facts(conn: &Connection) -> Result<(), FactRebuildError> {
    let tx = conn.unchecked_transaction()?;
    replay_facts(&tx)?;
    tx.commit()?;
    Ok(())
}

fn check_as_of(conn: &Connection, as_of: &str) -> Result<(), FactError> {
    let normal: Option<String> = conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
        (as_of,),
        |row| row.get(0),
    )?;
    if normal.as_deref() == Some(as_of) {
        Ok(())
    } else {
        Err(FactError::Invalid(
            "as_of: must be a UTC time like 2026-11-10T09:00:00Z",
        ))
    }
}

fn write_fact(
    conn: &Connection,
    event: &NewSourceEvent<'_>,
    subject: &str,
    as_of: &str,
) -> Result<FactReport, FactError> {
    if insert_source_event(conn, event)? == AppendReport::AlreadyStored {
        let ours = read_event_meta(conn, event.event_id)?.is_some_and(|meta| {
            meta.kind == "fact.record"
                && meta.principal_id == event.principal_id
                && meta.audience == event.audience
        });
        return if ours {
            Ok(FactReport::AlreadyStored)
        } else {
            Err(FactError::Invalid("event_id: already used"))
        };
    }
    let current = current_ids(conn, event.principal_id, event.audience, subject)?;
    if current.len() > 1 {
        return Err(FactError::Invalid("subject: more than one current fact"));
    }
    let replaces = current.first().map(String::as_str);
    conn.execute(
        "INSERT INTO fact_spec (event_id, subject, as_of, replaces_fact_id)
         VALUES (?1, ?2, ?3, ?4)",
        (event.event_id, subject, as_of, replaces),
    )?;
    if let Some(old_id) = replaces {
        let changed = link_replaced(
            conn,
            event.event_id,
            old_id,
            event.principal_id,
            event.audience,
            subject,
        )?;
        if changed != 1 {
            return Err(FactError::Invalid(
                "subject: the current fact could not be linked",
            ));
        }
    }
    conn.execute(
        "INSERT INTO fact (
            fact_id, principal_id, audience, subject, value, as_of, replaced_by
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)",
        (
            event.event_id,
            event.principal_id,
            event.audience,
            subject,
            event.body,
            as_of,
        ),
    )?;
    if let Some(old_id) = replaces {
        drop_cues(conn, event.principal_id, event.audience, old_id)?;
    }
    index_cues(
        conn,
        event.principal_id,
        event.audience,
        event.event_id,
        subject,
    )?;
    Ok(FactReport::Recorded)
}

fn current_ids(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    subject: &str,
) -> Result<Vec<String>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT fact_id FROM fact
         WHERE principal_id = ?1 AND audience = ?2 AND subject = ?3
           AND replaced_by IS NULL
         ORDER BY fact_id",
    )?;
    let rows = stmt.query_map((principal_id, audience, subject), |row| row.get(0))?;
    rows.collect()
}

fn link_replaced(
    conn: &Connection,
    new_id: &str,
    old_id: &str,
    principal_id: &str,
    audience: &str,
    subject: &str,
) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "UPDATE fact SET replaced_by = ?1
         WHERE fact_id = ?2 AND principal_id = ?3 AND audience = ?4
           AND subject = ?5 AND replaced_by IS NULL",
        (new_id, old_id, principal_id, audience, subject),
    )
}

fn drop_cues(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    fact_id: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM fact_cue
         WHERE principal_id = ?1 AND audience = ?2 AND fact_id = ?3",
        (principal_id, audience, fact_id),
    )?;
    Ok(())
}

fn cue_words(text: &str) -> Vec<String> {
    event_words(text)
        .into_iter()
        .filter(|word| {
            let chars = word.chars().count();
            (1..=64).contains(&chars)
                && !COMMON_WORDS.contains(&word.as_str())
                && !CONTRACTION_PIECES.contains(&word.as_str())
        })
        .collect()
}

fn folded_cue(word: &str) -> Option<String> {
    let folded = event_words(word);
    let cue = folded.iter().next()?;
    if folded.len() != 1 {
        return None;
    }
    cue_words(cue).into_iter().next()
}

/// A word already on more than half of at least `CUE_WIDTH_FLOOR` current
/// facts is too wide to index again.
fn cue_too_wide(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    fact_id: &str,
    word: &str,
) -> Result<bool, rusqlite::Error> {
    let others: i64 = conn.query_row(
        "SELECT COUNT(*) FROM fact
         WHERE principal_id = ?1 AND audience = ?2 AND replaced_by IS NULL
           AND fact_id != ?3",
        (principal_id, audience, fact_id),
        |row| row.get(0),
    )?;
    if others < CUE_WIDTH_FLOOR {
        return Ok(false);
    }
    let hits: i64 = conn.query_row(
        "SELECT COUNT(*) FROM fact_cue c
         JOIN fact f ON f.fact_id = c.fact_id
          AND f.principal_id = c.principal_id AND f.audience = c.audience
         WHERE c.principal_id = ?1 AND c.audience = ?2 AND c.word = ?3
           AND f.replaced_by IS NULL",
        (principal_id, audience, word),
        |row| row.get(0),
    )?;
    Ok(hits * 2 > others)
}

fn index_cues(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    fact_id: &str,
    subject: &str,
) -> Result<(), rusqlite::Error> {
    for word in cue_words(subject) {
        if cue_too_wide(conn, principal_id, audience, fact_id, &word)? {
            continue;
        }
        conn.execute(
            "INSERT OR IGNORE INTO fact_cue (principal_id, audience, word, fact_id)
             VALUES (?1, ?2, ?3, ?4)",
            (principal_id, audience, word, fact_id),
        )?;
    }
    Ok(())
}

/// What one spoken word finds among current facts.
///
/// `None` is a common word, an unknown word, or no current fact.
/// `One` is the only current fact with that cue, with the date it became true.
/// `Many` is the word and how many current facts have it. The lines stay put
/// until the caller opens that word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactAsk {
    None,
    One(FactLine),
    Many { word: String, count: i64 },
}

/// One fact a caller asked to see. `old` is set when the row has been replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactLine {
    pub fact_id: String,
    pub value: String,
    pub as_of: String,
    pub old: bool,
}

/// The current fact for one spoken word, or the count when several match.
///
/// A common word and a word that is not a cue return `None`. A replaced row
/// is not a match. This does not store anything and it does not fire a reminder.
pub fn ask_current(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    word: &str,
) -> Result<FactAsk, FactError> {
    let Some(cue) = folded_cue(word) else {
        return Ok(FactAsk::None);
    };
    let mut stmt = conn.prepare(
        "SELECT f.fact_id, f.value, f.as_of
         FROM fact_cue c
         JOIN fact f ON f.fact_id = c.fact_id
          AND f.principal_id = c.principal_id AND f.audience = c.audience
         WHERE c.principal_id = ?1 AND c.audience = ?2 AND c.word = ?3
           AND f.replaced_by IS NULL
         ORDER BY f.fact_id
         LIMIT 2",
    )?;
    let found: Vec<(String, String, String)> = stmt
        .query_map((principal_id, audience, cue.as_str()), |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<Result<_, _>>()?;
    match found.len() {
        0 => Ok(FactAsk::None),
        1 => {
            let (fact_id, value, as_of) = found.into_iter().next().expect("one");
            Ok(FactAsk::One(FactLine {
                fact_id,
                value,
                as_of,
                old: false,
            }))
        }
        _ => {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM fact_cue c
                 JOIN fact f ON f.fact_id = c.fact_id
                  AND f.principal_id = c.principal_id AND f.audience = c.audience
                 WHERE c.principal_id = ?1 AND c.audience = ?2 AND c.word = ?3
                   AND f.replaced_by IS NULL",
                (principal_id, audience, cue.as_str()),
                |row| row.get(0),
            )?;
            Ok(FactAsk::Many { word: cue, count })
        }
    }
}

/// The facts for a word the caller named, current ones first.
///
/// `include_old` adds replaced rows, marked `old`. At most `FACT_OPEN_LIMIT`
/// lines come back. A common word returns an empty list.
pub fn open_word(
    conn: &Connection,
    principal_id: &str,
    audience: &str,
    word: &str,
    include_old: bool,
) -> Result<Vec<FactLine>, FactError> {
    let Some(cue) = folded_cue(word) else {
        return Ok(Vec::new());
    };
    let sql = if include_old {
        "SELECT f.fact_id, f.value, f.as_of, f.replaced_by IS NOT NULL
         FROM fact_cue c
         JOIN fact f ON f.fact_id = c.fact_id
          AND f.principal_id = c.principal_id AND f.audience = c.audience
         WHERE c.principal_id = ?1 AND c.audience = ?2 AND c.word = ?3
         ORDER BY (f.replaced_by IS NOT NULL), f.fact_id
         LIMIT ?4"
    } else {
        "SELECT f.fact_id, f.value, f.as_of, 0
         FROM fact_cue c
         JOIN fact f ON f.fact_id = c.fact_id
          AND f.principal_id = c.principal_id AND f.audience = c.audience
         WHERE c.principal_id = ?1 AND c.audience = ?2 AND c.word = ?3
           AND f.replaced_by IS NULL
         ORDER BY f.fact_id
         LIMIT ?4"
    };
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(
        (principal_id, audience, cue.as_str(), FACT_OPEN_LIMIT as i64),
        |row| {
            Ok(FactLine {
                fact_id: row.get(0)?,
                value: row.get(1)?,
                as_of: row.get(2)?,
                old: row.get::<_, i64>(3)? != 0,
            })
        },
    )?;
    rows.collect::<Result<_, _>>().map_err(FactError::Sql)
}

fn map_fact(row: &rusqlite::Row<'_>) -> rusqlite::Result<FactRow> {
    Ok(FactRow {
        fact_id: row.get(0)?,
        principal_id: row.get(1)?,
        audience: row.get(2)?,
        subject: row.get(3)?,
        value: row.get(4)?,
        as_of: row.get(5)?,
        replaced_by: row.get(6)?,
    })
}

struct LoggedFact {
    event_id: String,
    value: String,
    principal_id: String,
    audience: String,
    subject: Option<String>,
    as_of: Option<String>,
    replaces_fact_id: Option<String>,
}

fn replay_facts(conn: &Connection) -> Result<(), FactRebuildError> {
    conn.execute("DELETE FROM fact", [])?;
    conn.execute("DELETE FROM fact_cue", [])?;
    let logged = {
        let mut stmt = conn.prepare(
            "SELECT s.event_id, s.body, s.principal_id, s.audience,
                    f.subject, f.as_of, f.replaces_fact_id
             FROM source_event s
             LEFT JOIN fact_spec f ON f.event_id = s.event_id
             WHERE s.kind = 'fact.record'
             ORDER BY s.seq",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(LoggedFact {
                event_id: row.get(0)?,
                value: row.get(1)?,
                principal_id: row.get(2)?,
                audience: row.get(3)?,
                subject: row.get(4)?,
                as_of: row.get(5)?,
                replaces_fact_id: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    for row in logged {
        let (Some(subject), Some(as_of)) = (row.subject, row.as_of) else {
            return Err(FactRebuildError::Unreplayable {
                event_id: row.event_id,
                reason: "fact_spec: missing",
            });
        };
        if let Some(old_id) = row.replaces_fact_id.as_deref() {
            if old_id.is_empty() {
                return Err(FactRebuildError::Unreplayable {
                    event_id: row.event_id,
                    reason: "replaces_fact_id: empty",
                });
            }
            let changed = link_replaced(
                conn,
                &row.event_id,
                old_id,
                &row.principal_id,
                &row.audience,
                &subject,
            )?;
            if changed != 1 {
                return Err(FactRebuildError::Unreplayable {
                    event_id: row.event_id,
                    reason: "replaces_fact_id: not the current fact of this subject",
                });
            }
            drop_cues(conn, &row.principal_id, &row.audience, old_id)?;
        }
        conn.execute(
            "INSERT INTO fact (
                fact_id, principal_id, audience, subject, value, as_of, replaced_by
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)",
            (
                row.event_id.as_str(),
                row.principal_id.as_str(),
                row.audience.as_str(),
                subject.as_str(),
                row.value.as_str(),
                as_of.as_str(),
            ),
        )?;
        index_cues(
            conn,
            &row.principal_id,
            &row.audience,
            &row.event_id,
            &subject,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        append_source_event, get_intention, intend, open, rebuild_intentions, AppendError,
        IntendReport, IntentionCue, SourceTrust, SCHEMA_VERSION,
    };
    use std::path::{Path, PathBuf};

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "fieldjay-fact-{name}-{}.sqlite",
                std::process::id()
            ));
            let _ = std::fs::remove_file(&path);
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    fn event<'a>(id: &'a str, value: &'a str, audience: &'a str) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id: id,
            body: value,
            occurred_at: "2026-11-30T12:00:00Z",
            session_id: "ses_fact",
            task_id: "tsk_fact",
            trace_ids: "[]",
            contract_version: "fieldjay-fact-0",
            kind: "fact.record",
            principal_id: "prn_fact",
            audience,
            source_trust: SourceTrust::Observed,
        }
    }

    fn user_version(conn: &Connection) -> i32 {
        conn.pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version")
    }

    #[test]
    fn a_new_file_is_stamped_and_an_old_file_keeps_zero() {
        let fresh = Scratch::new("stamp-new");
        let conn = open(&fresh).expect("open new");
        assert_eq!(user_version(&conn), SCHEMA_VERSION);
        drop(conn);
        let conn = open(&fresh).expect("reopen new");
        assert_eq!(user_version(&conn), SCHEMA_VERSION);

        let old = Scratch::new("stamp-old");
        {
            let conn = rusqlite::Connection::open(&*old).expect("raw open");
            conn.execute_batch("CREATE TABLE source_event (event_id TEXT);")
                .expect("old table");
        }
        let conn = open(&old).expect("open old");
        assert_eq!(user_version(&conn), 0);
        let facts: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'fact'",
                [],
                |row| row.get(0),
            )
            .expect("fact table");
        assert_eq!(facts, 1);
    }

    #[test]
    fn a_newer_stamp_is_refused_before_any_table_is_created() {
        let path = Scratch::new("stamp-newer");
        {
            let conn = rusqlite::Connection::open(&*path).expect("raw open");
            conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
                .expect("stamp");
        }
        let err = open(&path).expect_err("refused");
        let text = err.to_string();
        assert!(text.contains("format 2"), "{text}");
        assert!(!text.to_lowercase().contains("fauna"), "{text}");
        let conn = rusqlite::Connection::open(&*path).expect("still opens raw");
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'source_event'",
                [],
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(tables, 0);
    }

    #[test]
    fn appending_a_fact_kind_stores_nothing() {
        let path = Scratch::new("append-refused");
        let conn = open(&path).expect("open");
        let err = append_source_event(&conn, &event("evt_fact_1", "ended 31 October", "aud_shop"))
            .expect_err("refused");
        match err {
            AppendError::Invalid(message) => {
                assert_eq!(message, "kind: the fact. prefix is reserved for fact calls");
            }
            AppendError::Sql(error) => panic!("sql: {error}"),
        }
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))
            .expect("count");
        assert_eq!(count, 0);
    }

    #[test]
    fn a_second_fact_keeps_the_old_value_and_the_current_read_skips_it() {
        let path = Scratch::new("replace");
        let conn = open(&path).expect("open");
        let first = event("evt_fact_oct", "ended 31 October", "aud_shop");
        let second = event("evt_fact_nov", "ended 30 November", "aud_shop");
        assert_eq!(
            record_fact(
                &conn,
                &NewFact {
                    event: &first,
                    subject: "acme/special",
                    as_of: "2026-10-31T00:00:00Z",
                },
            )
            .expect("first"),
            FactReport::Recorded
        );
        assert_eq!(
            record_fact(
                &conn,
                &NewFact {
                    event: &second,
                    subject: "acme/special",
                    as_of: "2026-11-30T00:00:00Z",
                },
            )
            .expect("second"),
            FactReport::Recorded
        );
        let old = read_fact(&conn, "prn_fact", "aud_shop", "evt_fact_oct")
            .expect("read old")
            .expect("old row");
        assert_eq!(old.value, "ended 31 October");
        assert_eq!(old.as_of, "2026-10-31T00:00:00Z");
        assert_eq!(old.replaced_by.as_deref(), Some("evt_fact_nov"));
        let current = read_current_fact(&conn, "prn_fact", "aud_shop", "acme/special")
            .expect("current")
            .expect("one current");
        assert_eq!(current.fact_id, "evt_fact_nov");
        assert_eq!(current.value, "ended 30 November");
        assert_eq!(current.as_of, "2026-11-30T00:00:00Z");
        assert_eq!(current.replaced_by, None);
        assert!(
            read_current_fact(&conn, "prn_fact", "aud_other", "acme/special")
                .expect("other audience")
                .is_none()
        );
        let price = event("evt_fact_price", "40 dollars", "aud_shop");
        record_fact(
            &conn,
            &NewFact {
                event: &price,
                subject: "acme/price",
                as_of: "2026-11-30T00:00:00Z",
            },
        )
        .expect("other subject");
        let still = read_current_fact(&conn, "prn_fact", "aud_shop", "acme/special")
            .expect("special")
            .expect("not replaced by another subject");
        assert_eq!(still.fact_id, "evt_fact_nov");
        let elsewhere = event("evt_fact_elsewhere", "ended 1 December", "aud_other");
        record_fact(
            &conn,
            &NewFact {
                event: &elsewhere,
                subject: "acme/special",
                as_of: "2026-12-01T00:00:00Z",
            },
        )
        .expect("other audience");
        let shop = read_current_fact(&conn, "prn_fact", "aud_shop", "acme/special")
            .expect("shop")
            .expect("shop current");
        assert_eq!(shop.fact_id, "evt_fact_nov");
        let oct = read_fact(&conn, "prn_fact", "aud_shop", "evt_fact_oct")
            .expect("oct")
            .expect("oct");
        assert_eq!(oct.replaced_by.as_deref(), Some("evt_fact_nov"));
    }

    #[test]
    fn the_current_fact_is_still_there_after_reopen_and_rebuild() {
        let path = Scratch::new("rebuild");
        {
            let conn = open(&path).expect("open");
            let first = event("evt_fact_oct", "ended 31 October", "aud_shop");
            let second = event("evt_fact_nov", "ended 30 November", "aud_shop");
            record_fact(
                &conn,
                &NewFact {
                    event: &first,
                    subject: "acme/special",
                    as_of: "2026-10-31T00:00:00Z",
                },
            )
            .expect("first");
            record_fact(
                &conn,
                &NewFact {
                    event: &second,
                    subject: "acme/special",
                    as_of: "2026-11-30T00:00:00Z",
                },
            )
            .expect("second");
            conn.execute("DELETE FROM fact", [])
                .expect("drop projection");
            rebuild_facts(&conn).expect("rebuild");
        }
        let conn = open(&path).expect("reopen");
        let current = read_current_fact(&conn, "prn_fact", "aud_shop", "acme/special")
            .expect("current")
            .expect("rebuilt");
        assert_eq!(current.value, "ended 30 November");
        let old = read_fact(&conn, "prn_fact", "aud_shop", "evt_fact_oct")
            .expect("old")
            .expect("kept");
        assert_eq!(old.value, "ended 31 October");
        assert_eq!(old.replaced_by.as_deref(), Some("evt_fact_nov"));
    }

    #[test]
    fn a_fact_event_with_no_spec_fails_the_rebuild_and_keeps_the_rows() {
        let path = Scratch::new("unreplayable");
        let conn = open(&path).expect("open");
        let first = event("evt_fact_oct", "ended 31 October", "aud_shop");
        record_fact(
            &conn,
            &NewFact {
                event: &first,
                subject: "acme/special",
                as_of: "2026-10-31T00:00:00Z",
            },
        )
        .expect("first");
        conn.execute(
            "INSERT INTO source_event (
                event_id, body, occurred_at, session_id, task_id, trace_ids, contract_version,
                kind, principal_id, audience, source_trust
             ) VALUES (
                'evt_fact_bare', 'no spec', '2026-12-01T00:00:00Z', 'ses', 'tsk', '[]',
                'fieldjay-fact-0', 'fact.record', 'prn_fact', 'aud_shop', 'observed'
             )",
            [],
        )
        .expect("bare event");
        let err = rebuild_facts(&conn).expect_err("stops");
        match err {
            FactRebuildError::Unreplayable { event_id, reason } => {
                assert_eq!(event_id, "evt_fact_bare");
                assert_eq!(reason, "fact_spec: missing");
            }
            FactRebuildError::Sql(error) => panic!("sql: {error}"),
        }
        let current = read_current_fact(&conn, "prn_fact", "aud_shop", "acme/special")
            .expect("still current")
            .expect("not wiped");
        assert_eq!(current.fact_id, "evt_fact_oct");
    }

    #[test]
    fn a_repeat_and_a_bad_time_store_nothing_new() {
        let path = Scratch::new("refuse");
        let conn = open(&path).expect("open");
        let first = event("evt_fact_oct", "ended 31 October", "aud_shop");
        record_fact(
            &conn,
            &NewFact {
                event: &first,
                subject: "acme/special",
                as_of: "2026-10-31T00:00:00Z",
            },
        )
        .expect("first");
        let again = event("evt_fact_oct", "ended 30 November", "aud_shop");
        assert_eq!(
            record_fact(
                &conn,
                &NewFact {
                    event: &again,
                    subject: "acme/other",
                    as_of: "2026-11-30T00:00:00Z",
                },
            )
            .expect("repeat"),
            FactReport::AlreadyStored
        );
        let current = read_current_fact(&conn, "prn_fact", "aud_shop", "acme/special")
            .expect("current")
            .expect("unchanged");
        assert_eq!(current.value, "ended 31 October");
        assert!(
            read_current_fact(&conn, "prn_fact", "aud_shop", "acme/other")
                .expect("other subject")
                .is_none()
        );
        let bad = event("evt_fact_bad", "ended 32 October", "aud_shop");
        let err = record_fact(
            &conn,
            &NewFact {
                event: &bad,
                subject: "acme/special",
                as_of: "2026-10-32T00:00:00Z",
            },
        )
        .expect_err("bad time");
        match err {
            FactError::Invalid(message) => {
                assert!(message.starts_with("as_of:"), "{message}");
            }
            FactError::Sql(error) => panic!("sql: {error}"),
        }
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM source_event", [], |row| row.get(0))
            .expect("count");
        assert_eq!(count, 1);
    }

    #[test]
    fn recording_a_fact_does_not_fire_a_reminder() {
        let path = Scratch::new("no-fire");
        let conn = open(&path).expect("open");
        let cue = NewSourceEvent {
            event_id: "evt_intend_special",
            body: "tell me the special",
            occurred_at: "2026-10-01T00:00:00Z",
            session_id: "ses_fact",
            task_id: "tsk_fact",
            trace_ids: "[]",
            contract_version: "fieldjay-fact-0",
            kind: "intention.create",
            principal_id: "prn_fact",
            audience: "aud_shop",
            source_trust: SourceTrust::Observed,
        };
        assert_eq!(
            intend(
                &conn,
                &cue,
                &IntentionCue::Words {
                    words: &["special"],
                    task_scope: None,
                    expires_at: None,
                },
            )
            .expect("intend"),
            IntendReport::Created
        );
        let fact = event("evt_fact_oct", "the special ended 31 October", "aud_shop");
        record_fact(
            &conn,
            &NewFact {
                event: &fact,
                subject: "acme/special",
                as_of: "2026-10-31T00:00:00Z",
            },
        )
        .expect("fact");
        let reminder = get_intention(&conn, "prn_fact", "aud_shop", "evt_intend_special")
            .expect("read")
            .expect("reminder");
        assert_eq!(reminder.state, "dormant");
        rebuild_intentions(&conn).expect("intention rebuild");
        let reminder = get_intention(&conn, "prn_fact", "aud_shop", "evt_intend_special")
            .expect("read after rebuild")
            .expect("reminder");
        assert_eq!(reminder.state, "dormant");
    }

    fn store(conn: &Connection, id: &str, subject: &str, value: &str, as_of: &str) {
        let event = event(id, value, "aud_shop");
        record_fact(
            conn,
            &NewFact {
                event: &event,
                subject,
                as_of,
            },
        )
        .expect("record");
    }

    #[test]
    fn one_spoken_word_returns_the_current_line_and_its_date() {
        let scratch = Scratch::new("ask-one");
        let conn = open(&scratch).expect("open");
        store(
            &conn,
            "evt_ask_1",
            "Acme renewal",
            "The price is 42",
            "2026-11-30T00:00:00Z",
        );
        match ask_current(&conn, "prn_fact", "aud_shop", "Acme").expect("ask") {
            FactAsk::One(line) => {
                assert_eq!(line.value, "The price is 42");
                assert_eq!(line.as_of, "2026-11-30T00:00:00Z");
                assert_eq!(line.fact_id, "evt_ask_1");
                assert!(!line.old);
            }
            other => panic!("expected one line, got {other:?}"),
        }
        assert_eq!(
            ask_current(&conn, "prn_fact", "aud_shop", "the").expect("common"),
            FactAsk::None
        );
    }

    #[test]
    fn several_facts_return_the_count_and_opening_the_word_returns_the_lines() {
        let scratch = Scratch::new("ask-many");
        let conn = open(&scratch).expect("open");
        store(
            &conn,
            "evt_ask_a",
            "Acme renewal",
            "The price is 42",
            "2026-11-30T00:00:00Z",
        );
        store(
            &conn,
            "evt_ask_b",
            "Acme pilot",
            "The pilot starts Monday",
            "2026-12-01T00:00:00Z",
        );
        match ask_current(&conn, "prn_fact", "aud_shop", "acme").expect("ask") {
            FactAsk::Many { word, count } => {
                assert_eq!(word, "acme");
                assert_eq!(count, 2);
            }
            other => panic!("expected a count, got {other:?}"),
        }
        let lines = open_word(&conn, "prn_fact", "aud_shop", "acme", false).expect("open");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].value, "The price is 42");
        assert_eq!(lines[1].value, "The pilot starts Monday");
        assert!(lines.iter().all(|line| !line.old));
    }

    #[test]
    fn a_replaced_fact_is_not_what_a_word_returns() {
        let scratch = Scratch::new("ask-old");
        let conn = open(&scratch).expect("open");
        store(
            &conn,
            "evt_ask_old",
            "Acme renewal",
            "The price is 40",
            "2026-10-31T00:00:00Z",
        );
        store(
            &conn,
            "evt_ask_new",
            "Acme renewal",
            "The price is 42",
            "2026-11-30T00:00:00Z",
        );
        match ask_current(&conn, "prn_fact", "aud_shop", "renewal").expect("ask") {
            FactAsk::One(line) => {
                assert_eq!(line.value, "The price is 42");
                assert_eq!(line.as_of, "2026-11-30T00:00:00Z");
            }
            other => panic!("expected the new line, got {other:?}"),
        }
        let lines = open_word(&conn, "prn_fact", "aud_shop", "renewal", true).expect("open");
        assert_eq!(
            lines.len(),
            1,
            "the old row lost the cue when it was replaced"
        );
    }

    #[test]
    fn a_word_on_most_of_a_pile_is_not_a_cue_for_the_next_fact() {
        let scratch = Scratch::new("ask-wide");
        let conn = open(&scratch).expect("open");
        for n in 1..=8 {
            store(
                &conn,
                &format!("evt_wide_{n}"),
                &format!("Acme lane {n}"),
                &format!("note {n}"),
                "2026-11-30T00:00:00Z",
            );
        }
        store(
            &conn,
            "evt_wide_9",
            "Acme ninth",
            "the ninth note",
            "2026-12-02T00:00:00Z",
        );
        match ask_current(&conn, "prn_fact", "aud_shop", "acme").expect("ask") {
            FactAsk::Many { count, .. } => assert_eq!(count, 8),
            other => panic!("expected the pile to stay at 8, got {other:?}"),
        }
        match ask_current(&conn, "prn_fact", "aud_shop", "ninth").expect("ninth") {
            FactAsk::One(line) => assert_eq!(line.value, "the ninth note"),
            other => panic!("expected the ninth fact by its own word, got {other:?}"),
        }
    }

    #[test]
    fn asking_still_finds_the_line_after_a_rebuild() {
        let scratch = Scratch::new("ask-rebuild");
        let conn = open(&scratch).expect("open");
        store(
            &conn,
            "evt_ask_rb",
            "Acme renewal",
            "The price is 42",
            "2026-11-30T00:00:00Z",
        );
        rebuild_facts(&conn).expect("rebuild");
        match ask_current(&conn, "prn_fact", "aud_shop", "acme").expect("ask") {
            FactAsk::One(line) => assert_eq!(line.value, "The price is 42"),
            other => panic!("expected the line after rebuild, got {other:?}"),
        }
    }
}
