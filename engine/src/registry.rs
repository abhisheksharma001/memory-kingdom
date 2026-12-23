//! The table registry (P13 feature 2, step IP-7): every table that can hold
//! text, what each of its text columns holds, which column links a row to its
//! source, and what `delete recorded` does to it. It states; it does not
//! delete. The module is built only for tests, and the tests below fail when
//! the schema of a fresh file and this list disagree, or when a delete on a
//! scratch file does not do to a column what its entry says.
//!
//! Which columns are listed: every table in `sqlite_master`, with no
//! exceptions (virtual tables, their shadow tables and SQLite's own
//! `sqlite_*` tables are tables there too), and in each every column whose
//! declared type has TEXT, BLOB or NUMERIC affinity, or no type
//! (sqlite.org/datatype3.html, section 3.1). `PRAGMA table_xinfo` is read, so
//! generated and hidden columns count. INTEGER and REAL columns are left out;
//! SQLite can still store text in one, which this check does not see. Views
//! and indexes hold nothing of their own.

use rusqlite::Connection;

/// What `delete recorded` does to a column's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnDelete {
    /// The row is removed when it is a recorded event (its kind is in
    /// `delete::RECORDED_KINDS`) of the principal and audience the delete
    /// names; every other row is kept.
    Deleted,
    /// The row is removed together with the recorded event it names.
    DeletedWithEvent,
    /// The rebuild's replay works the value out again from the remaining log,
    /// so it can differ after a delete.
    ResetByReplay,
    /// The value stays.
    Kept,
}

/// One column that can hold text.
pub(crate) struct Column {
    pub name: &'static str,
    /// The column holds text or words that a person, a model or a tool wrote,
    /// or a copy of them, or the session metadata stored beside them. False
    /// for ids, times, the principal and audience, and fixed words.
    pub derived_text: bool,
    pub on_delete: OnDelete,
}

/// One table that has at least one such column.
pub(crate) struct Table {
    pub name: &'static str,
    /// The column that links a row to the event it came from; `None` when the
    /// row is not made from another row. A table with any `derived_text`
    /// column must have one, except `source_event`, which is the source.
    pub link: Option<&'static str>,
    pub columns: &'static [Column],
}

/// A column with `derived_text` true.
const fn text(name: &'static str, on_delete: OnDelete) -> Column {
    Column { name, derived_text: true, on_delete }
}

/// A column with `derived_text` false.
const fn plain(name: &'static str, on_delete: OnDelete) -> Column {
    Column { name, derived_text: false, on_delete }
}

