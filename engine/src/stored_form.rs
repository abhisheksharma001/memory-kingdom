//! The two forms the coding-agent recorder stores (F-51.8a; spec section 11,
//! memo D-060 item 7): tool output as a word set, a typed prompt as text cut
//! to a size. Both take text that `redact` has already returned; neither
//! redacts, and neither may be called on text before redaction, because a
//! cut made first could split a secret so that no rule matches either half.

use std::collections::BTreeMap;
use unicode_normalization::char::canonical_combining_class;
use unicode_normalization::{is_nfc_quick, IsNormalized};

/// What `cut_text` puts between the head and the tail it keeps. It holds no
/// letter, digit, or mark, so it adds no word to the stored prompt. It is not
/// a delimiter: a prompt can hold the same text, so a reader takes the bytes
/// left out from the recorder's trace, never by looking for the marker.
pub const CUT_MARKER: &str = "\n[...]\n";

/// Tool output as stored: the words of the text, split and folded exactly as
/// the matcher splits and folds an event (spec section 5), each kept once,
/// sorted by its folded form, joined by one space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordSet {
    /// The stored body, at most the `max_bytes` given.
    pub body: String,
    /// How many distinct words the text has.
    pub words: usize,
    /// Words left out because no reminder can ever be cued by them: a common
    /// word, a contraction piece, or a word of more than 64 characters
    /// (`intend` refuses all three as cue words). Only when the full set is
    /// over `max_bytes`.
    pub unmatchable_dropped: usize,
    /// Words that could cue a reminder and still did not fit. A reminder
    /// that waits on one of them is not cued by this event.
    pub dropped: usize,
}

/// The word set of `text` in at most `max_bytes` bytes (F-51.8a).
///
/// Each distinct word is stored in its folded form, except a word whose
/// folded form would not split and fold back to itself (lowercasing can
/// leave text that composition changes again: `Ά` followed by U+0345 folds
/// to `ά` and U+0345, which composes to `ᾴ`); such a word is stored as the
/// text first wrote it, which folds back to the same word.
///
/// When all its words fit, the matcher's words of the body are exactly the
/// matcher's words of `text`, so the body cues the reminders `text` would
/// cue, live and on rebuild. When they do not fit, first the words no
/// reminder can match are left out (`unmatchable_dropped`); if the rest
/// still does not fit, the words are taken in sorted order and each one
/// that still fits is kept, and the others are counted in `dropped`. The
/// body never holds a word that `text` does not hold. Sorting hides order,
/// not content: a secret that is one run of letters and digits is one word
/// here, so redact first.
pub fn word_set(text: &str, max_bytes: usize) -> WordSet {
    let composed = crate::compose(text);
    let mut forms: BTreeMap<String, &str> = BTreeMap::new();
    for piece in composed.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()) {
        forms.entry(crate::fold_word(piece)).or_insert(piece);
    }
    let forms: Vec<(String, String)> = forms
        .into_iter()
        .map(|(word, piece)| {
            let reads_back = crate::event_words(&word).into_iter().eq([word.clone()]);
            let form = if reads_back { word.clone() } else { piece.to_string() };
            (word, form)
        })
        .collect();
    let words = forms.len();
    let full = forms.iter().map(|(_, form)| form.as_str()).collect::<Vec<_>>().join(" ");
    if full.len() <= max_bytes {
        return WordSet { body: full, words, unmatchable_dropped: 0, dropped: 0 };
    }
    let matchable: Vec<&String> =
        forms.iter().filter(|(word, _)| could_cue(word)).map(|(_, form)| form).collect();
    let unmatchable_dropped = words - matchable.len();
    let mut body = String::new();
    let mut dropped = 0;
    for form in matchable {
        let room = if body.is_empty() { form.len() } else { form.len() + 1 };
        if body.len() + room <= max_bytes {
            if !body.is_empty() {
                body.push(' ');
            }
            body.push_str(form);
        } else {
            dropped += 1;
        }
    }
    WordSet { body, words, unmatchable_dropped, dropped }
}

