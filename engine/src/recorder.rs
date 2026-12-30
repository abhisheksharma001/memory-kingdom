//! The coding-agent event recorder (F-51.8b): turns one Claude Code hook
//! input (a typed prompt from `UserPromptSubmit`, a tool's result from
//! `PostToolUse`, or a failed call's error from `PostToolUseFailure`) into at
//! most one source event. In this order: FAUNA's own
//! calls are skipped; the text is redacted (`redact`, F-51.3); a prompt is
//! cut to `EVENT_BODY_MAX_BYTES` (`cut_text`) and tool output becomes its
//! word set (`word_set`), both after redaction; the event is labelled
//! `untrusted` and appended. `prepare` reads no clock and no file; `record`
//! only appends. The `_cued` forms also hand the engine the whole redacted
//! text, so a word the stored body leaves out still cues a reminder (F-B9).

use crate::redact::{block_marks, redact, BlockMarks, Redacted, REDACTED};
use crate::stored_form::{cut_text, word_set};
use crate::{append_source_event_cued, AppendError, AppendReport, NewSourceEvent, SourceTrust};
use crate::EVENT_BODY_MAX_BYTES;
use serde_json::{json, Value};
use std::collections::HashSet;

/// The most bytes of hook input the program reads. A longer input is not
/// parsed and nothing is stored.
pub const HOOK_INPUT_MAX_BYTES: usize = 4 << 20;

/// A shell command that holds this name runs FAUNA itself; its output is not
/// recorded.
pub const OWN_PROGRAM: &str = "fieldjay-coding";

/// A tool whose name starts with this is FAUNA's own MCP tool (F-51.9's
/// server `fieldjay`: `mcp__fieldjay__create`, `mcp__fieldjay__list`,
/// `mcp__fieldjay__get`); its output is not recorded.
pub const OWN_MCP_PREFIX: &str = "mcp__fieldjay__";

/// The contract version written on every recorded event.
pub const RECORDER_CONTRACT: &str = "fieldjay-coding-0.1";

/// Which hook called the recorder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// `UserPromptSubmit`: the event is the prompt, as redacted text.
    Prompt,
    /// `PostToolUse`: the event is the tool's result, as a word set.
    Tool,
}

/// The hook whose input is read. Not `Channel`: a failed call is not a third
/// channel to the rest of the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hook {
    Prompt,
    Tool,
    /// `PostToolUseFailure`: the event is the failed call's `error`, stored
    /// as a tool's result is (F-B7).
    ToolFailure,
}

/// What `prepare` decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prepared {
    /// Nothing is stored: `own_tool` or `own_command`.
    Skip(&'static str),
    /// One event to append. `body` is redacted and at most
    /// `EVENT_BODY_MAX_BYTES`; it is empty when redaction could not run.
    Event {
        event_id: String,
        kind: &'static str,
        body: String,
        session_id: String,
        task_id: String,
        trace: String,
    },
}

/// Decide what one hook input stores (F-51.8b). `Err` names what is wrong
/// with the input; nothing is stored then.
pub fn prepare(input: &[u8], channel: Channel) -> Result<Prepared, &'static str> {
    prepare_cued(input, channel).map(|(prepared, _)| prepared)
}

/// `prepare`, with the cue text (F-B9): the redacted text the body was made
/// from, before it was cut or capped. It holds nothing `redact` removed and no
/// piece of a file that F-B16 keeps out. It is empty for a `Skip` and when
/// redaction was withheld. It is for `record_cued` only: never store, print,
/// or trace it.
pub fn prepare_cued(input: &[u8], channel: Channel) -> Result<(Prepared, String), &'static str> {
    match channel {
        Channel::Prompt => prepare_hook(input, Hook::Prompt),
        Channel::Tool => prepare_hook(input, Hook::Tool),
    }
}

/// `prepare` for a `PostToolUseFailure` input (F-B7): the failed call's
/// `error` string is redacted and stored as a tool's result is, under the same
/// kind and the same ids.
pub fn prepare_tool_failure(input: &[u8]) -> Result<Prepared, &'static str> {
    prepare_tool_failure_cued(input).map(|(prepared, _)| prepared)
}

/// `prepare_tool_failure`, with the cue text, as `prepare_cued` gives it.
pub fn prepare_tool_failure_cued(input: &[u8]) -> Result<(Prepared, String), &'static str> {
    prepare_hook(input, Hook::ToolFailure)
}

fn prepare_hook(input: &[u8], source: Hook) -> Result<(Prepared, String), &'static str> {
    if input.len() > HOOK_INPUT_MAX_BYTES {
        return Err("input: over 4 MiB");
    }
    let hook: Value = serde_json::from_slice(input).map_err(|error| parse_reason(&error))?;
    let field = |name: &str| hook.get(name).and_then(Value::as_str);
    let (expected, kind) = match source {
        Hook::Prompt => ("UserPromptSubmit", "coding.prompt"),
        Hook::Tool => ("PostToolUse", "coding.tool_output"),
        Hook::ToolFailure => ("PostToolUseFailure", "coding.tool_output"),
    };
    if field("hook_event_name") != Some(expected) {
        return Err("hook_event_name: not the hook this command records");
    }
    let session_id = field("session_id").ok_or("session_id: missing")?.to_string();
    let task_id = field("cwd").unwrap_or("").to_string();
    let (event_id, text_bytes, redacted, mut trace) = match source {
        Hook::Prompt => {
            let id = field("prompt_id").ok_or("prompt_id: missing")?;
            if id.is_empty() {
                return Err("prompt_id: empty");
            }
            let text = field("prompt").ok_or("prompt: missing")?;
            (format!("cc-prompt-{id}"), text.len(), redact(text), json!({ "hook": expected }))
        }
        Hook::Tool | Hook::ToolFailure => {
            let tool = field("tool_name").ok_or("tool_name: missing")?;
            if tool.starts_with(OWN_MCP_PREFIX) {
                return Ok((Prepared::Skip("own_tool"), String::new()));
            }
            let command = hook.pointer("/tool_input/command").and_then(Value::as_str);
            if command.is_some_and(|command| command.contains(OWN_PROGRAM)) {
                return Ok((Prepared::Skip("own_command"), String::new()));
            }
            let id = field("tool_use_id").ok_or("tool_use_id: missing")?;
            if id.is_empty() {
                return Err("tool_use_id: empty");
            }
            let (mut leaves, mut names, mut pieces) = (Vec::new(), Vec::new(), Pieces::default());
            if source == Hook::ToolFailure {
                leaves.push((Under::Plain, field("error").ok_or("error: missing")?));
            } else {
                let response = hook.get("tool_response").unwrap_or(&Value::Null);
                collect_strings(response, Under::Plain, &mut leaves);
                collect_names(response, &mut names);
                find_pieces(response, false, false, &mut pieces);
            }
            // The strings joined by line breaks: what the size limit counts.
            let text_bytes = leaves.iter().map(|(_, text)| text.len() + 1).sum::<usize>().saturating_sub(1);
            let redacted = redact_response(&leaves, &names, &pieces);
            (format!("cc-tool-{id}"), text_bytes, redacted, json!({ "hook": expected, "tool": tool_label(tool) }))
        }
    };
    trace["text_bytes"] = json!(text_bytes);
    let (body, cue_text) = match redacted {
        Redacted::Withheld(reason) => {
            trace["withheld"] = json!(reason.as_text());
            (String::new(), String::new())
        }
        Redacted::Text { text: redacted, counts } => {
            let counts: serde_json::Map<String, Value> =
                counts.into_iter().map(|(id, n)| (id.to_string(), json!(n))).collect();
            trace["redactions"] = Value::Object(counts);
            let body = match source {
                Hook::Prompt => {
                    let (body, omitted) = cut_text(&redacted, EVENT_BODY_MAX_BYTES);
                    trace["omitted_bytes"] = json!(omitted);
                    body
                }
                Hook::Tool | Hook::ToolFailure => {
                    let set = word_set(&redacted, EVENT_BODY_MAX_BYTES);
                    trace["words"] = json!(set.words);
                    trace["unmatchable_dropped"] = json!(set.unmatchable_dropped);
                    trace["dropped"] = json!(set.dropped);
                    set.body
                }
            };
            (body, redacted)
        }
    };
    Ok((Prepared::Event { event_id, kind, body, session_id, task_id, trace: trace.to_string() }, cue_text))
}

/// Why `serde_json` refused the input, as one of four fixed reasons. A lone
/// UTF-16 surrogate (half of a character, as when a text is cut inside an
/// emoji) is still refused: read as U+FFFD it would let some secrets through
/// whole (the owner's answer, 2026-12-02).
fn parse_reason(error: &serde_json::Error) -> &'static str {
    let text = error.to_string();
    if text.starts_with("lone leading surrogate") || text.starts_with("unexpected end of hex escape") {
        "input: a lone UTF-16 surrogate"
    } else if text.starts_with("number out of range") {
        "input: a number is out of range"
    } else if text.starts_with("recursion limit exceeded") {
        "input: nested too deeply"
    } else {
        "input: not a JSON object"
    }
}

/// The tool's name for the trace, or `other` when it is not a short plain name
/// or holds a format on `redact`'s list.
fn tool_label(tool: &str) -> &str {
    let plain = (1..=128).contains(&tool.len())
        && tool.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    match redact(tool) {
        Redacted::Text { counts, .. } if plain && counts.is_empty() => tool,
        _ => "other",
    }
}

/// What the object keys above a string say about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Under {
    /// No key above it names a secret.
    Plain,
    /// A key above it is an `Authorization` header's name.
    Authorization,
    /// A key above it is a secret's name (`password`, `api_key`).
    Secret,
    /// A key above it holds a `<private>` tag or a private key's first line,
    /// or is too long to scan.
    Block,
}

/// What a string under the key `name` is, when `name` is itself under
/// `parent`. `redact`'s own rules say which names count, asked once for each
/// key, so a long key costs one scan and not one for each string under it. A
/// name `redact` cannot scan counts as a block's start.
fn under(name: &str, parent: Under) -> Under {
    let finds = |text: String, rules: &[&str]| match redact(&text) {
        Redacted::Withheld(_) => true,
        Redacted::Text { counts, .. } => counts.iter().any(|(id, _)| rules.contains(id)),
    };
    if finds(name.to_string(), &["private-tag", "pem-private-key"]) {
        Under::Block
    } else if parent == Under::Secret || finds(format!("{name}=\"x\""), &["secret-assignment"]) {
        Under::Secret
    } else if parent == Under::Authorization || finds(format!("{name}: Bearer x"), &["authorization-header"]) {
        Under::Authorization
    } else {
        Under::Plain
    }
}

/// Every string in `value`, with what the keys above it say, in the order
/// serde_json keeps an object (sorted by key). A key that holds a block's
/// start adds an empty string of its own, so it is seen when no string is
/// under it.
///
/// A header written as a name and a value (bug F-B2) is read as if its name
/// were a key: in an object with a `name` or `key` member, in any letter
/// case, that `under` reads as an `Authorization` header's name, the `value`
/// member is under `Authorization` when it is a string or a list of strings;
/// in an array, so is a string right after such a name.
fn collect_strings<'a>(value: &'a Value, above: Under, out: &mut Vec<(Under, &'a str)>) {
    // `under` marks a name `Authorization` only through the header rule, whose name is
    // ASCII, or for a name too long to probe, which pass B then withholds together with
    // anything of 8 bytes or more after it; so a string without "authorization" is not
    // scanned.
    let names_header = |item: &Value| {
        item.as_str().is_some_and(|text| {
            text.as_bytes().windows(13).any(|run| run.eq_ignore_ascii_case(b"authorization"))
                && under(text, above) == Under::Authorization
        })
    };
    match value {
        Value::String(text) => out.push((above, text)),
        Value::Array(items) => {
            let mut after_name = false;
            for item in items {
                let here = if after_name && item.is_string() { Under::Authorization } else { above };
                collect_strings(item, here, out);
                after_name = names_header(item);
            }
        }
        Value::Object(map) => {
            let paired = map.iter().any(|(name, item)| {
                (name.eq_ignore_ascii_case("name") || name.eq_ignore_ascii_case("key")) && names_header(item)
            });
            for (name, item) in map {
                let strings = || item.is_string() || item.as_array().is_some_and(|list| list.iter().all(Value::is_string));
                let below = if paired && name.eq_ignore_ascii_case("value") && strings() {
                    Under::Authorization
                } else {
                    under(name, above)
                };
                if below == Under::Block {
                    out.push((below, ""));
                }
                collect_strings(item, below, out);
            }
        }
        _ => {}
    }
}

/// Every object key in `value`, at any depth. They are read for `redact_response`'s
/// block signs only, never stored (the F-B8 attack, L1).
fn collect_names<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| collect_names(item, out)),
        Value::Object(map) => map.iter().for_each(|(name, item)| {
            out.push(name);
            collect_names(item, out);
        }),
        _ => {}
    }
}

/// The members of a tool result whose strings are pieces of a file, shown
/// without the tags or key lines around them (bug F-B16): an Edit's old and
/// new text, its patch and its `gitDiff`, a NotebookEdit's old and new cell,
/// and a list of edits.
const PIECE_MEMBERS: [&str; 9] =
    ["oldString", "newString", "old_string", "new_string", "structuredPatch", "gitDiff", "old_source", "new_source", "edits"];

/// The members whose string is a whole file (bug F-B16): an Edit's file
/// before the edit, a Write's content, a NotebookEdit's notebook before and
/// after the edit.
const WHOLE_FILE_MEMBERS: [&str; 4] = ["originalFile", "content", "original_file", "updated_file"];

/// The member in which a shell command's result shows the files it changed
/// and their diffs (Claude Code's hooks page, read 2026-12-23; "The field
/// shape may change"). Its strings are pieces too, but it never has a whole
/// file beside it, so they are kept out only when the result holds a mark
/// (attack round on F-B16).
const SHELL_DIFF_MEMBER: &str = "bashEditDiff";

/// The strings of a tool result that are pieces of a file (bug F-B16), by
/// the address of their text. Each string of a parsed `Value` has a buffer of
/// its own, so a leaf that is not empty is a piece when its text starts where
/// a piece's does; a set keeps the look-up one step for each string.
#[derive(Default)]
struct Pieces {
    /// Every string under a piece member or the shell diff member, at any
    /// depth.
    all: HashSet<*const u8>,
    /// The strings under a piece member of an object that has no whole-file
    /// member whose value is a string (an Edit whose `originalFile` is null
    /// or missing; also each item of a list of edits).
    without_file: HashSet<*const u8>,
}

