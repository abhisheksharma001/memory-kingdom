//! The two forms the coding-agent recorder stores (F-51.8a; spec section 11,
//! memo D-060 item 7): tool output as a word set, a typed prompt as text cut
//! to a size. Both take text that `redact` has already returned; neither
//! redacts, and neither may be called on text before redaction, because a
//! cut made first could split a secret so that no rule matches either half.

use std::collections::BTreeMap;

/// What `cut_text` puts between the head and the tail it keeps.
pub const CUT_MARKER: &str = "\n[... bytes omitted ...]\n";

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
/// `max_bytes` bytes; otherwise its head, `CUT_MARKER`, and its tail, each
/// end cut at a character boundary, in at most `max_bytes` bytes. Returns
/// the text and how many bytes were left out. When `max_bytes` is smaller
/// than the marker, nothing is kept.
pub fn cut_text(text: &str, max_bytes: usize) -> (String, usize) {
    if text.len() <= max_bytes {
        return (text.to_string(), 0);
    }
    if max_bytes < CUT_MARKER.len() {
        return (String::new(), text.len());
    }
    let room = (max_bytes - CUT_MARKER.len()) / 2;
    let mut head = room;
    while !text.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = text.len() - room;
    while !text.is_char_boundary(tail) {
        tail += 1;
    }
    (format!("{}{CUT_MARKER}{}", &text[..head], &text[tail..]), tail - head)
}

#[cfg(test)]
mod tests {
    use super::{cut_text, word_set, WordSet, CUT_MARKER};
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
    }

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

    #[test]
    fn cut_text_keeps_the_head_and_tail_within_the_limit() {
        assert_eq!(CUT_MARKER.len(), 25);
        for seed in 0..2000u64 {
            let g = Gen::new(seed + 40_000);
            let text = g.text(1 + g.below(3000));
            for max in [0, 24, 25, 26, 100, 1001, 8192] {
                let (out, omitted) = cut_text(&text, max);
                assert!(out.len() <= max || (text.len() <= max && out == text), "seed {seed} max {max}");
                if text.len() <= max {
                    assert_eq!((out.as_str(), omitted), (text.as_str(), 0));
                } else if max < CUT_MARKER.len() {
                    assert_eq!((out.as_str(), omitted), ("", text.len()));
                } else {
                    let (head, tail) = out.split_once(CUT_MARKER).expect("marker");
                    assert!(text.starts_with(head) && text.ends_with(tail), "seed {seed} max {max}");
                    assert_eq!(head.len() + omitted + tail.len(), text.len());
                    let room = (max - CUT_MARKER.len()) / 2;
                    assert!(head.len() <= room && head.len() + 3 >= room, "seed {seed} max {max}");
                    assert!(tail.len() <= room && tail.len() + 3 >= room, "seed {seed} max {max}");
                }
            }
        }
    }
}