/// P13 feature 2's "Today" table, one entry per table.
pub(crate) const REGISTRY: &[Table] = &[
    // The log. A recorded event is its own source.
    Table {
        name: "source_event",
        link: None,
        columns: &[
            plain("event_id", OnDelete::Deleted),
            text("body", OnDelete::Deleted),
            plain("recorded_at", OnDelete::Deleted),
            plain("occurred_at", OnDelete::Deleted),
            text("session_id", OnDelete::Deleted),
            text("task_id", OnDelete::Deleted),
            text("trace_ids", OnDelete::Deleted),
            plain("contract_version", OnDelete::Deleted),
            plain("kind", OnDelete::Deleted),
            plain("principal_id", OnDelete::Deleted),
            plain("audience", OnDelete::Deleted),
            plain("source_trust", OnDelete::Deleted),
        ],
    },
    // Fires: a recorded event set off a reminder.
    Table {
        name: "intention_fire",
        link: Some("event_id"),
        columns: &[
            plain("event_id", OnDelete::DeletedWithEvent),
            plain("intention_id", OnDelete::DeletedWithEvent),
        ],
    },
    // Reminders. `intention_id` is the create event's id; `fired_by_event_id`
    // also points at the event that fired it.
    Table {
        name: "intention",
        link: Some("intention_id"),
        columns: &[
            plain("intention_id", OnDelete::Kept),
            plain("principal_id", OnDelete::Kept),
            plain("audience", OnDelete::Kept),
            text("task_scope", OnDelete::Kept),
            text("text", OnDelete::Kept),
            text("words", OnDelete::Kept),
            plain("due_at", OnDelete::Kept),
            plain("expires_at", OnDelete::Kept),
            plain("created_trust", OnDelete::Kept),
            plain("created_occurred_at", OnDelete::Kept),
            plain("state", OnDelete::ResetByReplay),
            plain("fired_by_event_id", OnDelete::ResetByReplay),
        ],
    },
    // The cue index. The replay rewrites its rows, so a reminder that a
    // deleted event fired gets the rows of the same words back.
    Table {
        name: "intention_word",
        link: Some("intention_id"),
        columns: &[
            plain("principal_id", OnDelete::Kept),
            plain("audience", OnDelete::Kept),
            text("word", OnDelete::Kept),
            plain("intention_id", OnDelete::Kept),
        ],
    },
    Table {
        name: "intention_spec",
        link: Some("event_id"),
        columns: &[
            plain("event_id", OnDelete::Kept),
            text("words", OnDelete::Kept),
            plain("due_at", OnDelete::Kept),
            plain("expires_at", OnDelete::Kept),
            text("task_scope", OnDelete::Kept),
        ],
    },
    Table {
        name: "intention_words_given",
        link: Some("event_id"),
        columns: &[
            plain("event_id", OnDelete::Kept),
            text("words", OnDelete::Kept),
        ],
    },
    Table {
        name: "intention_outcome",
        link: Some("event_id"),
        columns: &[
            plain("event_id", OnDelete::Kept),
            plain("outcome", OnDelete::Kept),
            plain("reason", OnDelete::Kept),
            plain("existing_intention_id", OnDelete::Kept),
        ],
    },
    Table {
        name: "intention_ref",
        link: Some("event_id"),
        columns: &[
            plain("event_id", OnDelete::Kept),
            plain("intention_id", OnDelete::Kept),
        ],
    },
    // Facts, made from `fact.record` events, which delete does not remove.
    Table {
        name: "fact_spec",
        link: Some("event_id"),
        columns: &[
            plain("event_id", OnDelete::Kept),
            text("subject", OnDelete::Kept),
            plain("as_of", OnDelete::Kept),
            plain("replaces_fact_id", OnDelete::Kept),
        ],
    },
    Table {
        name: "fact",
        link: Some("fact_id"),
        columns: &[
            plain("fact_id", OnDelete::Kept),
            plain("principal_id", OnDelete::Kept),
            plain("audience", OnDelete::Kept),
            text("subject", OnDelete::Kept),
            text("value", OnDelete::Kept),
            plain("as_of", OnDelete::Kept),
            plain("replaced_by", OnDelete::Kept),
        ],
    },
    Table {
        name: "fact_cue",
        link: Some("fact_id"),
        columns: &[
            plain("principal_id", OnDelete::Kept),
            plain("audience", OnDelete::Kept),
            text("word", OnDelete::Kept),
            plain("fact_id", OnDelete::Kept),
        ],
    },
    // SQLite's own AUTOINCREMENT counter: a table name and a number.
    Table {
        name: "sqlite_sequence",
        link: None,
        columns: &[
            plain("name", OnDelete::Kept),
            plain("seq", OnDelete::Kept),
        ],
    },
];

/// Whether a column declared with this type can be expected to hold text.
fn can_hold_text(declared: &str) -> bool {
    let declared = declared.to_ascii_uppercase();
    let has = |part: &str| declared.contains(part);
    if has("INT") {
        return false;
    }
    has("CHAR") || has("CLOB") || has("TEXT") || has("BLOB") || !(has("REAL") || has("FLOA") || has("DOUB"))
}