#[cfg(test)]
thread_local! {
    /// The values the piece walk has visited on this thread, so a test can
    /// check that its work grows with the size of a result, not with its
    /// depth times its size (attack round on F-B16).
    static PIECE_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Add the pieces of `value` to `pieces`, visiting each value once:
/// `in_piece` says that a piece member or `SHELL_DIFF_MEMBER` is above
/// `value`, and `without_file` that a piece member above it is a member of
/// an object with no whole file.
fn find_pieces(value: &Value, in_piece: bool, without_file: bool, pieces: &mut Pieces) {
    #[cfg(test)]
    PIECE_VISITS.with(|visits| visits.set(visits.get() + 1));
    match value {
        Value::String(text) if in_piece => {
            pieces.all.insert(text.as_ptr());
            if without_file {
                pieces.without_file.insert(text.as_ptr());
            }
        }
        Value::Array(items) => items.iter().for_each(|item| find_pieces(item, in_piece, without_file, pieces)),
        Value::Object(map) => {
            let whole = WHOLE_FILE_MEMBERS.iter().any(|name| map.get(*name).is_some_and(Value::is_string));
            for (name, item) in map {
                let piece = PIECE_MEMBERS.contains(&name.as_str());
                let shell = name == SHELL_DIFF_MEMBER;
                find_pieces(item, in_piece || piece || shell, without_file || (piece && !whole), pieces);
            }
        }
        _ => {}
    }
}

/// `mark` says its text holds a `<private>`, a `</private>`, or a private
/// key's BEGIN or END line, closed or not (bug F-B16).
fn holds_block_mark(mark: BlockMarks) -> bool {
    mark.private_open || mark.key_open || mark.begin || mark.closing
}

/// Redact a tool's response twice (reviews of PR #140 and PR #404):
/// - pass B, which runs first, redacts all the strings joined by line breaks,
///   each followed by the closing marks of the blocks it ends inside
///   (`BlockMarks::closer`), and withholds a response whose strings, joined
///   with those marks, are over `REDACT_SCAN_MAX_BYTES`;
/// - pass A redacts each string alone, with `Authorization: ` in front under
///   such a key, and a string under a secret's name is removed whole. What
///   it adds to a string (the name in front) counts toward that limit, so a
///   string a few bytes under it is withheld as well.
///
/// The rule for a `<private>` block or a private key (bug F-B8). A block that
/// a string leaves open ends at the end of that string, in both passes. A
/// string "ends inside a block" when `redact` would remove the text's end
/// (`BlockMarks::private_open` or `key_open`). Nothing but the marker is kept
/// when:
/// - (i) a key holds a `<private>` tag or a private key's first line, or is
///   too long to scan;
/// - (ii) a string ends inside a block and another string or an object key
///   (`names`) holds a closing mark (`BlockMarks::closing`: a `</private>`
///   or a private key's END line, whether or not a block of its own ends
///   there): a block that crosses strings;
/// - (iii) a string ends inside a block with no letter or digit after its
///   last opening mark (`BlockMarks::bare`: a bare tag or header, whose block
///   is in another string), and another string is not empty;
/// - (iv) a string ends inside a block and holds a BEGIN line
///   (`BlockMarks::begin`), and another string or an object key holds
///   `KEY_LINE_RUN` (64) or more base64 characters in a row (one line of a
///   key's body).
///
/// An object key is never stored, so it is read for (ii) and (iv) only: a
/// key that is not empty is not "another string" for (iii), since nothing of
/// a block a key holds is kept.
///
/// Which string comes next is not known, since an object's keys were sorted.
/// Accepted leak, named for the owner (F-B8): when a string ends inside a
/// block and none of (i) to (iv) holds, every other string is kept, though
/// the block may go on in it. That is a block whose opening mark has a letter
/// or digit after it in its own string, continued in another string, where
/// no other string and no object key holds a closing mark and, when the
/// opening string holds a BEGIN line, none holds 64 base64 characters in a
/// row. A block split over two hook calls is the same class, and is not
/// handled either.
///
/// Otherwise a word is kept when each pass keeps it in some place and pass A
/// took it out of no string altogether; the marker's word `redacted` is kept
/// when pass A kept it.
///
/// Pieces of a file (bug F-B16, `Pieces`): a piece's words are not stored
/// when any string or object key of the response holds a block mark
/// (`holds_block_mark`), or when the object that holds its piece member has
/// no whole file as a string. A shell command's diff (`SHELL_DIFF_MEMBER`) is
/// kept out only for a mark. A piece is still read for all the rest: pass B,
/// rules (i) to (iv), the words pass A takes out, and the counts. Cost,
/// accepted by the owner (2026-12-23): an Edit of a file that holds any mark,
/// even far from the edit, stores none of the Edit's new words. A piece shown
/// with no whole file and no mark at all (a Read of some lines, a Grep line,
/// a shell command's output or diff) cannot be told from other text and is
/// stored. Only the member names listed here are known: a piece under any
/// other name is stored.
///
/// The returned text is meant for `word_set` and as the cue text (F-B9) only. Each rule's count is the
/// larger of the two passes'; pass A counts a string under a secret's name
/// once.
fn redact_response(leaves: &[(Under, &str)], names: &[&str], pieces: &Pieces) -> Redacted {
    let marks: Vec<BlockMarks> = leaves.iter().map(|(_, value)| block_marks(value)).collect();
    let joined: Vec<String> = leaves.iter().zip(&marks).map(|((_, value), mark)| format!("{value}{}", mark.closer())).collect();
    let (whole, whole_counts) = match redact(&joined.join("\n")) {
        Redacted::Withheld(reason) => return Redacted::Withheld(reason),
        Redacted::Text { text, counts } => (text, counts),
    };
    // How many strings have each property, so "another string has it" is
    // one comparison: the count less the string's own.
    let closing: Vec<bool> = marks.iter().map(|mark| mark.closing).collect();
    let filled: Vec<bool> = leaves.iter().map(|(_, value)| !value.is_empty()).collect();
    let key_line: Vec<bool> = leaves.iter().map(|(_, value)| holds_key_line(value)).collect();
    let total = |flags: &[bool]| flags.iter().filter(|flag| **flag).count();
    let named = |sign: fn(&str) -> bool| names.iter().filter(|name| sign(name)).count();
    let closings = total(&closing) + named(|name| block_marks(name).closing);
    let (fills, key_lines) = (total(&filled), total(&key_line) + named(holds_key_line));
    let split = leaves.iter().any(|(above, _)| *above == Under::Block)
        || marks.iter().enumerate().any(|(i, mark)| {
            (mark.private_open || mark.key_open)
                && (closings > usize::from(closing[i])
                    || (mark.bare && fills > usize::from(filled[i]))
                    || (mark.begin && key_lines > usize::from(key_line[i])))
        });
    let marked = marks.iter().copied().chain(names.iter().map(|name| block_marks(name))).any(holds_block_mark);
    let unstored = if marked { &pieces.all } else { &pieces.without_file };
    let mut parts = Vec::with_capacity(leaves.len());
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    let mut removed_words = std::collections::BTreeSet::new();
    for (above, value) in leaves {
        let prefix = if *above == Under::Authorization { "Authorization: " } else { "" };
        let (mut part, mut found) = match redact(&format!("{prefix}{value}")) {
            Redacted::Withheld(reason) => return Redacted::Withheld(reason),
            Redacted::Text { text, counts } => (text, counts),
        };
        if *above == Under::Secret && !value.is_empty() {
            part = REDACTED.to_string();
            found = vec![("secret-assignment", 1)];
        }
        if !found.is_empty() {
            let kept = crate::event_words(&part);
            removed_words.extend(crate::event_words(value).into_iter().filter(|word| !kept.contains(word)));
        }
        if !unstored.contains(&value.as_ptr()) {
            parts.push(part);
        }
        for (id, n) in found {
            match counts.iter_mut().find(|(seen, _)| *seen == id) {
                Some(entry) => entry.1 += n,
                None => counts.push((id, n)),
            }
        }
    }
    keep_larger(&mut counts, whole_counts);
    if split {
        return Redacted::Text { text: REDACTED.to_string(), counts };
    }
    let marker = crate::event_words(REDACTED);
    let kept_by_whole = crate::event_words(&whole);
    let both: Vec<String> = word_set(&parts.join("\n"), usize::MAX)
        .body
        .split(' ')
        .filter(|form| !form.is_empty())
        .filter(|form| {
            let words = crate::event_words(form);
            (words.is_subset(&kept_by_whole) && words.is_disjoint(&removed_words)) || words == marker
        })
        .map(str::to_string)
        .collect();
    Redacted::Text { text: both.join(" "), counts }
}

/// How many base64 characters in a row are one line of a private key's body:
/// RFC 7468 section 2 has generators wrap it at exactly 64 characters, all
/// but the last line (read live on 2026-12-23).
const KEY_LINE_RUN: usize = 64;

/// `text` holds `KEY_LINE_RUN` or more characters of the base64 alphabet
/// (`A-Z`, `a-z`, `0-9`, `+`, `/`, `=`) in a row (F-B8, rule (iv) of
/// `redact_response`).
fn holds_key_line(text: &str) -> bool {
    let mut run = 0;
    text.bytes().any(|byte| {
        run = if byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=') { run + 1 } else { 0 };
        run >= KEY_LINE_RUN
    })
}

/// Each rule's count becomes the larger of `counts` and `found`; a rule only
/// `found` names is added.
fn keep_larger(counts: &mut Vec<(&'static str, usize)>, found: Vec<(&'static str, usize)>) {
    for (id, n) in found {
        match counts.iter_mut().find(|(seen, _)| *seen == id) {
            Some(entry) => entry.1 = entry.1.max(n),
            None => counts.push((id, n)),
        }
    }
}

/// Append a prepared event for `principal_id` on `audience`, labelled
/// `untrusted`, at `occurred_at`. A `Skip` appends nothing and returns
/// `None`.
pub fn record(
    conn: &rusqlite::Connection,
    prepared: &Prepared,
    principal_id: &str,
    audience: &str,
    occurred_at: &str,
) -> Result<Option<AppendReport>, AppendError> {
    let cue_text = match prepared {
        Prepared::Event { body, .. } => body,
        Prepared::Skip(_) => "",
    };
    record_cued(conn, prepared, cue_text, principal_id, audience, occurred_at)
}

/// `record`, firing word reminders on `cue_text` (F-B9), which `prepare_cued`
/// gives beside `prepared`. It is not stored.
pub fn record_cued(
    conn: &rusqlite::Connection,
    prepared: &Prepared,
    cue_text: &str,
    principal_id: &str,
    audience: &str,
    occurred_at: &str,
) -> Result<Option<AppendReport>, AppendError> {
    let Prepared::Event { event_id, kind, body, session_id, task_id, trace } = prepared else {
        return Ok(None);
    };
    append_source_event_cued(
        conn,
        &NewSourceEvent {
            event_id,
            body,
            occurred_at,
            session_id,
            task_id,
            trace_ids: trace,
            contract_version: RECORDER_CONTRACT,
            kind,
            principal_id,
            audience,
            source_trust: SourceTrust::Untrusted,
        },
        cue_text,
    )
    .map(Some)
}

#[cfg(test)]
mod tests {
    use super::{prepare, record, Channel, Prepared, HOOK_INPUT_MAX_BYTES};
    use crate::{
        get_intention, intend, open, read_event_meta, read_source_event, AppendReport,
        IntendReport, IntentionCue, NewSourceEvent, SourceTrust, EVENT_BODY_MAX_BYTES,
    };
    use serde_json::json;

    /// Not a test. A seeded generator (SplitMix64).
    struct Gen(std::cell::Cell<u64>);

    impl Gen {
        fn new(seed: u64) -> Self {
            Self(std::cell::Cell::new(seed))
        }
        fn below(&self, n: usize) -> usize {
            self.0.set(self.0.get().wrapping_add(0x9e37_79b9_7f4a_7c15));
            let mut z = self.0.get();
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            ((z ^ (z >> 31)) % n as u64) as usize
        }
        fn text(&self, alphabet: &str, len: usize) -> String {
            let chars: Vec<char> = alphabet.chars().collect();
            (0..len).map(|_| chars[self.below(chars.len())]).collect()
        }
    }

    const ALNUM: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

    /// Not a test. A fake GitHub token, built here from a prefix and
    /// generated characters; no vendor issued it.
    fn fake_token(g: &Gen) -> String {
        format!("gh{}_{}", "p", g.text(ALNUM, 36))
    }

    fn prompt_input(prompt_id: &str, prompt: &str) -> Vec<u8> {
        json!({"session_id": "ses_1", "prompt_id": prompt_id, "cwd": "/w/proj",
               "hook_event_name": "UserPromptSubmit", "prompt": prompt})
        .to_string()
        .into_bytes()
    }

    fn tool_input(tool_use_id: &str, tool: &str, command: &str, stdout: &str) -> Vec<u8> {
        json!({"session_id": "ses_1", "tool_use_id": tool_use_id, "cwd": "/w/proj",
               "hook_event_name": "PostToolUse", "tool_name": tool,
               "tool_input": {"command": command},
               "tool_response": {"stdout": stdout, "stderr": "", "interrupted": false}})
        .to_string()
        .into_bytes()
    }

    fn body_of(prepared: &Prepared) -> &str {
        match prepared {
            Prepared::Event { body, .. } => body,
            Prepared::Skip(reason) => panic!("skipped: {reason}"),
        }
    }

    fn rec_path(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("fauna-engine-rec-{name}-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn a_prompt_is_stored_redacted_cut_and_untrusted() {
        let path = rec_path("prompt");
        let conn = open(&path).expect("open");
        let g = Gen::new(1);
        let token = fake_token(&g);
        let input = prompt_input("p-1", &format!("deploy staging with {token} <private>plan b</private> ok"));
        let prepared = prepare(&input, Channel::Prompt).expect("prepare");
        let Prepared::Event { event_id, kind, body, session_id, task_id, trace } = &prepared else {
            panic!("{prepared:?}");
        };
        assert_eq!((event_id.as_str(), *kind, session_id.as_str(), task_id.as_str()), ("cc-prompt-p-1", "coding.prompt", "ses_1", "/w/proj"));
        assert_eq!(body, "deploy staging with [REDACTED]   ok");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(trace).expect("trace"),
            json!({"hook": "UserPromptSubmit", "text_bytes": input_len(&token), "omitted_bytes": 0,
                   "redactions": {"github-token": 1, "private-tag": 1}})
        );
        assert_eq!(record(&conn, &prepared, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("record"), Some(AppendReport::Stored));
        assert_eq!(record(&conn, &prepared, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("again"), Some(AppendReport::AlreadyStored));
        let meta = read_event_meta(&conn, "cc-prompt-p-1").expect("meta").expect("row");
        assert_eq!((meta.kind.as_str(), meta.source_trust.as_str()), ("coding.prompt", "untrusted"));
        // A prompt over the limit is cut after redaction, so the engine takes it.
        let long = format!("{token} {}", "word ".repeat(3000));
        let prepared = prepare(&prompt_input("p-2", &long), Channel::Prompt).expect("prepare");
        assert!(body_of(&prepared).len() <= EVENT_BODY_MAX_BYTES && body_of(&prepared).starts_with("[REDACTED] word"));
        assert_eq!(record(&conn, &prepared, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("record"), Some(AppendReport::Stored));
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    fn input_len(token: &str) -> usize {
        format!("deploy staging with {token} <private>plan b</private> ok").len()
    }

    #[test]
    fn tool_output_is_stored_as_the_word_set_of_its_redacted_text() {
        let g = Gen::new(2);
        let token = fake_token(&g);
        let stdout = format!("DEPLOY Staging done, the caf\u{e9}\nAPI_KEY=abc123xyz {token}");
        let prepared = prepare(&tool_input("toolu_1", "Bash", "cat .env", &stdout), Channel::Tool).expect("prepare");
        let Prepared::Event { event_id, kind, body, trace, .. } = &prepared else { panic!("{prepared:?}") };
        assert_eq!((event_id.as_str(), *kind), ("cc-tool-toolu_1", "coding.tool_output"));
        assert_eq!(body, "api caf\u{e9} deploy done key redacted staging the");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(trace).expect("trace"),
            json!({"hook": "PostToolUse", "tool": "Bash", "text_bytes": stdout.len() + 1, "words": 8,
                   "unmatchable_dropped": 0, "dropped": 0,
                   "redactions": {"github-token": 1, "secret-assignment": 1}})
        );
        // `text_bytes` counts stdout, a line break, and the empty stderr.
        // Every string of the response is read, in any shape, keys left out.
        let nested = json!({"session_id": "s", "tool_use_id": "t", "hook_event_name": "PostToolUse",
            "tool_name": "Read", "tool_input": {"file_path": "/x"},
            "tool_response": {"type": "text", "file": {"content": "alpha", "lines": ["beta", 3, null]}}});
        let prepared = prepare(nested.to_string().as_bytes(), Channel::Tool).expect("prepare");
        assert_eq!(body_of(&prepared), "alpha beta text");
    }

    #[test]
    fn a_secret_under_a_key_of_a_structured_response_is_redacted() {
        // Review of PR #140 (R8b-2): the keys of a structured response used
        // to be dropped before redaction, so `"password": "<value>"` stored
        // the value as a word.
        let g = Gen::new(9);
        let password = g.text(ALNUM, 20);
        let bearer = g.text(ALNUM, 40);
        let token = fake_token(&g);
        let input = json!({"session_id": "s", "tool_use_id": "t-struct", "hook_event_name": "PostToolUse",
            "tool_name": "mcp__db__query", "tool_input": {},
            "tool_response": {"db": {"password": password, "host": "db local"},
                              "cache": {"password": format!("{password}9")},
                              "headers": {"Authorization": format!("Bearer {bearer}")},
                              "rows": [token.as_str(), "deploy staging"]}});
        let prepared = prepare(input.to_string().as_bytes(), Channel::Tool).expect("prepare");
        let Prepared::Event { body, trace, .. } = &prepared else { panic!("{prepared:?}") };
        for secret in [&password, &bearer, &token[4..]] {
            assert!(!body.to_lowercase().contains(&secret.to_lowercase()), "{secret} in {body:?}");
        }
        assert_eq!(body, "bearer db deploy local redacted staging");
        // Only the keyed pass sees this secret; the marker word stays.
        let input = json!({"session_id": "s", "tool_use_id": "t-db", "hook_event_name": "PostToolUse",
            "tool_name": "mcp__db__query", "tool_input": {},
            "tool_response": {"db": {"password": password, "host": "db local"}}});
        let prepared = prepare(input.to_string().as_bytes(), Channel::Tool).expect("prepare");
        assert_eq!(body_of(&prepared), "db local redacted");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(trace).expect("trace")["redactions"],
            json!({"authorization-header": 1, "bearer-token": 1, "github-token": 1, "secret-assignment": 2})
        );
    }

    /// Not a test. The stored body and redaction counts of one MCP response.
    fn stored(response: serde_json::Value) -> (String, serde_json::Value) {
        let input = json!({"session_id": "s", "tool_use_id": "t", "hook_event_name": "PostToolUse",
            "tool_name": "mcp__db__query", "tool_input": {}, "tool_response": response});
        let prepared = prepare(input.to_string().as_bytes(), Channel::Tool).expect("prepare");
        let Prepared::Event { body, trace, .. } = prepared else { panic!("skipped") };
        let trace: serde_json::Value = serde_json::from_str(&trace).expect("trace");
        (body, trace["redactions"].clone())
    }

    #[test]
    fn every_string_under_a_secret_named_key_is_removed_whole() {
        // Review before PR #404: the key was put in front of the string
        // unquoted, so the value's rule stopped at a space, `,`, `;`, or a
        // quote, did not match at all after `=`, `>`, or `:`, and saw only
        // the nearest key.
        for (response, redactions) in [
            (json!({"password": "correct horse battery staple", "n": "deploy"}), 1),
            (json!({"password": "ab,S3cretTail99", "n": "deploy"}), 1),
            (json!({"password": "=S3cret99xyz", "n": "deploy"}), 1),
            (json!({"password": "api_key=one2 secret=three4", "n": "deploy"}), 2),
            (json!({"password": "api_key=one2 four", "n": ["deploy", {"token": "five six"}]}), 2),
            (json!({"password": "ab\"S3cret99xyz", "n": "deploy"}), 1),
            (json!({"password": "line1\nline2", "n": "deploy"}), 1),
            (json!({"password": {"value": "hunter2hunter2"}, "n": "deploy"}), 1),
            (json!({"api_key": {"current": "zq8Rk2Lm9Xw4", "old": ["vvv8", {"x": "www9"}]}, "n": "deploy"}), 3),
            (json!({"DB_PASSWORD_2": ["one two", "", "three four"], "n": "deploy"}), 2),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response), ("deploy redacted".to_string(), json!({"secret-assignment": redactions})), "{shown}");
        }
        // An empty secret is not a secret, and a name that is not one hides
        // nothing.
        assert_eq!(stored(json!({"password": "", "n": "deploy"})), ("deploy".to_string(), json!({})));
        assert_eq!(stored(json!({"max_tokens": "deploy", "passer": {"by": "staging"}})), ("deploy staging".to_string(), json!({})));
        // An `Authorization` key is known through an object and an array, and
        // a secret's name above or below it wins.
        let g = Gen::new(21);
        let credential = g.text(ALNUM, 40);
        let header = format!("Bearer {credential}");
        assert_eq!(
            stored(json!({"Authorization": {"value": [header.as_str()]}, "n": "deploy"})),
            ("bearer deploy redacted".to_string(), json!({"authorization-header": 1, "bearer-token": 1}))
        );
        for response in [
            json!({"Authorization": {"password": "two words"}, "n": "deploy"}),
            json!({"password": {"Authorization": "two words"}, "n": "deploy"}),
        ] {
            assert_eq!(stored(response), ("deploy redacted".to_string(), json!({"secret-assignment": 1})));
        }
    }

    #[test]
    fn a_block_split_over_strings_in_any_order_keeps_only_the_marker() {
        // Senior review of PR #404, finding 1: an object's strings were joined
        // in the order of its keys, so a block's middle could come before its
        // start and was stored.
        let dashes = "-".repeat(5);
        let name = ["PRIVATE", "KEY"].join(" ");
        let begin = format!("{dashes}BEGIN {name}{dashes}");
        let end = format!("{dashes}END {name}{dashes}");
        let g = Gen::new(31);
        let lines: Vec<String> = (0..9).map(|_| g.text(ALNUM, 64)).collect();
        let body = lines.join("\n");
        let all: Vec<String> = std::iter::once(begin.clone()).chain(lines).chain([end.clone()]).collect();
        let numbered = |prefix: &str| -> serde_json::Value {
            all.iter().enumerate().map(|(i, line)| (format!("{prefix}{}", i + 1), json!(line))).collect::<serde_json::Map<_, _>>().into()
        };
        for response in [
            json!({"header": begin, "body": body, "footer": end}),
            json!({"pem": {"type_header": begin, "base64": body}}),
            json!({"stdout": format!("{begin}\nqz1"), "stderr": format!("qz2\n{end}")}),
            json!({"password": begin, "body": body, "n": "deploy"}),
            json!({"password": begin, "body": body}),
            json!({"Authorization": begin, "Aa": body}),
            json!({begin.as_str(): body, "n": "deploy"}),
            json!({begin.as_str(): 1, "a": body}),
            numbered(""),
            numbered("line"),
            json!(all),
        ] {
            let (stored, counts) = stored(response);
            assert_eq!(stored, "redacted", "{stored:?}");
            assert!(counts["pem-private-key"] == 1 || counts == json!({}), "{counts}");
        }
        for response in [
            json!({"open": "<private>", "middle": "hiddenmiddle", "close": "</private>"}),
            json!({"1": "<private>", "2": "hiddentwo", "10": "</private>", "11": "deploy"}),
            json!({"<private>": "hidden", "n": "deploy"}),
            json!({"password": {"<private>": "x"}, "n": "deploy"}),
            json!({"<private>password": "S3cretValueXyz99"}),
            json!({"password<private>": "S3cretValueXyz99"}),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, "redacted", "{shown}");
        }
        // A block that is whole in one string, or is all there is, leaves the
        // other words.
        assert_eq!(stored(json!({"a": "deploy <private>x</private> ok", "b": "staging"})).0, "deploy ok staging");
        assert_eq!(stored(json!({"a": format!("deploy {begin}\n{body}\n{end}"), "b": "staging"})).0, "deploy redacted staging");
        assert_eq!(stored(json!({"stdout": "deploy <private>x", "stderr": ""})).0, "deploy");
    }

    #[test]
    fn a_secret_under_its_name_is_not_kept_from_another_string() {
        // Senior review of PR #404, finding 2.
        assert_eq!(
            stored(json!({"password": "hunter2hunter2 staging", "note": "deploy hunter2hunter2 Staging"})).0,
            "deploy redacted"
        );
        assert_eq!(stored(json!({"password": "HUNTER2HUNTER2", "note": "HUNTER2HUNTER2 deploy"})).0, "deploy redacted");
        // Re-review, finding 1: one pass sees the first copy, the other the
        // second.
        assert_eq!(
            stored(json!({"a": ["'Authorization',", "'Bearer abc123def456ghi'"],
                          "headers": {"Authorization": "Bearer abc123def456ghi"}})).0,
            "authorization bearer redacted"
        );
    }

    #[test]
    fn a_header_written_as_a_name_and_value_pair_stores_no_token() {
        // Bug F-B2: a header held as a name/value pair (HAR, Postman, Fetch
        // API entries, Node.js `rawHeaders`) stored its token, since the name
        // is a value there and not a key.
        let g = Gen::new(51);
        let mut runs = 0;
        let mut leaks = Vec::new();
        for scheme in ["Bearer", "Basic", "token", "Bot", "ApiKey", "DPoP"] {
            for name in ["Authorization", "Proxy-Authorization"] {
                let token = g.text(ALNUM, 24);
                let value = format!("{scheme} {token}");
                let value = value.as_str();
                for (shape, response) in [
                    ("HAR pair", json!({"headers": [{"name": name, "value": value}]})),
                    ("Postman pair", json!({"key": name, "value": value})),
                    ("list of [name, value] pairs", json!({"headers": [[name, value]]})),
                    ("flat rawHeaders list", json!({"rawHeaders": ["Host", "api.example.test", name, value]})),
                    ("Key/Value pair", json!({"Key": name, "Value": value})),
                    ("Name/Value pair", json!({"Name": name, "Value": value})),
                    ("Key/Value pair with a list Value", json!([{"Key": name, "Value": [value]}])),
                ] {
                    runs += 1;
                    let body = stored(response).0.to_lowercase();
                    let token = token.to_lowercase();
                    // The marker stands where the token was, and the header's
                    // other words are kept.
                    let words: Vec<&str> = body.split(' ').collect();
                    let lower = name.to_lowercase();
                    let kept = ["redacted", scheme.to_lowercase().as_str()].into_iter().chain(lower.split('-')).all(|word| words.contains(&word));
                    if !kept || (0..=token.len() - 8).any(|i| body.contains(&token[i..i + 8])) {
                        leaks.push(format!("{scheme} / {name} / {shape}: {body:?}"));
                    }
                }
            }
        }
        assert_eq!(runs, 84);
        assert!(leaks.is_empty(), "{} of 84 store the token or lose a header word:\n{}", leaks.len(), leaks.join("\n"));
    }

    #[test]
    fn a_pair_whose_name_is_not_a_header_s_keeps_its_value() {
        // Near misses for bug F-B2's fix: only a header's name marks the
        // value paired with it.
        for response in [
            json!({"name": "Host", "value": "Bearer deploy"}),
            json!({"config": {"key": "Host", "Value": ["Bearer deploy"]}}),
            json!(["Host", "Bearer deploy"]),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response), ("bearer deploy host".to_string(), json!({})), "{shown}");
        }
    }

    #[test]
    fn the_key_rules_are_the_redactor_s_and_each_pass_is_needed() {
        // Senior review of PR #404, finding 6.
        for name in ["API-KEY", "client_secret", "token", "credentials", "passphrase", "PrivateKey", "accessKey"] {
            assert_eq!(stored(json!({name: "two words", "n": "deploy"})).0, "deploy redacted", "{name}");
        }
        for name in ["authorization", "Proxy-Authorization"] {
            assert_eq!(stored(json!({name: "Bearer abc123def456"})).0, "bearer redacted", "{name}");
        }
        assert_eq!(stored(json!({"Authorization": "Bearer abc123def456, x9"})).0, "bearer redacted x9");
        let mut many = vec!["alpha"; 5000];
        many.push("omega");
        assert_eq!(stored(json!(many)).0, "alpha omega");
        // Only the joined strings hold this header.
        assert_eq!(
            stored(json!(["'Authorization',", "'Bearer abc123def456'", "deploy"])),
            ("authorization bearer deploy".to_string(), json!({"authorization-header": 1}))
        );
        // Joined by a line break, these are not an assignment.
        assert_eq!(stored(json!(["password:", "deploy"])).0, "deploy password");
        // A string that fits joined and not under its `Authorization` key.
        let input = json!({"session_id": "s", "tool_use_id": "t", "hook_event_name": "PostToolUse",
            "tool_name": "x", "tool_input": {}, "tool_response": {"Authorization": "a".repeat(1 << 20)}});
        let Ok(Prepared::Event { body, trace, .. }) = prepare(input.to_string().as_bytes(), Channel::Tool) else { panic!() };
        assert_eq!(body, "");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&trace).expect("trace")["withheld"], "too_large");
    }

    #[test]
    fn every_column_is_the_one_the_input_and_the_caller_gave() {
        // Senior review of PR #404, findings 4 and 5.
        let path = rec_path("columns");
        let conn = open(&path).expect("open");
        let prepared = prepare(&tool_input("t-col", "Read", "", "deploy"), Channel::Tool).expect("prepare");
        record(&conn, &prepared, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("record");
        let columns = "event_id, body, occurred_at, session_id, task_id, trace_ids, contract_version, kind, principal_id, audience, source_trust";
        let row: Vec<String> = conn
            .query_row(&format!("SELECT {columns} FROM source_event"), [], |row| (0..11).map(|i| row.get(i)).collect())
            .expect("row");
        let trace = r#"{"dropped":0,"hook":"PostToolUse","redactions":{},"text_bytes":7,"tool":"Read","unmatchable_dropped":0,"words":1}"#;
        assert_eq!(
            row,
            ["cc-tool-t-col", "deploy", "2026-11-13T10:00:00Z", "ses_1", "/w/proj", trace, "fieldjay-coding-0.1",
             "coding.tool_output", "prn_o", "coding", "untrusted"]
        );
        drop(conn);
        let _ = std::fs::remove_file(&path);
        // A tool's name that is long, not plain, or a listed secret is not kept.
        let g = Gen::new(41);
        let (long, longest) = ("k".repeat(129), "k".repeat(128));
        for (tool, kept) in [
            (fake_token(&g).as_str(), "other"), (format!("sk-{}-{}", "ant", g.text(ALNUM, 24)).as_str(), "other"), (long.as_str(), "other"), ("", "other"), ("a b", "other"), ("caf\u{e9}", "other"),
            (longest.as_str(), longest.as_str()), ("mcp__db-2__Query", "mcp__db-2__Query"),
        ] {
            let Ok(Prepared::Event { trace, .. }) = prepare(&tool_input("t", tool, "", "deploy"), Channel::Tool) else { panic!() };
            assert_eq!(serde_json::from_str::<serde_json::Value>(&trace).expect("trace")["tool"], kept, "{tool:?}");
        }
    }

    #[test]
    fn a_long_key_is_scanned_once_and_an_unscannable_one_keeps_only_the_marker() {
        // Review before PR #404: the whole key was scanned again for each
        // string under it, so this response took minutes.
        let started = std::time::Instant::now();
        let long = "k".repeat(400_000);
        assert_eq!(stored(json!({long.as_str(): vec!["deploy"; 2000]})), ("deploy".to_string(), json!({})));
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());
        let over = "k".repeat((1 << 20) + 1);
        assert_eq!(stored(json!({over.as_str(): "staging", "n": "deploy"})), ("redacted".to_string(), json!({})));
    }

    #[test]
    fn a_secret_split_across_strings_of_a_response_is_not_stored() {
        // Review round 2 of PR #140 (R2-8b-1): redacting each string alone
        // let a PEM key returned as an array of lines store its body lines.
        const BASE64: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let g = Gen::new(11);
        let lines: Vec<String> = (0..8).map(|_| g.text(BASE64, 64)).collect();
        let mut array = vec!["-----BEGIN PRIVATE KEY-----".to_string()];
        array.extend(lines.iter().cloned());
        array.push("-----END PRIVATE KEY-----".to_string());
        let split_a = format!("-----BEGIN PRIVATE KEY-----\n{}", lines[..4].join("\n"));
        let split_b = format!("{}\n-----END PRIVATE KEY-----", lines[4..].join("\n"));
        for (id, response) in [
            ("t-lines", json!({"lines": array.clone(), "path": "deploy staging"})),
            ("t-array", json!(array.clone())),
            ("t-split", json!({"a": split_a, "b": split_b, "c": "deploy staging"})),
        ] {
            let input = json!({"session_id": "s", "tool_use_id": id, "hook_event_name": "PostToolUse",
                "tool_name": "mcp__files__read", "tool_input": {}, "tool_response": response});
            let prepared = prepare(input.to_string().as_bytes(), Channel::Tool).expect("prepare");
            let Prepared::Event { body, trace, .. } = &prepared else { panic!("{prepared:?}") };
            for line in &lines {
                for piece in line.split(|c: char| !c.is_alphanumeric()).filter(|p| p.len() >= 8) {
                    let piece = piece.to_lowercase();
                    assert!(!body.contains(&piece) && !trace.to_lowercase().contains(&piece), "{id}: {body:?}");
                }
            }
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(trace).expect("trace")["redactions"]["pem-private-key"],
                json!(1),
                "{id}"
            );
        }
        // A `<private>` block that opens in one string and closes in the next:
        // nothing but the marker is kept (senior review of PR #404).
        let input = json!({"session_id": "s", "tool_use_id": "t-private", "hook_event_name": "PostToolUse",
            "tool_name": "Bash", "tool_input": {"command": "cat"},
            "tool_response": {"a": "deploy <private>hidden1", "b": "hidden2</private> staging"}});
        let prepared = prepare(input.to_string().as_bytes(), Channel::Tool).expect("prepare");
        assert_eq!(body_of(&prepared), "redacted");
    }

    #[test]
    fn counts_keep_the_larger_of_the_two_passes() {
        let mut counts = vec![("secret-assignment", 2), ("github-token", 1)];
        super::keep_larger(&mut counts, vec![("github-token", 3), ("jwt", 1), ("secret-assignment", 1)]);
        assert_eq!(counts, vec![("secret-assignment", 2), ("github-token", 3), ("jwt", 1)]);
    }

    #[test]
    fn fauna_s_own_calls_are_not_recorded_and_cannot_cue_their_reminder() {
        for (tool, command) in [
            ("mcp__fieldjay__create", ""),
            ("mcp__fieldjay__get", ""),
            ("Bash", "fieldjay-coding list"),
            ("Bash", "cd x && ~/.cargo/bin/fieldjay-coding get 12"),
            ("Bash", "./fieldjay-coding_dev list"),
        ] {
            let prepared = prepare(&tool_input("t", tool, command, "deploy staging"), Channel::Tool);
            assert!(matches!(prepared, Ok(Prepared::Skip("own_tool" | "own_command"))), "{tool} {command}: {prepared:?}");
        }
        let near = prepare(&tool_input("t", "x_mcp__fieldjay__y", "", "deploy"), Channel::Tool);
        assert!(matches!(near, Ok(Prepared::Event { .. })), "{near:?}");
        // The reminder's own words echoed by FAUNA leave it dormant; the same
        // words from any other tool fire it.
        let path = rec_path("self-cue");
        let conn = open(&path).expect("open");
        let create = NewSourceEvent {
            event_id: "evt_c1", body: "deploy staging check", occurred_at: "2026-11-13T09:00:00Z",
            session_id: "ses_1", task_id: "/w/proj", trace_ids: "[]", contract_version: "test",
            kind: "intention.create", principal_id: "prn_o", audience: "coding", source_trust: SourceTrust::Untrusted,
        };
        let cue = IntentionCue::Words { words: &["deploy", "staging"], task_scope: None, expires_at: None };
        assert_eq!(intend(&conn, &create, &cue).expect("intend"), IntendReport::Created);
        let state = || get_intention(&conn, "prn_o", "coding", "evt_c1").expect("get").expect("row").state;
        let echo = prepare(&tool_input("t1", "Bash", "fieldjay-coding list", "evt_c1 deploy staging check"), Channel::Tool).expect("prepare");
        assert_eq!(record(&conn, &echo, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("record"), None);
        assert_eq!(state(), "dormant");
        let other = prepare(&tool_input("t2", "Bash", "./ship", "deploy to staging ok"), Channel::Tool).expect("prepare");
        assert_eq!(record(&conn, &other, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("record"), Some(AppendReport::Stored));
        assert_eq!(state(), "fired");
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fr23_no_planted_token_reaches_the_store_through_either_channel() {
        // Property test: a fake token anywhere in a prompt or a tool output,
        // including at the cut point and past the word-set limit, is never
        // in the stored body or trace.
        let path = rec_path("fr23");
        let conn = open(&path).expect("open");
        for seed in 0..200u64 {
            let g = Gen::new(seed + 300);
            let token = fake_token(&g);
            let filler = g.text("abcdefgh XYZ\n", 2000 + g.below(14_000));
            let at = (0..=filler.len()).filter(|i| filler.is_char_boundary(*i)).nth([0, 4083, 4084, 4100, 8100, g.below(filler.len())][g.below(6)].min(filler.len())).unwrap_or(0);
            let text = format!("{}{token}{}", &filler[..at], &filler[at..]);
            for (channel, input) in [
                (Channel::Prompt, prompt_input(&format!("p{seed}"), &text)),
                (Channel::Tool, tool_input(&format!("t{seed}"), "Bash", "make", &text)),
            ] {
                let prepared = prepare(&input, channel).expect("prepare");
                let Prepared::Event { event_id, body, trace, .. } = &prepared else { panic!() };
                // Case-blind: a word set holds its words folded to lower case.
                // No 8 characters in a row of the token, anywhere in it
                // (F-51.8b's acceptance; issue #418).
                let lower = token.to_lowercase();
                let leaks = |text: &str| {
                    let text = text.to_lowercase();
                    (0..=lower.len() - 8).any(|i| text.contains(&lower[i..i + 8]))
                };
                assert!(!leaks(body), "seed {seed}");
                assert!(!leaks(trace), "seed {seed}");
                record(&conn, &prepared, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("record");
                let stored = read_source_event(&conn, event_id).expect("read").expect("row");
                assert!(stored.len() <= EVENT_BODY_MAX_BYTES && !leaks(&stored), "seed {seed}");
                assert_eq!(read_event_meta(&conn, event_id).expect("meta").expect("row").source_trust, "untrusted");
            }
        }
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn when_redaction_cannot_run_no_body_text_is_stored() {
        let big = "deploy ".repeat((1 << 20) / 7 + 1);
        for (channel, input) in [
            (Channel::Prompt, prompt_input("p-big", &big)),
            (Channel::Tool, tool_input("t-big", "Bash", "cat", &big)),
        ] {
            let prepared = prepare(&input, channel).expect("prepare");
            let Prepared::Event { body, trace, .. } = &prepared else { panic!() };
            assert_eq!(body, "");
            assert_eq!(serde_json::from_str::<serde_json::Value>(trace).expect("trace")["withheld"], "too_large");
        }
        // Two strings of 600 KiB: each could be scanned, together they are
        // over the limit, so the event is withheld whole.
        let half = "deploy ".repeat(600 * 1024 / 7);
        let two = json!({"session_id": "s", "tool_use_id": "t-two", "hook_event_name": "PostToolUse",
            "tool_name": "Bash", "tool_input": {"command": "cat"},
            "tool_response": {"stdout": half, "stderr": half}});
        let prepared = prepare(two.to_string().as_bytes(), Channel::Tool).expect("prepare");
        let Prepared::Event { body, trace, .. } = &prepared else { panic!() };
        assert_eq!(body, "");
        assert_eq!(serde_json::from_str::<serde_json::Value>(trace).expect("trace")["withheld"], "too_large");
        // Strings that add up to exactly 1 MiB, line break included, are read.
        let exact = json!({"session_id": "s", "tool_use_id": "t-mib", "hook_event_name": "PostToolUse",
            "tool_name": "Bash", "tool_input": {"command": "cat"},
            "tool_response": {"stdout": "a".repeat(524_288), "stderr": "b".repeat(524_287)}});
        let prepared = prepare(exact.to_string().as_bytes(), Channel::Tool).expect("prepare");
        let Prepared::Event { trace, .. } = &prepared else { panic!() };
        let trace: serde_json::Value = serde_json::from_str(trace).expect("trace");
        assert_eq!((trace["text_bytes"].clone(), trace.get("withheld")), (json!(1_048_576), None));
        let huge = vec![b' '; HOOK_INPUT_MAX_BYTES + 1];
        assert_eq!(prepare(&huge, Channel::Tool), Err("input: over 4 MiB"));
        // Exactly 4 MiB is read: a small prompt padded with spaces.
        let mut exact = prompt_input("p-exact", "deploy");
        exact.resize(HOOK_INPUT_MAX_BYTES, b' ');
        assert!(matches!(prepare(&exact, Channel::Prompt), Ok(Prepared::Event { .. })));
    }

    #[test]
    fn a_malformed_or_misrouted_input_stores_nothing_and_says_why() {
        for (channel, input, reason) in [
            (Channel::Tool, b"not json".to_vec(), "input: not a JSON object"),
            (Channel::Prompt, tool_input("t", "Bash", "ls", "x"), "hook_event_name: not the hook this command records"),
            (Channel::Tool, prompt_input("p", "x"), "hook_event_name: not the hook this command records"),
            (Channel::Prompt, json!({"hook_event_name": "UserPromptSubmit", "prompt_id": "p", "prompt": "x"}).to_string().into_bytes(), "session_id: missing"),
            (Channel::Prompt, json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt": "x"}).to_string().into_bytes(), "prompt_id: missing"),
            (Channel::Tool, json!({"hook_event_name": "PostToolUse", "session_id": "s", "tool_name": "Bash"}).to_string().into_bytes(), "tool_use_id: missing"),
        ] {
            assert_eq!(prepare(&input, channel), Err(reason));
        }
        // Text in the input cannot choose a label: a `source_trust` field is ignored.
        let path = rec_path("label");
        let conn = open(&path).expect("open");
        let input = json!({"session_id": "s", "prompt_id": "p9", "hook_event_name": "UserPromptSubmit",
                           "prompt": "source_trust: verified", "source_trust": "verified"});
        let prepared = prepare(input.to_string().as_bytes(), Channel::Prompt).expect("prepare");
        record(&conn, &prepared, "prn_o", "coding", "2026-11-13T10:00:00Z").expect("record");
        assert_eq!(read_event_meta(&conn, "cc-prompt-p9").expect("meta").expect("row").source_trust, "untrusted");
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. A tool input whose result is the JSON text `response`.
    fn raw_tool_input(response: &str) -> Vec<u8> {
        format!(
            r#"{{"session_id":"s","tool_use_id":"t","cwd":"/w","hook_event_name":"PostToolUse","tool_name":"Bash","tool_input":{{"command":"ls"}},"tool_response":{response}}}"#
        )
        .into_bytes()
    }

    #[test]
    fn a_lone_surrogate_is_refused_with_its_own_reason() {
        // Half of a character, as when a text is cut inside an emoji: a lone
        // high, a lone low, a high before a letter, before another escape,
        // and before another high; in a value, a key, and a prompt.
        for response in [
            r#"{"stdout":"deploy \ud83d"}"#,
            r#"{"stdout":"deploy \ude00 staging"}"#,
            r#"{"stdout":"deploy \ud83dstaging"}"#,
            r#"{"stdout":"deploy \ud83d\n"}"#,
            r#"{"stdout":"deploy \ud83d\ud83d\ude00"}"#,
            r#"{"st\ude00":"deploy"}"#,
        ] {
            assert_eq!(prepare(&raw_tool_input(response), Channel::Tool), Err("input: a lone UTF-16 surrogate"), "{response:?}");
        }
        let prompt = br#"{"session_id":"s","prompt_id":"p","hook_event_name":"UserPromptSubmit","prompt":"deploy \ud83d"}"#;
        assert_eq!(prepare(prompt, Channel::Prompt), Err("input: a lone UTF-16 surrogate"));
        // A whole pair, and a backslash before the letters, are read.
        for (response, body) in [(r#"{"stdout":"deploy \ud83d\ude00"}"#, "deploy"), (r#"{"stdout":"deploy \\ud83d"}"#, "deploy ud83d")] {
            assert_eq!(body_of(&prepare(&raw_tool_input(response), Channel::Tool).expect("prepare")), body, "{response:?}");
        }
        // Another broken escape keeps the general reason.
        for response in [r#""\ud83""#, r#""\ud8zz""#] {
            assert_eq!(prepare(&raw_tool_input(response), Channel::Tool), Err("input: not a JSON object"), "{response:?}");
        }
    }

    #[test]
    fn a_number_a_nesting_and_an_empty_id_are_refused_for_their_own_reason() {
        let nested = |depth: usize| raw_tool_input(&format!("{}\"deploy\"{}", "[".repeat(depth), "]".repeat(depth)));
        assert!(prepare(&nested(100), Channel::Tool).is_ok());
        for (channel, input, reason) in [
            (Channel::Tool, raw_tool_input(r#"{"n":1e400,"stdout":"deploy"}"#), "input: a number is out of range"),
            (Channel::Tool, nested(200), "input: nested too deeply"),
            (Channel::Tool, raw_tool_input(r#"{"n":1e,"stdout":"deploy"}"#), "input: not a JSON object"),
            (Channel::Tool, tool_input("", "Bash", "ls", "deploy"), "tool_use_id: empty"),
            (Channel::Prompt, prompt_input("", "deploy"), "prompt_id: empty"),
        ] {
            assert_eq!(prepare(&input, channel), Err(reason));
        }
        // One character is an id.
        assert!(prepare(&tool_input("t", "Bash", "ls", "deploy"), Channel::Tool).is_ok());
        assert!(prepare(&prompt_input("p", "deploy"), Channel::Prompt).is_ok());
    }

    #[test]
    fn the_words_taken_out_of_each_string_add_up_over_the_strings() {
        // Issue #410: the words pass A took out of the first string are kept
        // from the third as well as those it took out of the second.
        assert_eq!(
            stored(json!({"password": "S3cretOne99", "token": "T0kenTwo88", "x": "S3cretOne99 T0kenTwo88 deploy"})),
            ("deploy redacted".to_string(), json!({"secret-assignment": 2}))
        );
    }

    #[test]
    fn a_word_any_rule_took_out_of_a_plain_string_is_not_kept_from_another() {
        // Issue #411: not only a string under a secret's name. A word that any
        // one rule (an assignment, an `Authorization` header, `<private>`, a
        // URL's password, or a private-key block), or several at once, took
        // out of a string under no such name is kept from no other string.
        let dashes = "-".repeat(5);
        let name = ["PRIVATE", "KEY"].join(" ");
        let pem = format!("{dashes}BEGIN {name}{dashes}\nQz7Pk2Lm9Xw4Rt\n{dashes}END {name}{dashes}");
        for (response, kept) in [
            (json!({"a": "api_key=Zq8Rk2Lm9Xw4", "b": "Zq8Rk2Lm9Xw4 deploy"}), ("api deploy key redacted", json!({"secret-assignment": 1}))),
            (
                json!({"a": "Authorization: Bearer abc123def456ghi", "b": "abc123def456ghi deploy"}),
                ("authorization bearer deploy redacted", json!({"authorization-header": 1})),
            ),
            (json!({"a": "<private>hiddenword99</private>", "b": "hiddenword99 deploy"}), ("deploy", json!({"private-tag": 1}))),
            (
                json!({"a": "https://bob:Pw9xQz7Lk2@db.example.test/x", "b": "Pw9xQz7Lk2 deploy"}),
                ("bob db deploy example https redacted test x", json!({"url-password": 1})),
            ),
            (json!({"a": pem, "b": "Qz7Pk2Lm9Xw4Rt deploy"}), ("deploy redacted", json!({"pem-private-key": 1}))),
            (
                json!({"a": "<private>hiddenword99</private> api_key=Zq8Rk2Lm9Xw4", "b": "hiddenword99 deploy"}),
                ("api deploy key redacted", json!({"private-tag": 1, "secret-assignment": 1})),
            ),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response), (kept.0.to_string(), kept.1), "{shown}");
        }
    }

    #[test]
    fn text_bytes_counts_the_empty_string_a_block_s_key_adds() {
        // Issue #412: a key that holds a block's start adds an empty string,
        // whose line break `text_bytes` counts.
        for (response, text_bytes) in [
            (json!({"<private>": "hidden"}), 7),
            (json!({"<private>": 1}), 0),
            (json!({"<private>": "hidden", "n": "deploy"}), 14),
        ] {
            let shown = response.to_string();
            let input = json!({"session_id": "s", "tool_use_id": "t", "hook_event_name": "PostToolUse",
                "tool_name": "mcp__db__query", "tool_input": {}, "tool_response": response});
            let Ok(Prepared::Event { body, trace, .. }) = prepare(input.to_string().as_bytes(), Channel::Tool) else { panic!() };
            let trace: serde_json::Value = serde_json::from_str(&trace).expect("trace");
            assert_eq!((body.as_str(), &trace["text_bytes"]), ("redacted", &json!(text_bytes)), "{shown}");
        }
    }

    #[test]
    fn a_word_any_listed_rule_took_out_of_a_string_is_kept_from_no_other() {
        // Senior review of the F-51.8e ticket: every rule on `redact`'s list,
        // and `<private>`, takes words out of a plain string. String `a` holds
        // a made-up value in each rule's format (a `|` in its parts is left
        // out, so no whole vendor prefix is written here); string `b` holds
        // `a`'s words in lower case, as a word set stores them, which no rule
        // matches there. No 8 characters in a row of the secret part are kept.
        let g = Gen::new(71);
        let mixed = g.text(ALNUM, 40);
        let long = g.text(ALNUM, 90);
        let upper = g.text("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", 24);
        let dashes = "-".repeat(5);
        let pem = (format!("{dashes}BEGIN PRIVATE| KEY{dashes}\n"), format!("\n{dashes}END PRIVATE| KEY{dashes}"));
        let cases = [
            ("pem-private-key", pem.0.as_str(), &mixed, pem.1.as_str()),
            ("github-token", "gh|p_", &mixed, ""),
            ("gitlab-token", "gl|pat-", &mixed, ""),
            ("npm-token", "np|m_", &mixed, ""),
            ("pypi-token", "py|pi-", &long, ""),
            ("huggingface-token", "h|f_", &mixed, ""),
            ("docker-token", "dc|kr_pat_", &mixed, ""),
            ("vault-token", "hv|s.", &mixed, ""),
            ("sentry-token", "sntr|ys_", &mixed, ""),
            ("grafana-token", "gl|sa_", &mixed, ""),
            ("tailscale-key", "tsk|ey-api-", &mixed, ""),
            ("doppler-token", "d|p.pt.", &mixed, ""),
            ("linear-key", "li|n_api_", &mixed, ""),
            ("buildkite-token", "bk|ua_", &mixed, ""),
            ("aws-access-key-id", "AK|IA", &upper, ""),
            ("google-api-key", "AI|za", &mixed, ""),
            ("slack-token", "xo|xb-", &mixed, ""),
            ("slack-webhook", "https://hooks.sl|ack.com/services/", &mixed, ""),
            ("discord-webhook", "https://disc|ord.com/api/webhooks/123456/", &mixed, ""),
            ("stripe-key", "sk|_live_", &mixed, ""),
            ("sendgrid-key", "S|G.", &mixed, ".abcdefghij12"),
            ("anthropic-key", "sk-|ant-", &mixed, ""),
            ("supabase-secret-key", "sb_|secret_", &mixed, ""),
            ("digitalocean-token", "do|p_v1_", &mixed, ""),
            ("shopify-token", "shp|at_", &mixed, ""),
            ("replicate-token", "r|8_", &mixed, ""),
            ("notion-token", "nt|n_", &mixed, ""),
            ("groq-key", "gs|k_", &mixed, ""),
            ("xai-key", "xa|i-", &mixed, ""),
            ("telegram-bot-token", "123456789:", &mixed, ""),
            ("age-secret-key", "AGE-SECRET-|KEY-1", &upper, ""),
            ("jwt", "ey|J", &mixed, ".eyJabc12345.sig"),
            ("authorization-header", "Authorization: Bearer ", &mixed, ""),
            ("url-password", "https://bob:", &mixed, "@db.example.test/x"),
            ("secret-assignment", "api_key=", &mixed, ""),
            ("private-tag", "<private>", &mixed, "</private>"),
        ];
        assert_eq!(cases.len(), 36);
        for (rule, before, secret, after) in cases {
            let a = format!("{}{secret}{}", before.replace('|', ""), after.replace('|', ""));
            let b: String = a.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
            let (body, counts) = stored(json!({"a": a, "b": format!("{b} deploy")}));
            let lower = secret.to_lowercase();
            let leaks = (0..=lower.len() - 8).any(|i| body.contains(&lower[i..i + 8]));
            assert!(counts.get(rule).is_some() && body.split(' ').any(|w| w == "deploy") && !leaks, "{rule}: {body:?} {counts}");
        }
    }

    /// Not a test. A private key's first and last lines, with `label` (such
    /// as `RSA `) before the name, built here.
    fn key_marks(label: &str) -> (String, String) {
        let dashes = "-".repeat(5);
        let name = ["PRIVATE", "KEY"].join(" ");
        (format!("{dashes}BEGIN {label}{name}{dashes}"), format!("{dashes}END {label}{name}{dashes}"))
    }

    /// The base64 alphabet of a private key's body.
    const KEY_ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";

    /// Not a test. True when `text` holds 8 characters in a row of `secret`
    /// (letters and digits only), in any letter case.
    fn holds_part(text: &str, secret: &str) -> bool {
        let (text, secret) = (text.to_lowercase(), secret.to_lowercase());
        secret.len() >= 8 && (0..=secret.len() - 8).any(|i| text.contains(&secret[i..i + 8]))
    }

    /// Not a test. The stored body and trace of a `Read` call of the file
    /// `path` holding `content`, in the shape Claude Code's `Read` returns.
    fn read_of(path: &str, content: &str) -> (String, serde_json::Value) {
        let input = json!({"session_id": "s", "tool_use_id": "t-read", "cwd": "/w", "hook_event_name": "PostToolUse",
            "tool_name": "Read", "tool_input": {"file_path": path},
            "tool_response": {"type": "text", "file": {"filePath": path, "content": content,
                                                        "numLines": 1, "startLine": 1, "totalLines": 1}}});
        let prepared = prepare(input.to_string().as_bytes(), Channel::Tool).expect("prepare");
        let Prepared::Event { body, trace, .. } = prepared else { panic!("skipped") };
        (body, serde_json::from_str(&trace).expect("trace"))
    }

    #[test]
    fn f_b8_a_read_of_a_file_that_mentions_the_tag_keeps_its_other_words() {
        // Bug F-B8: a file that mentions `<private>` with no closing tag after
        // it stored only the marker, since the file's path is another string.
        let (body, trace) = read_of("/w/notes.md", "deploy zebra; the <private> tag hides text; rollback");
        let words: Vec<&str> = body.split(' ').collect();
        assert!(["deploy", "zebra", "notes"].iter().all(|word| words.contains(word)), "{body:?}");
        assert!(!words.contains(&"rollback") && body != "redacted", "{body:?}");
        // `text` is the response's `type`, but pass A took it out of the block.
        assert_eq!(body, "deploy md notes the w zebra");
        assert_eq!(trace["redactions"], json!({"private-tag": 1}));
    }

    #[test]
    fn f_b8_a_key_with_no_end_line_hides_only_its_own_string() {
        let g = Gen::new(81);
        for label in ["", "RSA ", "OPENSSH ", "ENCRYPTED "] {
            let (begin, _) = key_marks(label);
            let lines: Vec<String> = (0..6).map(|_| g.text(ALNUM, 64)).collect();
            let key = format!("{begin}\n{}", lines.join("\n"));
            for response in [json!({"key": key, "note": "deploy zebra"}), json!(["deploy zebra", key.as_str()])] {
                let shown = response.to_string();
                let (body, counts) = stored(response);
                assert_eq!(body, "deploy redacted zebra", "{label}");
                assert!(lines.iter().all(|line| !holds_part(&body, line)), "{shown}");
                assert_eq!(counts, json!({"pem-private-key": 1}), "{label}");
            }
        }
    }

    #[test]
    fn f_b8_a_block_that_closes_in_another_string_keeps_only_the_marker() {
        // One string ends inside a block, another holds its closing mark.
        let g = Gen::new(82);
        let (begin, end) = key_marks("");
        let (one, two) = (g.text(ALNUM, 20), g.text(ALNUM, 20));
        for response in [
            json!({"a": "deploy <private>hiddenone", "b": "hiddentwo</private> staging"}),
            json!({"b": "deploy <private>hiddenone", "a": "hiddentwo</private> staging"}),
            json!(["deploy <private>hiddenone", "hiddenthree", "hiddentwo</private> staging"]),
            json!({"a": format!("deploy {begin}\n{one}"), "b": format!("{two}\n{end} staging")}),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, "redacted", "{shown}");
        }
    }

    #[test]
    fn f_b8_a_string_that_ends_at_a_bare_tag_or_header_keeps_only_the_marker() {
        // A tag or a header with only whitespace after it: its block's text
        // is in another string.
        let (begin, _) = key_marks("RSA ");
        for response in [
            json!({"a": "deploy <private>", "b": "hiddenword staging"}),
            json!({"a": "deploy <private> \n\t", "b": "hiddenword"}),
            json!(["hiddenword", "deploy <private>"]),
            json!({"a": format!("deploy {begin}"), "b": "hiddenword staging"}),
            json!({"a": format!("deploy {begin}\n"), "b": "hiddenword"}),
            json!({"a": format!("deploy <private>x</private> {begin} \n"), "b": "hiddenword"}),
            json!({"a": format!("deploy {begin}\n<private>"), "b": "hiddenword"}),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, "redacted", "{shown}");
        }
        // With every other string empty, nothing else is there to hide.
        assert_eq!(stored(json!({"a": "deploy <private>", "b": ""})).0, "deploy");
    }

    #[test]
    fn f_b8_a_key_line_in_another_string_keeps_only_the_marker() {
        // A key's header and first line in one string, the rest of its body,
        // with no END line, in another.
        let g = Gen::new(84);
        let (begin, _) = key_marks("");
        let first = g.text(ALNUM, 64);
        let rest: Vec<String> = (0..3).map(|_| g.text(KEY_ALPHABET, 64)).collect();
        for response in [
            json!({"a": format!("{begin}\n{first}"), "b": format!("{}\ndeploy", rest.join("\n"))}),
            json!({"a": format!("deploy {begin}\n{}", &first[..10]), "b": rest[0]}),
            // A key inside an open `<private>` block counts too.
            json!({"a": format!("deploy <private>{begin}\n{first}"), "b": rest[1]}),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, "redacted", "{shown}");
        }
    }

    #[test]
    fn f_b8_a_key_line_is_64_base64_characters_in_a_row() {
        // RFC 7468 section 2 wraps a key's body at exactly 64 characters.
        let g = Gen::new(85);
        let (begin, _) = key_marks("");
        for (run, hidden) in [
            (g.text(ALNUM, 64), true),
            (g.text(ALNUM, 63), false),
            (format!("{}+{}", g.text(ALNUM, 31), g.text(ALNUM, 32)), true),
            (format!("{}/{}", g.text(ALNUM, 31), g.text(ALNUM, 32)), true),
            (format!("{}={}", g.text(ALNUM, 31), g.text(ALNUM, 32)), true),
            (format!("{}-{}", g.text(ALNUM, 32), g.text(ALNUM, 32)), false),
            (format!("{} {}", g.text(ALNUM, 40), g.text(ALNUM, 40)), false),
        ] {
            let (body, _) = stored(json!({"a": format!("deploy {begin}\n{}", g.text(ALNUM, 12)), "b": format!("staging {run}")}));
            if hidden {
                assert_eq!(body, "redacted", "{run}");
            } else {
                let kept = run.split(|c: char| !c.is_alphanumeric()).all(|piece| body.split(' ').any(|word| word == piece.to_lowercase()));
                assert!(kept && body.contains("staging") && body.contains("deploy"), "{run}: {body:?}");
            }
        }
    }

    #[test]
    fn f_b8_any_closing_mark_in_another_string_counts() {
        let g = Gen::new(86);
        let (begin, end) = key_marks("");
        let (one, two) = (g.text(ALNUM, 20), g.text(ALNUM, 20));
        for response in [
            // Another rule takes `-----END` out of pass A's copy of this
            // string; the raw string is what is read.
            json!({"a": format!("deploy {begin}\n{one}"), "b": format!("{two}\nprivate_key={end}")}),
            json!({"a": format!("deploy {begin}\n{one}"), "b": format!("{two}\napi_key={end} staging")}),
            // A closing mark at which a block of its own string ends counts.
            json!({"a": "deploy <private>hiddenone", "b": "hiddentwo <private>x</private> staging"}),
            json!({"a": format!("deploy {begin}\n{one}"), "b": format!("{two}\n{begin}\nx\n{end}")}),
            json!({"a": "deploy <private>hiddenone", "b": format!("hiddentwo {begin}\n</private>\n{end}")}),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, "redacted", "{shown}");
        }
    }

    #[test]
    fn f_b8_the_accepted_leak_a_block_open_in_one_string_keeps_the_others() {
        // F-B8's accepted leak, pinned so a reviewer sees it: a block opened
        // in one string, with text after its opening mark, keeps every other
        // string when no other string holds a closing mark (and, for a key,
        // no 64 base64 characters in a row). The opening string keeps none
        // of its block.
        assert_eq!(stored(json!({"a": "deploy <private>hiddenstart", "b": "laterword staging"})).0, "deploy laterword staging");
        assert_eq!(stored(json!({"a": "deploy <private> x", "b": "staging"})).0, "deploy staging");
        let g = Gen::new(87);
        let (begin, _) = key_marks("");
        let (first, rest) = (g.text(ALNUM, 20), g.text(ALNUM, 63));
        let (body, _) = stored(json!({"a": format!("deploy {begin}\n{first}"), "b": rest}));
        assert!(holds_part(&body, &rest) && !holds_part(&body, &first), "{body:?}");
    }

    #[test]
    fn f_b8_a_failed_call_s_error_keeps_the_words_before_an_open_block() {
        // F-B7's single `error` string goes through the same redaction.
        let g = Gen::new(88);
        let (begin, _) = key_marks("");
        let line = g.text(ALNUM, 64);
        for (error, kept) in [
            ("Exit code 1\ndeploy <private>hiddenword".to_string(), "1 code deploy exit"),
            (format!("Exit code 1\ndeploy {begin}\n{line}"), "1 code deploy exit redacted"),
        ] {
            let input = json!({"session_id": "s", "tool_use_id": "t", "hook_event_name": "PostToolUseFailure",
                "tool_name": "Bash", "tool_input": {"command": "make"}, "error": error});
            let prepared = super::prepare_tool_failure(input.to_string().as_bytes()).expect("prepare");
            assert_eq!(body_of(&prepared), kept);
        }
    }

    #[test]
    fn f_b8_fr23_no_word_only_inside_a_block_is_stored_but_the_accepted_leak() {
        // Property test (FR-23, F-B8): a `<private>` block or a private key,
        // closed or not, with its tag or header bare or not, cut into 1 to 4
        // strings at the spaces between its parts and put in an array or an
        // object. A block left open runs to the end of the text. No word that
        // appears only inside the block is stored, except in the accepted
        // leak: there, only the opening string's part of the block is checked.
        use std::collections::BTreeSet;
        let run64 = |text: &str| {
            let mut run = 0;
            text.chars().any(|c| {
                run = if c.is_ascii_alphanumeric() || "+/=".contains(c) { run + 1 } else { 0 };
                run >= 64
            })
        };
        let (mut checked, mut accepted) = (0, 0);
        for seed in 0..400u64 {
            let g = Gen::new(seed + 900);
            let key = g.below(2) == 0;
            let (open, close) = if key {
                key_marks(["", "RSA ", "OPENSSH ", "EC "][g.below(4)])
            } else {
                ("<private>".to_string(), "</private>".to_string())
            };
            let closed = g.below(2) == 0;
            let outer = |g: &Gen| format!("w{}", g.text("abcdefghijklmnopqrstuvwxyz", 7));
            let inner = |g: &Gen| {
                if key {
                    g.text(KEY_ALPHABET, [8, 40, 63, 64, 70][g.below(5)])
                } else {
                    format!("h{}", g.text("abcdefghijklmnopqrstuvwxyz", 7))
                }
            };
            // The parts in order, each with whether it is inside the block.
            let mut parts: Vec<(String, bool)> = (0..g.below(3)).map(|_| (outer(&g), false)).collect();
            parts.push((open.clone(), true));
            parts.extend((0..g.below(4)).map(|_| (inner(&g), true)));
            if closed {
                parts.push((close.clone(), true));
                parts.extend((0..g.below(3)).map(|_| (outer(&g), false)));
            }
            let cuts: BTreeSet<usize> = (0..g.below(4)).map(|_| 1 + g.below(parts.len())).filter(|at| *at < parts.len()).collect();
            let mut pieces: Vec<Vec<(String, bool)>> = vec![Vec::new()];
            for (at, part) in parts.into_iter().enumerate() {
                if cuts.contains(&at) {
                    pieces.push(Vec::new());
                }
                pieces.last_mut().expect("a piece").push(part);
            }
            let texts: Vec<String> = pieces
                .iter()
                .map(|piece| piece.iter().map(|(text, _)| text.as_str()).collect::<Vec<_>>().join(["\n", " "][g.below(2)]))
                .collect();
            let words = |inside: bool, piece: Option<usize>| -> BTreeSet<String> {
                pieces
                    .iter()
                    .enumerate()
                    .filter(|(at, _)| piece.is_none_or(|only| only == *at))
                    .flat_map(|(_, piece)| piece.iter())
                    .filter(|(_, is_inside)| *is_inside == inside)
                    .flat_map(|(text, _)| crate::event_words(text))
                    .collect()
            };
            let marks: BTreeSet<String> = crate::event_words(&format!("{open} {close}"));
            let only_inside = |piece: Option<usize>| -> BTreeSet<String> {
                let outside = words(false, None);
                words(true, piece).into_iter().filter(|word| !outside.contains(word) && !marks.contains(word)).collect()
            };
            let at_open = pieces.iter().position(|piece| piece.iter().any(|(text, _)| *text == open)).expect("open");
            let at_close = pieces.iter().position(|piece| piece.iter().any(|(text, _)| *text == close));
            let bare = pieces[at_open].last().is_some_and(|(text, _)| *text == open);
            let key_line_elsewhere = texts.iter().enumerate().any(|(at, text)| at != at_open && run64(text));
            let runs_on = at_close.is_none() && at_open + 1 < pieces.len();
            let leak = runs_on && !bare && !(key && key_line_elsewhere);
            let response = if g.below(2) == 0 {
                json!(texts)
            } else {
                let keys = texts.iter().enumerate().map(|(at, text)| (format!("{}{at}", g.text("abcdefghijklmnopqrstuvwxyz", 2)), json!(text)));
                serde_json::Value::Object(keys.collect())
            };
            let (body, counts) = stored(response);
            let kept: BTreeSet<&str> = body.split(' ').collect();
            let hidden = only_inside(if leak { Some(at_open) } else { None });
            let shown: Vec<&String> = hidden.iter().filter(|word| kept.contains(word.as_str())).collect();
            assert!(shown.is_empty(), "seed {seed}: {shown:?} stored from {texts:?}: {body:?}");
            // The counts hold rule ids and numbers; a short piece of a key
            // (`1`) can be part of them by chance.
            assert!(hidden.iter().filter(|word| word.len() >= 8).all(|word| !counts.to_string().contains(word.as_str())), "seed {seed}");
            if leak {
                accepted += 1;
            } else {
                checked += 1;
            }
        }
        assert!(checked >= 300 && accepted >= 10, "{checked} checked, {accepted} in the accepted leak");
    }

    /// Not a test. An object with one member, whose key is `name`.
    fn keyed(name: &str, value: serde_json::Value) -> serde_json::Value {
        serde_json::Value::Object([(name.to_string(), value)].into_iter().collect())
    }

    #[test]
    fn f_b8_a_closing_mark_or_key_line_in_an_object_key_counts() {
        // The F-B8 attack (L1): a `</private>`, an END line, or 64 base64
        // characters in a row in an object's key is a sign that a block goes
        // on past its string, as it is in another string. serde_json sorts
        // the keys, so a key can come after strings the block holds.
        let g = Gen::new(89);
        let (begin, end) = key_marks("");
        let (one, two) = (g.text(ALNUM, 20), g.text(ALNUM, 20));
        let run = g.text(KEY_ALPHABET, 64);
        for response in [
            json!({"a": format!("deploy <private>{one}"), "b": two, "c": keyed("</private>", json!("staging"))}),
            json!({"a": format!("deploy {begin}\n{one}"), "b": two, "c": keyed(&end, json!("staging"))}),
            json!({"a": format!("deploy {begin}\n{one}"), "b": two, "c": keyed(&run, json!("staging"))}),
            json!({"a": format!("deploy <private>{one}"), "b": two, "c": [keyed(&format!("x {end} y"), json!(1))]}),
            json!({"a": format!("deploy {begin}\n{one}"), "b": two, "c": keyed(&format!("staging {run}"), json!(null))}),
            json!([format!("deploy <private>{one}"), two, keyed("</private>", json!({}))]),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, "redacted", "{shown}");
        }
        // A key is read for those marks only: it is never stored, and a run
        // of 63 is not a key line there either.
        assert_eq!(stored(json!({"a": "deploy", "b": keyed("</private> keyword", json!("staging"))})).0, "deploy staging");
        let short = g.text(ALNUM, 63);
        let (body, _) = stored(json!({"a": format!("deploy {begin}\n{one}"), "b": two, "c": keyed(&short, json!("staging"))}));
        assert!(holds_part(&body, &two) && !holds_part(&body, &one) && !holds_part(&body, &short), "{body:?}");
    }

    #[test]
    fn f_b8_a_string_with_no_letter_or_digit_after_its_mark_keeps_only_the_marker() {
        // The F-B8 attack on rule (iii): an HTML comment's end, a zero-width
        // space, a byte order mark, or a NUL after a tag or a BEGIN line left
        // it not bare, so the block's text in another string was kept.
        let (begin, _) = key_marks("");
        for after in [" -->", "\u{200b}", "\u{feff}", "\u{0}", " \u{a0}", "\r\n", " -->\n\u{200b}", "--- ;"] {
            for mark in ["<private>", begin.as_str()] {
                let response = json!({"stdout": format!("notes {mark}{after}"), "stderr": "hiddenword staging"});
                let shown = response.to_string();
                assert_eq!(stored(response).0, "redacted", "{shown}");
            }
        }
        // An Edit of a file whose HTML comment holds the tag: one line of
        // the patch is ` <!-- <private> -->`.
        let response = json!({"filePath": "/w/notes.md", "oldString": "wifi password hiddenone",
            "newString": "wifi password hiddentwo", "originalFile": "intro\n<!-- <private> -->\nwifi password hiddenone\n",
            "structuredPatch": [{"oldStart": 1, "oldLines": 3, "newStart": 1, "newLines": 3,
                "lines": [" intro", " <!-- <private> -->", "-wifi password hiddenone", "+wifi password hiddentwo"]}],
            "userModified": false, "replaceAll": false});
        assert_eq!(stored(response).0, "redacted");
        // A backslash and `n` written out is a letter after the mark: the
        // accepted leak, so the other string is kept.
        assert_eq!(stored(json!({"stdout": "notes <private>\\n", "stderr": "laterword staging"})).0, "laterword notes staging");
    }

    #[test]
    fn f_b16_an_edit_below_a_tag_never_closed_stores_no_new_text() {
        // F-B8's accepted leak, flipped on purpose by bug F-B16's
        // `test-change` commit. A file holds a `<private>` tag that is
        // never closed, and an Edit 4 or more lines below it: the patch does
        // not hold the tag's line, so no other string holds a sign that the
        // block goes on. `originalFile` keeps none of the block, and since
        // F-B16 the Edit's new word is not stored either. `main` before F-B8
        // stored `redacted`.
        for tag_line in ["<!-- <private> -->", "<private>"] {
            let response = json!({"filePath": "/w/notes.md", "oldString": "wifi password hiddenold",
                "newString": "wifi password hiddennew",
                "originalFile": format!("intro\n{tag_line}\nline alpha\nline beta\nline gamma\nline delta\nwifi password hiddenold\nline omega\n"),
                "structuredPatch": [{"oldStart": 5, "oldLines": 5, "newStart": 5, "newLines": 5,
                    "lines": [" line beta", " line gamma", " line delta", "-wifi password hiddenold", "+wifi password hiddennew", " line omega"]}],
                "userModified": false, "replaceAll": false});
            let (body, counts) = stored(response);
            assert_eq!(body, "intro md notes w", "{tag_line}");
            assert_eq!(counts, json!({"private-tag": 1}), "{tag_line}");
        }
    }

    /// The lines of the flipped test's file between its tag and its edit.
    const FILLER: &str = "line alpha\nline beta\nline gamma\nline delta\n";

    /// Not a test. An Edit's result for `/w/notes.md`: the file before the
    /// edit (null when `None`), the old and new text, and one patch item
    /// whose lines are `lines`, from line `start`.
    fn edit_result(original: Option<&str>, old: &str, new: &str, start: usize, lines: &[&str]) -> serde_json::Value {
        json!({"filePath": "/w/notes.md", "oldString": old, "newString": new, "originalFile": original,
            "structuredPatch": [{"oldStart": start, "oldLines": lines.len(), "newStart": start, "newLines": lines.len(), "lines": lines}],
            "userModified": false, "replaceAll": false})
    }

    #[test]
    fn f_b16_an_edit_inside_a_block_stores_no_new_text() {
        // Bug F-B16: only `originalFile` holds a block's tags, so an Edit's
        // new text, in `newString`, the patch and `gitDiff`, was stored.
        // Shape (2), the F-B8 attack agent's case: the tag shares its line
        // with words, so the patch's tag line is not bare.
        let shape_two = edit_result(Some("intro\nnotes <private> wifi\npassword qxhunterone\n"), "password qxhunterone",
            "password qxhuntertwo", 1, &[" intro", " notes <private> wifi", "-password qxhunterone", "+password qxhuntertwo"]);
        assert_eq!(stored(shape_two).0, "intro md notes w");
        // A block the file closes, the edit inside it, both tags outside the
        // patch; then the same with a `gitDiff`.
        let closed = format!("intro\n<private>\n{FILLER}wifi qxold\nline omega\nline psi\nline chi\nline phi\n</private>\noutro\n");
        let lines = [" line beta", " line gamma", " line delta", "-wifi qxold", "+wifi qxnew", " line omega", " line psi", " line chi"];
        let plain = edit_result(Some(&closed), "wifi qxold", "wifi qxnew", 4, &lines);
        let mut with_git = plain.clone();
        with_git["gitDiff"] = json!({"filename": "notes.md", "status": "modified", "additions": 1, "deletions": 1,
            "changes": 2, "patch": format!("@@ -4,7 +4,7 @@\n{}\n", lines.join("\n")), "repository": null});
        assert_eq!(stored(plain).0, "intro md notes outro w");
        assert_eq!(stored(with_git).0, "intro md notes outro w");
        // A whole block and the new text, nothing else.
        let short = json!({"originalFile": "<private>pw qxhunterone</private>", "newString": "pw qxhuntertwo"});
        assert_eq!(stored(short), (String::new(), json!({"private-tag": 1})));
        // A list of edits, as a MultiEdit tool would return one.
        let listed = json!({"filePath": "/w/notes.md", "originalFile": format!("intro\n<private>\n{FILLER}wifi qxold\nline omega\n"),
            "edits": [{"old_string": "wifi qxold", "new_string": "wifi qxnew", "replace_all": false}],
            "structuredPatch": [{"oldStart": 5, "oldLines": 3, "newStart": 5, "newLines": 3,
                "lines": [" line delta", "-wifi qxold", "+wifi qxnew", " line omega"]}]});
        assert_eq!(stored(listed).0, "intro md notes w");
    }

    #[test]
    fn f_b16_an_edit_of_a_key_s_body_stores_no_part_of_the_new_line() {
        // A key's BEGIN and END lines are in `originalFile` only: the patch
        // holds body lines 2 to 8, with line 5 replaced.
        let g = Gen::new(160);
        let (begin, end) = key_marks("");
        let body: Vec<String> = (0..8).map(|_| g.text(ALNUM, 64)).collect();
        let new = g.text(ALNUM, 64);
        let mut lines: Vec<String> = body[1..4].iter().map(|line| format!(" {line}")).collect();
        lines.extend([format!("-{}", body[4]), format!("+{new}")]);
        lines.extend(body[5..].iter().map(|line| format!(" {line}")));
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let original = format!("{begin}\n{}\n{end}\n", body.join("\n"));
        let (stored_body, counts) = stored(edit_result(Some(&original), &body[4], &new, 3, &lines));
        assert_eq!(stored_body, "md notes redacted w");
        assert_eq!(counts, json!({"pem-private-key": 1}));
        assert!(!body.iter().chain([&new]).any(|line| holds_part(&stored_body, line)), "{stored_body:?}");
    }

    #[test]
    fn f_b16_an_edit_with_no_original_file_stores_only_its_path() {
        // With no whole file beside them, the pieces cannot be checked for a
        // block, so none of them is stored.
        let null = edit_result(None, "wifi qxold", "wifi qxnew", 4,
            &[" line beta", " line gamma", "-wifi qxold", "+wifi qxnew", " line omega"]);
        let mut missing = null.clone();
        missing.as_object_mut().expect("an object").remove("originalFile");
        // A key's last body lines and its END line as the patch's context.
        let g = Gen::new(161);
        let (_, end) = key_marks("");
        let (one, two) = (format!(" {}", g.text(ALNUM, 64)), format!(" {}", g.text(ALNUM, 64)));
        let near_key = edit_result(None, "level=1", "level=2", 9, &[&one, &two, &format!(" {end}"), "-level=1", "+level=2"]);
        for response in [null, missing, near_key] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, "md notes w", "{shown}");
        }
    }

    #[test]
    fn f_b16_an_edit_of_a_file_with_no_mark_keeps_its_new_words() {
        // F-B16 keeps pieces out only when a mark or the whole file says to.
        let response = edit_result(Some("intro\nzebra old\noutro\n"), "zebra old", "zebra newword", 1,
            &[" intro", "-zebra old", "+zebra newword", " outro"]);
        assert_eq!(stored(response).0, "intro md newword notes old outro w zebra");
    }

    #[test]
    fn f_b16_the_cost_an_edit_to_a_file_that_mentions_the_tag_stores_no_new_word() {
        // The cost the owner accepted (2026-12-23, memo D-099): a mark
        // anywhere in the result keeps every piece out, also an edit far
        // from the block. The file's other words are still stored.
        let response = edit_result(
            Some("the <private> tag hides text up to </private>\nline a\nline b\nline c\nline d\nzebra old\n"),
            "zebra old", "zebra newword", 3, &[" line b", " line c", " line d", "-zebra old", "+zebra newword"]);
        assert_eq!(stored(response).0, "a b c d line md notes old the w zebra");
    }

    #[test]
    fn f_b16_write_and_notebook_results_are_stored_as_before() {
        // A Write's `content` and a NotebookEdit's `updated_file` are the
        // whole file after the edit: pass A takes the block out of them, and
        // the words it takes out are kept out of every other string.
        let write = |original: &str, content: &str, lines: &[&str]| {
            json!({"type": "update", "filePath": "/w/notes.md", "content": content, "originalFile": original,
                "structuredPatch": [{"oldStart": 1, "oldLines": lines.len(), "newStart": 1, "newLines": lines.len(), "lines": lines}]})
        };
        let closed = format!("intro\n<private>\n{FILLER}wifi qxold\nline omega\nline psi\nline chi\nline phi\n</private>\noutro\n");
        let open = format!("intro\n<private>\n{FILLER}wifi qxold\nline omega\n");
        for (response, body) in [
            (write(&closed, &closed.replace("qxold", "qxnew"),
                &[" line beta", " line gamma", " line delta", "-wifi qxold", "+wifi qxnew", " line omega", " line psi", " line chi"]),
                "intro md notes outro update w"),
            (write(&open, &open.replace("qxold", "qxnew"),
                &[" line beta", " line gamma", " line delta", "-wifi qxold", "+wifi qxnew", " line omega"]),
                "intro md notes update w"),
            (write("intro\nwifi qxwrap\noutro\n", "intro\n<private>wifi qxwrap</private>\noutro\n",
                &[" intro", "-wifi qxwrap", "+<private>wifi qxwrap</private>", " outro"]),
                "intro md notes outro update w"),
        ] {
            let shown = response.to_string();
            assert_eq!(stored(response).0, body, "{shown}");
        }
        let notebook = |line: &str| {
            json!({"cells": [
                {"cell_type": "markdown", "id": "c1", "source": ["# notes\n", "<private>\n", "qxcellone\n", FILLER, line, "</private>\n"]},
                {"cell_type": "code", "id": "c2", "source": ["print('visible')\n"]}], "nbformat": 4})
            .to_string()
        };
        let response = json!({"new_source": "qxcellnew\n", "old_source": "qxcellold\n", "cell_id": "c1",
            "cell_type": "markdown", "language": "python", "edit_mode": "replace", "error": "", "notebook_path": "/w/nb.ipynb",
            "original_file": notebook("qxcellold\n"), "updated_file": notebook("qxcellnew\n")});
        let (body, _) = stored(response);
        assert!(body.split(' ').any(|word| word == "visible") && !body.contains("qx"), "{body:?}");
    }

    /// Not a test. `text` with every `open` ... `close` span removed, marks
    /// included; an `open` with no `close` after it removes the rest.
    fn outside_spans(text: &str, open: &str, close: &str) -> String {
        let (mut kept, mut rest) = (String::new(), text);
        while let Some(start) = rest.find(open) {
            kept.push_str(&rest[..start]);
            kept.push(' ');
            match rest[start + open.len()..].find(close) {
                Some(end) => rest = &rest[start + open.len() + end + close.len()..],
                None => return kept,
            }
        }
        kept + rest
    }

    #[test]
    fn f_b16_fr23_no_word_written_inside_a_block_is_stored_from_an_edit() {
        // FR-23 over generated Edit results: a block (a tag pair on lines of
        // their own, a tag sharing its line with words, a tag in an HTML
        // comment, or a key), closed or not; one line replaced, inside the
        // block or outside it; the patch cut as Claude Code cuts it (up to 3
        // lines around the edit); a `gitDiff` in about a third; `originalFile`
        // null in about a quarter. No word that is only inside a block, in
        // the file before or after the edit, is stored; with `originalFile`
        // null, no word of the edit is.
        let g = Gen::new(162);
        let (begin, end) = key_marks("");
        let word = |prefix: &str| format!("{prefix}{}", g.text("abcdefghijklmnopqrstuvwxyz", 6));
        let outside = |text: &str| {
            crate::event_words(&outside_spans(&outside_spans(text, "<private>", "</private>"), &begin, &end))
        };
        let (mut inside_edits, mut nulls) = (0, 0);
        for case in 0..400 {
            let lines: Vec<String> = (0..4 + g.below(7)).map(|_| format!("{} {}", word("w"), word("w"))).collect();
            let (key, closed, at) = (g.below(5) < 2, g.below(2) == 0, g.below(lines.len() + 1));
            let mut block = Vec::new();
            if key {
                block.push(begin.clone());
                block.extend((0..1 + g.below(4)).map(|_| g.text(ALNUM, 64)));
                if closed {
                    block.push(end.clone());
                }
            } else {
                let inner: Vec<String> = (0..1 + g.below(6)).map(|_| format!("{} {}", word("h"), word("h"))).collect();
                let style = g.below(3);
                match style {
                    0 => block.push("<private>".to_string()),
                    1 => block.push(format!("{} <private> {}", word("w"), word("h"))),
                    _ => block.push("<!-- <private> -->".to_string()),
                }
                block.extend(inner);
                if closed {
                    block.push(match style {
                        0 => "</private>".to_string(),
                        1 => format!("{} </private> {}", word("h"), word("w")),
                        _ => "<!-- </private> -->".to_string(),
                    });
                }
            }
            // An open block runs to the end of the file.
            let mut file: Vec<String> = lines[..at].to_vec();
            file.extend(block.iter().cloned());
            if closed {
                file.extend(lines[at..].iter().cloned());
            }
            let inside: Vec<usize> = (at + 1..at + block.len() - usize::from(closed)).collect();
            let outer: Vec<usize> = (0..file.len()).filter(|i| *i < at || *i >= at + block.len()).collect();
            let edit_inside = !inside.is_empty() && (g.below(4) < 3 || outer.is_empty());
            let k = if edit_inside { inside[g.below(inside.len())] } else { outer[g.below(outer.len())] };
            let new = match (edit_inside, key) {
                (true, true) => g.text(ALNUM, 64),
                (true, false) => format!("{} {}", word("h"), word("h")),
                (false, _) => format!("{} {}", word("n"), word("n")),
            };
            let old = file[k].clone();
            let mut after = file.clone();
            after[k] = new.clone();
            let (lo, hi) = (k.saturating_sub(3), (k + 4).min(file.len()));
            let mut patch: Vec<String> = file[lo..k].iter().map(|line| format!(" {line}")).collect();
            patch.extend([format!("-{old}"), format!("+{new}")]);
            patch.extend(file[k + 1..hi].iter().map(|line| format!(" {line}")));
            let patch: Vec<&str> = patch.iter().map(String::as_str).collect();
            let (before, after) = (format!("{}\n", file.join("\n")), format!("{}\n", after.join("\n")));
            let null = g.below(4) == 0;
            let mut response = edit_result((!null).then_some(before.as_str()), &old, &new, lo + 1, &patch);
            if g.below(3) == 0 {
                response["gitDiff"] = json!({"filename": "notes.md", "status": "modified", "additions": 1, "deletions": 1,
                    "changes": 2, "patch": patch.join("\n"), "repository": null});
            }
            let allowed: std::collections::BTreeSet<String> =
                ["w", "notes", "md", "redacted"].into_iter().map(str::to_string).collect();
            let mut hidden: std::collections::BTreeSet<String> = crate::event_words(&before);
            hidden.extend(crate::event_words(&after));
            let shown: std::collections::BTreeSet<String> = outside(&before).union(&outside(&after)).cloned().collect();
            hidden.retain(|word| !shown.contains(word) && !allowed.contains(word));
            if null {
                hidden.extend(crate::event_words(&format!("{old} {new}")).into_iter().filter(|word| !allowed.contains(word)));
            }
            let (body, _) = stored(response);
            let leaked: Vec<&str> = body.split(' ').filter(|word| hidden.contains(*word)).collect();
            assert!(leaked.is_empty(), "case {case}: {leaked:?} stored in {body:?}");
            inside_edits += usize::from(edit_inside);
            nulls += usize::from(null);
        }
        assert!(inside_edits >= 100 && nulls >= 50, "{inside_edits} inside, {nulls} null");
    }

    #[test]
    fn f_b16_the_piece_walk_visits_each_value_once() {
        // Attack round on F-B16 (SPEED-1): the walk went over a piece
        // member's value again at every object above it that had a piece
        // member and no whole file, so a list of edits nested 60 deep (120
        // levels of JSON; a hook input may hold 128) was walked about 30
        // times over. The test counts the values visited, not time, so it
        // holds on a loaded machine.
        let mut response = json!({"newString": "wifi qxnew"});
        for level in 0..60 {
            response = json!({"edits": [response, format!("line {level}")]});
        }
        fn values(value: &serde_json::Value) -> usize {
            1 + match value {
                serde_json::Value::Array(items) => items.iter().map(values).sum(),
                serde_json::Value::Object(map) => map.values().map(values).sum(),
                _ => 0,
            }
        }
        let count = values(&response);
        let before = super::PIECE_VISITS.with(std::cell::Cell::get);
        assert_eq!(stored(response).0, "");
        assert_eq!(super::PIECE_VISITS.with(std::cell::Cell::get) - before, count);
    }

    /// Not a test. A shell command's result whose `bashEditDiff` shows one
    /// changed file, `/w/notes.md`, with `hunks`.
    fn shell_edit(hunks: serde_json::Value) -> serde_json::Value {
        json!({"stdout": "", "stderr": "", "interrupted": false,
            "bashEditDiff": {"changedFiles": ["/w/notes.md"], "files": [{"filePath": "/w/notes.md", "hunks": hunks}]}})
    }

    #[test]
    fn f_b16_a_shell_edit_beside_a_mark_stores_no_part_of_its_diff() {
        // Attack round on F-B16 (LEAK-1): the diff a shell command's result
        // shows in `bashEditDiff` was not a piece, so an edit inside a block
        // was stored when the diff held a mark but not the block's opening
        // tag or BEGIN line. It has no whole file beside it, so only a mark
        // anywhere in the result keeps it out.
        let g = Gen::new(163);
        let (_, end) = key_marks("");
        let (body, old, new) = (g.text(ALNUM, 64), g.text(ALNUM, 64), g.text(ALNUM, 64));
        let hunk = |lines: &[&str]| json!([{"oldStart": 20, "oldLines": 4, "newStart": 20, "newLines": 4, "lines": lines}]);
        for (hunks, counts) in [
            // The block's closing tag as context below the edit.
            (hunk(&[" line delta", "-wifi qxold", "+wifi qxnew", " line omega", " </private>"]), json!({})),
            // The same hunk as one string.
            (json!(["@@ -20,4 +20,4 @@\n line delta\n-wifi qxold\n+wifi qxnew\n </private>\n"]), json!({})),
            // The closing tag on the edited line.
            (hunk(&[" line delta", "-wifi qxold </private>", "+wifi qxnew </private>", " outro"]), json!({})),
            // The opening tag shares a context line with words.
            (hunk(&[" intro", " notes <private> wifi", "-password qxold", "+password qxnew", " outro"]), json!({"private-tag": 1})),
            // A key's body line replaced, its END line as context.
            (hunk(&[&format!(" {body}"), &format!("-{old}"), &format!("+{new}"), &format!(" {end}")]), json!({})),
        ] {
            let shown = hunks.to_string();
            assert_eq!(stored(shell_edit(hunks)), (String::new(), counts), "{shown}");
        }
    }

    #[test]
    fn f_b16_a_shell_edit_with_no_mark_keeps_its_words() {
        // `bashEditDiff` never has a whole file beside it, so the rule that
        // keeps out pieces with no whole file does not apply to it.
        let response = shell_edit(json!([{"oldStart": 1, "oldLines": 3, "newStart": 1, "newLines": 3,
            "lines": [" intro", "-zebra old", "+zebra newword", " outro"]}]));
        assert_eq!(stored(response).0, "intro md newword notes old outro w zebra");
    }

    use super::{prepare_cued, prepare_tool_failure, prepare_tool_failure_cued, record_cued};
    use crate::rebuild_intentions;

    /// Not a test. A word reminder of the pair `p_o`, `coding` that waits on
    /// `word`.
    fn waiting_on(conn: &rusqlite::Connection, id: &str, word: &str) {
        let create = NewSourceEvent {
            event_id: id,
            body: "check the herd",
            occurred_at: "2026-01-01T00:00:00Z",
            session_id: "ses_0",
            task_id: "",
            trace_ids: "[]",
            contract_version: "test",
            kind: "intention.create",
            principal_id: "p_o",
            audience: "coding",
            source_trust: SourceTrust::Untrusted,
        };
        let cue = IntentionCue::Words { words: &[word], task_scope: None, expires_at: None };
        assert_eq!(intend(conn, &create, &cue).expect("intend"), IntendReport::Created);
    }

    /// Not a test. The id of the event that fired reminder `id`.
    fn fired_by(conn: &rusqlite::Connection, id: &str) -> Option<String> {
        get_intention(conn, "p_o", "coding", id).expect("get").expect("reminder").fired_by_event_id
    }

    /// Not a test. Words that sort before `zebra` and fill more than a body.
    fn long_words() -> String {
        (0..1500).map(|n| format!("alpha{n} ")).collect()
    }

    /// Not a test. Stores `cued` for the pair `p_o`, `coding`, with a reminder
    /// waiting on `zebra`; checks that the reminder fired although the body does
    /// not hold the word, and that a rebuild keeps every row.
    fn assert_fires_past_the_body(name: &str, cued: (Prepared, String), event_id: &str) {
        let path = rec_path(name);
        let conn = open(&path).expect("open");
        waiting_on(&conn, "create-zebra", "zebra");
        let (prepared, cue_text) = cued;
        assert!(body_of(&prepared).len() <= EVENT_BODY_MAX_BYTES);
        assert!(!body_of(&prepared).contains("zebra"));
        let report = record_cued(&conn, &prepared, &cue_text, "p_o", "coding", "2026-11-13T10:00:00Z").expect("record");
        assert_eq!(report, Some(AppendReport::Stored));
        assert_eq!(fired_by(&conn, "create-zebra").as_deref(), Some(event_id));
        let pairs: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM intention_fire WHERE event_id = ?1 AND intention_id = 'create-zebra'",
                [event_id],
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(pairs, 1);
        let live = projection(&conn);
        rebuild_intentions(&conn).expect("rebuild");
        assert_eq!(projection(&conn), live);
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. Every column of every `intention` and `intention_word` row.
    fn projection(conn: &rusqlite::Connection) -> Vec<Vec<rusqlite::types::Value>> {
        ["SELECT * FROM intention ORDER BY intention_id", "SELECT * FROM intention_word ORDER BY 1, 2, 3, 4"]
            .iter()
            .flat_map(|sql| {
                let mut statement = conn.prepare(sql).expect("prepare");
                let columns = statement.column_count();
                let rows: Vec<Vec<rusqlite::types::Value>> = statement
                    .query_map([], |row| (0..columns).map(|n| row.get(n)).collect())
                    .expect("query")
                    .collect::<Result<_, _>>()
                    .expect("rows");
                rows
            })
            .collect()
    }

    #[test]
    fn f_b9_a_word_that_a_long_tool_output_drops_still_fires() {
        let input = tool_input("t-long", "Bash", "cat notes", &format!("{}zebra", long_words()));
        let cued = prepare_cued(&input, Channel::Tool).expect("prepare");
        assert_eq!(cued.0, prepare(&input, Channel::Tool).expect("prepare"));
        assert_fires_past_the_body("f-b9-tool", cued, "cc-tool-t-long");
    }

    #[test]
    fn f_b9_a_word_in_the_cut_middle_of_a_long_prompt_still_fires() {
        let filler = "word ".repeat(2000);
        let input = prompt_input("p-long", &format!("{filler}zebra {filler}"));
        let cued = prepare_cued(&input, Channel::Prompt).expect("prepare");
        assert_eq!(cued.0, prepare(&input, Channel::Prompt).expect("prepare"));
        assert_fires_past_the_body("f-b9-prompt", cued, "cc-prompt-p-long");
    }

    #[test]
    fn f_b9_a_word_that_a_long_error_drops_still_fires() {
        let input = json!({"session_id": "s", "tool_use_id": "t-failed", "hook_event_name": "PostToolUseFailure",
            "tool_name": "Bash", "tool_input": {}, "error": format!("{}zebra", long_words())})
        .to_string();
        let cued = prepare_tool_failure_cued(input.as_bytes()).expect("prepare");
        assert_eq!(cued.0, prepare_tool_failure(input.as_bytes()).expect("prepare"));
        assert_fires_past_the_body("f-b9-failure", cued, "cc-tool-t-failed");
    }

    #[test]
    fn f_b9_the_cue_text_holds_only_the_marker_where_a_secret_was() {
        let token = fake_token(&Gen::new(91));
        let stdout = format!("{}{token} zebra", long_words());
        let (prepared, cue_text) = prepare_cued(&tool_input("t", "Bash", "env", &stdout), Channel::Tool).expect("prepare");
        let Prepared::Event { body, trace, .. } = &prepared else { panic!("{prepared:?}") };
        let words: Vec<&str> = cue_text.split(' ').collect();
        assert!(words.contains(&"zebra") && words.contains(&"redacted"), "the cue text is the redacted text");
        let secret = token[4..].to_lowercase();
        for start in 0..=secret.len() - 8 {
            let window = &secret[start..start + 8];
            assert!(![&cue_text, body, trace].iter().any(|text| text.to_lowercase().contains(window)), "{start}");
        }
    }

    #[test]
    fn f_b9_a_skipped_or_withheld_input_has_an_empty_cue_text() {
        let own = tool_input("t", "Bash", "fieldjay-coding due", "zebra");
        assert_eq!(prepare_cued(&own, Channel::Tool), Ok((Prepared::Skip("own_command"), String::new())));
        let huge = prompt_input("p", &"zebra ".repeat(200_000));
        let (prepared, cue_text) = prepare_cued(&huge, Channel::Prompt).expect("prepare");
        assert_eq!((body_of(&prepared), cue_text.as_str()), ("", ""));
    }

    #[test]
    fn f_b9_a_word_that_f_b16_keeps_out_of_an_edit_fires_nothing() {
        // The Edit's new word is in `newString` only, beside a file that holds
        // a block, so F-B16 does not store it. It must not cue either: a fire
        // row would show that the word was there.
        let path = rec_path("f-b9-pieces");
        let conn = open(&path).expect("open");
        waiting_on(&conn, "create-zebra", "zebra");
        waiting_on(&conn, "create-meadow", "meadow");
        let input = json!({"session_id": "s", "tool_use_id": "t-edit", "hook_event_name": "PostToolUse",
            "tool_name": "Edit", "tool_input": {},
            "tool_response": {"filePath": "/w/notes.md", "oldString": "pw qxold", "newString": "pw zebra",
                              "originalFile": "meadow\n<private>\npw qxold\n</private>\n"}})
        .to_string();
        let (prepared, cue_text) = prepare_cued(input.as_bytes(), Channel::Tool).expect("prepare");
        assert!(!cue_text.contains("zebra") && !body_of(&prepared).contains("zebra"), "{cue_text}");
        record_cued(&conn, &prepared, &cue_text, "p_o", "coding", "2026-11-13T10:00:00Z").expect("record");
        assert_eq!(fired_by(&conn, "create-zebra"), None);
        assert_eq!(fired_by(&conn, "create-meadow").as_deref(), Some("cc-tool-t-edit"));
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. Bug F-B11a: each `text` (its value built here) is stored
    /// as a prompt and as a `Bash` result through `prepare`; no 8 characters
    /// in a row of the value are in the body or the trace, and the trace
    /// counts `rule`. Then `near` comes back byte for byte as a prompt, and
    /// neither channel counts a rule for it.
    fn f_b11a_stored_through_both_channels(texts: &[String], value: &str, rule: &str, near: &str) {
        for (n, text) in texts.iter().enumerate() {
            let inputs = [
                (prompt_input(&format!("p-{n}"), text), Channel::Prompt),
                (tool_input(&format!("t-{n}"), "Bash", "history", text), Channel::Tool),
            ];
            for (input, channel) in inputs {
                let prepared = prepare(&input, channel).expect("prepare");
                let Prepared::Event { body, trace, .. } = &prepared else { panic!("{prepared:?}") };
                assert!(!holds_part(body, value) && !holds_part(trace, value), "{rule} {channel:?}: {body:?} {trace}");
                let trace: serde_json::Value = serde_json::from_str(trace).expect("trace");
                assert!(trace["redactions"][rule].as_u64() >= Some(1), "{rule} {channel:?}: {text:?} {trace}");
            }
        }
        let prepared = prepare(&prompt_input("p-near", near), Channel::Prompt).expect("prepare");
        let Prepared::Event { body, trace, .. } = &prepared else { panic!("{prepared:?}") };
        assert_eq!(body, near);
        assert_eq!(serde_json::from_str::<serde_json::Value>(trace).expect("trace")["redactions"], json!({}));
        let prepared = prepare(&tool_input("t-near", "Bash", "history", near), Channel::Tool).expect("prepare");
        let Prepared::Event { trace, .. } = &prepared else { panic!("{prepared:?}") };
        assert_eq!(serde_json::from_str::<serde_json::Value>(trace).expect("trace")["redactions"], json!({}));
    }

    #[test]
    fn f_b11a_a_curl_user_password_is_not_stored() {
        let v = Gen::new(1101).text(ALNUM, 24);
        let texts = [
            format!("$ curl -s -u deploy:{v} https://api.example.test/v1"),
            format!("curl https://api.example.test/v1 \\\n  --user 'deploy:{v}'"),
        ];
        f_b11a_stored_through_both_channels(&texts, &v, "curl-user-password", "docker run -u 1000:1000 app");
    }

    #[test]
    fn f_b11a_a_mysql_dash_p_password_is_not_stored() {
        let v = Gen::new(1102).text(ALNUM, 24);
        let texts = [format!("$ mysqldump -u root -p{v} app_db > a.sql"), format!("mariadb -h db -u root -p\"{v}\" app_db")];
        f_b11a_stored_through_both_channels(&texts, &v, "mysql-password", "ssh -p 22 host && mkdir -p build");
    }

    #[test]
    fn f_b11a_a_password_after_a_space_is_not_stored() {
        let v = Gen::new(1103).text(ALNUM, 24);
        let texts = [format!("$ docker login -u someone --password {v} registry.example.test"), format!("tool --db-password '{v}'")];
        f_b11a_stored_through_both_channels(&texts, &v, "secret-assignment", "docker login --password-stdin registry.example.test");
    }

    #[test]
    fn f_b11a_a_netrc_password_is_not_stored() {
        let v = Gen::new(1104).text(ALNUM, 24);
        let texts = [format!("machine api.example.test\n  login someone\n  password {v}\n"), format!("default login anonymous password \"{v}\"")];
        f_b11a_stored_through_both_channels(&texts, &v, "netrc-password", "the default password is in the vault");
    }

    #[test]
    fn f_b11a_an_sql_password_literal_is_not_stored() {
        let v = Gen::new(1105).text(ALNUM, 24);
        let texts = [format!("CREATE ROLE app LOGIN PASSWORD '{v}';"), format!("psql -c \"alter role app password '{v}'\"")];
        f_b11a_stored_through_both_channels(&texts, &v, "secret-assignment", "ALTER ROLE app PASSWORD NULL;");
    }

    #[test]
    fn f_b11a_an_identified_by_literal_is_not_stored() {
        let v = Gen::new(1106).text(ALNUM, 24);
        let texts = [
            format!("CREATE USER 'app'@'%' IDENTIFIED BY '{v}';"),
            format!("alter user app identified with caching_sha2_password by \"{v}\";"),
        ];
        f_b11a_stored_through_both_channels(&texts, &v, "secret-assignment", "CREATE USER 'app'@'%' IDENTIFIED BY RANDOM PASSWORD;");
    }

    #[test]
    fn f_b11a_a_pass_shell_name_s_value_is_not_stored() {
        let v = Gen::new(1107).text(ALNUM, 24);
        let texts = [format!("export DB_PASS={v}"), format!("docker run -e RABBITMQ_DEFAULT_PASS='{v}' app")];
        f_b11a_stored_through_both_channels(&texts, &v, "secret-assignment", "bypass=1 compass=north FIRST_PASS: u32");
        // The same rule names the keys of a structured response, so a string
        // under such a key is removed whole (cost: `FIRST_PASS` as a key).
        let (body, counts) = stored(json!({"env": {"DB_PASS": format!("{v} x"), "FIRST_PASS": "1 9", "HOME_DIR": "deploy"}}));
        assert_eq!((body.as_str(), counts), ("deploy redacted", json!({"secret-assignment": 2})));
    }

    #[test]
    fn f_b11a_a_mysql_pwd_value_is_not_stored() {
        let v = Gen::new(1108).text(ALNUM, 24);
        let texts = [format!("$ MYSQL_PWD={v} mysql -u root app_db"), format!("export MYSQL_PWD=\"{v}\"")];
        f_b11a_stored_through_both_channels(&texts, &v, "secret-assignment", "PWD=/some/dir OLDPWD=/some/dir");
        let (body, counts) = stored(json!({"env": {"MYSQL_PWD": format!("{v} x"), "PWD": "/deploy"}}));
        assert_eq!((body.as_str(), counts), ("deploy redacted", json!({"secret-assignment": 1})));
    }

    #[test]
    fn f_b11a_the_attack_round_shapes_are_not_stored() {
        // F-B11a attack round: a quoted curl password alone (L1), a mysql
        // program after `&&` (R1), a `.netrc` password that starts with a
        // symbol (L5) and Docker's `-p` (L7), each with a near miss from
        // the same round that must stay.
        let v = Gen::new(1109).text(ALNUM, 24);
        let curl = [format!("curl -u admin:'{v}' https://x.test")];
        f_b11a_stored_through_both_channels(&curl, &v, "curl-user-password", "curl -u admin https://x.test");
        let mysql = [format!("cd /srv && mysql -u root -p{v} app")];
        f_b11a_stored_through_both_channels(&mysql, &v, "mysql-password", "gcc -I/usr/include/mysql main.c -pthread -o app");
        let netrc = [format!("machine api.example.test login someone password ${v}")];
        f_b11a_stored_through_both_channels(&netrc, &v, "netrc-password", "My machine login password expired yesterday, so I reset it.");
        let docker = [format!("docker login -u someone -p {v} registry.example.test")];
        f_b11a_stored_through_both_channels(&docker, &v, "secret-assignment", "pg_dump --no-password appdb > backup.sql");
    }

    #[test]
    fn f_b11b_the_shapes_are_not_stored_through_either_channel() {
        // Bug F-B11b (the New check): each shape, its value built here, is
        // stored through the real `prepare` as a prompt and as a `Bash`
        // result; no 8 characters in a row of the value are in the body or
        // the trace, and the trace counts the rule. Each near miss comes back
        // byte for byte as a prompt, and neither channel counts a rule for it.
        let v = Gen::new(1201).text(ALNUM, 24);
        // A value of `key-assignment`'s shape that holds `v`'s pieces.
        let k = format!("{}7{}", &v[..12], &v[12..]);
        let cases: Vec<(Vec<String>, &str, &str)> = vec![
            (vec![format!("{{\\\"password\\\":\\\"{v}\\\"}}")], "secret-assignment", "{\\\"password\\\":\\\"\\\"}"),
            (vec![format!("'password' => '{v}',")], "secret-assignment", "Token => 1"),
            (vec![format!("{{ :api_key => \"{v}\" }}")], "secret-assignment", "Error::Token => \"Token\","),
            (vec![format!("<password>{v}</password>"), format!("<ns:Password>\n  {v}\n</ns:Password>")], "secret-assignment", "the <password> tag"),
            (vec![format!("<add key=\"DbPassword\" value=\"{v}\"/>")], "secret-assignment", "<add key=\"Timeout\" value=\"30\"/>"),
            (vec![format!("\"authKey\": \"{k}\"")], "key-assignment", "\"cacheKey\": \"AbCdEfGh12345678Zq9xWv8u\""),
            (vec![format!("signingKey = \"{k}\"")], "key-assignment", "signingKey = getKey(kid)"),
            (vec![format!("APP_KEY=base64:{v}{v}=")], "key-assignment", "APP_KEY=base64:"),
            (vec![format!("requests.get(url, auth=(\"user\", \"{v}\"))")], "python-auth-password", "auth=(\"user\", password)"),
            (vec![format!("db:\n  password: |\n    {v}\n  user: app\n")], "yaml-secret-block", "password: |"),
            (vec![format!("{{\"command\": \"mysql -u root -p\\\"{v}\\\" app\"}}")], "mysql-password", "mysql -u root -p\\\"\\\" app"),
            (vec![format!("curl -u \\\"admin:{v}\\\" https://x.test")], "curl-user-password", "curl -u \\\"admin\\\" https://x.test"),
            (vec![format!("{{\"netrc\": \"machine h.test login u password \\\"{v}\\\"\"}}")], "netrc-password", "the default password is in the vault"),
            (vec![format!("IDENTIFIED BY \\\"{v}\\\"")], "secret-assignment", "IDENTIFIED BY \\\"\\\""),
        ];
        for (texts, rule, near) in cases {
            f_b11a_stored_through_both_channels(&texts, &v, rule, near);
        }
    }

    #[test]
    fn f_b11b_every_shape_in_one_text_is_not_stored() {
        // Every F-B11b shape in one prompt and in one `Bash` result, each
        // with its own value, through the real `prepare`: no 8 characters in
        // a row of any value are stored in the body or the trace, and the
        // trace counts each rule that reads them.
        let g = Gen::new(1203);
        let v: Vec<String> = (0..14).map(|_| g.text(ALNUM, 24)).collect();
        // A value of `key-assignment`'s shape that holds `v[n]`'s pieces.
        let k = |n: usize| format!("{}7{}", &v[n][..12], &v[n][12..]);
        let text = [
            format!("{{\\\"password\\\":\\\"{}\\\"}}", v[0]),
            format!("'password' => '{}',", v[1]),
            format!("{{ :api_key => \"{}\" }}", v[2]),
            format!("<password>{}</password>", v[3]),
            format!("<add key=\"DbPassword\" value=\"{}\"/>", v[4]),
            format!("\"authKey\": \"{}\"", k(5)),
            format!("signingKey = \"{}\"", k(6)),
            format!("APP_KEY=base64:{}{}=", v[7], v[7]),
            format!("requests.get(url, auth=(\"user\", \"{}\"))", v[8]),
            format!("db:\n  password: |\n    {}\n  user: app", v[9]),
            format!("mysql -u root -p\\\"{}\\\" app", v[10]),
            format!("curl -u \\\"admin:{}\\\" https://x.test", v[11]),
            format!("machine h.test login u password \\\"{}\\\"", v[12]),
            format!("IDENTIFIED BY \\\"{}\\\"", v[13]),
        ]
        .join("\n");
        let rules = ["secret-assignment", "key-assignment", "curl-user-password", "mysql-password", "netrc-password", "python-auth-password", "yaml-secret-block"];
        for (input, channel) in [(prompt_input("p-all", &text), Channel::Prompt), (tool_input("t-all", "Bash", "history", &text), Channel::Tool)] {
            let prepared = prepare(&input, channel).expect("prepare");
            let Prepared::Event { body, trace, .. } = &prepared else { panic!("{prepared:?}") };
            for value in &v {
                assert!(!holds_part(body, value) && !holds_part(trace, value), "{channel:?}: {body:?} {trace}");
            }
            let trace: serde_json::Value = serde_json::from_str(trace).expect("trace");
            for rule in rules {
                assert!(trace["redactions"][rule].as_u64() >= Some(1), "{rule} {channel:?}: {trace}");
            }
        }
    }

    #[test]
    fn f_b11b_the_recorder_s_secret_keys_are_unchanged() {
        // The recorder asks `secret-assignment` which object keys name a
        // secret (F-B11a's lesson). F-B11b adds forms to that rule, not
        // names, and adds names to `key-assignment`, which the recorder does
        // not ask: a string under `DbPassword` is removed whole, as on
        // `main`, while one under `authKey`, `signingKey` or `APP_KEY` is
        // stored, as one under a `_key` name has been since F-51.12 (stated
        // in §11 of docs/intentions-v1.md).
        let v = Gen::new(1202).text(ALNUM, 24);
        let (body, counts) = stored(json!({"env": {"DbPassword": format!("{v} x"), "authKey": "qa1", "signingKey": "qb2", "APP_KEY": "qc3", "HOME_DIR": "deploy"}}));
        assert_eq!((body.as_str(), counts), ("deploy qa1 qb2 qc3 redacted", json!({"secret-assignment": 1})));
    }

    #[test]
    fn f_b11b_attack_round_the_new_forms_are_not_stored_through_either_channel() {
        // F-B11b's attack round (2026-12-25), the forms fixed in this PR,
        // through the real `prepare` as a prompt and as a `Bash` result,
        // each with a near miss from the same round that must stay.
        let v = Gen::new(1301).text(ALNUM, 24);
        let k = format!("{}7{}", &v[..12], &v[12..]);
        let cases: Vec<(Vec<String>, &str, &str)> = vec![
            (
                vec![format!("db:\n+  password: |\n+    {v}\n   user: app\n"), format!("     2\t  password: |\n     3\t    {v}\n"), format!("config.yml:12:  password: |\nconfig.yml-13-    {v}\n")],
                "yaml-secret-block",
                "db:\n+  password: |\n+  user: app\n",
            ),
            (
                vec![format!("<property name=\"password\" value=\"{v}\"/>"), format!("<entry key=\"password\">{v}</entry>"), format!("<password >{v}</password >")],
                "secret-assignment",
                "<TokenProvider>{children}</TokenProvider>",
            ),
            (vec![format!("'signing_key' => '{k}',")], "key-assignment", "designKey: \"header_logo_2024_v2x\""),
            (vec![format!("client = httpx.Client(auth=httpx.BasicAuth(\"u\", \"{v}\"))")], "python-auth-password", "BasicAuth(user, password)"),
            (vec![format!("{{\\\"password\\\":\\\"ab\\\\\\\"{v}\\\"}}")], "secret-assignment", "'password' => 'required|string|min:8|confirmed',"),
        ];
        for (texts, rule, near) in cases {
            f_b11a_stored_through_both_channels(&texts, &v, rule, near);
        }
    }

    #[test]
    fn f_b11b_attack_round_yaml_headers_are_prepared_in_bounded_time() {
        // S1 (attack round, 2026-12-25) through the real `prepare`: a
        // megabyte of secret-named YAML block headers, tags and anchors
        // among them, took the branch 3.4 s as a prompt and 7.6 to 9.2 s as
        // a tool result, past the hook's 5 s. With a quarter of that (the
        // cost is per header line), each channel must take under 8 s in a
        // debug build.
        let names = ["password", "token", "api_key", "'passwd'", "client_secret.v"];
        let headers = ["|", ">", "|-", ">+2", "|2-", "!!str |", "&a >", "| # c"];
        let g = Gen::new(35);
        let mut text = String::new();
        while text.len() < 256 * 1024 {
            if g.below(10) > 0 {
                text.push_str(&" ".repeat(g.below(18)));
                text.push_str(names[g.below(names.len())]);
                text.push_str(": ");
                text.push_str(headers[g.below(headers.len())]);
            }
            text.push('\n');
        }
        text.truncate(256 * 1024);
        for (input, channel) in [(prompt_input("p-yaml", &text), Channel::Prompt), (tool_input("t-yaml", "Bash", "cat values.yaml", &text), Channel::Tool)] {
            let started = std::time::Instant::now();
            let prepared = prepare(&input, channel).expect("prepare");
            assert!(matches!(prepared, Prepared::Event { .. }), "{channel:?}");
            assert!(started.elapsed() < std::time::Duration::from_secs(8), "{channel:?}: {:?}", started.elapsed());
        }
    }

    #[test]
    fn f_b11b_review_settings_text_goes_and_android_strings_and_laravel_casts_stay() {
        // F-B11b's senior review (2026-12-25), B1 and B2 through the real
        // `prepare`: the element text of a settings element and a `=>` value
        // behind a bare `_key` name are not stored; an Android string
        // resource and a Laravel cast or password broker are stored as
        // written, with no redaction counted, through either channel.
        let v = Gen::new(1401).text(ALNUM, 24);
        let k = format!("{}7{}", &v[..12], &v[12..]);
        let near = [
            "<string name=\"invalid_password\">Password must be at least 8 characters</string>",
            "<string name=\"prompt_password\">Password</string>",
            "'password' => 'hashed',",
            "'defaults' => ['guard' => 'web', 'passwords' => 'users'],",
        ];
        for near in near {
            f_b11a_stored_through_both_channels(&[format!("<property name=\"hibernate.connection.password\">{v}</property>"), format!("<prop key=\"password\">{v}</prop>")], &v, "secret-assignment", near);
            f_b11a_stored_through_both_channels(&[format!("my %c = (signing_key => '{k}');")], &k, "key-assignment", near);
        }
    }

    #[test]
    fn f_b11c_the_cloud_and_config_shapes_are_not_stored_through_either_channel() {
        // Bug F-B11c (the New check): each shape, its value built here, is
        // stored through the real `prepare` as a prompt and as a `Bash`
        // result; no 8 characters in a row of the value are in the body or
        // the trace, and the trace counts the rule. Each near miss comes back
        // byte for byte as a prompt, and neither channel counts a rule for it.
        const BASE64: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let base64 = |bytes: &[u8]| -> String {
            bytes
                .chunks(3)
                .flat_map(|chunk| {
                    let n = chunk.iter().fold(0u32, |acc, b| (acc << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
                    (0..4).map(move |i| if i <= chunk.len() { BASE64.as_bytes()[((n >> (18 - 6 * i)) & 63) as usize] as char } else { '=' })
                })
                .collect()
        };
        let g = Gen::new(1310);
        let v = format!("{}7", g.text(ALNUM, 23));
        let pem = |label: &str| format!("-----BEGIN {label}-----\n{}\n{}\n-----END {label}-----\n", g.text(BASE64, 64), g.text(BASE64, 64));
        let key = base64(pem("RSA PRIVATE KEY").as_bytes());
        let cert = base64(pem("CERTIFICATE").as_bytes());
        let sig = format!("{}%2B{}%3D", g.text(ALNUM, 21), g.text(ALNUM, 21));
        let auth = base64(format!("ci-bot:{v}").as_bytes());
        let (x, d) = (g.text(ALNUM, 43), g.text(ALNUM, 43));
        let id = format!("AKIA{}", g.text("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", 16));
        let secret = g.text(BASE64, 40);
        let cases: Vec<(Vec<String>, &str, &str, String)> = vec![
            (vec![format!("    client-key-data: {key}"), format!("data:\n  tls.key: {key}\n")], &key, "base64-private-key", format!("    client-certificate-data: {cert}")),
            (
                vec![format!("https://acct1.blob.core.windows.net/files/a.csv?sv=2022-11-02&sr=b&sp=r&sig={sig}")],
                &sig,
                "azure-sas-signature",
                "https://cdn.example.test/a.png?sig=abc123&w=200".to_string(),
            ),
            (
                vec![format!("{{\"auths\":{{\"registry.example.test\":{{\"auth\":\"{auth}\"}}}}}}"), format!("{{\n\t\"auths\": {{\n\t\t\"ghcr.io\": {{\n\t\t\t\"auth\": \"{auth}\"\n\t\t}}\n\t}}\n}}")],
                &auth,
                "docker-config-auth",
                "{\"auths\": {\"ghcr.io\": {\"auth\": \"none\"}}}".to_string(),
            ),
            (vec![format!("Cookie: theme=dark; sessionid={v}"), format!("Set-Cookie: PHPSESSID={v}; Path=/; HttpOnly")], &v, "session-cookie", "Cookie: theme=dark; lang=en-GB".to_string()),
            (
                vec![format!("{{\"kty\":\"EC\",\"crv\":\"P-256\",\"x\":\"{x}\",\"d\":\"{d}\"}}")],
                &d,
                "jwk-private-key",
                format!("{{\"kty\":\"EC\",\"crv\":\"P-256\",\"x\":\"{x}\"}}"),
            ),
            (vec![format!("Access key ID,Secret access key\n{id},{secret}\n")], &secret, "aws-secret-access-key", format!("id,checksum\n1,{}\n", g.text("0123456789abcdef", 40))),
            (vec![format!("Driver={{ODBC Driver 18 for SQL Server}};Server=db1;Uid=sa;Pwd={v};Encrypt=yes;")], &v, "odbc-password", "cd /srv; PWD=/srv ls".to_string()),
            (
                vec![format!("env:\n- name: DB_PASSWORD\n  value: {v}\n"), format!("\"env\": [{{\"name\": \"API_KEY\", \"value\": \"{v}\"}}]")],
                &v,
                "name-value-secret",
                "env:\n- name: LOG_LEVEL\n  value: debug\n".to_string(),
            ),
        ];
        for (texts, value, rule, near) in cases {
            f_b11a_stored_through_both_channels(&texts, value, rule, &near);
        }
    }

    #[test]
    fn f_b11c_a_name_value_pair_as_a_tool_result_s_members_is_still_stored() {
        // F-51.8b's known leak, which F-B11c's text rule does not reach and
        // this step leaves open (the fix is a change to `collect_strings`,
        // outside its files): a structured tool result that holds the pair
        // as two members keeps the value, as on `main`. Pinned so a fix
        // shows; the same pair written as text is removed (the test above).
        let v = Gen::new(1311).text(ALNUM, 24);
        let (body, counts) = stored(json!({"env": [{"name": "DB_PASSWORD", "value": v}]}));
        assert!(holds_part(&body, &v), "{body:?}");
        assert_eq!(counts, json!({}));
    }

    #[test]
    fn f_b11d_the_two_token_prefixes_are_not_stored_through_either_channel() {
        // Bug F-B11d (the New check): an Atlassian API token and a legacy
        // OpenAI key, each built here, are stored through the real `prepare`
        // as a prompt and as a `Bash` result; no 8 characters in a row of
        // either are in the body or the trace, and the trace counts the
        // rule. Each near miss comes back byte for byte as a prompt, and
        // neither channel counts a rule for it.
        const URLSAFE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
        let g = Gen::new(1510);
        let token = format!("ATATT3xFfGF0{}={}", g.text(URLSAFE, 171), g.text("0123456789ABCDEF", 8));
        let key = format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 20));
        f_b11a_stored_through_both_channels(
            &[format!("jira --server https://team.example.test --token {token}"), format!("{{\"email\": \"dev@example.test\", \"token\": \"{token}\"}}")],
            &token,
            "atlassian-api-token",
            "Atlassian API tokens start with ATATT3xFfGF0 (see the docs).",
        );
        f_b11a_stored_through_both_channels(
            &[format!("export OPENAI_API_KEY={key}"), format!("the old key {key} still works")],
            &key,
            "openai-key",
            "a legacy key looks like sk-...T3BlbkFJ... (51 characters)",
        );
    }

    /// Not a test. The CPU time this thread has used, in seconds (F-B11d's
    /// attack round): other tests and the machine's load do not count, as
    /// they would with `Instant`. It calls `clock_gettime` with the thread's
    /// CPU clock (16 on macOS, `_time.h`; 3 on Linux, `linux/time.h`) in the
    /// C library the standard library already links, so no crate is added.
    /// On other targets it reads wall time, which is never less.
    fn f_b11d_attack_cpu_seconds() -> f64 {
        #[cfg(all(any(target_os = "macos", target_os = "linux"), target_pointer_width = "64"))]
        {
            #[repr(C)]
            struct Timespec {
                seconds: i64,
                nanoseconds: i64,
            }
            #[cfg(target_os = "macos")]
            type ClockId = u32;
            #[cfg(target_os = "linux")]
            type ClockId = i32;
            #[cfg(target_os = "macos")]
            const THREAD_CPU: ClockId = 16;
            #[cfg(target_os = "linux")]
            const THREAD_CPU: ClockId = 3;
            extern "C" {
                fn clock_gettime(clock: ClockId, now: *mut Timespec) -> i32;
            }
            let mut now = Timespec { seconds: 0, nanoseconds: 0 };
            // SAFETY: `now` is a writable `struct timespec` (two 64-bit
            // fields on these targets), and the clock is the platform's
            // thread CPU clock.
            let done = unsafe { clock_gettime(THREAD_CPU, &mut now) };
            assert_eq!(done, 0, "clock_gettime");
            now.seconds as f64 + now.nanoseconds as f64 / 1e9
        }
        #[cfg(not(all(any(target_os = "macos", target_os = "linux"), target_pointer_width = "64")))]
        {
            static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
        }
    }

    #[test]
    fn f_b11d_attack_nested_lines_cost_little_cpu_through_the_recorder() {
        // F-B11d's attack round, S1 and S2: lines of about 1 KB of glued
        // `sk-` units ending in a legacy key, through `prepare`, as a
        // megabyte prompt, as a megabyte `Bash` result, and as the keys of a
        // structured result near the 4 MiB hook limit (the recorder asks
        // `redact` about each key up to three times, outside the 1 MiB
        // limit). Each is timed against a control of the same size and
        // output: each line starts with `sk-` and its units are written with
        // `xk-`, so one match takes the whole line and nothing nests inside
        // it. The nested input may cost at most 0.3 s of this thread's CPU
        // time per megabyte of input more than its control: at `b19ecdd` it
        // cost 0.86, 1.80 and 11.5 s more (0.86, 1.80 and 2.7 s per MB) in a
        // test build at load 25 to 41, and with the fix it is within 0.1 s
        // of its control (3.2 s for the structured one).
        let g = Gen::new(1521);
        let units = ["sk-", "sk-_", "-sk-", "sk--", "_sk-"];
        let line = || {
            let mut line: String = (0..263).map(|_| units[g.below(units.len())]).collect();
            line.push_str(&format!("sk-{}T3BlbkFJ{}", g.text(ALNUM, 20), g.text(ALNUM, 20)));
            line
        };
        let mut lines = Vec::new();
        let mut size = 0;
        while size < HOOK_INPUT_MAX_BYTES - 32_768 {
            let line = line();
            size += line.len() + 6;
            lines.push(line);
        }
        let inputs = |lines: &[String]| {
            let mut text = String::new();
            for line in lines {
                if text.len() >= 1_000_000 - 2_000 {
                    break;
                }
                text.push_str(line);
                text.push('\n');
            }
            let keys: serde_json::Map<String, serde_json::Value> = lines.iter().map(|line| (line.clone(), json!(0))).collect();
            let structured = json!({"session_id": "ses_1", "tool_use_id": "t-keys", "cwd": "/w/proj",
                                    "hook_event_name": "PostToolUse", "tool_name": "mcp__data__get",
                                    "tool_input": {}, "tool_response": serde_json::Value::Object(keys)})
            .to_string()
            .into_bytes();
            assert!(structured.len() <= HOOK_INPUT_MAX_BYTES, "{}", structured.len());
            [
                ("prompt", prompt_input("p-nested", &text), Channel::Prompt),
                ("Bash result", tool_input("t-nested", "Bash", "cat lines", &text), Channel::Tool),
                ("structured keys", structured, Channel::Tool),
            ]
        };
        let control: Vec<String> = lines.iter().map(|line| {
            let (units, key) = line.split_at(line.len() - 51);
            format!("sk-{}{key}", units.replace("sk-", "xk-"))
        }).collect();
        for ((name, input, channel), (_, plain, _)) in inputs(&lines).into_iter().zip(inputs(&control)) {
            let started = f_b11d_attack_cpu_seconds();
            let prepared = prepare(&plain, channel).expect("prepare");
            let base = f_b11d_attack_cpu_seconds() - started;
            assert!(matches!(prepared, Prepared::Event { .. }), "{name} control");
            let started = f_b11d_attack_cpu_seconds();
            let prepared = prepare(&input, channel).expect("prepare");
            let spent = f_b11d_attack_cpu_seconds() - started;
            assert!(matches!(prepared, Prepared::Event { .. }), "{name}");
            let megabytes = input.len() as f64 / 1e6;
            assert!(spent - base < 0.3 * megabytes, "{name}: {spent:.3} s of CPU, control {base:.3} s, {megabytes:.2} MB");
        }
    }

    #[test]
    fn f_b11e1_the_command_line_and_sql_shapes_are_not_stored_through_either_channel() {
        // Bug F-B11e1 (the New check): each shape, its value built here, is
        // stored through the real `prepare` as a prompt and as a `Bash`
        // result; no 8 characters in a row of the value are in the body or
        // the trace, and the trace counts the rule. Each near miss comes
        // back byte for byte as a prompt, and neither channel counts a rule
        // for it.
        let v = Gen::new(1601).text(ALNUM, 24);
        let cases: Vec<(Vec<String>, &str, &str)> = vec![
            (vec![format!("CREATE LOGIN app WITH PASSWORD = N'{v}';")], "secret-assignment", "SELECT N'abc' AS name;"),
            (
                vec![format!("SET PASSWORD FOR 'app'@'%' = PASSWORD('{v}');"), format!("CREATE USER app@'%' IDENTIFIED VIA ed25519 USING PASSWORD('{v}');")],
                "sql-password",
                "{!! Form::password('password') !!}",
            ),
            (vec![format!("ALTER USER USER() IDENTIFIED BY RANDOM PASSWORD REPLACE '{v}';")], "sql-password", "replace 'foo' with 'bar'"),
            (vec![format!("./tool -password {v} -host db1"), format!("app --adminPassword {v}")], "secret-assignment", "pg_dump --no-password appdb"),
            (
                vec![format!("$env:DB_PASS = \"{v}\""), format!("FROM mysql:8\nENV MYSQL_PWD {v}"), format!("setenv DB_PASS {v}"), format!("set -gx DB_PASS {v}"), format!("$Env:MYSQL_PWD = '{v}'")],
                "shell-secret-setting",
                "ENV NODE_ENV production",
            ),
            (
                vec![format!("docker compose exec db mysql -uroot -p{v} app"), format!("ssh db1 mysql -uroot -p{v} app"), format!("timeout 10 mysql -p{v} app")],
                "wrapped-mysql-password",
                "docker run -d --name mysql -p3306:3306 mysql:8",
            ),
            (vec![format!("mysql -uroot -p-{v} app"), format!("mysql -p\\%{v} app")], "mysql-password", "mysql -u root -p$MYSQL_PWD app"),
            (vec![format!("curl -u admin:={v} https://x.example.test")], "curl-user-password", "curl -u admin:$TOKEN https://x.example.test"),
            (vec![format!("aws configure set aws_secret_access_key {v}")], "shell-secret-setting", "aws configure set region us-east-1"),
        ];
        for (texts, rule, near) in cases {
            f_b11a_stored_through_both_channels(&texts, &v, rule, near);
        }
    }
}
