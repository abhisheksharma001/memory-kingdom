//! The delete's receipt block (P13 feature 6, step IP-19): a fixed-format
//! text that `fieldjay-coding delete` prints last, after the scan. Unsigned
//! in this version. Which bytes a later signature covers, and where its line
//! goes, is open until IP-18 and IP-20 settle it (P13 section 9, IP-20).
//!
//! No deleted text can reach it, by type: `Receipt` holds numbers, enums,
//! 16 random bytes, a time made of numbers, and one `&'static str` (what the
//! delete cannot reach, a constant of the program). It has no field for an
//! event's text, an event id, a session, folder or trace value, or a hash of
//! any of them (P13 section 2, R-12; rules 2 and 3). A `&'static str` could
//! only carry deleted text if a caller leaked a runtime string on purpose;
//! the canary test (`engine/tests/fieldjay_coding_receipt.rs`) is the guard
//! for that.
//!
//! Byte rules, so a verifier needs no parser (P13 feature 6, item 3): the
//! block starts with `FIRST_LINE` and ends with `LAST_LINE`; every line ends
//! with `\n`, including the last; ASCII only, printable characters only (no
//! tab, no carriage return, no other control character); no empty line; no
//! trailing space. ASCII because every value is a number, a fixed word or a
//! constant written in ASCII, and so no Unicode normalization or terminal
//! escape can change the printed bytes. It stores nothing (memo D-088): `render`
//! returns a `String` and writes nowhere.

use crate::delete::{Scrub, ScrubFailure};
use crate::scan::{Failure, Stats, Verdict};

/// The block's first line: the format and its version.
pub const FIRST_LINE: &str = "fieldjay-coding delete receipt v1";
/// The block's last line. Nothing after it belongs to the block.
pub const LAST_LINE: &str = "end of delete receipt v1";
/// The key line's value: no key signs this block (signing is IP-20, not built).
pub const UNSIGNED: &str = "unsigned";
/// The limit FR-23 asks every receipt text to state.
pub const LIMIT_LINE: &str = "limit: redaction before storing removes only the secret formats on its rule list; a secret in a form that is not on the list may persist (FR-23).";

/// A UTC time to the second, as numbers. Built only by `parse`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UtcTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

impl UtcTime {
    /// `YYYY-MM-DDTHH:MM:SSZ` in ASCII digits, as SQLite's
    /// `strftime('%Y-%m-%dT%H:%M:%SZ', 'now')` writes it, or `None`.
    pub fn parse(text: &str) -> Option<UtcTime> {
        let bytes = text.as_bytes();
        let shape = b"dddd-dd-ddTdd:dd:ddZ";
        if bytes.len() != shape.len()
            || !bytes.iter().zip(shape).all(|(byte, want)| if *want == b'd' { byte.is_ascii_digit() } else { byte == want })
        {
            return None;
        }
        let number = |from: usize, to: usize| text[from..to].parse::<u16>().ok();
        let time = UtcTime {
            year: number(0, 4)?,
            month: number(5, 7)? as u8,
            day: number(8, 10)? as u8,
            hour: number(11, 13)? as u8,
            minute: number(14, 16)? as u8,
            second: number(17, 19)? as u8,
        };
        let in_range = (1..=12).contains(&time.month)
            && (1..=31).contains(&time.day)
            && time.hour < 24
            && time.minute < 60
            && time.second < 60;
        in_range.then_some(time)
    }
}

impl std::fmt::Display for UtcTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// Which delete form ran. The one-event form names no id: the id is of a
/// deleted event (P13 feature 6, item 2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Recorded,
    OneEvent,
    OlderThan { days: u32 },
}

/// What the scrub managed, as `scrub_line` in the program says it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Compaction {
    Completed,
    /// Another connection held the file.
    Busy,
    DiskFull,
    Failed,
}

impl Compaction {
    pub fn of(scrub: &Scrub) -> Compaction {
        match (scrub.vacuum_failed, scrub.clean()) {
            (_, true) => Compaction::Completed,
            (Some(ScrubFailure::DiskFull), _) => Compaction::DiskFull,
            (Some(ScrubFailure::Other), _) => Compaction::Failed,
            _ => Compaction::Busy,
        }
    }
}

