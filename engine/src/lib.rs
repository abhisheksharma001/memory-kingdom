//! One append-only source event in an embedded SQLite file.
//!
//! This is not retrieval, not a Unix socket, not a model call, and not the
//! Light Harness sidecar. The table has `event_id` and `body`. Those two
//! columns are this slice's pair, not the E/S/PR/IN/AR schema. A second
//! append of the same `event_id` keeps the first body and does not add a
//! row. That is this table's repeat rule, not a projection and not a
//! delivery-result type.
//!
//! SQLite access is rusqlite 0.41.1 with the `bundled` feature. SQLx is not
//! a dependency. Read from the installed crate manifest on 2026-11-06:
//! `bundled` enables `libsqlite3-sys`'s bundled SQLite.

use rusqlite::{Connection, OptionalExtension};
use std::path::Path;

/// Open a SQLite file and create the source-event table if it is absent.
pub fn open(path: &Path) -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS source_event (
            event_id TEXT PRIMARY KEY,
            body TEXT NOT NULL
        );",
    )?;
    Ok(conn)
}

/// Insert one source event. A repeated `event_id` keeps the stored body.
/// This function does not update or delete.
pub fn append_source_event(
    conn: &Connection,
    event_id: &str,
    body: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO source_event (event_id, body) VALUES (?1, ?2)
         ON CONFLICT(event_id) DO NOTHING",
        (event_id, body),
    )?;
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::{append_source_event, open, read_source_event};

    #[test]
    fn appended_source_event_survives_reopen() {
        let path = std::env::temp_dir().join(format!(
            "fauna-engine-source-event-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let conn = open(&path).expect("open");
            append_source_event(&conn, "evt_source_1", "worker started").expect("append");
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
        append_source_event(&conn, "evt_source_1", "worker started").expect("append");
        append_source_event(&conn, "evt_source_1", "worker started again").expect("append again");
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
}
