//! `fieldjay-file record` writes one fact into a file the caller names.
//!
//! The file is not the coding-agent database. This command refuses that
//! path and does not open it. It does not choose a principal, an audience,
//! or a file of its own. It does not fire a reminder and it does not call
//! a model. A repeat of the same event id prints `already-stored` and
//! writes nothing.

use fieldjay_engine::fact::{
    ask_current, open_word, record_fact, FactAsk, FactError, FactReport, NewFact,
};
use fieldjay_engine::{open, NewSourceEvent, SourceTrust};
use std::path::{Component, Path};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("record") => match record(&args[1..]) {
            Ok(report) => {
                let line = match report {
                    FactReport::Recorded => "recorded",
                    FactReport::AlreadyStored => "already-stored",
                };
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(reason) => {
                let _ = writeln_err(reason);
                ExitCode::from(1)
            }
        },
        Some("ask") => match ask(&args[1..]) {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(reason) => {
                let _ = writeln_err(reason);
                ExitCode::from(1)
            }
        },
        Some("open") => match open_lines(&args[1..]) {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(reason) => {
                let _ = writeln_err(reason);
                ExitCode::from(1)
            }
        },
        _ => {
            let _ = writeln_err(
                "usage: fieldjay-file record --db <path> --principal <id> --audience <name> --subject <text> --as-of <time> --event <id> --session <id> --value <text> | fieldjay-file ask|open --db <path> --principal <id> --audience <name> --word <word>",
            );
            ExitCode::from(2)
        }
    }
}

fn writeln_err(line: &str) -> std::io::Result<()> {
    use std::io::Write;
    writeln!(std::io::stderr(), "fieldjay-file: {line}")
}

/// The last two normal parts of `path` are `.fieldjay` and `coding.db`.
pub fn coding_agent_db(path: &Path) -> bool {
    let parts: Vec<&str> = path
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => part.to_str(),
            _ => None,
        })
        .collect();
    matches!(parts.as_slice(), [.., ".fieldjay", "coding.db"])
}

struct RecordArgs {
    db: String,
    principal: String,
    audience: String,
    subject: String,
    as_of: String,
    event: String,
    session: String,
    value: String,
}

fn take(args: &[String]) -> Result<RecordArgs, &'static str> {
    let flags = flag_map(args)?;
    let need = |name: &str| -> Result<String, &'static str> {
        match flags.get(name).copied() {
            Some(value) if !value.is_empty() => Ok(value.to_string()),
            _ => Err("a required flag is missing"),
        }
    };
    Ok(RecordArgs {
        db: need("db")?,
        principal: need("principal")?,
        audience: need("audience")?,
        subject: need("subject")?,
        as_of: need("as-of")?,
        event: need("event")?,
        session: need("session")?,
        value: need("value")?,
    })
}

fn ask(args: &[String]) -> Result<String, &'static str> {
    let got = ask_args(args)?;
    let conn = open_file(&got.db)?;
    let hit = ask_current(&conn, &got.principal, &got.audience, &got.word)
        .map_err(|_| "could not read the fact")?;
    let line = match hit {
        FactAsk::None => serde_json::json!({"kind": "none"}).to_string(),
        FactAsk::One(fact) => serde_json::json!({
            "kind": "one",
            "fact_id": fact.fact_id,
            "value": fact.value,
            "as_of": fact.as_of
        })
        .to_string(),
        FactAsk::Many { word, count } => {
            serde_json::json!({"kind": "many", "word": word, "count": count}).to_string()
        }
    };
    Ok(line)
}

fn open_lines(args: &[String]) -> Result<String, &'static str> {
    let include_old = args.iter().any(|arg| arg == "--old");
    let rest: Vec<String> = args
        .iter()
        .filter(|arg| arg.as_str() != "--old")
        .cloned()
        .collect();
    let got = ask_args(&rest)?;
    let conn = open_file(&got.db)?;
    let lines = open_word(&conn, &got.principal, &got.audience, &got.word, include_old)
        .map_err(|_| "could not read the fact")?;
    let shown: Vec<_> = lines
        .into_iter()
        .map(|line| {
            serde_json::json!({
                "fact_id": line.fact_id,
                "value": line.value,
                "as_of": line.as_of,
                "old": line.old
            })
        })
        .collect();
    Ok(serde_json::Value::Array(shown).to_string())
}

struct AskArgs {
    db: String,
    principal: String,
    audience: String,
    word: String,
}

fn ask_args(args: &[String]) -> Result<AskArgs, &'static str> {
    let flags = flag_map(args)?;
    let need = |name: &str| -> Result<String, &'static str> {
        match flags.get(name).copied() {
            Some(value) if !value.is_empty() => Ok(value.to_string()),
            _ => Err("a required flag is missing"),
        }
    };
    Ok(AskArgs {
        db: need("db")?,
        principal: need("principal")?,
        audience: need("audience")?,
        word: need("word")?,
    })
}

fn open_file(db: &str) -> Result<rusqlite::Connection, &'static str> {
    let path = Path::new(db);
    if coding_agent_db(path) {
        return Err("refusing the coding-agent database");
    }
    open(path).map_err(|_| "could not open the file")
}

fn flag_map(args: &[String]) -> Result<std::collections::BTreeMap<&str, &str>, &'static str> {
    if !args.len().is_multiple_of(2) {
        return Err("a flag is missing its value");
    }
    let mut flags = std::collections::BTreeMap::new();
    for pair in args.chunks(2) {
        let name = pair[0].strip_prefix("--").ok_or("flags start with --")?;
        if flags.insert(name, pair[1].as_str()).is_some() {
            return Err("a flag was given twice");
        }
    }
    Ok(flags)
}

fn record(args: &[String]) -> Result<FactReport, &'static str> {
    let got = take(args)?;
    let conn = open_file(&got.db)?;
    let event = NewSourceEvent {
        event_id: &got.event,
        body: &got.value,
        occurred_at: &got.as_of,
        session_id: &got.session,
        task_id: "",
        trace_ids: "[]",
        contract_version: "fieldjay-fact-0",
        kind: "fact.record",
        principal_id: &got.principal,
        audience: &got.audience,
        source_trust: SourceTrust::Observed,
    };
    let fact = NewFact {
        event: &event,
        subject: &got.subject,
        as_of: &got.as_of,
    };
    match record_fact(&conn, &fact) {
        Ok(report) => Ok(report),
        Err(FactError::Invalid(_)) => Err("the fact was refused and nothing was stored"),
        Err(FactError::Sql(_)) => Err("could not write the fact"),
    }
}

#[cfg(test)]
mod tests {
    use super::coding_agent_db;
    use std::path::Path;

    #[test]
    fn the_coding_agent_database_is_recognised_and_another_file_is_not() {
        assert!(coding_agent_db(Path::new("/tmp/home/.fieldjay/coding.db")));
        assert!(coding_agent_db(Path::new(".fieldjay/coding.db")));
        assert!(!coding_agent_db(Path::new("/tmp/home/.fieldjay/ella.db")));
        assert!(!coding_agent_db(Path::new("/tmp/coding.db")));
    }
}