/// One file's figures from the scan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FileFigures {
    pub size: u64,
    pub body_finds: u64,
    pub metadata_finds: u64,
}

/// The windows made from the deleted text, from the index: known whether or
/// not the files could then be read. No bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WindowFigures {
    pub windows_made: u64,
    pub low_variety: u64,
    pub dropped: u64,
    pub too_short_texts: u64,
    pub live_body_windows: u64,
}

impl WindowFigures {
    pub fn of(stats: Stats) -> WindowFigures {
        WindowFigures {
            windows_made: stats.windows_made,
            low_variety: stats.low_variety,
            dropped: stats.dropped,
            too_short_texts: stats.too_short_texts,
            live_body_windows: stats.live_body_windows,
        }
    }
}

/// The scan's figures: counts, control results and failures. No bytes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ScanFigures {
    /// `coding.db`, `coding.db-wal`, `coding.db-shm`, in that order.
    pub files: [FileFigures; 3],
    pub windows: WindowFigures,
    pub header_held: bool,
    /// `None` when there was no kept text to check.
    pub kept_held: Option<bool>,
    pub negative_held: bool,
    pub probe_held: bool,
    /// Empty only when the scan passed.
    pub failures: Vec<Failure>,
}

impl ScanFigures {
    pub fn of(verdict: &Verdict) -> ScanFigures {
        ScanFigures {
            files: verdict.files().map(|file| FileFigures {
                size: file.size,
                body_finds: file.body_finds,
                metadata_finds: file.metadata_finds,
            }),
            windows: WindowFigures::of(verdict.stats()),
            header_held: verdict.header_control_held(),
            kept_held: verdict.kept_control_held(),
            negative_held: verdict.negative_control_held(),
            probe_held: verdict.probe_held(),
            failures: verdict.failures().to_vec(),
        }
    }
}

/// Whether the scan ran.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Scan {
    /// Nothing was deleted in this run, so no deleted text is known.
    NotRun,
    /// The files could not be read; the windows had been made.
    Unreadable(WindowFigures),
    Ran(ScanFigures),
}

/// Everything the block says. See the module comment for why no field can
/// hold deleted text.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Receipt {
    /// From SQLite's `randomblob(16)`, read once per run.
    pub id: [u8; 16],
    /// The run's one clock read, through SQLite.
    pub time: UtcTime,
    pub form: Form,
    pub prompts: u64,
    pub tool_results: u64,
    /// Old events `--older-than` reached but kept; 0 for the other forms.
    pub kept_for_open_reminders: u64,
    pub compaction: Compaction,
    pub scan: Scan,
    /// The file's own `PRAGMA user_version`.
    pub file_layout: i32,
    /// What the delete cannot reach: the program's constant, one line per
    /// line of it.
    pub not_reached: &'static str,
}

const FILE_NAMES: [&str; 3] = ["coding.db", "coding.db-wal", "coding.db-shm"];

