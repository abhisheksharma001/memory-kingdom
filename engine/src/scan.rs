//! The self-scan behind `delete` (P13 feature 1): find windows of deleted text in the
//! bytes of `coding.db`, `coding.db-wal` and `coding.db-shm`, and prove the search can
//! both find and not find. Built in IP-4; IP-5 wires it into `delete`
//! (`delete::delete_and_index` builds the index, `fieldjay-coding` scans).
//!
//! n8n analogy: a check node at the end of the workflow. Earlier nodes (the text
//! windows, the drop of windows a kept row also holds) build a lookup table in memory;
//! this node streams the three files past that table and counts matches. The controls
//! are two extra test items fed through the same node: one that must match and one
//! that must not.
//!
//! How it works:
//! 1. Each stored text (bytes) is cut into 16-byte windows at stride 8 from byte 0,
//!    plus one window ending at the last byte (no duplicate when the stride already
//!    ends there). A window with fewer than 6 distinct byte values is counted as
//!    low-variety and not indexed. A text under 16 bytes is counted as too short.
//! 2. Windows are indexed by a polynomial rolling hash modulo 2^61 - 1. The index
//!    keeps (text number, offset) into the held texts. Every hash hit is compared
//!    byte for byte, so a collision is never a find.
//! 3. `WindowIndex::drop_kept` rolls the same hash over a value that stays in the
//!    database and drops every indexed window found there. No set of kept windows
//!    is built.
//! 4. `Scanner::scan` reads a stream in chunks that overlap by 15 bytes, so a window
//!    across a chunk edge is found once and nothing in the overlap counts twice. It
//!    counts; it never copies found bytes out.
//! 5. Controls go through the same index and the same pass: the SQLite header must be
//!    found in `coding.db`, a window of a kept body (if the caller supplies one) must
//!    be found in `coding.db`, and a window the caller supplies and never wrote must
//!    be found in none of the three files.
//! 6. `verify_index` turns the counts into a `Verdict`. It first runs a fixed probe
//!    through the same scanner: about a mebibyte of zero bytes, then the SQLite header, so
//!    the header sits at a non-zero offset that crosses the default chunk edge. The probe
//!    must find the header once and nothing else. Without it the header control (offset 0
//!    of `coding.db`) would never exercise the rolling step, and a broken roll could pass
//!    a file that still holds deleted text. The inner `verify` takes any `&dyn Scanner`, so
//!    a test can plug in a scanner that finds nothing or finds everything; it is not
//!    public, so stats from one index cannot be paired with another's scanner.
//!
//! Readers, not paths: the library takes `impl Read` streams. IP-5 must open
//! `coding.db`, `coding.db-wal` and `coding.db-shm` while its SQLite connection is
//! still open, and close those descriptors only after the connection is dropped: a
//! `close()` of any descriptor on these files while a connection is open in the same
//! process cancels that process's POSIX locks (sqlite.org/howtocorrupt.html, section
//! 2.2), and closing the last connection checkpoints and deletes `-wal` and `-shm`.
//! A handle opened before the drop still reads the old bytes.
//!
//! Rules (P13 rules 2 and 3): text and windows live in memory only. No type here that
//! holds them is `Debug` or `Display`, nothing is printed or written, and the output
//! types hold counts and file names only. Memory is not wiped on drop: that is owner
//! decision D-4.

use std::io::{self, Read};

/// Bytes in one window.
pub const WINDOW: usize = 16;
/// Distance between window starts when a text is cut.
pub const STRIDE: usize = 8;
/// A window with fewer different byte values than this is low-variety and not indexed.
pub const MIN_DISTINCT: usize = 6;
/// Bytes kept from the end of one chunk to the start of the next (window - 1).
pub const OVERLAP: usize = WINDOW - 1;
/// New bytes read per chunk. Only tests change it: the probe proves the rolling step at
/// this size, and at chunk size 1 the roll would never run.
pub const DEFAULT_CHUNK: usize = 1 << 20;
/// The smallest base `IndexBuilder::new` accepts. Smaller bases make a weak hash.
pub const MIN_BASE: u64 = 256;
/// The first 16 bytes of every SQLite database file: the positive control for `coding.db`.
pub const SQLITE_HEADER: [u8; WINDOW] = *b"SQLite format 3\0";
/// File names used in a `Verdict`.
pub const DB_NAME: &str = "coding.db";
pub const WAL_NAME: &str = "coding.db-wal";
pub const SHM_NAME: &str = "coding.db-shm";

const MODULUS: u64 = (1 << 61) - 1;

/// Whether a stored text is an event body or one of its metadata values
/// (`trace_ids`, `session_id`, `task_id`). The caller tags it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextKind {
    Body,
    Metadata,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Body = 0,
    Metadata = 1,
    Header = 2,
    KeptBody = 3,
    Negative = 4,
}

impl Class {
    fn is_control(self) -> bool {
        !matches!(self, Class::Body | Class::Metadata)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScanError {
    /// The hash base is under `MIN_BASE` or over 2^61 - 3. The code refuses 2^61 - 2 too: it
    /// is -1 modulo 2^61 - 1, so the hash would alternate in sign.
    DegenerateBase,
    /// A text longer than `u32::MAX` bytes, or more than `u32::MAX` texts.
    TooLarge,
}

#[derive(Clone, Copy)]
struct Entry {
    hash: u64,
    text: u32,
    offset: u32,
}

/// Counts that describe the index. No bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Stats {
    /// Windows cut from body and metadata texts, low-variety ones included.
    pub windows_made: u64,
    /// Windows with fewer than `MIN_DISTINCT` different bytes (made, not indexed).
    pub low_variety: u64,
    /// Windows removed by `drop_kept` because a kept value holds them too.
    pub dropped: u64,
    /// Texts under `WINDOW` bytes (body and metadata together), not scanned.
    pub too_short_texts: u64,
    /// Body windows the scan searches for: indexed (not low-variety) and not
    /// dropped. Zero means no window of a deleted body is looked for, whatever
    /// metadata windows are live (owner decision D-093).
    pub live_body_windows: u64,
    /// A kept-body window control was supplied.
    pub kept_control_supplied: bool,
    /// A negative control was supplied.
    pub negative_control_supplied: bool,
}

/// What one pass over one stream found.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Bytes read.
    pub size: u64,
    /// Positions where a live body window matched.
    pub body: u64,
    /// Positions where a live metadata window matched.
    pub metadata: u64,
    /// Positions where the SQLite header matched.
    pub header: u64,
    /// Positions where the kept-body control matched.
    pub kept_body: u64,
    /// Positions where the negative control matched.
    pub negative: u64,
}

/// Something that counts matches in a stream. `WindowIndex` is the real one; tests
/// plug in a blind one and a match-all one to show `verify` rejects them.
pub trait Scanner {
    fn scan(&self, reader: &mut dyn Read) -> io::Result<Counts>;
}

// ---- hash ------------------------------------------------------------------------

fn reduce(x: u128) -> u64 {
    let lo = (x & MODULUS as u128) as u64;
    let hi = (x >> 61) as u64;
    let mut r = lo + hi;
    r = (r & MODULUS) + (r >> 61);
    if r >= MODULUS {
        r -= MODULUS;
    }
    r
}

fn mulmod(a: u64, b: u64) -> u64 {
    reduce(a as u128 * b as u128)
}

fn add_byte(h: u64, byte: u8) -> u64 {
    let r = h + byte as u64;
    if r >= MODULUS {
        r - MODULUS
    } else {
        r
    }
}

fn window_hash(window: &[u8], base: u64) -> u64 {
    window.iter().fold(0, |h, &b| add_byte(mulmod(h, base), b))
}

/// base^(WINDOW - 1): the weight of the byte that leaves the window.
fn leaving_weight(base: u64) -> u64 {
    (1..WINDOW).fold(1, |p, _| mulmod(p, base))
}

fn roll(h: u64, out: u8, incoming: u8, base: u64, weight: u64) -> u64 {
    let without = h + MODULUS - mulmod(out as u64, weight);
    let without = if without >= MODULUS { without - MODULUS } else { without };
    add_byte(mulmod(without, base), incoming)
}

/// Calls `f(hash, window)` for every 16-byte window of `data`, in order.
fn each_window(data: &[u8], base: u64, weight: u64, mut f: impl FnMut(u64, &[u8])) {
    if data.len() < WINDOW {
        return;
    }
    let mut h = window_hash(&data[..WINDOW], base);
    for i in 0..=data.len() - WINDOW {
        f(h, &data[i..i + WINDOW]);
        if i + WINDOW < data.len() {
            h = roll(h, data[i], data[i + WINDOW], base, weight);
        }
    }
}

/// A text whose length, or a text count, does not fit the `u32` fields of an entry.
fn too_large(text_len: usize, text_count: usize) -> bool {
    u32::try_from(text_len).is_err() || u32::try_from(text_count).is_err()
}

/// Window start offsets for a text of `len` bytes: stride 8 from 0, plus one ending at the last byte.
fn window_offsets(len: usize) -> impl Iterator<Item = usize> {
    let last = len.checked_sub(WINDOW);
    let strided = last.into_iter().flat_map(|last| (0..=last).step_by(STRIDE));
    let tail = last.filter(|last| last % STRIDE != 0);
    strided.chain(tail)
}

