//! The table registry (P13 feature 2, step IP-7): every table that can hold
//! text, what each of its text columns holds, which column links a row to its
//! source, and what `delete recorded` does to it. It states; it does not
//! delete. The module is built only for tests, and the tests below fail when
//! the schema of a fresh file and this list disagree.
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
    /// The row is removed when its event's kind is in
    /// `delete::RECORDED_KINDS`; rows of every other kind are kept.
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
    /// row is not made from another row.
    pub link: Option<&'static str>,
    pub columns: &'static [Column],
}

pub(crate) const REGISTRY: &[Table] = &[];

/// Whether a column declared with this type can be expected to hold text.
fn can_hold_text(declared: &str) -> bool {
    let declared = declared.to_ascii_uppercase();
    let has = |part: &str| declared.contains(part);
    if has("INT") {
        return false;
    }
    has("CHAR") || has("CLOB") || has("TEXT") || has("BLOB") || !(has("REAL") || has("FLOA") || has("DOUB"))
}

/// Every way the schema of `conn` and `registry` disagree, one line each,
/// naming the table and the column. Empty means they agree.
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
    use crate::open;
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
}