/// The block's text, byte for byte as printed.
pub fn render(receipt: &Receipt) -> String {
    let mut lines: Vec<String> = vec![String::from(FIRST_LINE)];
    lines.push(format!("id: {}", receipt.id.iter().map(|byte| format!("{byte:02x}")).collect::<String>()));
    lines.push(format!("time (run start): {}", receipt.time));
    lines.push(match receipt.form {
        Form::Recorded => String::from("form: delete recorded"),
        Form::OneEvent => String::from("form: delete one event, its id not shown"),
        Form::OlderThan { days } => format!("form: delete recorded --older-than {days}"),
    });
    lines.push(format!("deleted: {} prompt(s), {} tool result(s)", receipt.prompts, receipt.tool_results));
    lines.push(format!("kept because they fired an open reminder: {}", receipt.kept_for_open_reminders));
    lines.push(String::from(match receipt.compaction {
        Compaction::Completed => "compaction: completed",
        Compaction::Busy => "compaction: not completed, another program had the file open",
        Compaction::DiskFull => "compaction: not completed, the disk was too full",
        Compaction::Failed => "compaction: not completed",
    }));
    let figures = match &receipt.scan {
        Scan::Ran(figures) => Some(figures),
        Scan::NotRun | Scan::Unreadable(_) => None,
    };
    let windows = match &receipt.scan {
        Scan::Ran(figures) => Some(figures.windows),
        Scan::Unreadable(windows) => Some(*windows),
        Scan::NotRun => None,
    };
    lines.push(String::from(match receipt.scan {
        Scan::Ran(_) => "scan: ran",
        Scan::NotRun => "scan: not run, no deleted text is known to this run",
        Scan::Unreadable(_) => "scan: could not read the files",
    }));
    for (index, name) in FILE_NAMES.iter().enumerate() {
        lines.push(match figures {
            Some(figures) => {
                let file = figures.files[index];
                format!(
                    "{name}: {} bytes, {} window(s) of deleted text, {} row leftover window(s)",
                    file.size, file.body_finds, file.metadata_finds
                )
            }
            None => format!("{name}: not scanned"),
        });
    }
    lines.push(match windows {
        Some(w) => format!(
            "windows: {} made, {} low-variety, {} dropped, {} text(s) under 16 bytes, {} searched for",
            w.windows_made, w.low_variety, w.dropped, w.too_short_texts, w.live_body_windows
        ),
        None => String::from("windows: none made"),
    });
    lines.push(match figures {
        Some(f) => format!(
            "controls: SQLite header {}; kept window {}; never-written window {}; probe {}",
            if f.header_held { "found" } else { "not found" },
            match f.kept_held {
                Some(true) => "found",
                Some(false) => "not found",
                None => "not checked, no kept text",
            },
            if f.negative_held { "found nowhere" } else { "found" },
            if f.probe_held { "held" } else { "failed" },
        ),
        None => String::from("controls: not run"),
    });
    lines.push(match &receipt.scan {
        Scan::NotRun => String::from("result: not verified, the scan did not run"),
        Scan::Unreadable(_) => String::from("result: not clean, the scan could not read the files"),
        Scan::Ran(f) if !f.failures.is_empty() => format!(
            "result: not clean, {}",
            f.failures.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
        ),
        Scan::Ran(f) if f.windows.live_body_windows == 0 => String::from("result: nothing of the deleted text to search for"),
        Scan::Ran(_) => String::from("result: clean"),
    });
    lines.push(format!("program: fieldjay-coding {}", env!("CARGO_PKG_VERSION")));
    lines.push(format!("file layout: {} (this program writes {})", receipt.file_layout, crate::SCHEMA_VERSION));
    lines.push(String::from(LIMIT_LINE));
    // The constant is ASCII today; the byte rules hold even if it changes.
    for line in receipt.not_reached.lines() {
        let line: String = line.chars().map(|c| if (' '..='~').contains(&c) { c } else { '?' }).collect();
        let line = line.trim_end();
        if !line.is_empty() {
            lines.push(line.to_string());
        }
    }
    lines.push(format!("key: {UNSIGNED}"));
    lines.push(String::from(LAST_LINE));
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time() -> UtcTime {
        UtcTime::parse("2026-12-23T02:10:05Z").expect("a time")
    }

    fn figures() -> ScanFigures {
        ScanFigures {
            files: [
                FileFigures { size: 12288, body_finds: 0, metadata_finds: 0 },
                FileFigures { size: 0, body_finds: 0, metadata_finds: 0 },
                FileFigures { size: 32768, body_finds: 0, metadata_finds: 0 },
            ],
            windows: WindowFigures { windows_made: 14, low_variety: 1, dropped: 3, too_short_texts: 2, live_body_windows: 9 },
            header_held: true,
            kept_held: Some(true),
            negative_held: true,
            probe_held: true,
            failures: Vec::new(),
        }
    }

    fn receipt(scan: Scan) -> Receipt {
        Receipt {
            id: [0xa7; 16],
            time: time(),
            form: Form::Recorded,
            prompts: 2,
            tool_results: 1,
            kept_for_open_reminders: 0,
            compaction: Compaction::Completed,
            scan,
            file_layout: 1,
            not_reached: "Not reached: the first thing.\nAnd one more line.\n",
        }
    }

    /// The byte rules of the module comment, for any block.
    fn assert_byte_rules(text: &str) {
        assert!(text.starts_with(&format!("{FIRST_LINE}\n")), "{text:?}");
        assert!(text.ends_with(&format!("\n{LAST_LINE}\n")), "{text:?}");
        assert_eq!(text.matches(FIRST_LINE).count(), 1, "{text:?}");
        assert_eq!(text.matches(LAST_LINE).count(), 1, "{text:?}");
        assert!(text.bytes().all(|byte| byte == b'\n' || (b' '..=b'~').contains(&byte)), "{text:?}");
        for line in text.split_terminator('\n') {
            assert!(!line.is_empty() && !line.ends_with(' '), "{line:?}");
        }
    }

    #[test]
    fn a_clean_run_renders_exactly_this_block() {
        let text = render(&receipt(Scan::Ran(figures())));
        let expected = format!(
            "fieldjay-coding delete receipt v1
id: a7a7a7a7a7a7a7a7a7a7a7a7a7a7a7a7
time (run start): 2026-12-23T02:10:05Z
form: delete recorded
deleted: 2 prompt(s), 1 tool result(s)
kept because they fired an open reminder: 0
compaction: completed
scan: ran
coding.db: 12288 bytes, 0 window(s) of deleted text, 0 row leftover window(s)
coding.db-wal: 0 bytes, 0 window(s) of deleted text, 0 row leftover window(s)
coding.db-shm: 32768 bytes, 0 window(s) of deleted text, 0 row leftover window(s)
windows: 14 made, 1 low-variety, 3 dropped, 2 text(s) under 16 bytes, 9 searched for
controls: SQLite header found; kept window found; never-written window found nowhere; probe held
result: clean
program: fieldjay-coding {}
file layout: 1 (this program writes {})
{LIMIT_LINE}
Not reached: the first thing.
And one more line.
key: unsigned
end of delete receipt v1
",
            env!("CARGO_PKG_VERSION"),
            crate::SCHEMA_VERSION
        );
        assert_eq!(text, expected);
        assert_byte_rules(&text);
    }

    #[test]
    fn every_form_compaction_and_scan_keeps_the_byte_rules_and_the_same_line_keys() {
        let keys = |text: &str| -> Vec<String> {
            text.lines().map(|line| line.split(": ").next().unwrap_or_default().to_string()).collect()
        };
        let base = keys(&render(&receipt(Scan::Ran(figures()))));
        let mut failing = figures();
        failing.failures = vec![Failure::CompactionIncomplete, Failure::BodyFound];
        failing.files[0].body_finds = 4;
        failing.kept_held = None;
        failing.header_held = false;
        failing.negative_held = false;
        failing.probe_held = false;
        let mut nothing = figures();
        nothing.windows.live_body_windows = 0;
        for form in [Form::Recorded, Form::OneEvent, Form::OlderThan { days: 30 }] {
            for compaction in [Compaction::Completed, Compaction::Busy, Compaction::DiskFull, Compaction::Failed] {
                for scan in [Scan::NotRun, Scan::Unreadable(figures().windows), Scan::Ran(figures()), Scan::Ran(failing.clone()), Scan::Ran(nothing.clone())] {
                    let text = render(&Receipt { form, compaction, scan, ..receipt(Scan::NotRun) });
                    assert_byte_rules(&text);
                    assert_eq!(keys(&text), base, "{text}");
                }
            }
        }
    }

    #[test]
    fn the_result_line_says_what_the_scan_showed_and_no_more() {
        let result = |scan: Scan| render(&receipt(scan)).lines().find(|line| line.starts_with("result: ")).expect("result").to_string();
        assert_eq!(result(Scan::Ran(figures())), "result: clean");
        let mut nothing = figures();
        nothing.windows.live_body_windows = 0;
        assert_eq!(result(Scan::Ran(nothing)), "result: nothing of the deleted text to search for");
        let mut failing = figures();
        failing.failures = vec![Failure::BodyFound, Failure::MetadataFound];
        assert_eq!(result(Scan::Ran(failing)), "result: not clean, deleted body windows found; row leftovers found");
        assert_eq!(result(Scan::NotRun), "result: not verified, the scan did not run");
        assert_eq!(result(Scan::Unreadable(figures().windows)), "result: not clean, the scan could not read the files");
        let text = render(&receipt(Scan::NotRun));
        assert!(text.contains("\nscan: not run, no deleted text is known to this run\ncoding.db: not scanned\ncoding.db-wal: not scanned\ncoding.db-shm: not scanned\nwindows: none made\ncontrols: not run\n"), "{text}");
    }

    /// Review round 1: a scan that could not read the files still made its
    /// windows, and the block counts them; the files and controls were not
    /// scanned.
    #[test]
    fn an_unreadable_scan_counts_the_windows_it_made_and_no_file_or_control() {
        let text = render(&receipt(Scan::Unreadable(figures().windows)));
        assert!(text.contains("\nscan: could not read the files\ncoding.db: not scanned\ncoding.db-wal: not scanned\ncoding.db-shm: not scanned\nwindows: 14 made, 1 low-variety, 3 dropped, 2 text(s) under 16 bytes, 9 searched for\ncontrols: not run\nresult: not clean, the scan could not read the files\n"), "{text}");
        assert_byte_rules(&text);
    }

    /// A failure outranks "nothing to search for": a scan that failed is not
    /// clean even when no window of a deleted body was live (review round 1).
    #[test]
    fn a_scan_that_failed_with_nothing_of_the_text_to_search_for_is_not_clean() {
        let mut failing = figures();
        failing.windows.live_body_windows = 0;
        failing.failures = vec![Failure::CompactionIncomplete, Failure::MetadataFound];
        let text = render(&receipt(Scan::Ran(failing)));
        let result = text.lines().find(|line| line.starts_with("result: ")).expect("result");
        assert_eq!(result, "result: not clean, compaction did not complete; row leftovers found", "{text}");
    }

    #[test]
    fn the_one_event_form_names_no_id_and_the_age_form_names_its_days() {
        let form = |form: Form| render(&Receipt { form, ..receipt(Scan::NotRun) }).lines().nth(3).expect("form").to_string();
        assert_eq!(form(Form::OneEvent), "form: delete one event, its id not shown");
        assert_eq!(form(Form::OlderThan { days: 36500 }), "form: delete recorded --older-than 36500");
    }

    #[test]
    fn a_not_reached_text_that_breaks_the_byte_rules_is_made_to_keep_them() {
        let text = render(&Receipt { not_reached: "tab\there  \n\nnon-ascii \u{e9}\r\n", ..receipt(Scan::NotRun) });
        assert_byte_rules(&text);
        assert!(text.contains("\ntab?here\nnon-ascii ?\nkey: unsigned\n"), "{text}");
    }

    #[test]
    fn a_time_is_only_the_exact_utc_form() {
        assert_eq!(time().to_string(), "2026-12-23T02:10:05Z");
        for text in ["2026-12-23T02:10:05", "2026-12-23 02:10:05Z", "2026-13-23T02:10:05Z", "2026-12-00T02:10:05Z", "2026-12-23T24:10:05Z", "2026-12-23T02:60:05Z", "2026-12-23T02:10:60Z", "+026-12-23T02:10:05Z", "２026-12-23T02:10:05Z", ""] {
            assert_eq!(UtcTime::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn compaction_follows_the_scrub_as_the_program_s_line_does() {
        let scrub = |vacuum_failed, wal_emptied| Compaction::of(&Scrub { vacuum_failed, wal_emptied });
        assert_eq!(scrub(None, true), Compaction::Completed);
        assert_eq!(scrub(None, false), Compaction::Busy);
        assert_eq!(scrub(Some(ScrubFailure::Busy), true), Compaction::Busy);
        assert_eq!(scrub(Some(ScrubFailure::DiskFull), false), Compaction::DiskFull);
        assert_eq!(scrub(Some(ScrubFailure::Other), true), Compaction::Failed);
    }
}