fn distinct_bytes(window: &[u8]) -> usize {
    let mut seen = [false; 256];
    for &b in window {
        seen[b as usize] = true;
    }
    seen.iter().filter(|&&s| s).count()
}

// ---- building the index ----------------------------------------------------------

/// Collects the deleted texts and the controls, then `build`s the lookup.
pub struct IndexBuilder {
    base: u64,
    texts: Vec<Box<[u8]>>,
    classes: Vec<Class>,
    entries: Vec<Entry>,
    stats: Stats,
}

impl IndexBuilder {
    /// `base` is the hash base for this run (IP-5 draws it from SQLite `randomblob`).
    /// A base under `MIN_BASE` (256) or over 2^61 - 3 is refused (2^61 - 2 is -1 modulo
    /// 2^61 - 1, and larger values are not below the modulus).
    pub fn new(base: u64) -> Result<Self, ScanError> {
        if !(MIN_BASE..MODULUS - 1).contains(&base) {
            return Err(ScanError::DegenerateBase);
        }
        Ok(Self::with_base(base))
    }

    /// Tests only: any base, to force hash collisions.
    #[cfg(test)]
    fn new_forced(base: u64) -> Self {
        Self::with_base(base)
    }

    fn with_base(base: u64) -> Self {
        let mut builder = IndexBuilder {
            base,
            texts: Vec::new(),
            classes: Vec::new(),
            entries: Vec::new(),
            stats: Stats::default(),
        };
        builder.push_control(Class::Header, SQLITE_HEADER);
        builder
    }

    fn push_control(&mut self, class: Class, window: [u8; WINDOW]) {
        let text = self.texts.len() as u32;
        self.entries.push(Entry { hash: window_hash(&window, self.base), text, offset: 0 });
        self.texts.push(Box::new(window));
        self.classes.push(class);
    }

    /// Cuts `bytes` into windows and indexes them. The bytes are copied in.
    pub fn add_text(&mut self, kind: TextKind, bytes: &[u8]) -> Result<(), ScanError> {
        if bytes.len() < WINDOW {
            self.stats.too_short_texts += 1;
            return Ok(());
        }
        if too_large(bytes.len(), self.texts.len()) {
            return Err(ScanError::TooLarge);
        }
        let text = self.texts.len() as u32;
        let before = self.entries.len();
        for offset in window_offsets(bytes.len()) {
            let window = &bytes[offset..offset + WINDOW];
            self.stats.windows_made += 1;
            if distinct_bytes(window) < MIN_DISTINCT {
                self.stats.low_variety += 1;
                continue;
            }
            self.entries.push(Entry { hash: window_hash(window, self.base), text, offset: offset as u32 });
            if kind == TextKind::Body {
                self.stats.live_body_windows += 1;
            }
        }
        if self.entries.len() > before {
            self.texts.push(bytes.into());
            self.classes.push(match kind {
                TextKind::Body => Class::Body,
                TextKind::Metadata => Class::Metadata,
            });
        }
        Ok(())
    }

    /// A 16-byte window of a body that stays: it must be found in `coding.db`. A window
    /// that equals one of the probe's windows (16 zero bytes, or k zero bytes followed by
    /// the first 16 - k bytes of the SQLite header) makes `verify_index`'s probe fail,
    /// which is the safe side.
    pub fn add_kept_control(&mut self, window: [u8; WINDOW]) {
        self.stats.kept_control_supplied = true;
        self.push_control(Class::KeptBody, window);
    }

    /// A 16-byte window that was never written (random): it must be found nowhere. A window
    /// that equals one of the probe's windows (16 zero bytes, or k zero bytes followed by
    /// the first 16 - k bytes of the SQLite header) makes `verify_index`'s probe fail,
    /// which is the safe side.
    pub fn add_negative_control(&mut self, window: [u8; WINDOW]) {
        self.stats.negative_control_supplied = true;
        self.push_control(Class::Negative, window);
    }

    pub fn build(mut self) -> WindowIndex {
        self.entries.sort_unstable_by_key(|e| e.hash);
        let dropped = vec![0u64; self.entries.len().div_ceil(64)];
        // About 16 to 32 filter bits per window keeps most random positions out of the search.
        let bits = (self.entries.len() * 16).next_power_of_two().max(64);
        let filter_shift = 64 - bits.trailing_zeros();
        let mut filter = vec![0u64; bits / 64];
        for e in &self.entries {
            let slot = filter_slot(e.hash, filter_shift);
            filter[slot / 64] |= 1 << (slot % 64);
        }
        WindowIndex {
            base: self.base,
            weight: leaving_weight(self.base),
            texts: self.texts,
            classes: self.classes,
            entries: self.entries,
            dropped,
            filter,
            filter_shift,
            stats: self.stats,
            chunk: DEFAULT_CHUNK,
        }
    }
}

// ---- the index -------------------------------------------------------------------

/// The lookup: sorted (hash, text, offset) entries into the held texts, a bit per entry
/// for "dropped", a small bit table that rules most positions out before the search
/// (it can say "maybe" wrongly, never "no" wrongly), and the controls. Holds deleted
/// text: no `Debug`, no `Display`.
pub struct WindowIndex {
    base: u64,
    weight: u64,
    texts: Vec<Box<[u8]>>,
    classes: Vec<Class>,
    entries: Vec<Entry>,
    dropped: Vec<u64>,
    filter: Vec<u64>,
    filter_shift: u32,
    stats: Stats,
    chunk: usize,
}

/// Which bit of the filter a hash sets: the top bits of hash * a fixed odd constant.
fn filter_slot(hash: u64, shift: u32) -> usize {
    (hash.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> shift) as usize
}

impl WindowIndex {
    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// New bytes read per chunk (at least 1). Tests use small values to put chunk edges
    /// inside windows.
    #[cfg(test)]
    fn set_chunk_size(&mut self, chunk: usize) {
        self.chunk = chunk.max(1);
    }

    fn is_dropped(&self, i: usize) -> bool {
        (self.dropped[i / 64] >> (i % 64)) & 1 == 1
    }

    fn class_of(&self, i: usize) -> Class {
        self.classes[self.entries[i].text as usize]
    }

    fn bytes_of(&self, i: usize) -> &[u8] {
        let e = &self.entries[i];
        let start = e.offset as usize;
        &self.texts[e.text as usize][start..start + WINDOW]
    }

    /// Indexes of live entries whose hash is `h` and whose bytes equal `window`.
    fn matches<'a>(&'a self, h: u64, window: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
        let slot = filter_slot(h, self.filter_shift);
        let maybe = (self.filter[slot / 64] >> (slot % 64)) & 1 == 1;
        let (start, end) = if maybe {
            (self.entries.partition_point(|e| e.hash < h), self.entries.len())
        } else {
            (0, 0)
        };
        (start..end)
            .take_while(move |&i| self.entries[i].hash == h)
            .filter(move |&i| !self.is_dropped(i) && self.bytes_of(i) == window)
    }

    /// Drops every indexed window that `value` (a value that stays in the database) also
    /// holds, byte for byte, and returns how many were dropped now. Controls are never dropped.
    pub fn drop_kept(&mut self, value: &[u8]) -> u64 {
        let mut found = Vec::new();
        each_window(value, self.base, self.weight, |h, window| {
            found.extend(self.matches(h, window).filter(|&i| !self.class_of(i).is_control()));
        });
        let mut newly = 0;
        for i in found {
            if !self.is_dropped(i) {
                self.dropped[i / 64] |= 1 << (i % 64);
                newly += 1;
                if self.class_of(i) == Class::Body {
                    self.stats.live_body_windows -= 1;
                }
            }
        }
        self.stats.dropped += newly;
        newly
    }

    /// Whether `value` holds at least one live window of a deleted body, byte
    /// for byte. Metadata windows and the controls do not count. It changes
    /// nothing, so it can be asked of many kept values in turn and each gets
    /// the same answer; `drop_kept` cannot be used for that, because a window
    /// it drops for one value is no longer matched for the next.
    pub fn holds_body_window(&self, value: &[u8]) -> bool {
        let mut held = false;
        each_window(value, self.base, self.weight, |h, window| {
            held = held || self.matches(h, window).any(|i| self.class_of(i) == Class::Body);
        });
        held
    }

    fn scan_chunked(&self, reader: &mut dyn Read, chunk: usize) -> io::Result<Counts> {
        let mut counts = Counts::default();
        // `buf` holds the carried overlap, then the new bytes. Every window in it ends in
        // the new part (the carry is under 16 bytes), so each window is seen once.
        let mut buf: Vec<u8> = Vec::with_capacity(OVERLAP + chunk);
        loop {
            let carry = buf.len();
            buf.resize(carry + chunk, 0);
            let n = read_full(reader, &mut buf[carry..])?;
            buf.truncate(carry + n);
            counts.size += n as u64;
            each_window(&buf, self.base, self.weight, |h, window| {
                let mut seen = 0u8;
                for i in self.matches(h, window) {
                    seen |= 1 << self.class_of(i) as u8;
                }
                if seen != 0 {
                    counts.body += ((seen >> Class::Body as u8) & 1) as u64;
                    counts.metadata += ((seen >> Class::Metadata as u8) & 1) as u64;
                    counts.header += ((seen >> Class::Header as u8) & 1) as u64;
                    counts.kept_body += ((seen >> Class::KeptBody as u8) & 1) as u64;
                    counts.negative += ((seen >> Class::Negative as u8) & 1) as u64;
                }
            });
            if n < chunk {
                return Ok(counts);
            }
            let cut = buf.len().saturating_sub(OVERLAP);
            buf.drain(..cut);
        }
    }
}