/// Whether a folded event word can equal a stored cue word: `intend` stores
/// a cue word only when it is at most 64 characters after folding and is
/// not on either common-word list.
fn could_cue(word: &str) -> bool {
    word.chars().count() <= crate::INTENTION_WORD_MAX_CHARS
        && !crate::COMMON_WORDS.contains(&word)
        && !crate::CONTRACTION_PIECES.contains(&word)
}

/// A typed prompt as stored (F-51.8a): `text` whole when it is at most
/// `max_bytes` bytes; otherwise its head, `CUT_MARKER`, and its tail, in at
/// most `max_bytes` bytes. Returns the text and how many bytes were left
/// out. When `max_bytes` is smaller than the marker, nothing is kept.
///
/// Each end gets at most `floor((max_bytes - 7) / 2)` bytes and is cut only
/// just before a plain separator (`is_plain_separator`): the head is the
/// longest that ends right before one, and the tail is the longest that
/// starts with one. The marker is made of plain separators too. So the
/// matcher composes and splits the stored prompt as it does the prompt, and
/// every word it finds in the stored prompt is a word of the prompt: a cut
/// never halves a word and never parts a letter from a mark that composes
/// with it. The cost: each cut loses the word it would have halved, and an
/// end whose room holds no plain separator (one long run, such as base64)
/// keeps nothing, because any part of the run would be a word the prompt
/// does not hold.
pub fn cut_text(text: &str, max_bytes: usize) -> (String, usize) {
    if text.len() <= max_bytes {
        return (text.to_string(), 0);
    }
    if max_bytes < CUT_MARKER.len() {
        return (String::new(), text.len());
    }
    let room = (max_bytes - CUT_MARKER.len()) / 2;
    let cut_before = |i: usize| text.get(i..).and_then(|rest| rest.chars().next()).is_some_and(is_plain_separator);
    let head = (0..=room).rev().find(|&i| cut_before(i)).unwrap_or(0);
    let tail = (text.len() - room..text.len()).find(|&i| cut_before(i)).unwrap_or(text.len());
    (format!("{}{CUT_MARKER}{}", &text[..head], &text[tail..]), tail - head)
}

/// Whether text can be cut just before `c` without changing the matcher's
/// words: `c` is not a letter or digit, so a word ends before it; and its
/// canonical combining class is 0 and its NFC quick check is Yes, so NFC
/// never reorders it or composes it with what comes before, and the text on
/// each side composes as it does in the whole (Unicode Standard Annex #15,
/// section 9.1). A mark that passes all three (such as U+20DD) is a plain
/// separator: the matcher splits there already.
fn is_plain_separator(c: char) -> bool {
    !c.is_alphanumeric()
        && canonical_combining_class(c) == 0
        && is_nfc_quick(std::iter::once(c)) == IsNormalized::Yes
}

#[cfg(test)]
mod tests {
    use super::{cut_text, is_plain_separator, word_set, WordSet, CUT_MARKER};
    use crate::{
        append_source_event, event_words, get_intention, intend, open, AppendReport,
        IntendReport, IntentionCue, NewSourceEvent, SourceTrust, COMMON_WORDS,
        CONTRACTION_PIECES,
    };
    use std::collections::BTreeSet;