/// Every way the schema of `conn` and `registry` disagree, and every entry
/// that contradicts itself, one line each, naming the table and the column.
/// Empty means there is none. An entry contradicts itself when it holds
/// written text and names no link (`source_event` aside), lists a column
/// twice, or gives its columns different behaviours while one of them removes
/// the row, which removes them all.
pub(crate) fn check(conn: &Connection, registry: &[Table]) -> Result<Vec<String>, rusqlite::Error> {
    let mut statement = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")?;
    let tables = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut columns_of = conn.prepare("SELECT name, type FROM pragma_table_xinfo(?1)")?;
    let mut problems = Vec::new();
    for table in &tables {
        let columns = columns_of
            .query_map([table], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        let text: Vec<&str> = columns
            .iter()
            .filter(|(_, declared)| can_hold_text(declared))
            .map(|(name, _)| name.as_str())
            .collect();
        let Some(entry) = registry.iter().find(|entry| entry.name == table) else {
            if !text.is_empty() {
                problems.push(format!("{table}: not registered (text columns: {})", text.join(", ")));
            }
            continue;
        };
        for name in &text {
            if !entry.columns.iter().any(|column| column.name == *name) {
                problems.push(format!("{table}.{name}: text column not in the registry entry"));
            }
        }
        for column in entry.columns {
            if !text.contains(&column.name) {
                problems.push(format!("{table}.{}: registered, but no such text column", column.name));
            }
            if entry.columns.iter().filter(|other| other.name == column.name).count() > 1 {
                problems.push(format!("{table}.{}: listed more than once", column.name));
            }
        }
        if entry.link.is_none() && table != "source_event" && entry.columns.iter().any(|column| column.derived_text) {
            problems.push(format!("{table}: holds derived text, but the entry names no link"));
        }
        let removes_rows = |on_delete| matches!(on_delete, OnDelete::Deleted | OnDelete::DeletedWithEvent);
        if entry.columns.iter().any(|column| removes_rows(column.on_delete))
            && entry.columns.iter().any(|column| column.on_delete != entry.columns[0].on_delete)
        {
            problems.push(format!("{table}: a delete removes whole rows, but the columns' behaviours differ"));
        }
        if let Some(link) = entry.link {
            if !columns.iter().any(|(name, _)| name == link) {
                problems.push(format!("{table}.{link}: registered as the link, but no such column"));
            }
        }
    }
    for entry in registry {
        if !tables.iter().any(|table| table == entry.name) {
            problems.push(format!("{}: registered, but no such table", entry.name));
        }
        if registry.iter().filter(|other| other.name == entry.name).count() > 1 {
            problems.push(format!("{}: registered more than once", entry.name));
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delete::{delete_recorded_events, RECORDED_KINDS};
    use crate::fact::{record_fact, NewFact};
    use crate::{ack_intention, append_source_event, intend, open, IntentionCue, NewSourceEvent, SourceTrust};
    use rusqlite::types::Value;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    /// A fresh file made by the engine's own `open`, removed on drop.
    struct Fresh(PathBuf);

    impl Fresh {
        fn new(name: &str) -> (Self, Connection) {
            let path = std::env::temp_dir().join(format!("fieldjay-registry-{name}-{}.db", std::process::id()));
            let _ = std::fs::remove_file(&path);
            let conn = open(&path).expect("open");
            (Self(path), conn)
        }
    }

    impl Drop for Fresh {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn every_table_of_a_fresh_file_is_registered() {
        let (_file, conn) = Fresh::new("fresh");
        let problems = check(&conn, REGISTRY).expect("check");
        assert!(problems.is_empty(), "registry and schema disagree:\n{}", problems.join("\n"));
    }

    #[test]
    fn a_table_with_a_text_column_and_no_entry_is_reported() {
        let (_file, conn) = Fresh::new("table");
        conn.execute_batch(
            "CREATE TABLE stray (id INTEGER PRIMARY KEY, note TEXT);
             CREATE TABLE stray_untyped (anything);
             CREATE TABLE stray_numbers (n INTEGER, x REAL);",
        )
        .expect("create");
        let problems = check(&conn, REGISTRY).expect("check");
        assert!(problems.contains(&"stray: not registered (text columns: note)".to_string()), "{problems:?}");
        assert!(
            problems.contains(&"stray_untyped: not registered (text columns: anything)".to_string()),
            "{problems:?}"
        );
        assert!(!problems.iter().any(|problem| problem.starts_with("stray_numbers")), "{problems:?}");
    }

    #[test]
    fn a_new_text_column_on_a_registered_table_is_reported() {
        let (_file, conn) = Fresh::new("column");
        conn.execute_batch(
            "ALTER TABLE intention ADD COLUMN summary TEXT;
             ALTER TABLE intention ADD COLUMN echo TEXT GENERATED ALWAYS AS (text) VIRTUAL;",
        )
        .expect("alter");
        let problems = check(&conn, REGISTRY).expect("check");
        for column in ["summary", "echo"] {
            let line = format!("intention.{column}: text column not in the registry entry");
            assert!(problems.contains(&line), "{problems:?}");
        }
    }

    #[test]
    fn a_registered_table_or_column_that_is_gone_is_reported() {
        let (_file, conn) = Fresh::new("gone");
        conn.execute_batch("DROP TABLE fact_cue; ALTER TABLE intention_outcome RENAME COLUMN outcome TO result;")
            .expect("change");
        let problems = check(&conn, REGISTRY).expect("check");
        for line in [
            "fact_cue: registered, but no such table",
            "intention_outcome.outcome: registered, but no such text column",
        ] {
            assert!(problems.contains(&line.to_string()), "{problems:?}");
        }
    }

    fn event<'a>(event_id: &'a str, body: &'a str, kind: &'a str) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id,
            body,
            occurred_at: "2026-11-10T09:00:00Z",
            session_id: "session-one",
            task_id: "task-one",
            trace_ids: "trace-one",
            contract_version: "lh-fauna-0.1",
            kind,
            principal_id: "p",
            audience: "a",
            source_trust: SourceTrust::Verified,
        }
    }

    /// The registry with one entry changed.
    fn registry_with(name: &str, change: impl Fn(&Table) -> Table) -> Vec<Table> {
        REGISTRY
            .iter()
            .map(|table| {
                let same = Table { name: table.name, link: table.link, columns: table.columns };
                if table.name == name { change(&same) } else { same }
            })
            .collect()
    }

    #[test]
    fn a_table_with_derived_text_and_no_link_is_reported() {
        let (_file, conn) = Fresh::new("link");
        let registry = registry_with("fact", |table| Table { link: None, ..*table });
        let problems = check(&conn, &registry).expect("check");
        assert_eq!(problems, ["fact: holds derived text, but the entry names no link"]);
    }

    #[test]
    fn an_entry_that_contradicts_itself_is_reported() {
        const TWICE: &[Column] = &[
            plain("event_id", OnDelete::Kept),
            plain("intention_id", OnDelete::Kept),
            plain("intention_id", OnDelete::Kept),
        ];
        const MIXED: &[Column] = &[plain("event_id", OnDelete::DeletedWithEvent), plain("intention_id", OnDelete::Kept)];
        let (_file, conn) = Fresh::new("entry");
        for (columns, line) in [
            (TWICE, "intention_fire.intention_id: listed more than once"),
            (MIXED, "intention_fire: a delete removes whole rows, but the columns' behaviours differ"),
        ] {
            let registry = registry_with("intention_fire", |table| Table { columns, ..*table });
            let problems = check(&conn, &registry).expect("check");
            assert!(problems.iter().any(|problem| problem == line), "{problems:?}");
        }
    }

    /// Rows in every registered table, with a value in every listed column:
    /// two recorded events, of which one fires the reminder `fires`; the
    /// other kinds of event; a reminder by time, an acknowledged one and a
    /// refused duplicate; and a fact that replaced another. One more recorded
    /// event each of another principal and of another audience, which the
    /// delete does not name.
    fn fill(conn: &Connection) {
        let words = |words, task_scope, expires_at| IntentionCue::Words { words, task_scope, expires_at };
        let create = |id, body, cue: &IntentionCue<'_>| {
            intend(conn, &event(id, body, "intention.create"), cue).expect("intend");
        };
        let scoped = words(&["deploy"], Some("task-one"), Some("2026-12-01T00:00:00Z"));
        create("fires", "check the logs", &scoped);
        create("fires-again", "check the logs", &scoped);
        create("acked", "tag the release", &words(&["ship"], None, None));
        create("by-time", "renew the pass", &IntentionCue::DueAt { due_at: "2026-12-01T00:00:00Z" });
        ack_intention(conn, &event("ack", "done", "intention.ack"), "acked").expect("ack");
        for (id, value) in [("fact-old", "blue"), ("fact-new", "green")] {
            let event = event(id, value, "fact.record");
            record_fact(conn, &NewFact { event: &event, subject: "door colour", as_of: "2026-11-10T09:00:00Z" })
                .expect("fact");
        }
        append_source_event(conn, &event("typed", "please deploy it now", RECORDED_KINDS[0])).expect("prompt");
        append_source_event(conn, &event("result", "build finished", RECORDED_KINDS[1])).expect("tool result");
        let other = event("other-principal", "not yours", RECORDED_KINDS[0]);
        append_source_event(conn, &NewSourceEvent { principal_id: "q", ..other }).expect("other principal");
        let other = event("other-audience", "not here", RECORDED_KINDS[0]);
        append_source_event(conn, &NewSourceEvent { audience: "b", ..other }).expect("other audience");
    }

    /// One row: column name to value.
    type Row = BTreeMap<String, Value>;

    /// Every row of `table`, by its primary key (its rowid when it has none).
    fn rows(conn: &Connection, table: &str) -> BTreeMap<String, Row> {
        let mut keys = conn
            .prepare("SELECT name FROM pragma_table_xinfo(?1) WHERE pk > 0 ORDER BY pk")
            .expect("prepare")
            .query_map([table], |row| row.get::<_, String>(0))
            .expect("keys")
            .collect::<Result<Vec<_>, _>>()
            .expect("key");
        if keys.is_empty() {
            keys.push("rowid".to_string());
        }
        let mut statement = conn.prepare(&format!("SELECT {}, * FROM {table}", keys.join(", "))).expect("select");
        let names: Vec<String> = statement.column_names().map(str::to_string).collect();
        let mut found = statement.query([]).expect("query");
        let mut all = BTreeMap::new();
        while let Some(row) = found.next().expect("row") {
            let value = |i: usize| row.get::<_, Value>(i).expect("value");
            let key = format!("{:?}", (0..keys.len()).map(value).collect::<Vec<_>>());
            let columns = (keys.len()..names.len()).map(|i| (names[i].clone(), value(i))).collect();
            assert!(all.insert(key, columns).is_none(), "{table}: two rows with one key");
        }
        all
    }

    /// Holds each entry's `on_delete` against a real delete. `Kept`: every
    /// row stays with its value. `Deleted` and `DeletedWithEvent`: the rows
    /// of the recorded events of the pair the delete names, or naming one
    /// through the link, are gone, the rest stay with their values, and at
    /// least one row did go.
    /// `ResetByReplay`: every row stays and at least one value changed. So an
    /// entry that states the wrong one of these fails.
    #[test]
    fn delete_does_to_each_column_what_its_entry_says() {
        let (_file, conn) = Fresh::new("delete");
        fill(&conn);
        let before: BTreeMap<&str, _> = REGISTRY.iter().map(|table| (table.name, rows(&conn, table.name))).collect();
        let text = |row: &Row, column: &str| match row.get(column) {
            Some(Value::Text(text)) => Some(text.clone()),
            _ => None,
        };
        // A recorded event of the pair the delete names.
        let recorded = |row: &Row| {
            text(row, "kind").is_some_and(|kind| RECORDED_KINDS.contains(&kind.as_str()))
                && text(row, "principal_id").as_deref() == Some("p")
                && text(row, "audience").as_deref() == Some("a")
        };
        let gone_events: Vec<String> = before["source_event"]
            .values()
            .filter(|row| recorded(row))
            .filter_map(|row| text(row, "event_id"))
            .collect();
        assert_eq!(gone_events, ["typed", "result"]);

        delete_recorded_events(&conn, "p", "a", None).expect("delete");

        let mut wrong = Vec::new();
        for table in REGISTRY {
            let old = &before[table.name];
            let new = rows(&conn, table.name);
            for column in table.columns {
                let name = format!("{}.{}", table.name, column.name);
                // A column that was empty everywhere would prove nothing.
                assert!(old.values().any(|row| row[column.name] != Value::Null), "{name}: no value before");
                let (mut gone, mut changed) = (0, 0);
                for (key, row) in old {
                    let expected_gone = match column.on_delete {
                        OnDelete::Deleted => recorded(row),
                        OnDelete::DeletedWithEvent => table
                            .link
                            .and_then(|link| text(row, link))
                            .is_some_and(|event_id| gone_events.contains(&event_id)),
                        OnDelete::ResetByReplay | OnDelete::Kept => false,
                    };
                    match new.get(key) {
                        None if expected_gone => gone += 1,
                        None => wrong.push(format!("{name}: a row is gone")),
                        Some(_) if expected_gone => wrong.push(format!("{name}: a row is still there")),
                        Some(now) if now[column.name] != row[column.name] => {
                            changed += 1;
                            if column.on_delete != OnDelete::ResetByReplay {
                                wrong.push(format!("{name}: a value changed"));
                            }
                        }
                        Some(_) => {}
                    }
                }
                match column.on_delete {
                    OnDelete::Deleted | OnDelete::DeletedWithEvent if gone == 0 => {
                        wrong.push(format!("{name}: stated {:?}, but no row went", column.on_delete));
                    }
                    OnDelete::ResetByReplay if changed == 0 => {
                        wrong.push(format!("{name}: stated ResetByReplay, but no value changed"));
                    }
                    _ => {}
                }
            }
            // Only the cue index gains rows; it is checked below.
            if table.name != "intention_word" {
                assert!(new.keys().all(|key| old.contains_key(key)), "{}: a row appeared", table.name);
            }
        }
        assert!(wrong.is_empty(), "entries and delete disagree:\n{}", wrong.join("\n"));

        // `intention_word` is `Kept`, and more: the fire had removed the rows
        // of the reminder it fired, and the replay writes them back.
        let words = &before["intention_word"];
        let added: Vec<(Option<String>, Option<String>)> = rows(&conn, "intention_word")
            .iter()
            .filter(|(key, _)| !words.contains_key(*key))
            .map(|(_, row)| (text(row, "intention_id"), text(row, "word")))
            .collect();
        assert_eq!(added, [(Some("fires".to_string()), Some("deploy".to_string()))]);
        let reminders = rows(&conn, "intention");
        let fired = reminders.values().find(|row| text(row, "intention_id").as_deref() == Some("fires")).expect("fires");
        assert_eq!((text(fired, "state"), &fired["fired_by_event_id"]), (Some("dormant".to_string()), &Value::Null));
    }
}