impl Scanner for WindowIndex {
    fn scan(&self, reader: &mut dyn Read) -> io::Result<Counts> {
        self.scan_chunked(reader, self.chunk)
    }
}

/// Fills `buf` unless the stream ends first; returns the bytes read.
fn read_full(reader: &mut dyn Read, buf: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match reader.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(filled)
}

// ---- the verdict -----------------------------------------------------------------

/// The three streams of one scan, in the order SQLite names them.
pub struct Files<'a> {
    pub db: &'a mut dyn Read,
    pub wal: &'a mut dyn Read,
    pub shm: &'a mut dyn Read,
}

/// One part of the verdict that failed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failure {
    /// `VACUUM` or the checkpoint did not complete.
    CompactionIncomplete,
    /// A window of a deleted body is still in a file.
    BodyFound,
    /// A window of a deleted row's `trace_ids`, `session_id` or `task_id` is still in a file.
    MetadataFound,
    /// The SQLite header was not found in `coding.db`: the scanner is blind.
    HeaderControl,
    /// The kept-body window was not found in `coding.db`.
    KeptControl,
    /// The probe (the SQLite header after a long run of zero bytes) was not found exactly
    /// once, or something else was found in it: the scanner misses windows away from the
    /// start of a file, or a control is a window of zero bytes.
    ProbeFailed,
    /// No negative control was supplied.
    NegativeControlMissing,
    /// The negative control was found: the scanner matches things that are not there.
    NegativeControlFound,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Failure::CompactionIncomplete => "compaction did not complete",
            Failure::BodyFound => "deleted body windows found",
            Failure::MetadataFound => "row leftovers found",
            Failure::HeaderControl => "positive control (SQLite header) not found",
            Failure::KeptControl => "positive control (kept body window) not found",
            Failure::ProbeFailed => "probe (header after a long run of zero bytes) failed",
            Failure::NegativeControlMissing => "negative control not supplied",
            Failure::NegativeControlFound => "negative control found",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FileReport {
    pub name: &'static str,
    pub size: u64,
    pub body_finds: u64,
    pub metadata_finds: u64,
}

/// Counts and a pass or fail. Never any bytes. The fields are private and only
/// `verify_index` builds one, so a `Verdict` with no failures always comes from a scan.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Verdict {
    /// `coding.db`, `coding.db-wal`, `coding.db-shm`, in that order.
    files: [FileReport; 3],
    stats: Stats,
    body_finds: u64,
    metadata_finds: u64,
    compaction_completed: bool,
    header_control_held: bool,
    /// The probe held: the header found once at a non-zero offset, nothing else found.
    probe_held: bool,
    /// `None` when no kept-body control was supplied.
    kept_control_held: Option<bool>,
    negative_control_held: bool,
    /// Empty only when everything held.
    failures: Vec<Failure>,
}

impl Verdict {
    /// True only when compaction completed, no body and no metadata window was found,
    /// and every control held.
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }

    /// `coding.db`, `coding.db-wal`, `coding.db-shm`, in that order.
    pub fn files(&self) -> &[FileReport; 3] {
        &self.files
    }

    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// Windows of deleted bodies found, all three files together.
    pub fn body_finds(&self) -> u64 {
        self.body_finds
    }

    /// Row leftovers (`trace_ids`, `session_id`, `task_id` windows) found, all files together.
    pub fn metadata_finds(&self) -> u64 {
        self.metadata_finds
    }

    pub fn compaction_completed(&self) -> bool {
        self.compaction_completed
    }

    pub fn header_control_held(&self) -> bool {
        self.header_control_held
    }

    /// The probe held: the header found once at a non-zero offset, nothing else found.
    pub fn probe_held(&self) -> bool {
        self.probe_held
    }

    /// `None` when no kept-body control was supplied.
    pub fn kept_control_held(&self) -> Option<bool> {
        self.kept_control_held
    }

    pub fn negative_control_held(&self) -> bool {
        self.negative_control_held
    }

    /// Empty only when everything held, in the order the parts are checked.
    pub fn failures(&self) -> &[Failure] {
        &self.failures
    }
}

/// Runs the index's scanner over the three files and decides. This is the entry point:
/// the stats come from the same index, so they cannot claim a control the scanner never
/// held. A read error is an `Err`: the caller treats it as not verified.
pub fn verify_index(index: &WindowIndex, files: Files<'_>, compaction_completed: bool) -> io::Result<Verdict> {
    verify(index, index.stats(), files, compaction_completed)
}

/// Runs the probe through `scanner`. The filler is `DEFAULT_CHUNK - 5` zero bytes, then
/// `SQLITE_HEADER`: the header starts at a non-zero offset, 5 bytes before a chunk edge
/// of the default size. It must be found once and no other class at all.
///
/// Why the filler cannot match anything else: a body or metadata window is indexed only
/// with at least `MIN_DISTINCT` different bytes, and every window of the all-zero filler
/// has just one.
/// A window that mixes zero bytes with the header's first bytes would have to equal a
/// deleted text, which would then be a find in a real file too. A control window is not
/// checked for variety, so a caller who supplies a control equal to one of the probe's
/// windows (16 zero bytes, or k zero bytes followed by the first 16 - k bytes of the
/// header) makes the probe fail. A control of any other bytes, even 16 equal ones, does
/// not. The failure is on the safe side: the verdict is "not clean", never a false "clean".
/// The probe's bytes: `PROBE_HEADER_AT` zero bytes, then `SQLITE_HEADER`.
fn probe_stream() -> impl Read {
    io::repeat(0).take(PROBE_HEADER_AT as u64).chain(&SQLITE_HEADER[..])
}

/// Where the header starts in the probe: 5 bytes before the end of a default-size chunk.
const PROBE_HEADER_AT: usize = DEFAULT_CHUNK - 5;

fn run_probe(scanner: &dyn Scanner) -> io::Result<bool> {
    let c = scanner.scan(&mut probe_stream())?;
    Ok(c.header == 1 && c.body == 0 && c.metadata == 0 && c.kept_body == 0 && c.negative == 0)
}