    /// Not a test. A seeded generator (SplitMix64): every run makes the same
    /// inputs, and a failure names its seed.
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
        /// A text of `len` pieces drawn from `PIECES`.
        fn text(&self, len: usize) -> String {
            (0..len).map(|_| PIECES[self.below(PIECES.len())]).collect()
        }
        /// A text of `len` pieces drawn from `PIECES` and `CUT_PIECES`.
        fn cut_text(&self, len: usize) -> String {
            let n = PIECES.len() + CUT_PIECES.len();
            (0..len)
                .map(|_| match self.below(n) {
                    i if i < PIECES.len() => PIECES[i],
                    i => CUT_PIECES[i - PIECES.len()],
                })
                .collect()
        }
    }

    /// More pieces for the cut tests, each one a way a cut can change a word:
    /// lone combining marks (U+0301 composes with a letter before it; U+0591
    /// and U+0334 have a lower combining class, so U+0301 still composes
    /// past them);
    /// Hangul jamo that compose into a syllable, and a syllable that takes a
    /// final jamo; Devanagari and Bengali vowel signs (letters) and the
    /// Bengali pair that composes; symbols that compose with U+0338 or a
    /// Greek accent; characters NFC replaces (U+037E, U+1FBE, U+2000);
    /// U+20DD and ZWJ; and a long run of letters and digits with no
    /// separator.
    const CUT_PIECES: &[&str] = &[
        "\u{301}", "\u{300}", "\u{591}", "\u{334}", "\u{345}", "\u{93c}", "e", "e\u{301}", "\u{1100}",
        "\u{1161}", "\u{11a8}", "\u{ac00}", "\u{915}", "\u{93e}", "\u{94d}", "\u{9c7}",
        "\u{9be}", "<", "=", "\u{338}", "\u{a8}", "\u{1fbf}", "\u{37e}", "\u{387}", "\u{1fbe}",
        "\u{2000}", "\u{20dd}", "\u{200d}", "checklist", "deployment",
        "QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVphYmNkZWZnaGlqa2xtbm9wcXJzdHV2d3h5ejAxMjM0NTY3ODk",
    ];

    /// Pieces of text, chosen to reach every branch of compose, split, and
    /// fold: ASCII, separators, common words, precomposed and decomposed
    /// accents, the dotted capital I, Greek with its iota subscript (U+0345
    /// is a letter), Cyrillic, a nukta letter and its decomposed form, CJK
    /// and a CJK compatibility ideograph, Hangul jamo, full-width letters,
    /// digits of other scripts, an emoji, and a [REDACTED] marker.
    const PIECES: &[&str] = &[
        "deploy", "Staging", "THE", "and", "don't", " ", " ", "\n", ".", ",", "-", "_", "/",
        "caf\u{e9}", "cafe\u{301}", "\u{130}STANBUL", "I\u{307}", "\u{3a9}\u{345}", "\u{1fa9}",
        "\u{3a3}\u{39f}\u{3a6}\u{39f}\u{3a3}", "\u{41c}\u{43e}\u{441}\u{43a}\u{432}\u{430}",
        "\u{958}", "\u{915}\u{93c}", "\u{65e5}\u{672c}", "\u{f900}", "\u{1100}\u{1161}",
        "\u{ff24}\u{ff25}", "\u{661}\u{662}", "\u{1f680}", "[REDACTED]", "x2", "42",
        "\u{df}", "\u{1e9e}", "\u{212b}", "\u{2126}", "\u{3d2}\u{301}", "a\u{30a}", "\u{386}\u{345}", "\u{1fb4}",
    ];

    fn words_of(body: &str) -> BTreeSet<String> {
        event_words(body)
    }

    #[test]
    fn word_set_split_and_fold_equals_the_text_s() {
        // The property test spec section 11 asks for before F-51.8 builds on
        // the word-set rule: the split-and-fold of the stored form equals the
        // split-and-fold of the redacted text.
        // Each word is stored in its folded form (review of PR #140).
        assert_eq!(word_set("Deploy STAGING caf\u{e9} Deploy", usize::MAX).body, "caf\u{e9} deploy staging");
        for seed in 0..3000u64 {
            let g = Gen::new(seed);
            let text = g.text(1 + g.below(200));
            let set = word_set(&text, usize::MAX);
            assert_eq!(words_of(&set.body), words_of(&text), "seed {seed}: {text:?}");
            assert_eq!(
                (set.words, set.unmatchable_dropped, set.dropped),
                (words_of(&text).len(), 0, 0),
                "seed {seed}"
            );
            let stored: Vec<&str> = set.body.split(' ').filter(|w| !w.is_empty()).collect();
            let folded: Vec<String> = stored.iter().flat_map(|w| words_of(w)).collect();
            let mut sorted = folded.clone();
            sorted.sort();
            assert_eq!((stored.len(), &folded), (sorted.len(), &sorted), "seed {seed}");
        }
    }

    #[test]
    fn word_set_holds_for_every_letter_and_digit_alone_and_with_a_mark() {
        let mut text = String::new();
        for c in (0..=0x10ffffu32).filter_map(char::from_u32).filter(|c| c.is_alphanumeric()) {
            for mark in ["", "\u{301}", "\u{307}", "\u{345}", "\u{93c}"] {
                text.push(c);
                text.push_str(mark);
                text.push(' ');
            }
        }
        let set = word_set(&text, usize::MAX);
        assert_eq!(words_of(&set.body), words_of(&text));
    }

    #[test]
    fn word_set_under_a_limit_never_adds_a_word_or_goes_over() {
        for seed in 0..500u64 {
            let g = Gen::new(seed + 10_000);
            let text = g.text(1 + g.below(600));
            let all = words_of(&text);
            for max in [0, 1, 7, 64, 200, 1000, 8192] {
                let WordSet { body, words, unmatchable_dropped, dropped } = word_set(&text, max);
                let kept = words_of(&body);
                assert!(body.len() <= max, "seed {seed} max {max}");
                assert!(kept.is_subset(&all), "seed {seed} max {max}");
                assert_eq!(words, all.len());
                let full = word_set(&text, usize::MAX).body;
                if full.len() <= max {
                    assert_eq!((kept.clone(), unmatchable_dropped, dropped), (all.clone(), 0, 0));
                } else {
                    assert_eq!(kept.len() + unmatchable_dropped + dropped, words, "seed {seed} max {max}");
                    let matchable: BTreeSet<String> = all
                        .iter()
                        .filter(|w| w.chars().count() <= 64)
                        .filter(|w| !COMMON_WORDS.contains(&w.as_str()))
                        .filter(|w| !CONTRACTION_PIECES.contains(&w.as_str()))
                        .cloned()
                        .collect();
                    assert!(kept.is_subset(&matchable), "seed {seed} max {max}");
                    if dropped == 0 {
                        assert_eq!(kept, matchable, "seed {seed} max {max}");
                    }
                }
            }
        }
    }

    /// Not a test. A create or a consumer event of `prn_rec` on `audience`.
    fn event<'a>(event_id: &'a str, body: &'a str, kind: &'a str, audience: &'a str) -> NewSourceEvent<'a> {
        NewSourceEvent {
            event_id,
            body,
            occurred_at: "2026-11-13T10:00:00Z",
            session_id: "ses_rec",
            task_id: "tsk_rec",
            trace_ids: "[]",
            contract_version: "test",
            kind,
            principal_id: "prn_rec",
            audience,
            source_trust: SourceTrust::Untrusted,
        }
    }

    #[test]
    fn a_word_set_cues_the_reminders_its_text_cues() {
        let path = std::env::temp_dir().join(format!("fauna-engine-wordset-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let conn = open(&path).expect("open");
        // Padding made only of words no reminder can match: every common word
        // and contraction piece, or 60 distinct words of 65 to 124 letters.
        // The limit is the size of the text's own word set, so the set of the
        // padded text fits only if it leaves the padding out.
        let common: Vec<&str> = COMMON_WORDS.iter().chain(CONTRACTION_PIECES).copied().collect();
        let long: Vec<String> = (0..60).map(|n| format!("q{}", "z".repeat(64 + n))).collect();
        let paddings = [String::new(), common.join(" "), long.join(" ")];
        let candidates = ["deploy", "staging", "caf\u{e9}", "istanbul", "\u{3c9}\u{3b9}", "x2", "missing"];
        let mut fired = 0;
        for seed in 0..60u64 {
            let g = Gen::new(seed + 70_000);
            let plain = g.text(1 + g.below(80));
            let limit = word_set(&plain, usize::MAX).body.len().max(1);
            let text = format!("{plain} {}", paddings[seed as usize % 3]);
            let set = word_set(&text, limit);
            assert!(set.body.len() <= limit && set.dropped == 0, "seed {seed}: {set:?}");
            assert_eq!(set.unmatchable_dropped > 0, seed % 3 != 0, "seed {seed}");
            // One or two of the text's own words that a reminder can hold,
            // and one time in three a word the text does not hold.
            let own: Vec<String> = words_of(&plain)
                .into_iter()
                .filter(|w| w.chars().count() <= 64 && !common.contains(&w.as_str()))
                .collect();
            let mut picked: Vec<&str> = Vec::new();
            for _ in 0..1 + g.below(2) {
                if !own.is_empty() {
                    picked.push(&own[g.below(own.len())]);
                }
            }
            if picked.is_empty() || g.below(3) == 0 {
                picked.push(candidates[g.below(candidates.len())]);
            }
            for (audience, body) in [("aud_raw", text.as_str()), ("aud_set", set.body.as_str())] {
                let create = format!("evt_c_{audience}_{seed}");
                let cue = IntentionCue::Words { words: &picked, task_scope: None, expires_at: None };
                let note = format!("check it {seed}");
                let report = intend(&conn, &event(&create, &note, "intention.create", audience), &cue)
                    .expect("intend");
                assert_eq!(report, IntendReport::Created);
                let id = format!("evt_e_{audience}_{seed}");
                let stored = append_source_event(&conn, &event(&id, body, "coding.tool_output", audience));
                assert_eq!(stored.expect("append"), AppendReport::Stored);
            }
            let state = |audience: &str| {
                get_intention(&conn, "prn_rec", audience, &format!("evt_c_{audience}_{seed}"))
                    .expect("get")
                    .map(|record| record.state)
            };
            assert_eq!(state("aud_raw"), state("aud_set"), "seed {seed}: {picked:?} in {text:?}");
            fired += usize::from(state("aud_set").as_deref() == Some("fired"));
        }
        // Both outcomes occur, so the comparison is not empty.
        assert!((10..50).contains(&fired), "{fired} of 60 fired");
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    /// Not a test. Whether `cut_text` may cut `text` just before byte `i`.
    fn cut_point(text: &str, i: usize) -> bool {
        text.get(i..).and_then(|rest| rest.chars().next()).is_some_and(is_plain_separator)
    }

    #[test]
    fn cut_text_keeps_the_head_and_tail_within_the_limit() {
        assert_eq!(CUT_MARKER.len(), 7);
        for seed in 0..2000u64 {
            let g = Gen::new(seed + 40_000);
            let text = g.text(1 + g.below(3000));
            for max in [0, 6, 7, 8, 100, 1001, 8192] {
                let (out, omitted) = cut_text(&text, max);
                assert!(out.len() <= max || (text.len() <= max && out == text), "seed {seed} max {max}");
                if text.len() <= max {
                    assert_eq!((out.as_str(), omitted), (text.as_str(), 0));
                } else if max < CUT_MARKER.len() {
                    assert_eq!((out.as_str(), omitted), ("", text.len()));
                } else {
                    // These texts never hold the marker's text, so it splits
                    // the result in one place (a prompt can hold it; see
                    // `cut_text_cuts_only_before_a_plain_separator`).
                    let (head, tail) = out.split_once(CUT_MARKER).expect("marker");
                    assert!(text.starts_with(head) && text.ends_with(tail), "seed {seed} max {max}");
                    assert_eq!(head.len() + omitted + tail.len(), text.len());
                    // Each end is the longest that fits in `room` and is cut
                    // just before a plain separator, or empty when none is.
                    let room = (max - CUT_MARKER.len()) / 2;
                    let start = text.len() - tail.len();
                    assert!(head.len() <= room && tail.len() <= room, "seed {seed} max {max}");
                    assert!(head.is_empty() || cut_point(&text, head.len()), "seed {seed} max {max}");
                    assert!(tail.is_empty() || cut_point(&text, start), "seed {seed} max {max}");
                    assert!(!(head.len() + 1..=room).any(|i| cut_point(&text, i)), "seed {seed} max {max}");
                    assert!(!(text.len() - room..start).any(|i| cut_point(&text, i)), "seed {seed} max {max}");
                }
            }
        }
    }

    #[test]
    fn cut_text_never_adds_a_word() {
        // The stored prompt is an event body the matcher reads, so a cut
        // must not give it a word the prompt does not hold (review of PR
        // #283): over 600 texts and every kind of limit, the matcher's words
        // of the cut are a subset of the matcher's words of the text.
        let mut cut = 0;
        for seed in 0..600u64 {
            let g = Gen::new(seed + 90_000);
            let text = g.cut_text(1 + g.below(400));
            let all = words_of(&text);
            let len = text.len();
            let mut limits = vec![0, 1, 6, 7, 8, 9, 10, 12, 16, 24, 40, 64, 100, 8192, usize::MAX];
            limits.extend([len / 4, len / 3, len / 2, len.saturating_sub(1), len, len + 1]);
            limits.extend((0..12).map(|_| g.below(len + 1)));
            for max in limits {
                let (out, omitted) = cut_text(&text, max);
                assert!(words_of(&out).is_subset(&all), "seed {seed} max {max}: {out:?}");
                assert!(out.len() <= max || out == text, "seed {seed} max {max}");
                if omitted == 0 {
                    assert_eq!(out, text, "seed {seed} max {max}");
                } else if max < CUT_MARKER.len() {
                    assert_eq!((out.as_str(), omitted), ("", len), "seed {seed} max {max}");
                } else {
                    assert_eq!(out.len() + omitted, len + CUT_MARKER.len(), "seed {seed} max {max}");
                }
                cut += usize::from(omitted > 0 && omitted < len);
            }
        }
        // Most cuts keep a head or a tail, so the subset is not trivially empty.
        assert!(cut > 5000, "{cut} cuts kept something");
    }

    #[test]
    fn cut_text_cuts_only_before_a_plain_separator() {
        let m = CUT_MARKER.len();
        // One long run and no separator: nothing of either end is kept.
        let run = "QUJD".repeat(5000);
        assert_eq!(cut_text(&run, 8192), (CUT_MARKER.to_string(), 20_000));
        // A cut that would fall inside a word moves back to the space before
        // it (head) or forward to the space after it (tail): room 12 would
        // keep `deploy check` and `oyment ready`.
        let text = "deploy checklist, then the staging deployment ready";
        assert_eq!(cut_text(text, m + 24), (format!("deploy{CUT_MARKER} ready"), text.len() - 12));
        // A cut right between a letter and U+0301 would keep `abe`, not a
        // word of the text, which holds `abéfg`. So would a cut at U+0591,
        // which U+0301 composes past (combining class 220, then 230).
        let text = "xy abe\u{301}fg and more words here";
        assert_eq!(cut_text(text, m + 12).0, format!("xy{CUT_MARKER} here"));
        let text = "xy aba\u{591}\u{301}g and more words here";
        assert_eq!(words_of(text), words_of("xy ab\u{e1}\u{591}g and more words here"));
        assert_eq!(cut_text(text, m + 12).0, format!("xy{CUT_MARKER} here"));
        // The same with U+0334, a mark of combining class 1 that is not a
        // letter: U+0301 composes past it too, so a cut before it would
        // keep `ae`, not a word of the text, which holds `aé` (review T1:
        // class 1 must not count as a plain separator).
        let text = "xy ae\u{334}\u{301}g and more words here";
        assert_eq!(words_of(text), words_of("xy a\u{e9}\u{334}g and more words here"));
        assert_eq!(cut_text(text, m + 10), (format!("xy{CUT_MARKER} here"), 23));
        // Hangul jamo compose with the jamo before them: room 9 would keep
        // `ab ` and two jamo that compose to a syllable the text does not
        // hold, and a tail that starts with two jamo that compose to nothing.
        let text = "ab \u{1100}\u{1161}\u{11a8} and \u{1100}\u{1161}\u{11a8} cd";
        assert_eq!(cut_text(text, m + 18).0, format!("ab{CUT_MARKER} cd"));
        // NFC replaces U+037E (a question mark) with `;`: never a cut point,
        // though cutting before it would not change a word.
        assert!(!is_plain_separator('\u{37e}') && is_plain_separator(';'));
        assert!(!is_plain_separator('\u{301}') && !is_plain_separator('\u{591}'));
        assert!(is_plain_separator('\u{20dd}') && !is_plain_separator('a'));
        // A limit equal to the marker, or one byte more, keeps only the
        // marker; one byte less keeps nothing.
        let text = "alpha beta gamma delta";
        assert_eq!(cut_text(text, m), (CUT_MARKER.to_string(), text.len()));
        assert_eq!(cut_text(text, m + 1), (CUT_MARKER.to_string(), text.len()));
        assert_eq!(cut_text(text, m - 1), (String::new(), text.len()));
        assert_eq!(cut_text(text, 0), (String::new(), text.len()));
        assert_eq!(cut_text(text, 1), (String::new(), text.len()));
        assert_eq!(cut_text(text, usize::MAX), (text.to_string(), 0));
        assert_eq!(cut_text("", 0), (String::new(), 0));
        // The marker appears once, between the ends, when the text does not
        // hold it. A prompt can hold the marker's text, and then the first
        // marker in the result need not be the cut: readers must not parse
        // the marker; the recorder writes the bytes left out in the trace.
        let text = "alpha beta gamma delta epsilon";
        let (out, _) = cut_text(text, m + 16);
        assert_eq!((out.as_str(), out.matches(CUT_MARKER).count()), (format!("alpha{CUT_MARKER} epsilon").as_str(), 1));
        let text = format!("one{CUT_MARKER}two three four five six seven eight nine ten");
        let (out, omitted) = cut_text(&text, m + 20);
        assert_eq!((out.as_str(), omitted), (format!("one\n[...]{CUT_MARKER} nine ten").as_str(), 36));
        assert_eq!(out.split_once(CUT_MARKER).map(|(head, _)| head), Some("one"), "the marker is not where the cut is");
    }

    #[test]
    fn no_letter_or_digit_composes_from_a_plain_separator() {
        // The cut's other half of the argument: NFC can compose a plain
        // separator with the marks after it, and the result must still not
        // be a letter or digit, or the word before the cut would grow in the
        // prompt but not in the cut. Every composition from a separator
        // decomposes to start with the start of that separator's own
        // decomposition, so it is enough that no letter or digit's
        // decomposition starts where a separator's does.
        use unicode_normalization::char::decompose_canonical;
        let first = |c: char| {
            let mut first = None;
            decompose_canonical(c, |d| {
                first.get_or_insert(d);
            });
            first.expect("a decomposition is never empty")
        };
        let chars: Vec<char> = (0..=0x10ffffu32).filter_map(char::from_u32).collect();
        let starts: BTreeSet<char> = chars.iter().copied().filter(|&c| is_plain_separator(c)).map(first).collect();
        let bad: Vec<char> = chars.iter().copied().filter(|&c| c.is_alphanumeric() && starts.contains(&first(c))).collect();
        assert_eq!(bad, Vec::<char>::new());
        assert!(starts.contains(&'=') && starts.contains(&'\u{a8}'), "the test sees the composing separators");
    }
}