fn verify(
    scanner: &dyn Scanner,
    stats: Stats,
    files: Files<'_>,
    compaction_completed: bool,
) -> io::Result<Verdict> {
    let db = scanner.scan(files.db)?;
    let wal = scanner.scan(files.wal)?;
    let shm = scanner.scan(files.shm)?;
    let report = |name, c: &Counts| FileReport { name, size: c.size, body_finds: c.body, metadata_finds: c.metadata };
    let body_finds = db.body + wal.body + shm.body;
    let metadata_finds = db.metadata + wal.metadata + shm.metadata;
    let header_control_held = db.header >= 1;
    let kept_control_held = stats.kept_control_supplied.then_some(db.kept_body >= 1);
    let negative_found = db.negative + wal.negative + shm.negative;
    let negative_control_held = stats.negative_control_supplied && negative_found == 0;
    let probe_held = run_probe(scanner)?;

    let mut failures = Vec::new();
    if !compaction_completed {
        failures.push(Failure::CompactionIncomplete);
    }
    if body_finds > 0 {
        failures.push(Failure::BodyFound);
    }
    if metadata_finds > 0 {
        failures.push(Failure::MetadataFound);
    }
    if !header_control_held {
        failures.push(Failure::HeaderControl);
    }
    if kept_control_held == Some(false) {
        failures.push(Failure::KeptControl);
    }
    if !probe_held {
        failures.push(Failure::ProbeFailed);
    }
    if !stats.negative_control_supplied {
        failures.push(Failure::NegativeControlMissing);
    } else if negative_found > 0 {
        failures.push(Failure::NegativeControlFound);
    }
    Ok(Verdict {
        files: [report(DB_NAME, &db), report(WAL_NAME, &wal), report(SHM_NAME, &shm)],
        stats,
        body_finds,
        metadata_finds,
        compaction_completed,
        header_control_held,
        probe_held,
        kept_control_held,
        negative_control_held,
        failures,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::fs::File;
    use std::io::Write as _;
    use std::path::PathBuf;

    /// A small fixed-seed generator, so a failure repeats (same pattern as `delete.rs`).
    struct Rng(u64);
    impl Rng {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    const BASE: u64 = 0x1f2e_3d4c_5b6a_7988;

    /// Made-up text of `len` lowercase letters; the seed picks which.
    fn fake(seed: u64, len: usize) -> Vec<u8> {
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        (0..len).map(|_| b'a' + rng.below(26) as u8).collect()
    }

    fn index(base: u64, texts: &[(TextKind, &[u8])]) -> WindowIndex {
        let mut builder = IndexBuilder::new_forced(base);
        for (kind, bytes) in texts {
            builder.add_text(*kind, bytes).expect("add");
        }
        builder.build()
    }

    fn scan_with(idx: &WindowIndex, haystack: &[u8], chunk: usize) -> Counts {
        idx.scan_chunked(&mut &haystack[..], chunk).expect("scan")
    }

    fn with_text_at(len: usize, at: usize, text: &[u8]) -> Vec<u8> {
        let mut hay = vec![b'.'; len];
        hay[at..at + text.len()].copy_from_slice(text);
        hay
    }

    // ---- window cutting ----

    #[test]
    fn a_text_is_cut_at_stride_eight_plus_one_window_ending_at_the_last_byte() {
        // (length, windows made): 15 is too short, 16 has one, 17 has two (0 and 1),
        // 24 has two (0 and 8, the last already ends at the end), 25 has three (0, 8, 9).
        for (len, made, short) in [(15usize, 0u64, 1u64), (16, 1, 0), (17, 2, 0), (24, 2, 0), (25, 3, 0), (33, 4, 0)] {
            let text = fake(7, len);
            let idx = index(BASE, &[(TextKind::Body, &text)]);
            let stats = idx.stats();
            assert_eq!(stats.windows_made, made, "made, len {len}");
            assert_eq!(stats.too_short_texts, short, "too short, len {len}");
            assert_eq!(stats.low_variety, 0, "low variety, len {len}");
            // The text scanned against itself: each window is found once at its own place.
            assert_eq!(scan_with(&idx, &text, 4096).body, made, "finds, len {len}");
        }
    }

    #[test]
    fn the_last_window_ends_at_the_last_byte_and_the_stride_windows_start_at_eight_steps() {
        let text = fake(3, 25); // windows start at 0, 8, 9
        let idx = index(BASE, &[(TextKind::Body, &text)]);
        for (start, found) in [(0usize, 1u64), (1, 0), (7, 0), (8, 1), (9, 1)] {
            let hay = with_text_at(60, 5, &text[start..start + WINDOW]);
            assert_eq!(scan_with(&idx, &hay, 4096).body, found, "window at {start}");
        }
    }

    #[test]
    fn a_window_with_fewer_than_six_different_bytes_is_low_variety_and_not_indexed() {
        let flat = vec![b'a'; 16];
        let five: Vec<u8> = b"abcdeabcdeabcdea".to_vec();
        let six: Vec<u8> = b"abcdefabcdefabcd".to_vec();
        let idx = index(BASE, &[(TextKind::Body, &flat), (TextKind::Body, &five), (TextKind::Body, &six)]);
        let stats = idx.stats();
        assert_eq!((stats.windows_made, stats.low_variety), (3, 2));
        assert_eq!(scan_with(&idx, &flat, 64).body, 0);
        assert_eq!(scan_with(&idx, &five, 64).body, 0);
        assert_eq!(scan_with(&idx, &six, 64).body, 1);
    }

    #[test]
    fn a_text_under_sixteen_bytes_is_too_short_body_or_metadata_and_is_never_found() {
        let body = fake(1, 15);
        let meta = fake(2, 15);
        let idx = index(BASE, &[(TextKind::Body, &body), (TextKind::Metadata, &meta)]);
        let stats = idx.stats();
        assert_eq!((stats.too_short_texts, stats.windows_made), (2, 0));
        let hay = [&body[..], &meta[..], b"................"].concat();
        let counts = scan_with(&idx, &hay, 8);
        assert_eq!((counts.body, counts.metadata), (0, 0));
    }

    // ---- chunk edges ----

    #[test]
    fn a_window_across_a_chunk_edge_or_ending_on_it_is_found_once_for_every_chunk_size() {
        let text = fake(11, WINDOW);
        let idx = index(BASE, &[(TextKind::Body, &text)]);
        for chunk in 1..=70 {
            for at in 0..=60 {
                let hay = with_text_at(80, at, &text);
                let counts = scan_with(&idx, &hay, chunk);
                assert_eq!(counts.body, 1, "chunk {chunk}, window at {at}");
                assert_eq!(counts.size, 80);
            }
        }
    }

    #[test]
    fn named_chunk_edge_cases_chunk_thirty_two() {
        let text = fake(12, WINDOW);
        let idx = index(BASE, &[(TextKind::Body, &text)]);
        // Window 16..32 ends exactly at the edge; 24..40 straddles it; 17..33 ends one past it.
        for at in [16usize, 24, 17, 31, 32] {
            let counts = scan_with(&idx, &with_text_at(100, at, &text), 32);
            assert_eq!(counts.body, 1, "window at {at}");
        }
    }

    #[test]
    fn two_equal_windows_inside_the_overlap_are_two_finds_not_one_or_three() {
        let text = fake(13, WINDOW);
        let idx = index(BASE, &[(TextKind::Body, &text)]);
        // The same window at 0 and at 16, back to back across a chunk edge at 16.
        let hay = [&text[..], &text[..]].concat();
        for chunk in [1usize, 5, 16, 17, 31, 32, 64] {
            assert_eq!(scan_with(&idx, &hay, chunk).body, 2, "chunk {chunk}");
        }
    }

    #[test]
    fn short_reads_and_interrupts_do_not_change_the_count() {
        struct Slow<'a>(&'a [u8], bool);
        impl Read for Slow<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.1 = !self.1;
                if self.1 {
                    return Err(io::Error::from(io::ErrorKind::Interrupted));
                }
                let n = self.0.len().min(1).min(buf.len());
                buf[..n].copy_from_slice(&self.0[..n]);
                self.0 = &self.0[n..];
                Ok(n)
            }
        }
        let text = fake(14, WINDOW);
        let idx = index(BASE, &[(TextKind::Body, &text)]);
        let hay = with_text_at(70, 21, &text);
        let counts = idx.scan_chunked(&mut Slow(&hay, false), 20).expect("scan");
        assert_eq!((counts.body, counts.size), (1, 70));
    }

    #[test]
    fn a_read_error_is_returned_not_swallowed() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::from(io::ErrorKind::PermissionDenied))
            }
        }
        let idx = index(BASE, &[]);
        let err = idx.scan(&mut Broken).expect_err("error");
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
    }

    // ---- hash ----

    #[test]
    fn the_rolling_hash_equals_the_hash_of_each_window_for_any_base() {
        let mut rng = Rng(99);
        let data: Vec<u8> = (0..300).map(|_| rng.below(256) as u8).collect();
        for base in [0u64, 1, 2, 256, BASE, MODULUS - 2, MODULUS - 1] {
            let weight = leaving_weight(base);
            let mut i = 0;
            each_window(&data, base, weight, |h, window| {
                assert_eq!(window, &data[i..i + WINDOW]);
                assert_eq!(h, window_hash(window, base), "base {base}, position {i}");
                assert!(h < MODULUS);
                i += 1;
            });
            assert_eq!(i, data.len() - WINDOW + 1);
        }
    }

    #[test]
    fn the_hash_is_the_polynomial_modulo_two_to_the_61_minus_one() {
        // Written out with u128 and `%`, separately from the shift-and-add used in the code.
        let m = MODULUS as u128;
        let mut rng = Rng(5);
        for _ in 0..200 {
            let base = MIN_BASE + rng.below(MODULUS - 1 - MIN_BASE);
            let window: Vec<u8> = (0..WINDOW).map(|_| rng.below(256) as u8).collect();
            let mut want = 0u128;
            for &b in &window {
                want = (want * base as u128 + b as u128) % m;
            }
            assert_eq!(window_hash(&window, base) as u128, want, "base {base}");
        }
        // Small cases by hand: the last byte alone, and the first byte weighted by base^15.
        let mut w = [0u8; WINDOW];
        w[WINDOW - 1] = 200;
        assert_eq!(window_hash(&w, 1000), 200);
        w = [0u8; WINDOW];
        w[0] = 1;
        assert_eq!(window_hash(&w, 2), 1 << 15);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn a_text_or_a_text_count_beyond_u32_is_too_large() {
        let max = u32::MAX as usize;
        assert!(!too_large(0, 0));
        assert!(!too_large(max, max));
        assert!(too_large(max + 1, 0));
        assert!(too_large(0, max + 1));
    }

    #[test]
    fn a_text_of_only_low_variety_windows_is_not_held_and_the_lookup_table_has_room() {
        let mut b = IndexBuilder::new_forced(BASE);
        b.add_text(TextKind::Body, &[b'a'; 40]).unwrap();
        let idx = b.build();
        assert_eq!(idx.texts.len(), 1, "only the header control is held");
        assert_eq!(idx.entries.len(), 1);
        // 1000 windows: a power-of-two table of at least 16 bits for each entry.
        let text = fake(71, 8 * 1000 + 8);
        let idx = index(BASE, &[(TextKind::Body, &text)]);
        let bits = idx.filter.len() * 64;
        assert!(bits.is_power_of_two() && bits >= idx.entries.len() * 16 && bits < idx.entries.len() * 64);
    }

    #[test]
    fn the_lookup_table_spreads_the_hashes_so_it_can_rule_positions_out() {
        let text = fake(72, 8 * 1000 + 8); // about 1000 windows into 16 384 bits or more
        let idx = index(BASE, &[(TextKind::Body, &text)]);
        let set: u32 = idx.filter.iter().map(|w| w.count_ones()).sum();
        assert!(set > 900, "{set} bits set for {} entries", idx.entries.len());
    }

    #[test]
    fn the_chunk_size_is_the_number_of_new_bytes_asked_for_per_read_and_never_zero() {
        struct Spy<'a>(&'a [u8], Vec<usize>);
        impl Read for Spy<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.1.push(buf.len());
                let n = self.0.len().min(buf.len());
                buf[..n].copy_from_slice(&self.0[..n]);
                self.0 = &self.0[n..];
                Ok(n)
            }
        }
        let mut idx = index(BASE, &[]);
        for (set, asked) in [(7usize, 7usize), (0, 1)] {
            idx.set_chunk_size(set);
            let mut spy = Spy(&[0u8; 20], Vec::new());
            idx.scan(&mut spy).unwrap();
            assert_eq!(spy.1[0], asked, "set {set}");
        }
    }

    #[test]
    fn a_degenerate_base_is_refused_for_real_use_and_the_edges_are_exact() {
        for base in [0u64, 1, 255, MODULUS - 1, MODULUS, u64::MAX] {
            assert_eq!(IndexBuilder::new(base).err(), Some(ScanError::DegenerateBase), "base {base}");
        }
        for base in [256u64, 257, BASE, MODULUS - 2] {
            assert!(IndexBuilder::new(base).is_ok(), "base {base}");
        }
    }

    #[test]
    fn forced_hash_collisions_count_only_byte_for_byte_matches() {
        // Base 0 makes the hash the last byte alone; base 1 makes it the sum of the bytes.
        for base in [0u64, 1] {
            let text = fake(21, 24); // windows at 0 and 8
            let real = [text[..WINDOW].to_vec(), text[8..8 + WINDOW].to_vec()];
            let idx = index(base, &[(TextKind::Body, &text)]);
            let mut hay = Vec::new();
            for (n, window) in real.iter().enumerate() {
                for k in 0..20u64 {
                    // Same last byte, other bytes random: collides under base 0.
                    let mut w = fake(100 + k + 50 * n as u64, WINDOW);
                    w[WINDOW - 1] = window[WINDOW - 1];
                    hay.extend_from_slice(&w);
                    // Same bytes, two swapped: the same sum, so it collides under base 1.
                    let mut w = window.clone();
                    w.swap(0, k as usize % 15 + 1);
                    if !real.contains(&w) {
                        hay.extend_from_slice(&w);
                    }
                }
            }
            assert_eq!(scan_with(&idx, &hay, 37).body, 0, "base {base}: no true match yet");
            hay.extend_from_slice(&real[1]);
            assert_eq!(scan_with(&idx, &hay, 37).body, 1, "base {base}: one true match");
        }
    }

    // ---- drop ----

    #[test]
    fn a_window_also_in_a_kept_value_is_dropped_counted_and_not_a_find() {
        let doomed = fake(31, 24); // windows at 0 and 8
        let mut idx = index(BASE, &[(TextKind::Body, &doomed)]);
        let kept = [&b"xx"[..], &doomed[..WINDOW], b"yy"].concat();
        assert_eq!(idx.drop_kept(&kept), 1);
        assert_eq!(idx.stats().dropped, 1);
        let counts = scan_with(&idx, &doomed, 64);
        assert_eq!(counts.body, 1, "only the window the kept value does not hold is still a find");
        // The same value again drops nothing more.
        assert_eq!(idx.drop_kept(&kept), 0);
        assert_eq!(idx.stats().dropped, 1);
        // A value that holds no window drops nothing, and a value under 16 bytes none either.
        assert_eq!(idx.drop_kept(&fake(32, 40)), 0);
        assert_eq!(idx.drop_kept(&doomed[..15]), 0);
    }

    #[test]
    fn a_dropped_window_is_dropped_for_every_text_that_holds_it_and_for_metadata_too() {
        let session = fake(41, 20);
        let other = [&b"zz"[..], &session[..]].concat();
        let mut idx = index(
            BASE,
            &[(TextKind::Metadata, &session), (TextKind::Metadata, &other), (TextKind::Body, &fake(42, 16))],
        );
        // session: windows at 0 and 4; other: windows at 0, 8 and 6.
        // session (20 bytes): windows at 0 and 4. other (22 bytes): windows at 0 and 6.
        assert_eq!(idx.stats().windows_made, 2 + 2 + 1);
        let dropped = idx.drop_kept(&session);
        // Both of session's windows, and other's window at 6 (which is session's window at 4).
        assert_eq!(dropped, 3);
        assert_eq!(scan_with(&idx, &session, 64).metadata, 0);
        let counts = scan_with(&idx, &other, 64);
        assert_eq!(counts.metadata, 1, "only other's window at 0 is still indexed");
        assert_eq!(counts.body, 0);
    }

    #[test]
    fn controls_are_never_dropped() {
        let mut builder = IndexBuilder::new_forced(BASE);
        let kept_window: [u8; WINDOW] = *b"kept-window-0123";
        builder.add_kept_control(kept_window);
        let mut idx = builder.build();
        assert_eq!(idx.drop_kept(&SQLITE_HEADER), 0);
        assert_eq!(idx.drop_kept(&kept_window), 0);
        let counts = scan_with(&idx, &[&SQLITE_HEADER[..], &kept_window[..]].concat(), 64);
        assert_eq!((counts.header, counts.kept_body), (1, 1));
    }

    // ---- body and metadata ----

    #[test]
    fn body_and_metadata_finds_are_counted_apart() {
        let body = fake(51, 16);
        let meta = fake(52, 16);
        let idx = index(BASE, &[(TextKind::Body, &body), (TextKind::Metadata, &meta)]);
        let hay = [&body[..], b"....", &meta[..], &meta[..]].concat();
        let counts = scan_with(&idx, &hay, 9);
        assert_eq!((counts.body, counts.metadata), (1, 2));
    }

    // ---- controls and the verdict ----

    struct Blind;
    impl Scanner for Blind {
        fn scan(&self, reader: &mut dyn Read) -> io::Result<Counts> {
            let mut sink = Vec::new();
            reader.read_to_end(&mut sink)?;
            Ok(Counts { size: sink.len() as u64, ..Counts::default() })
        }
    }

    struct MatchAll;
    impl Scanner for MatchAll {
        fn scan(&self, reader: &mut dyn Read) -> io::Result<Counts> {
            let mut sink = Vec::new();
            reader.read_to_end(&mut sink)?;
            let n = sink.len() as u64;
            Ok(Counts { size: n, body: n, metadata: n, header: n, kept_body: n, negative: n })
        }
    }

    const KEPT: [u8; WINDOW] = *b"kept-body-win-01";
    const NEVER: [u8; WINDOW] = *b"\x91\x07\xc3\x5a\xee\x12\x80\x3f\xb4\x66\xd9\x01\xaa\x2c\x77\xf0";

    /// A scenario: a deleted body, a deleted session id, the controls.
    struct Case {
        body: Vec<u8>,
        meta: Vec<u8>,
    }

    fn case() -> Case {
        Case { body: fake(61, 40), meta: fake(62, 20) }
    }

    fn case_index(c: &Case, kept: bool, negative: bool) -> WindowIndex {
        let mut b = IndexBuilder::new_forced(BASE);
        b.add_text(TextKind::Body, &c.body).unwrap();
        b.add_text(TextKind::Metadata, &c.meta).unwrap();
        if kept {
            b.add_kept_control(KEPT);
        }
        if negative {
            b.add_negative_control(NEVER);
        }
        b.build()
    }

    /// A clean `coding.db`: header, then the kept window and filler. Nothing deleted.
    fn clean_db() -> Vec<u8> {
        [&SQLITE_HEADER[..], &KEPT[..], &[0u8; 64][..]].concat()
    }

    fn verdict_of(
        scanner: &dyn Scanner,
        stats: Stats,
        db: &[u8],
        wal: &[u8],
        shm: &[u8],
        compaction: bool,
    ) -> Verdict {
        verify(scanner, stats, Files { db: &mut &db[..], wal: &mut &wal[..], shm: &mut &shm[..] }, compaction)
            .expect("verify")
    }

    #[test]
    fn a_blind_scanner_is_rejected_because_the_positive_control_fails() {
        let c = case();
        let stats = case_index(&c, true, true).stats();
        let v = verdict_of(&Blind, stats, &clean_db(), b"", b"", true);
        assert!(!v.passed());
        assert!(v.failures.contains(&Failure::HeaderControl));
        assert!(v.failures.contains(&Failure::KeptControl));
        assert!(!v.header_control_held);
        assert_eq!(v.kept_control_held, Some(false));
        assert_eq!(v.body_finds, 0, "blind finds nothing, so the finds alone would have said clean");
    }

    #[test]
    fn a_match_all_scanner_is_rejected_because_the_negative_control_fails() {
        let c = case();
        let stats = case_index(&c, true, true).stats();
        let v = verdict_of(&MatchAll, stats, &clean_db(), b"", b"", true);
        assert!(!v.passed());
        assert!(v.failures.contains(&Failure::NegativeControlFound));
        assert!(!v.negative_control_held);
        assert!(v.header_control_held, "its positive control held: only the negative control catches it");
    }

    #[test]
    fn the_real_scanner_passes_a_clean_file_and_reports_sizes_and_names() {
        let c = case();
        let idx = case_index(&c, true, true);
        let db = clean_db();
        let v = verdict_of(&idx, idx.stats(), &db, b"", b"shm bytes", true);
        assert!(v.passed(), "{:?}", v.failures);
        assert_eq!(v.files[0], FileReport { name: "coding.db", size: db.len() as u64, body_finds: 0, metadata_finds: 0 });
        assert_eq!(v.files[1], FileReport { name: "coding.db-wal", size: 0, body_finds: 0, metadata_finds: 0 });
        assert_eq!(v.files[2], FileReport { name: "coding.db-shm", size: 9, body_finds: 0, metadata_finds: 0 });
        assert_eq!((v.body_finds, v.metadata_finds), (0, 0));
        assert!(v.header_control_held && v.negative_control_held);
        assert_eq!(v.kept_control_held, Some(true));
        assert!(v.compaction_completed);
    }

    #[test]
    fn the_verdict_names_each_failing_part_and_only_that_part() {
        let c = case();
        let idx = case_index(&c, true, true);
        let stats = idx.stats();
        let db = clean_db();
        let body_in = |bytes: &[u8]| [&b"...."[..], &bytes[..WINDOW], b"...."].concat();

        // compaction not completed
        let v = verdict_of(&idx, stats, &db, b"", b"", false);
        assert_eq!(v.failures, vec![Failure::CompactionIncomplete]);
        // a body window in each of the three files
        let planted = body_in(&c.body);
        let v = verdict_of(&idx, stats, &[&db[..], &planted[..]].concat(), b"", b"", true);
        assert_eq!((v.failures.clone(), v.files[0].body_finds), (vec![Failure::BodyFound], 1));
        let v = verdict_of(&idx, stats, &db, &planted, b"", true);
        assert_eq!((v.failures.clone(), v.files[1].body_finds), (vec![Failure::BodyFound], 1));
        let v = verdict_of(&idx, stats, &db, b"", &planted, true);
        assert_eq!((v.failures.clone(), v.files[2].body_finds), (vec![Failure::BodyFound], 1));
        // a metadata window: its own failure, and the body count stays 0
        let v = verdict_of(&idx, stats, &db, &body_in(&c.meta), b"", true);
        assert_eq!(v.failures, vec![Failure::MetadataFound]);
        assert_eq!((v.body_finds, v.metadata_finds), (0, 1));
        // no header in coding.db
        let v = verdict_of(&idx, stats, &KEPT, b"", b"", true);
        assert_eq!(v.failures, vec![Failure::HeaderControl]);
        // no kept window in coding.db
        let v = verdict_of(&idx, stats, &SQLITE_HEADER, b"", b"", true);
        assert_eq!(v.failures, vec![Failure::KeptControl]);
        // the header only in the wal does not count: the positive control is coding.db's
        let v = verdict_of(&idx, stats, &KEPT, &SQLITE_HEADER, b"", true);
        assert_eq!(v.failures, vec![Failure::HeaderControl]);
        // the negative control in any file
        for (wal, shm) in [(&NEVER[..], &b""[..]), (&b""[..], &NEVER[..])] {
            let v = verdict_of(&idx, stats, &db, wal, shm, true);
            assert_eq!(v.failures, vec![Failure::NegativeControlFound]);
        }
        let v = verdict_of(&idx, stats, &[&db[..], &NEVER[..]].concat(), b"", b"", true);
        assert_eq!(v.failures, vec![Failure::NegativeControlFound]);
        // several at once keep their order
        let v = verdict_of(&idx, stats, &KEPT, &planted, &NEVER, false);
        assert_eq!(
            v.failures,
            vec![
                Failure::CompactionIncomplete,
                Failure::BodyFound,
                Failure::HeaderControl,
                Failure::NegativeControlFound
            ]
        );
    }

    #[test]
    fn finds_in_all_three_files_are_summed_and_each_file_reports_its_own() {
        let c = case();
        let idx = case_index(&c, true, true);
        let (body, meta) = (&c.body[..WINDOW], &c.meta[..WINDOW]);
        let db = [&clean_db()[..], body, b"..", meta, meta].concat();
        let wal = [body, b"..", meta].concat();
        let shm = [meta, b"..", body, body, body].concat();
        let v = verdict_of(&idx, idx.stats(), &db, &wal, &shm, true);
        let per_file = v.files.map(|f| (f.body_finds, f.metadata_finds));
        assert_eq!(per_file, [(1, 2), (1, 1), (3, 1)]);
        assert_eq!((v.body_finds, v.metadata_finds), (5, 4));
        assert_eq!(v.failures, vec![Failure::BodyFound, Failure::MetadataFound]);
    }

    #[test]
    fn every_failure_has_its_own_plain_sentence() {
        let all = [
            Failure::CompactionIncomplete,
            Failure::BodyFound,
            Failure::MetadataFound,
            Failure::HeaderControl,
            Failure::KeptControl,
            Failure::NegativeControlMissing,
            Failure::NegativeControlFound,
        ];
        let sentences: HashSet<String> = all.iter().map(|f| f.to_string()).collect();
        assert_eq!(sentences.len(), all.len());
        assert!(sentences.iter().all(|s| s.len() > 10));
        assert_eq!(Failure::MetadataFound.to_string(), "row leftovers found");
    }

    /// Matches only at position 0 of a stream, the way a scanner whose rolling step is
    /// broken would: the first window is hashed fresh, every later one is wrong.
    struct StartOnly;
    impl Scanner for StartOnly {
        fn scan(&self, reader: &mut dyn Read) -> io::Result<Counts> {
            let mut all = Vec::new();
            reader.read_to_end(&mut all)?;
            let header = all.starts_with(&SQLITE_HEADER) as u64;
            Ok(Counts { size: all.len() as u64, header, ..Counts::default() })
        }
    }

    #[test]
    fn a_scanner_that_matches_only_at_the_start_is_rejected_by_the_probe_even_when_its_controls_hold() {
        let c = case();
        let stats = case_index(&c, false, true).stats();
        // A deleted body at offset 116, which this scanner cannot see.
        let db = [&SQLITE_HEADER[..], &[0u8; 100][..], &c.body[..WINDOW]].concat();
        let v = verdict_of(&StartOnly, stats, &db, b"", b"", true);
        assert_eq!(v.body_finds, 0, "the planted body is missed");
        assert!(v.header_control_held, "the header at offset 0 is found");
        assert!(!v.probe_held);
        assert_eq!(v.failures, vec![Failure::ProbeFailed]);
        assert!(!v.passed());
    }

    #[test]
    fn the_probe_holds_for_the_real_index_and_a_real_file_with_a_deleted_body_does_not_pass() {
        let c = case();
        let idx = case_index(&c, true, true);
        assert!(run_probe(&idx).unwrap());
        let mut small = case_index(&c, true, true);
        small.set_chunk_size(7);
        assert!(run_probe(&small).unwrap(), "any chunk size");
        let db = [&clean_db()[..], &[0u8; 20][..], &c.body[..WINDOW]].concat();
        let v = verdict_of(&idx, idx.stats(), &db, b"", b"", true);
        assert!(v.probe_held);
        assert_eq!(v.failures, vec![Failure::BodyFound]);
    }

    #[test]
    fn the_probe_puts_the_header_at_a_non_zero_offset_across_the_default_chunk_edge() {
        let mut bytes = Vec::new();
        probe_stream().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes.len(), DEFAULT_CHUNK - 5 + WINDOW);
        assert_eq!(&bytes[DEFAULT_CHUNK - 5..], &SQLITE_HEADER[..]);
        assert!(bytes[..DEFAULT_CHUNK - 5].iter().all(|&b| b == 0));
    }

    #[test]
    fn a_control_of_sixteen_equal_bytes_does_not_fail_the_probe_only_a_probe_window_does() {
        let c = case();
        for window in [[b'a'; WINDOW], [0xffu8; WINDOW]] {
            let mut b = IndexBuilder::new_forced(BASE);
            b.add_text(TextKind::Body, &c.body).unwrap();
            b.add_kept_control(window);
            b.add_negative_control(NEVER);
            assert!(run_probe(&b.build()).unwrap(), "{window:?}");
        }
        // Zero bytes followed by the first bytes of the header are probe windows too.
        let mut straddling = [0u8; WINDOW];
        straddling[4..].copy_from_slice(&SQLITE_HEADER[..WINDOW - 4]);
        let mut b = IndexBuilder::new_forced(BASE);
        b.add_negative_control(straddling);
        assert!(!run_probe(&b.build()).unwrap());
    }

    #[test]
    fn the_verdict_getters_read_what_verify_index_found() {
        let c = case();
        let idx = case_index(&c, true, true);
        let db = [&clean_db()[..], &c.body[..WINDOW]].concat();
        let v = verify_index(&idx, Files { db: &mut &db[..], wal: &mut &b""[..], shm: &mut &b"x"[..] }, false).unwrap();
        assert_eq!(v.files()[0].size, db.len() as u64);
        assert_eq!(v.files()[2].size, 1);
        assert_eq!(v.stats(), idx.stats());
        assert_eq!((v.body_finds(), v.metadata_finds()), (1, 0));
        assert!(!v.compaction_completed() && v.header_control_held() && v.probe_held() && v.negative_control_held());
        assert_eq!(v.kept_control_held(), Some(true));
        assert_eq!(v.failures(), &[Failure::CompactionIncomplete, Failure::BodyFound]);
        assert!(!v.passed());
    }

    #[test]
    fn a_control_made_of_zero_bytes_fails_the_probe_on_the_safe_side() {
        let c = case();
        let mut b = IndexBuilder::new_forced(BASE);
        b.add_text(TextKind::Body, &c.body).unwrap();
        b.add_negative_control([0u8; WINDOW]);
        let idx = b.build();
        assert!(!run_probe(&idx).unwrap());
        let v = verdict_of(&idx, idx.stats(), &SQLITE_HEADER, b"", b"", true);
        assert!(v.failures.contains(&Failure::ProbeFailed) && !v.passed());
    }

    #[test]
    fn verify_index_takes_its_stats_from_the_index_it_scans_with() {
        let c = case();
        let with_both = case_index(&c, true, true);
        let without = case_index(&c, false, false);
        let db = clean_db();
        let v = verify_index(&with_both, Files { db: &mut &db[..], wal: &mut &b""[..], shm: &mut &b""[..] }, true).unwrap();
        assert!(v.passed(), "{:?}", v.failures);
        assert_eq!(v.stats, with_both.stats());
        assert_eq!(v.kept_control_held, Some(true));
        // An index with no negative control cannot be reported as having one.
        let v = verify_index(&without, Files { db: &mut &db[..], wal: &mut &b""[..], shm: &mut &b""[..] }, true).unwrap();
        assert_eq!(v.stats, without.stats());
        assert_eq!(v.failures, vec![Failure::NegativeControlMissing]);
    }

    #[test]
    fn a_scan_with_no_live_windows_passes_today_and_this_is_an_open_decision_for_ip5() {
        // Every text too short, low-variety, or dropped: nothing was searched for, and the
        // verdict is still "passed" when the controls hold. IP-5 must decide whether the
        // clean line may be printed over such a scan.
        let mut b = IndexBuilder::new_forced(BASE);
        b.add_text(TextKind::Body, b"short").unwrap();
        b.add_text(TextKind::Metadata, &[b'a'; 40]).unwrap();
        let doomed = fake(81, 24);
        b.add_text(TextKind::Body, &doomed).unwrap();
        b.add_negative_control(NEVER);
        let mut idx = b.build();
        assert_eq!(idx.drop_kept(&doomed), 2, "both windows of the third text are dropped");
        let stats = idx.stats();
        assert_eq!((stats.windows_made, stats.low_variety, stats.dropped, stats.too_short_texts), (4 + 2, 4, 2, 1));
        let v = verify_index(&idx, Files { db: &mut &SQLITE_HEADER[..], wal: &mut &b""[..], shm: &mut &b""[..] }, true).unwrap();
        assert!(v.passed(), "{:?}", v.failures);
    }

    #[test]
    fn a_missing_negative_control_fails_and_a_missing_kept_control_is_not_required() {
        let c = case();
        let idx = case_index(&c, false, false);
        let v = verdict_of(&idx, idx.stats(), &SQLITE_HEADER, b"", b"", true);
        assert_eq!(v.failures, vec![Failure::NegativeControlMissing]);
        assert_eq!(v.kept_control_held, None);
        assert!(!v.negative_control_held);
        let idx = case_index(&c, false, true);
        let v = verdict_of(&idx, idx.stats(), &SQLITE_HEADER, b"", b"", true);
        assert!(v.passed(), "{:?}", v.failures);
        assert_eq!(v.kept_control_held, None);
    }

    #[test]
    fn the_verdict_carries_the_window_counts() {
        let c = case(); // body 40 bytes: windows at 0, 8, 16, 24; meta 20 bytes: 0, 4
        let mut idx = case_index(&c, true, true);
        idx.drop_kept(&c.meta[..WINDOW]);
        let short = fake(63, 9);
        let mut b = IndexBuilder::new_forced(BASE);
        b.add_text(TextKind::Body, &short).unwrap();
        b.add_text(TextKind::Body, &[b'a'; 30]).unwrap();
        let low = b.build().stats();
        assert_eq!((low.too_short_texts, low.windows_made, low.low_variety), (1, 3, 3));
        let v = verdict_of(&idx, idx.stats(), &clean_db(), b"", b"", true);
        assert_eq!(v.stats.windows_made, 6);
        assert_eq!(v.stats.dropped, 1);
        assert!(v.stats.kept_control_supplied && v.stats.negative_control_supplied);
    }

    // ---- real SQLite files ----

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fieldjay-scan-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        dir
    }

    const DOOMED: &str = "planted-zqxj-fake-body-text-0001";

    fn doomed_index() -> WindowIndex {
        let mut b = IndexBuilder::new_forced(BASE);
        b.add_text(TextKind::Body, DOOMED.as_bytes()).unwrap();
        b.add_negative_control(NEVER);
        b.build()
    }

    #[test]
    fn a_planted_window_in_a_real_coding_db_is_found() {
        let dir = scratch_dir("db");
        let path = dir.join("coding.db");
        let conn = rusqlite::Connection::open(&path).expect("open");
        conn.execute_batch("CREATE TABLE t(body TEXT); PRAGMA wal_checkpoint(TRUNCATE);").expect("create");
        conn.execute("INSERT INTO t VALUES (?1)", [DOOMED]).expect("insert");
        drop(conn);
        let mut idx = doomed_index();
        idx.set_chunk_size(7); // small, so the finds cross chunk edges
        let counts = idx.scan(&mut File::open(&path).expect("read")).expect("scan");
        assert!(counts.body >= 1, "{counts:?}");
        assert_eq!(counts.header, 1);
        assert_eq!(counts.negative, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_planted_window_in_a_real_wal_is_found_through_a_handle_opened_before_the_connection_dropped() {
        let dir = scratch_dir("wal");
        let path = dir.join("coding.db");
        let conn = rusqlite::Connection::open(&path).expect("open");
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE t(body TEXT);")
            .expect("wal");
        conn.execute("INSERT INTO t VALUES (?1)", [DOOMED]).expect("insert");
        // The IP-5 pattern: open the log while the connection is open, drop the
        // connection, read from the handle that is still open.
        let mut wal = File::open(dir.join("coding.db-wal")).expect("open wal");
        let mut db = File::open(&path).expect("open db");
        drop(conn);
        let mut idx = doomed_index();
        idx.set_chunk_size(7);
        let in_wal = idx.scan(&mut wal).expect("scan wal");
        assert!(in_wal.body >= 1, "{in_wal:?}");
        assert!(in_wal.size > 0);
        // The text was only in the log until the connection closed and checkpointed it.
        let in_db = idx.scan(&mut db).expect("scan db");
        assert!(in_db.body >= 1, "{in_db:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_planted_window_in_a_shm_file_is_found() {
        // SQLite writes only its wal-index (page numbers and hashes) into `-shm`, never
        // text, so the bytes are planted straight into a scratch file with that name.
        let dir = scratch_dir("shm");
        let path = dir.join("coding.db-shm");
        let mut file = File::create(&path).expect("create");
        file.write_all(&[0u8; 100]).expect("write");
        file.write_all(DOOMED.as_bytes()).expect("write");
        file.write_all(&[7u8; 50]).expect("write");
        drop(file);
        let mut idx = doomed_index();
        idx.set_chunk_size(7);
        let counts = idx.scan(&mut File::open(&path).expect("read")).expect("scan");
        assert!(counts.body >= 1, "{counts:?}");
        assert_eq!(counts.size, 100 + DOOMED.len() as u64 + 50);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_real_delete_with_vacuum_and_checkpoint_scans_clean_and_the_same_file_before_the_delete_does_not() {
        let dir = scratch_dir("end");
        let path = dir.join("coding.db");
        let conn = rusqlite::Connection::open(&path).expect("open");
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE t(id INTEGER, body TEXT);")
            .expect("wal");
        let kept = "kept-row-body-text-0001-zzzzzzzz";
        conn.execute("INSERT INTO t VALUES (1, ?1)", [kept]).expect("insert kept");
        conn.execute("INSERT INTO t VALUES (2, ?1)", [DOOMED]).expect("insert doomed");

        let mut b = IndexBuilder::new_forced(BASE);
        b.add_text(TextKind::Body, DOOMED.as_bytes()).unwrap();
        b.add_kept_control(kept.as_bytes()[..WINDOW].try_into().unwrap());
        b.add_negative_control(NEVER);
        let idx = b.build();

        let mut wal = File::open(dir.join("coding.db-wal")).expect("wal");
        let mut shm = File::open(dir.join("coding.db-shm")).expect("shm");
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").expect("checkpoint");
        let mut db = File::open(&path).expect("db");
        let before = verify(&idx, idx.stats(), Files { db: &mut db, wal: &mut wal, shm: &mut shm }, true).expect("verify");
        assert_eq!(before.failures, vec![Failure::BodyFound], "the row is still there");

        conn.execute_batch("PRAGMA secure_delete=ON; DELETE FROM t WHERE id = 2; VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")
            .expect("delete");
        let mut db = File::open(&path).expect("db");
        let mut wal = File::open(dir.join("coding.db-wal")).expect("wal");
        let mut shm = File::open(dir.join("coding.db-shm")).expect("shm");
        let after = verify(&idx, idx.stats(), Files { db: &mut db, wal: &mut wal, shm: &mut shm }, true).expect("verify");
        assert!(after.passed(), "{:?}", after.failures);
        assert_eq!(after.files[1].size, 0, "the log was truncated");
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ---- property test against a naive search ----

    /// A search written separately from the index: every window and every haystack
    /// position compared directly.
    struct Naive {
        windows: Vec<(usize, Vec<u8>)>, // (class number, bytes)
    }

    impl Naive {
        fn cut(text: &[u8]) -> Vec<Vec<u8>> {
            let mut starts = Vec::new();
            let mut at = 0;
            while at + 16 <= text.len() {
                starts.push(at);
                at += 8;
            }
            if text.len() >= 16 && !starts.contains(&(text.len() - 16)) {
                starts.push(text.len() - 16);
            }
            starts.into_iter().map(|s| text[s..s + 16].to_vec()).collect()
        }

        fn count(&self, haystack: &[u8]) -> [u64; 5] {
            let mut out = [0u64; 5];
            if haystack.len() < 16 {
                return out;
            }
            for p in 0..=haystack.len() - 16 {
                let window = &haystack[p..p + 16];
                for (class, slot) in out.iter_mut().enumerate() {
                    if self.windows.iter().any(|(c, w)| *c == class && w == window) {
                        *slot += 1;
                    }
                }
            }
            out
        }
    }

    #[test]
    fn counts_equal_a_naive_search_for_random_texts_haystacks_chunks_and_bases() {
        for seed in 1..=150u64 {
            let mut rng = Rng(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
            let alphabet = 4 + rng.below(12);
            let byte = |rng: &mut Rng| 33 + rng.below(alphabet) as u8;

            let mut texts: Vec<(TextKind, Vec<u8>)> = Vec::new();
            for _ in 0..1 + rng.below(6) {
                let len = rng.below(90) as usize;
                let kind = if rng.below(2) == 0 { TextKind::Body } else { TextKind::Metadata };
                texts.push((kind, (0..len).map(|_| byte(&mut rng)).collect()));
            }
            let kept_control: [u8; 16] = std::array::from_fn(|_| byte(&mut rng));
            let negative: [u8; 16] = std::array::from_fn(|_| 200 + rng.below(50) as u8);

            let base = match seed % 5 {
                0 => rng.below(3), // 0, 1 or 2: a lot of collisions
                _ => MIN_BASE + rng.below(MODULUS - 1 - MIN_BASE),
            };
            let mut builder = IndexBuilder::new_forced(base);
            for (kind, text) in &texts {
                builder.add_text(*kind, text).unwrap();
            }
            builder.add_kept_control(kept_control);
            builder.add_negative_control(negative);
            let mut idx = builder.build();

            // Windows by class: 0 body, 1 metadata, 2 header, 3 kept control, 4 negative.
            let mut naive = Naive { windows: vec![] };
            let (mut made, mut low, mut short) = (0u64, 0u64, 0u64);
            for (kind, text) in &texts {
                if text.len() < 16 {
                    short += 1;
                    continue;
                }
                for w in Naive::cut(text) {
                    made += 1;
                    if w.iter().collect::<HashSet<_>>().len() < 6 {
                        low += 1;
                    } else {
                        naive.windows.push((if *kind == TextKind::Body { 0 } else { 1 }, w));
                    }
                }
            }
            let stats = idx.stats();
            assert_eq!((stats.windows_made, stats.low_variety, stats.too_short_texts), (made, low, short), "seed {seed}");
            naive.windows.push((2, SQLITE_HEADER.to_vec()));
            naive.windows.push((3, kept_control.to_vec()));
            naive.windows.push((4, negative.to_vec()));

            // Kept values: pieces of the texts, so some windows are dropped, or noise.
            let mut dropped_expected = 0u64;
            for _ in 0..rng.below(4) {
                let kept: Vec<u8> = if !texts.is_empty() && rng.below(3) != 0 {
                    let t = &texts[rng.below(texts.len() as u64) as usize].1;
                    let from = rng.below(t.len() as u64 + 1) as usize;
                    let to = from + rng.below((t.len() - from) as u64 + 1) as usize;
                    t[from..to].to_vec()
                } else {
                    (0..rng.below(40)).map(|_| byte(&mut rng)).collect()
                };
                let kept_windows: Vec<Vec<u8>> = if kept.len() >= 16 {
                    (0..=kept.len() - 16).map(|p| kept[p..p + 16].to_vec()).collect()
                } else {
                    vec![]
                };
                let before = naive.windows.len();
                naive.windows.retain(|(c, w)| *c >= 2 || !kept_windows.contains(w));
                dropped_expected += (before - naive.windows.len()) as u64;
                idx.drop_kept(&kept);
            }
            assert_eq!(idx.stats().dropped, dropped_expected, "seed {seed}: dropped");

            // The haystack: noise, with text pieces and controls planted over it.
            let mut hay: Vec<u8> = (0..rng.below(300)).map(|_| byte(&mut rng)).collect();
            for _ in 0..rng.below(8) {
                let piece: Vec<u8> = match rng.below(4) {
                    0 => SQLITE_HEADER.to_vec(),
                    1 => negative.to_vec(),
                    2 => kept_control.to_vec(),
                    _ => {
                        let t = &texts[rng.below(texts.len() as u64) as usize].1;
                        let from = rng.below(t.len() as u64 + 1) as usize;
                        t[from..].to_vec()
                    }
                };
                if piece.is_empty() || piece.len() > hay.len() {
                    continue;
                }
                let at = rng.below((hay.len() - piece.len()) as u64 + 1) as usize;
                hay[at..at + piece.len()].copy_from_slice(&piece);
            }

            let expected = naive.count(&hay);
            let chunk = 1 + rng.below(50) as usize;
            let got = scan_with(&idx, &hay, chunk);
            assert_eq!(
                [got.body, got.metadata, got.header, got.kept_body, got.negative],
                expected,
                "seed {seed}, chunk {chunk}, base {base}"
            );
            assert_eq!(got.size, hay.len() as u64);
            // The chunk size never changes the answer.
            assert_eq!(scan_with(&idx, &hay, 1 + rng.below(50) as usize), got, "seed {seed}");
            assert_eq!(scan_with(&idx, &hay, DEFAULT_CHUNK), got, "seed {seed}");
        }
    }

    // ---- memory ----

    fn rss_kb() -> u64 {
        let out = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&out.stdout).trim().parse().expect("rss")
    }

    /// Run by hand: `/usr/bin/time -l <test binary> --ignored --nocapture memory_figure`.
    /// Builds the windows of about 42 MB of fake text (about 5.2 million windows) and
    /// scans 42 MB of fake bytes against them.
    #[test]
    #[ignore]
    fn memory_figure_for_five_million_windows() {
        let before = rss_kb();
        let mut rng = Rng(0x1234_5678_9abc_def1);
        let mut builder = IndexBuilder::new(BASE).expect("base");
        for _ in 0..40 {
            let text: Vec<u8> = (0..1 << 20).map(|_| rng.below(256) as u8).collect();
            builder.add_text(TextKind::Body, &text).expect("add");
        }
        let after_add = rss_kb();
        let idx = builder.build();
        let after_build = rss_kb();
        let windows = idx.stats().windows_made - idx.stats().low_variety;
        let haystack: Vec<u8> = (0..40 << 20).map(|_| rng.below(256) as u8).collect();
        let started = std::time::Instant::now();
        let counts = idx.scan(&mut &haystack[..]).expect("scan");
        println!(
            "windows {windows}; rss kb: before {before}, after add {after_add}, after build {after_build}; \
             index bytes per window {:.1}; scan of {} bytes took {:?}, finds {}",
            (after_build - before) as f64 * 1024.0 / windows as f64,
            counts.size,
            started.elapsed(),
            counts.body
        );
    }

    // ---- IP-8: which kept value holds a window (no drop) ----

    #[test]
    fn holds_body_window_answers_for_every_kept_value_and_drops_nothing() {
        let body = fake(51, 24); // windows at 0 and 8
        let session = fake(52, 20);
        let mut idx = index(BASE, &[(TextKind::Body, &body), (TextKind::Metadata, &session)]);
        let quote = [&b"see "[..], &body[4..20], b" again"].concat(); // holds no stride window
        let first = [&b"a "[..], &body[..WINDOW]].concat();
        let second = [&body[..WINDOW], &b" b"[..]].concat();
        // Two kept values that hold the same window both get a yes, asked in turn.
        assert!(idx.holds_body_window(&first));
        assert!(idx.holds_body_window(&second));
        assert!(idx.holds_body_window(&first), "asking again changes nothing");
        assert_eq!(idx.stats().dropped, 0);
        assert_eq!(idx.stats().live_body_windows, 2);
        // A piece of the body that is not one of its windows, a metadata
        // window, a control, and a value under 16 bytes: no.
        assert!(!idx.holds_body_window(&quote));
        assert!(!idx.holds_body_window(&session));
        assert!(!idx.holds_body_window(&SQLITE_HEADER));
        assert!(!idx.holds_body_window(&body[..15]));
        // After the drop, the window is no longer live, so no.
        idx.drop_kept(&first);
        assert!(!idx.holds_body_window(&second));
        assert!(idx.holds_body_window(&body[8..]));
    }
}
