# Prior art: classical Indian knowledge methods — can they propose rules for FAUNA?

Status: reference notes, written 2026-12-01; Parts D, E, F, and G added the same day. Not a design, not a dependency, and not a decision. Raised by the owner's question on 2026-12-01: can the classical methods studied for the owner's separate Shastra Leads project (outside this repository) give FAUNA anything, in the stages still to come and in the engine as built? No research flag id is allocated here; the planner allocates one if the owner wants this pursued. Nothing in `../../engine/` was changed.

## Sources

Every web source below was read on 2026-12-01 from a cached index copy; the copy's date is given. None was read live.

- Memory is not its own source of knowledge in Nyāya, and a memory is only as true as the experience that formed it: [Stanford Encyclopedia of Philosophy, "Analytic Philosophy in Early Modern India"](https://plato.stanford.edu/eNtRIeS/early-modern-india) (copy 2026-05-26).
- Knowledge sources, knowing an absence, and standing belief judged by the experience that formed it: [Stanford Encyclopedia of Philosophy, "Epistemology in Classical Indian Philosophy", Summer 2026 edition](https://plato.stanford.edu/archives/sum2026/entries/epistemology-india) (copy 2026-11-29).
- The Nyāya list of what brings a memory back: [Dasgupta, *A History of Indian Philosophy*, vol. 1, p. 316](https://en.wikisource.org/wiki/Page:A_History_of_Indian_Philosophy_Vol_1.djvu/316) (copy 2026-09-08). **Sources disagree on the count:** Dasgupta gives 19 items, [a 2026 essay](https://jivausa.org/2026/03/15/mechanisms-of-sa%E1%B9%81skaras) (copy 2026-10-24) says the sūtra (cited as 3.2.42) lists 26, and a third source reports 23. The sūtra number also varies by edition. Both counts are reported; neither is used as a fact below.
- When a general rule may be asserted (seen together, absent together, no hidden condition): [Chatterjee, *The Nyāya Theory of Knowledge*, on the ground of a universal relation](https://wisdomlib.org/hinduism/essay/the-nyaya-theory-of-knowledge/d/doc1540458.html) (copy 2026-05-24) and [Dasgupta, vol. 1, on inference](https://wisdomlib.org/hinduism/book/a-history-of-indian-philosophy-volume-1/d/doc209824.html) (copy 2026-07-14).
- The three faults of a definition (too wide, too narrow, impossible): [Radhakrishnan, *Indian Philosophy*](https://archive.org/stream/in.ernet.dli.2015.222901/2015.222901.Indian-Philosophy_djvu.txt) (copy 2026-10-23) and [Das, "The Search for Definitions in Early Nyāya-Vaiśeṣika"](https://dasnilanjan.com/uploads/5/7/6/4/57640813/the_search_for_definitions_in_early_nya%CC%84ya-vais%CC%81es%CC%A3ika_-_jip_submission.pdf) (copy 2026-05-18).
- How Pāṇini's grammar settles a clash between two rules: [Rajpopat, "In Pāṇini We Trust", Cambridge PhD thesis](https://repository.cam.ac.uk/handle/1810/332654?show=full) (abstract copy 2023-05-31; full text copy 2026-11-14) and [a worked model in Python](https://prasad.tech/blog/panini-ashtadhyayi-rewrite-system) (copy 2026-11-19). The thesis itself argues the traditional reading of the tie-break rule is wrong, so the tie-break is contested; "an exception beats its general rule" is common to both readings.
- The six marks for finding what a text really intends: [advaita-l list, 2011](https://advaita-vedanta.org/archives/advaita-l/2011-June/027693.html) (copy 2026-12-01) and [Sivananda, on the six marks](https://sivanandaonline.org/?cmd=displaysection&section_id=776) (copy 2026-05-26). These are teaching summaries, not scholarly editions.
- For Part D (added the same day, also cached copies read 2026-12-01):
  - How the Ṛgveda is arranged, how a hymn out of order shows an insertion, and what the old indexes record: [Jamison and Brereton, *The Rigveda*, introduction](https://vedisk.sites.ku.dk/files/2021/09/Jamison-Brereton-s.-2-15.pdf) (copy 2026-10-21), a scholarly source; and [Wikipedia, "Anukramaṇī"](https://en.wikipedia.org/wiki/Rigveda_Anukramani) (copy 2026-08-02).
  - The recitation patterns: [a 2026 article on the recitation modes](https://rigveda.live/blog/rigveda-oral-transmission-padapatha-vedic-schools) (copy 2026-11-22). This is a popular site that cites Staal's studies; Staal was not read. Its comparison with modern error-correcting codes is its own and is not relied on here.
  - Yoga Sūtra 1.9 and 1.11: [Pines and Gelblum's notes on al-Bīrūnī's version](https://archive.org/stream/albiruniyoga/albiruniyoga_djvu.txt) (copy 2026-11-29) and [the sūtra with its commentaries](https://wisdomlib.org/hinduism/book/yoga-sutras-with-commentaries/d/doc1216610.html) (copy 2026-06-05). **Two readings of 1.11 exist** and both are reported in D5.
  - Bṛhadāraṇyaka Upaniṣad, the teacher lists and verse 2.4.5: Wikipedia, ["Brihadaranyaka Upanishad"](https://en.wikipedia.org/wiki/Brihad-Aranyaka) (copy 2019-06-19, old) and ["Nididhyāsana"](https://en.wikipedia.org/wiki/Nididhy%C4%81sana) (copy 2026-10-22).
  - "The heard text outranks the remembered one": [a question-and-answer page quoting Jha's translation of the Mīmāṃsā Sūtra 1.3.1–3](https://hinduism.stackexchange.com/questions/32213/what-do-ancient-hindu-acharyas-say-about-accepting-the-authority-of-shruti-but-d) (copy 2026-10-13). The translation itself was not opened.
  - The five marks of a Purāṇa: [a teaching page](https://vedicpeople.com/knowledge/panchalakshana-of-a-purana) (copy 2026-11-16). Not a scholarly edition.
  - Chāndogya Upaniṣad 7.26.2 and Bhagavad Gītā 15.15: [a verse page](https://holy-bhagavad-gita.org/chapter/15/verse/15) (copy 2026-11-20) and [a blog quoting the Chāndogya line](https://mukundapriya.blogspot.com/2019/02/subhashitham020-ahara-suddhau-sattva.html) (copy 2026-08-11). Devotional sites; used only for the two lines quoted under "Words only".
- For Part E (added the same day). Each was read on 2026-12-01 as a search-result extract of a cached copy, not as a full page:
  - Four kinds of absence: [Encyclopedia.com, "Negation in Indian Philosophy"](https://encyclopedia.com/humanities/encyclopedias-almanacs-transcripts-and-maps/negation-indian-philosophy) (copy 2026-11-02) and [Stanford Encyclopedia of Philosophy, "Gaṅgeśa", Spring 2021 edition](https://plato.stanford.edu/archives/spr2021/entries/gangesa) (copy 2026-11-12).
  - Valid by default, or valid only once confirmed: [a 2018 journal article on the Nyāya commentators](https://link.springer.com/article/10.1007/s40961-018-0143-0) (copy 2026-10-25) and [a university course unit](https://egyankosh.ac.in/bitstream/123456789/81063/1/Unit-20.pdf) (copy 2026-05-29).
  - Whether several sources may confirm one thing: [a 2021 journal article, abstract only](https://tandfonline.com/doi/abs/10.1080/09552367.2021.1967571) (copy 2026-08-13).
  - The six-rung ladder, quoting Mīmāṃsā Sūtra 3.3.14: [a study of Mīmāṃsā interpretation](https://wisdomlib.org/hinduism/essay/mimamsa-interpretation-of-vedic-injunctions/d/doc627901.html) (copy 2026-06-04).
  - Five ways a reason fails: [a study of inference in Nyāya, giving Gaṅgeśa's list](https://wisdomlib.org/hinduism/essay/anumana-inference-in-nyaya/d/doc627348.html) (copy 2026-06-12) and [Wikipedia, "Nyāya Sūtras"](https://en.wikipedia.org/wiki/Ny%C4%81ya_S%C5%ABtras) (copy 2026-11-21). **The two lists differ on the fifth item** (offered at the wrong time, or overruled by a stronger source); both are reported in E5.
  - Postulation: [a 2019 paper on the commentators of the Ślokavārttika](https://mimamsa.logic.at/files/arthapatti_commentators_27_1_2019.pdf) (copy 2026-11-20) and [Chatterjee, *The Nyāya Theory of Knowledge*, on postulation](https://wisdomlib.org/hinduism/essay/the-nyaya-theory-of-knowledge/d/doc1540501.html) (copy 2026-07-17). **The schools disagree:** Mīmāṃsā counts it as its own source of knowledge, Nyāya says it is a kind of inference.
  - Two kinds of "not": [a 2022 journal article on the grammarian Nāgeśa](https://link.springer.com/content/pdf/10.1007/s10781-022-09527-z.pdf) (copy 2026-08-27) and [a journal abstract on negation in Pāṇini's rules](https://cambridge.org/core/journals/language/article/abs/negations-in-paninian-rules/DC07A71B9D3BD72F7BD1FA5736997789) (copy 2026-10-16).
  - The Jaina "in some respect" and its seven statements: [*Handbook of Logical Thought in India*](https://link.springer.com/article/10.1007/978-81-322-2577-5) (copy 2026-10-24).
  - Carrying a procedure to a similar case: [Jha's account of the Prābhākara school, on transfer](https://digitalcollections.crl.edu/record/365021/files/236.pdf) and [on what is dropped](https://digitalcollections.crl.edu/record/365021/files/248.pdf) (copies 2026-11-12 and 2026-11-11).
  - The sceptics who reject every general rule: ["The Problem of Induction in Indian Philosophy", 1984](https://jstor.org/stable/1398916) (copy 2026-10-24).
  - Recognition as one act that joins the present thing and the past one: [a study of Buddhism and Nyāya](https://wisdomlib.org/buddhism/essay/buddhism-and-nyaya-study/d/doc1239594.html) (copy 2026-06-03).
- For Part F (added the same day). Each was read on 2026-12-01 as a search-result extract of a cached copy, not as a full page:
  - The theories of how a mistake happens: [Chatterjee, *The Nyāya Theory of Knowledge*, on theories of illusion](https://wisdomlib.org/hinduism/essay/the-nyaya-theory-of-knowledge/d/doc1540311.html) (copy 2026-05-04), a scholarly book; [a teaching summary](https://sivanandaonline.org/?cmd=displaysection&section_id=804) (copy 2026-05-23); and [a 2010 list post](https://advaita-vedanta.org/archives/advaita-l/2010-April/024317.html) (copy 2026-05-25). The schools argue against each other's account; all are reported in F1 and none is taken as the right one.
  - Whether a result already sits in its cause: [Wikipedia, "Satkaryavada"](https://en.wikipedia.org/wiki/Satkaryavada) (copy 2026-11-08) and [a study of the Nyāya-Vaiśeṣika categories, on the opposite view](https://wisdomlib.org/hinduism/essay/nyaya-vaisheshika-categories-study/d/doc1149928.html) (copy 2026-07-16).
  - The inseparable tie and the separable one, and the list of seven categories: [a study of Nyāya-Vaiśeṣika](https://wisdomlib.org/hinduism/essay/nyaya-vaisheshika-critical-and-historical-study/d/doc1455994.html) (copy 2026-07-03) and [a 2024 journal article](https://anantaajournal.com/archives/2024/vol10issue1/PartA/9-5-44-994.pdf) (copy 2026-11-14).
  - A person as a stream of events, and the two kinds of truth: [Stanford Encyclopedia of Philosophy, "Buddha"](https://plato.stanford.edu/entries/buddha) (copy 2026-11-19).
  - The sentence as the unit of meaning: [Internet Encyclopedia of Philosophy, "Bhartrihari"](https://iep.utm.edu/bhartrihari) (copy 2026-11-19) and [Britannica, on the linguistic philosophies](https://britannica.com/topic/Indian-philosophy/The-linguistic-philosophies-Bhartrihari-and-Mandana-Mishra) (copy 2026-11-03), which also records that a rival school rejected the idea.
- For Part G (added the same day):
  - The book's contents and arguments: [Stanford Encyclopedia of Philosophy, "Gaṅgeśa"](https://plato.stanford.edu/entries/gangesa/), by Stephen Phillips, who made the only complete English translation. Read **live** on 2026-12-01; the page gives its last substantive revision as 2024-06-04. Sections 1 to 3.1 were read as page text. Sections 3.2 to 7 were read as a tool's summaries of the live page, not as the page text, so a quotation from them may not be exact.
  - The section list of that translation (*Jewel of Reflection on the Truth about Epistemology*, 3 volumes, 2020): [a bookseller's copy of the publisher's table of contents](https://fishpond.com/Books/Jewel-of-Reflection-on-Truth-about-Epistemology-Gangesa-Stephen-Phillips-Translated-by/9781350066533) (stored copy 2026-08-16, read 2026-12-01).
  - Size and dating: [Wikipedia, "Tattvachintamani"](https://en.wikipedia.org/wiki/Tattvacint%C4%81ma%E1%B9%87i), read live on 2026-12-01. **It disagrees with itself:** one sentence gives about 1325, another the 12th century. The Stanford article gives the first half of the 14th century. Both are reported.
  - A mark that is in a thing, and a pointer that only helps find it: [a 1992 journal article on word meaning in Nyāya](https://link.springer.com/article/10.1007/bf00157340) (extract of a copy dated 2026-10-24) and [a paper on verbal roots in Navya-Nyāya](http://archive.org/download/indologicataurinensia_202204/volumes/vol41_42/IT_41_42_10_WADA.pdf) (extract of a copy dated 2026-11-08).
  - Gaṅgeśa's definition of knowledge and why it leaves memory out: [a 2025 paper on knowing in Nyāya](https://philarchive.org/archive/SYLOTPv1) (extract of a copy dated 2026-05-10).
  - The modern projects named in the owner's notes: [arXiv 2604.04937](https://arxiv.org/abs/2604.04937), read live on 2026-12-01, and four GitHub repositories read through the GitHub API on 2026-12-01.
- FAUNA's own state was read from `main` at `b69a8b6` on 2026-12-01: [`../../PRD.md`](../../PRD.md) §1, §4.0 and §6, [`../intentions-v1.md`](../intentions-v1.md) §5, §7, §8 and §11, [`../mechanisms/README.md`](../mechanisms/README.md), [`../mechanisms/species-roster.md`](../mechanisms/species-roster.md), [`../prd/index.md`](../prd/index.md), and the public function list of `../../engine/src/lib.rs`. The full PRD, the tickets in [`../steps.md`](../steps.md), and the engine code were **not** read in full, so "not found" below means "not found in those parts".

**Not checked by anyone qualified.** The pairings of a classical idea with a FAUNA rule are the writer's own (Claude, 2026-12-01). No Sanskrit scholar has reviewed them.

## What these methods are, in plain words

- **Nyāya** is the classical Indian school of logic. It asks "how do you know that?" and sorts every piece of knowledge by its source: seen directly, inferred, told by a reliable speaker, or known by comparison. Other schools add a fifth: known because you looked properly and it was not there.
- **Pāṇini's grammar** (about 4,000 short rules for Sanskrit) is a rule system with written rules for what happens when two rules clash. Its comparison with modern grammar notation is disputed by scholars, so nothing here leans on that comparison.
- **Mīmāṃsā** is the school of text interpretation. It separates an instruction from praise or exaggeration.
- In n8n terms: Nyāya is a label on every item saying which node produced it. Pāṇini is a Switch node with a written rule for which branch wins when two match. Mīmāṃsā is a filter that drops "this is the best thing ever" and keeps "do this".

## The method is already shared

FAUNA's rule is: biology proposes a rule, and a test against a simpler rival decides whether it stays ([`../mechanisms/README.md`](../mechanisms/README.md), cross-cutting rule 6). The Shastra Leads plan has the same rule under another name. So nothing below asks for a redesign. Each item is one more **rival rule** for a proof test that FAUNA would run anyway. A classical source is no more evidence than an animal study is: the test decides.

## Already the same: no change

| FAUNA rule (built or decided) | Classical counterpart | Note |
|---|---|---|
| Repetition is not evidence; re-reading changes nothing; first-report confidence never changes | A memory has no authority of its own; it is as true as the first experience behind it | Agreement between two traditions, not proof. The Nyāya account assumes memory copies perfectly; FAUNA does not assume that, and is stricter. |
| The binary or hook that writes an event fixes its trust label; no text can choose one ([`../intentions-v1.md`](../intentions-v1.md) §11) | Testimony counts only from a reliable speaker: trust comes from who speaks, not from what the words claim | Same rule. |
| Never overwrite; revisions add versions | Commentary layers: a later comment is added beside the text, never written over it | Same rule. |
| The due list is a short index; full text only by id | Short rule first, full commentary on request | Same rule. |

## Part A — the engine as built (event log, reminders, coding adapter)

Four candidates. None is built, planned, or ticketed. Each names the plain baseline it would have to beat.

| # | Classical idea | Where it lands today | Candidate (proposed) | Plain baseline | Verdict |
|---|---|---|---|---|---|
| A1 | **Three faults of a definition:** too wide, too narrow, impossible | A cue is a definition of the events a reminder should catch. "Impossible" is already refused at create. "Too wide" is a fixed English list (124 common words plus 25 contraction pieces, 149 in all). "Too narrow" is not measured. | A read-only count at create: of this pair's last stored events, how many would this cue have fired on. Shown as a number; a warning above a limit the owner sets. Plus one report of three counts for the daily-use gate. | The fixed word list alone | **Candidate.** Strongest of the four. |
| A2 | **The syllable, not the letter, is the unit of the script:** a consonant cluster with its vowel is one unit, and the joining mark is inside it | Memo item O-036: the word split cuts Hindi words at the joining mark, so most Hindi words with a joined consonant cannot be cue words | No new rule. O-036 already proposes that a combining mark joins the word it follows. | — | **Supports O-036.** Adds a test text only (Part C). |
| A3 | **The five-step statement:** claim, reason, rule with an example, application, conclusion | The due item gives a reason code, the cue, the firing event's id, and trust labels. The spec lists as a weakness that a word set "cannot show a person why a reminder fired" ([`../intentions-v1.md`](../intentions-v1.md) §11). | A read-only "explain" for one reminder and one event that walks the six cue conditions of §5 and prints pass or fail for each. It writes nothing. | The reason code alone | **Candidate, small.** The classical form supplies only the layout. |
| A4 | **An exception beats its general rule, and a tie has a stated winner** | The order of checks for close requests is stated in prose ([`../intentions-v1.md`](../intentions-v1.md) §8: the trust check comes first). | One table in the spec giving the order of every check, for create and for close, and one test that runs every combination. Documents and tests only. | The prose as it stands | **Candidate, small.** Not checked: whether such a table already exists in a ticket. |

### A1 in more detail

- **What is true today.** A reminder fires when all its cue words appear in one event (F-47). Memo item O-013 part 2, recorded 2026-11-09: the common-word list is the Snowball English list only, so words such as *will*, *just*, and *may* are accepted as cues and would fire on most events. The list is English-only, so it does nothing for a Hindi cue.
- **Why this fits the architecture.** Once the recorder (F-51.8) stores tool output as word sets, the count is a scan of a bounded number of stored events for one principal and audience. It needs no index, no model call, and no network.
- **The three counts for the daily-use gate** ([`../../PRD.md`](../../PRD.md) §4.0, gate 2, which asks for reminders created, fired, missed, and closed): fired on noise (too wide), expired without firing or reported missed (too narrow), and refused at create (impossible). `ExpiredUnfired` already exists as a due reason.
- **What would make us drop it.** On the owner's own log, the count catches no reminder that the fixed list missed.
- **Must not.** Refuse a create on the count alone; change when a reminder fires; read another pair's events; write anything when the count is read.
- **Limit.** A new audience has no stored events, so the count says nothing there and the fixed list remains the only guard.

### A2 in more detail

A standalone probe run on 2026-12-01 (rustc 1.98.0, the same `char::is_alphanumeric` test the engine's split uses; the engine itself was not built or run):

| Text | Accepted as one cue word | Event text splits into |
|---|---|---|
| काम (work) | yes | 1 piece |
| दवाई (medicine) | yes | 1 piece |
| क्या (what) | no | 2 pieces |
| स्कूल (school) | no | 2 pieces |
| डॉक्टर (doctor) | no | 2 pieces |
| प्रोजेक्ट (project) | no | 3 pieces |

The vowel signs and the nasal dot count as letters; the joining mark (U+094D) and the dot below (U+093C) do not. This matches what the O-031 planner found on 2026-11-11 ([`../prd/log.md`](../prd/log.md)). It is a missed fire or a refused create only, never a cross-pair leak.

### What was looked at for the redactor and not reopened

Pāṇini's grammar has a rule that the output of a late rule is invisible to earlier rules. The same idea applied to the redactor would make a `[REDACTED]` span invisible to every rule on a second pass, which would close the idempotence gap of issue #230. That is the code change the owner already declined on 2026-11-16 by choosing option A for F-51.3a (document the exception as a class). This page brings no new evidence, so it does not reopen that decision.

## Part B — stages not built yet

| # | Classical idea | Stage, PRD | Candidate (proposed) | What it would add | Check before proposing |
|---|---|---|---|---|---|
| B1 | **Knowing by absence:** "I looked properly and it is not there" is knowledge, but only when the check could have found the thing | E and A; P07, P02 | A stored "checked, absent" record: what was looked for, in which scope, by which check, and when; with the "stale, re-observe" flag of stage D | Today "not covered" means "no memory of it". This would let an agent skip a search it already ran. | FR-36: an absence record must never be read as "safe". A stale absence is a risk, so the freshness flag is not optional. |
| B2 | **When a general rule may be asserted:** seen together, absent together, no counter-case, and no hidden condition | C; P05 | Promote a fact only when trusted episodes agree, the cases without the cause also lack the effect, one verified counter-case blocks promotion, and a fact that holds only under one condition is stored scoped to it | A clearly stated rival for the promotion gate, which the 2026-11-15 science audit marked as theory only | Whether "N trusted episodes from different sessions" already covers the hidden-condition check in practice |
| B3 | **How was it known:** seen, inferred, told, by comparison, by absence | P00, P03, P04 | One field for the way a record was known, and one rule: a record known by inference never revises a record known by observation; it becomes a flagged sibling | FAUNA holds this today across `source_trust`, FR-12 (synthesized provenance), and FR-40 (socially received claims) | This may be only a name for values the provenance field will already carry. Read P03 and P04 when they are written. |
| B4 | **Instruction or praise:** six marks show what a speaker really intends; exaggeration is not an instruction | P12 | Before a preference is stored, a check that drops exaggeration ("worst API ever"). A repeat may raise how much the preference matters, never how true it is. | A candidate answer to P12's open question of which preference changes need confirmation | Cross-cutting rule 3 (repetition is not evidence) must hold: the repeat touches salience only. Whether this can be done with no model call is unknown. |
| B5 | **What brings a memory back:** a classical list of triggers such as likeness, sequence, and opposition | G; P01 | A checklist only: which kinds of cue a reminder cannot express today (only exact words and a time) | A list to review after the daily-use numbers exist | The count of triggers differs by source (19, 23, or 26). Likeness would need a model or embeddings, which v1 excludes. |

## Part C — reuse from the Shastra Leads build plan

These come from that project's plan, not from any classical text. Nothing is built in either project.

| Item | In Shastra Leads | In FAUNA | Verdict |
|---|---|---|---|
| One test rig | An experiment comparing short cards, full records, and short-then-full when feeding records to a model; a record of each classical-versus-modern comparison, losses included | The stage E proof test (short keys against full bodies) and the evaluation harness P11, which is not planned yet | **Design once.** The two questions are the same question. Python is allowed for evaluation under ADR-013. |
| Quote checker | Every quoted line is checked against the stored text | FR-25: "no text from the erased source survives in a shared record" needs the same check pointed the other way | **Candidate for P08's proof test.** |
| Hindi test text | The pilot text is a 16th-century Hindi (Awadhi) hymn in Devanagari, with many joined consonants. Its age puts the text in the public domain; the owner confirms the printed edition. | A fixture for the O-036 step: every word of the text should survive the split as one word | **Candidate fixture** when O-036 is planned. |

## Part D — from the Veda, the Upaniṣads, and the Purāṇas

Added 2026-12-01 on the owner's follow-up question: is there more in these three bodies of text? Parts A and B drew on the logic and grammar schools. These three have different strengths:

- **The Veda** was kept exact for a very long time with no writing. Its methods are about not losing or changing a single word. That is the closest match to a memory engine.
- **The Upaniṣads** are about how knowledge is taken in and held. They give few mechanisms.
- **The Purāṇas** record who told what to whom, and which age a thing belongs to.

In n8n terms: the Veda gives checks that a workflow's data did not change between nodes; the Upaniṣads describe the order of the nodes; the Purāṇas are the execution log that says who ran what, and when.

| # | Source idea | Where it lands in FAUNA | Candidate (proposed) | Plain baseline | Verdict |
|---|---|---|---|---|---|
| D1 | **Two forms of one text that must agree** (Veda): the hymn is kept as running speech and again word by word, and a slip in one shows against the other | The log is the truth and the reminder table is built from it. `rebuild_intentions` exists. No command compares the two; the program's commands today are due, ack, cancel, rearm, adopt, and unadopt. | A read-only check command: replay the log inside a transaction that is rolled back, compare the result with the live rows, and print any difference. It repairs nothing. | Trusting the incremental upkeep and its tests, as today | **Candidate.** |
| D2 | **Step recitation** (Veda): each word is recited with the next one, so a dropped word breaks the chain | The design in [R-12](../research.md#r-12--should-faunas-records-carry-content-fingerprints-and-checksums-like-dna-storage-error-correction) covers a flipped byte (page checksums) and content fingerprints. Neither notices a row that is simply missing, and sequence numbers skip in normal use (memo F-048), so a gap proves nothing. | Each event also stores the id of the previous event of the same principal and audience. A missing middle row breaks the chain. | Sequence numbers plus page checksums | **Candidate input to R-12.** See limits below. |
| D3 | **A fixed order makes an insertion visible** (Veda): hymns sit in a strict order, so scholars spot a later insertion because it is out of place; an old index also lists each hymn's first word, verse count, poet, deity, and metre | The log has an append order (`seq`) and a store time (`recorded_at`) | One more line in the D1 check: as `seq` rises, the store time never goes backwards. A violation is reported, not repaired. | None today | **Candidate, small.** A clock set back would raise a false alarm. |
| D4 | **Every hand is named** (Upaniṣads, Purāṇas): the Bṛhadāraṇyaka ends two sections with lists of 57 and 59 teachers in order; a Purāṇa is told as "this one told that one" | FR-24 (text an agent wrote for a later agent) and shared memory, which is off by default | A record handed from one agent to another carries the ordered list of hands. Its trust is the lowest in the list and never rises. A list with a missing hand is `untrusted`. | The last writer's label only | **Later.** No consumer needs it now. |
| D5 | **Memory neither adds nor loses** (Yoga Sūtra 1.11, a later classical text, not a Veda) | Consolidation, P05; FR-12 (a higher-order note is stored with source links) | Two properties for every derived record. *No additions:* each stated value traces to a source record. *No loss:* its sources still return by id. For structured slots, which is all v1 consolidation handles, both checks are exact and need no model. | Source links alone | **Candidate proof property for P05.** |

**Limits of D2.** It needs a table change, and the engine has no migration ([`../../PRD.md`](../../PRD.md) §4.0). It finds an accidental loss; a deliberate editor can relink the chain. Legal erasure removes rows on purpose, so the erasure receipt would have to record the bridge. In its favour: a previous-event id is not a fingerprint of content, so it avoids the erased-hash problem R-12 records.

**Two readings of D5's source.** One translation reads Yoga Sūtra 1.11 as "memory is not adding to what was experienced"; another reads it as "memory is not letting what was experienced slip away". D5 uses both, one property each, and depends on neither being the only correct reading.

### Already the same: no change

| FAUNA rule | Source counterpart | Note |
|---|---|---|
| The log is truth; a projection that disagrees is rebuilt from the log | Mīmāṃsā Sūtra 1.3.3: when the heard text and a remembered text conflict, the remembered one is set aside | Same rule. **Do not copy the next step:** the same passage presumes that an unchallenged remembered text rests on a lost source. FAUNA requires the opposite: a derived record whose source is gone is rebuilt or removed (FR-25). |
| A rebuild replays each recorded outcome and never re-applies today's rules ([`../intentions-v1.md`](../intentions-v1.md) §9) | The Purāṇas divide time into ages, each with its own ruler and its own rules | Same idea: judge a record by the rules of its own age. It supports the schema-version check that PRD §4.0 already proposes. |
| Episodes first, then a checked promotion to a general fact | Bṛhadāraṇyaka 2.4.5: hear, then reason about it, then settle it | A name for the order of stages. Adds nothing beyond B2 and B3. |
| Text a model wrote with no source event is `untrusted` or stored as synthesized | Yoga Sūtra 1.9: knowledge that follows words and has no object behind it | A name only. |

### Words only, no rule

- Chāndogya Upaniṣad 7.26.2: when what is taken in is clean, the mind is clean, and then memory holds firm. The line literally speaks of food; whether commentators read it as everything taken in was not checked. It reads like a motto for the write gate. It is not a mechanism.
- Bhagavad Gītā 15.15 (part of the Mahābhārata epic) names memory, knowledge, and their loss together as three functions. A motto for a lifecycle product, nothing more.
- The four states of awareness, the five layers of a person, and the chariot picture (Upaniṣads) were considered from memory and not checked on 2026-12-01. No testable rule was seen in them, so none is proposed.

## Part E — from the owner's wider lists (other logic schools, Mīmāṃsā detail, Jaina and Buddhist logic, the sciences)

Added 2026-12-01 on the owner's third question. The owner supplied three catalogues of about 230 named systems (Indian logic schools, Vedānta, grammar, Tantra, law, medicine, mathematics, and Western logic) and one note on memorising techniques. The catalogues read as machine-written summaries and were **not** checked as a whole. Only the entries used below were checked against a source.

**How the lists sort.**

- **Most entries are theories of what the world is made of** (the Vedānta schools, Sāṃkhya, the Śaiva and Tantric systems, atoms, causation). They give no rule for a memory engine. **Corrected the same day in Part F:** this was too strong. Some of these theories match FAUNA's core, and four give a candidate.
- **About twenty are already in Parts A to D** under plainer names: the five-step statement, the general rule and its hidden condition, knowing by absence, an exception beating its rule, praise against instruction, the six marks, the trigger list, the old indexes, the recitation patterns, and Yoga Sūtra 1.11.
- **The memorising note is all covered.** Its four parts are B5 (triggers), the carry-over item under "Looked at and not proposed", D1 to D3 (indexes and recitation), and D5.
- **Eight entries give something new.** They are in the table below. All are for stages not built; none changes the engine as built.

In n8n terms: Parts A to D were about labelling items and checking that data did not change. Part E is about the **IF and Merge nodes**: what to do when two items disagree, and what kind of "empty" an empty result is.

| # | Source idea | Stage, PRD | Candidate (proposed) | Plain baseline | Verdict |
|---|---|---|---|---|---|
| E1 | **Four kinds of "not there":** not yet, no longer, never, and "it is a different thing" | Built part and B1; P07, P08 | The absence record of B1, and the proposed explain command, say which kind: not yet fired, closed or erased, or never existed. "No longer" is permanent: an erased record is never rebuilt. | One "not found" | **Candidate; sharpens B1.** See the note below: one merge must stay. |
| E2 | **Valid by default, or valid only once confirmed.** One school: believe a report until a defect in its source or a later contradiction shows up. The other: a report is neutral until acting on it works. | P04, P05 | Two rival confidence rules. *Default-valid:* a record stands until a recorded defeater. *Confirmed-by-use:* a record gains standing only after a verified outcome that used it. A third, mixed rule: default-valid for `verified`, confirmed-by-use for `untrusted`. | Counting repeats, which cross-cutting rule 3 already forbids | **Candidate rival pair for the P05 proof test.** The mixed rule is what adoption already does for agent-made reminder text (FR-24). |
| E3 | **May several sources confirm one thing?** One school says yes: the same fire can be seen, inferred, and told of. The other says each source has its own field. | P05 | Agreement counts once per independent channel (event kind), never once per repeat. The rival: a channel is believed only on its own kind of fact (a tool's output on what the tool printed; the owner's prompt on what the owner wants). | "N trusted episodes from different sessions" | **Candidate.** Check first whether "different sessions" already gives independence in practice. |
| E4 | **A six-rung ladder for a clash:** a direct statement beats what the words imply, which beats sentence connection, then context, then position, then a mere name | P04, P12 | When two records conflict, compare how directly each was stated before comparing dates. For structured slots the channel can set the rung with no model: the owner's own command is a direct statement; a value read out of tool output is implied. | The newer record wins | **Candidate rival for the revision rule.** The source uses the ladder for a narrower question (which detail belongs to which rite); the wider use is this page's own. |
| E5 | **Five ways a reason fails:** it appears with and without the result; it proves the opposite; an equally good reason points the other way; the reason itself is unproved; a stronger source overrules it | P05 | Named refusal reasons for the promotion gate of B2. Two add behaviour: "equally good reason the other way" means stay undecided and keep both; "overruled" means an observation beats an inference (B3). | A bare "not promoted" | **Small addition to B2.** The sources differ on the fifth item. |
| E6 | **Postulation:** two trusted facts clash ("the man is fat" and "the man does not eat by day"), so a third is supposed that makes both true ("the man eats at night") | P04 | When two trusted records conflict, neither is dropped. A flagged question record is stored; any supposed answer is labelled as inferred and never revises an observed record. | Newest wins, or the conflict is ignored | **Candidate, later.** Finding the third fact needs a model or the owner; storing the question does not. |
| E7 | **Two kinds of "not":** "not X" meaning "something other than X", and "X must not happen" with nothing put in its place | P12, P02 | A stored "do not" records which kind it is. "No tabs" implies an alternative. "Never push to main" implies none. | One negative flag | **Later, small.** Telling the two apart probably needs a model or the owner's confirmation. |
| E8 | **Carrying a procedure to a similar case:** the details of a model rite are carried to a variant, changed where the variant differs, and dropped where it says so | P09, P03 | A practised route reused in a new place records where it came from, what was swapped, and what was dropped. It stays below the trust of the original until it works there. | Reuse with no mark | **Later.** No consumer needs it now. |

**E1 and the merge that must stay.** The engine already keeps two of these kinds apart: a close request on a closed reminder is refused as `Closed`, and one on an unknown id as `NotFound` (read from `../../engine/src/lib.rs` on 2026-12-01). It also deliberately answers `NotFound` for another pair's id, "like a missing one". That hides whether another pair's reminder exists. E1 must not undo it: "never existed" and "exists but is not yours" stay one answer to every caller. The finer answer is for the owner's own pair only.

**The sceptic as the plainest baseline.** One school in the lists rejected every general rule: no number of sightings proves that two things always go together, and a hidden condition can never be ruled out. For B2, E2, E3, and E5 that is the simplest rival of all: **never promote; keep the episodes**. A promotion rule earns its place only by beating that.

### Already the same: no change

| FAUNA rule | Source counterpart | Note |
|---|---|---|
| The recorder skips events made by the engine's own tool and own command, so the engine does not record itself | The seer is never the thing seen | Seen in the recorder source on the F-51.8b branch, which is not on `main` yet (read 2026-12-01). That source idea was not checked against a text. |
| A fired reminder stores both its own id and the id of the event that fired it | Recognition is one act that joins the thing in front of you with the earlier impression of it | A name only. |
| Every record is held for one principal and one audience, and a question outside that scope is answered "not covered" | The Jaina rule that every statement is true "in some respect", fixed by substance, place, time, and state | Same idea. The seven-statement form adds nothing a scope and a "not covered" answer do not already give. |
| Text an agent wrote for a later agent is withheld until the owner adopts it | A report from an unproven speaker is neutral until something outside confirms it | The confirmed-by-use rule of E2, already built for one case. |

### Looked at in the lists and not proposed

- **A cue with must-not words** (from the Buddhist idea that a word means "not the other things"). It would change when a reminder fires, which the redo plan rules out.
- **Western, symbolic, many-valued, and fuzzy logic.** The engine is already written in the first two (every condition in the code, and SQL's three values). Graded truth is already a separate confidence field. Nothing to add.
- **Attention when learning, and holding one thought steady.** Advice for a person. Salience is already its own field; no rule was seen.
- **Verse metre as a check on a changed syllable.** Not checked against a source, and [R-12](../research.md#r-12--should-faunas-records-carry-content-fingerprints-and-checksums-like-dna-storage-error-correction) already covers checksums.
- **Aesthetics, music, architecture, alchemy, astronomy, mathematics, statecraft.** Not about memory.
- **One label in the lists was not confirmed.** Entry 98 credits the three kinds of debate to a grammar text. The source read here lists them among the sixteen topics of the Nyāya Sūtra.

## Part F — a second reading of the "what the world is made of" theories

Added 2026-12-01. **This part corrects a sentence in Part E.** Part E said these theories give no rule for a memory engine. The owner asked whether that was certain. It was not: the sentence was written after one quick pass. On a second, slower reading the theories sort three ways.

In n8n terms: these theories are not nodes you can drop into the workflow. They are opinions about **what kind of thing an item is**: a lasting record that gets edited, or a run of events. FAUNA already chose a side on that question, and that is where the match is.

### F-a. Deep, and already the same

These do not add a rule. They explain why the core is shaped as it is.

| FAUNA rule | Source counterpart | Note |
|---|---|---|
| The log of events is the truth. The reminder row is a convenience rebuilt from it. | The Buddhist view that a lasting thing is only a useful name for a stream of short events, and that there are two kinds of truth: the name people use, and the events underneath | The closest match in this whole page. On storage FAUNA sides with this school; on trust labels it sides with the logic school that opposed it. |
| A projection holds nothing the log does not hold | The Sāṃkhya view that a result already sits in its cause and is only brought out | Same idea. F2 turns it into a test. |
| A reminder is set now and acts later, and it lives in the store, not in the session that made it | The Mīmāṃsā idea of an unseen result that an act leaves behind until its time comes (entry 27 in the owner's list) | A name only. **Not checked against a source.** |

### F-b. Four candidates

| # | Source idea | Stage, PRD | Candidate (proposed) | Plain baseline | Verdict |
|---|---|---|---|---|---|
| F1 | **Six accounts of how a mistake happens** (the shell taken for silver). Each school blamed a different step. | P11, P07 | A map of six kinds of memory mistake, with the guard for each (table below). The evaluation set holds at least one case of every kind, and a result is reported per kind. | One score for "wrong recall" | **Candidate. The strongest in Parts E and F.** |
| F2 | **Does a result already sit in its cause, or is it new?** Two schools, opposite answers. | P05 | Every derived record is declared one of two kinds. *Rebuildable:* it adds nothing, and deleting and rebuilding it gives the same record. *New:* it adds something, so it is stored as its own log event with its own trust label. The test is the delete-and-rebuild itself. | Source links alone | **Candidate.** It joins D1 (the check command) and D5 (no additions). |
| F3 | **Two kinds of tie:** one that cannot be undone without destroying the thing (cloth and its threads), and one that can (a book on a table) | P08 | Each link from a derived record to a source is declared inseparable or separable. On erasure, an inseparable record goes with its source; a separable one stays and loses the link. | Erase everything linked to the source | **Candidate, with a risk.** The baseline is the safe one. A record wrongly marked separable would keep erased text, which FR-25 forbids. |
| F4 | **The sentence, not the word, carries the meaning**; words are pieces cut out of it afterwards | P01, later | None for v1. It names a known limit: a cue is a set of words with no order ([`../intentions-v1.md`](../intentions-v1.md) §11). | The word set | **Later rival only.** It needs a model, which v1 excludes. A rival school rejected the idea. |

A smaller item: the Vaiśeṣika school listed seven kinds of thing a statement can be about (a thing, a property, an action, a kind, what makes two alike things distinct, the inseparable tie, and an absence). It could serve as a **checklist for the fact schema of P04**. It is not a design.

### F1 in more detail: six kinds of memory mistake

| Kind of mistake (the school that described it) | In an agent with memory | Guard | Exists today? |
|---|---|---|---|
| A memory is taken for something seen now: the "this" is seen, the "silver" is remembered, and the difference is not noticed | Recalled text is read by the model as a present fact | Everything the engine hands to a model is marked as recalled, with its date and trust | Partly: the due line prints its reason and trust labels. The date the reminder was made is in the due item but is not printed (read from `../../engine/src/bin/fieldjay-coding.rs` on 2026-12-01). |
| A real thing from somewhere else is attached here: the silver is real, but it is in the market | A true fact from another project or task is applied to this one | Scope | Yes: principal, audience, and task scope |
| Something made inside is taken for something outside | Text a model wrote is treated as something observed | A trust label fixed by the channel | Yes: [`../intentions-v1.md`](../intentions-v1.md) §11 and FR-24 |
| Something that never was is shown as real | A "memory" with no source event behind it | D5, no additions | Proposed |
| Neither true nor false until looked at again | A record that was true when stored and may not be now | A stale flag | Proposed (B1) |
| A true part is taken for the whole | A cut or shortened text is read as complete | Mark every cut | Yes for the due line: a shortened text is printed with `[cut]`. Not checked for stored tool output. |

- **What FAUNA already has.** [`../mechanisms/write-gate-and-revision.md`](../mechanisms/write-gate-and-revision.md) already takes source monitoring from memory research for the write side. F1 adds a full map, for testing and for the read side.
- **What would make us drop it.** Scores per kind tell the owner nothing that the single score did not.
- **Must not.** Treat any one school's account as the correct theory of error. The six are a checklist of places to look.

### F-c. Still nothing

Proofs of a creator, the relation of the soul to the absolute, the grades of souls, the subtle body, sacred diagrams, and the paths to liberation. These have a meaning, and it is about a person's freedom, not about keeping records. Tying them to a storage rule would be decoration. A classical name can make a rule sound more settled than it is (see Risks).

## Part G — Gaṅgeśa's *Tattvacintāmaṇi* (added the same day)

The owner asked for this one book in detail. It is the work that later Nyāya ("the logic school") is built on, written in Mithilā in the first half of the 14th century. Its name means roughly "the jewel of thought about truth". It has four chapters, one for each way of knowing a thing: seeing it, working it out, learning a name by likeness, and being told. One source puts the book at about 300 pages and the commentaries on it at about a million.

**What was read, and what was not.** The Stanford Encyclopedia article by the book's translator, and the section list of the translation. **The book itself was not read.** Twelve sections are marked "title only" in the table: nothing but the title was read. For the others, only the article's short account was read.

In n8n terms: the book is a manual for four input nodes and for the error branch of each. Most of its length goes to the error branches.

### The whole book, by section

Section names are the translator's.

| Chapter | Sections | What it settles, in plain words | For FAUNA |
|---|---|---|---|
| 1. Perception: knowledge in general | Auspicious Performance; Knowing Veridicality; Production of Veridical Awareness; Defining Veridical Awareness; Perceptual Presentation of Something as Other Than What It Is | What knowledge is: "awareness of something there where it is". A report is trusted until something defeats it, and is checked only when it is doubted. A mistake happens when an old impression is woken and fused into what is seen now. | E2 and G3; F1, first row |
| 1. Perception: seeing | Defining Perception; Sensory Connection; Inherence; Non-Cognition; Absence; Apperception; Indeterminate Perception; Qualifiers versus Indirect Indicators; Determinate Perception | What seeing is. How an absence is known. Looking back at one's own earlier thought. A first sight that has no label yet. A mark that is in a thing, against a pointer that only helps find it. | B1 and E1; G2; G6 |
| 1. Perception: old physics | The Connection of the Sense Object and Light; The Perceptibility of Air; The Fiery Character of Gold; The Atomicity of the "Internal Organ" | Title only, not read. | Nothing expected |
| 2. Inference: the rule | Inferential Knowledge; Non-Sharing of a Location; Prima Facie Views of Pervasion; The Right View of Pervasion; Universal Absence; Pervasion among Particulars; A Quatrad of Entailments; The Method of Grasping Pervasion; Hypothetical Reasoning; The Uniformity of Pervasion; The Sensory Relation Characteristic of Universals; The *upādhi* | When "wherever A, there B" may be asserted. Twenty-four definitions are rejected before one is kept. Such a rule is learned from many sightings, from the cases with and the cases without, and from "what if it were not so" reasoning. A hidden condition breaks it. | B2; G1; G4 |
| 2. Inference: using it | What It Is To Be an Inferential Subject; Reflection; The Causal Status of the Inferential Mark; Positive-only Inference; Negative-only Inference; Implication; The Components | When an inference is called for at all: not where the thing is already settled and nobody asks again. The five-step statement. Postulation, treated here inside inference. | A3; B3; E6 |
| 2. Inference: how it fails | The "Pseudo-Prover"; Deviation (the Common, the Unexampled, the Inconclusive); the Contradictory; Counterinference; the "Unestablished"; the "Defeated"; Showing Inference Failure | Five ways a reason fails. This part drew the most commentary of all. | E5 |
| 2. Inference: three worked cases | Inference to the Lord; "Power"; Locatable Power; Causality; "Liberation" | A proof of a creator and of liberation, used as long worked examples. Title and a summary only. | Nothing (F-c) |
| 3. Analogy | One short chapter | Learning what a word names. Someone is told "a *gavaya* is like a cow", later meets one, and knows "this is what the word names". | Same shape as a reminder: a description now, a match later. A name only. |
| 4. Testimony: understanding | Denial of Testimony as a Knowledge Source; Mutual Expectation; Semantic Fit; Contiguity; Intention | Why being told is its own way of knowing. Four things a sentence needs before it can be understood. | The trust rule already built; G5 |
| 4. Testimony: Veda and duty | The Non-Eternality of Words; Parts of the Veda as Lost or Hidden; Injunction; *Apūrva* | Title only, not read. | Not judged |
| 4. Testimony: words | Reference to the Universal, parts one and two (the second, on indirect meaning, is the longest section of the book); Compounds; Verbal Endings; Verbal Roots; Verbal Prefixes; A Quatrad of Knowledge Sources | What a word points at. One rule for indirect meaning in place of an endless list of meanings. Sanskrit grammar (title only). Why there are four ways of knowing and no more. | Grammar: nothing. The rest: names only, below. |

### G-a. Already the same

| FAUNA rule | In the book | Note |
|---|---|---|
| The recorder skips the engine's own output; a repeat is not evidence | Knowledge is "fresh news". A memory replays an earlier awareness, so it is not a way of knowing. | The same match as the first row of the page's first table, now from Gaṅgeśa's own definition. |
| A simpler rival must be beaten before a rule is kept ([`../mechanisms/README.md`](../mechanisms/README.md), cross-cutting rule 6) | Two of the ten kinds of "what if not" reasoning are economy and its lack | Same idea. |
| Each rule is tried against a named baseline | Twenty-four definitions of one term are rejected, each by a counter-case, before one is kept | Same method. |
| The table of event kinds is closed; a new kind must be declared (redo plan, rule 7) | The last section argues that there are four ways of knowing and that other proposed ones reduce to these | A name only. |
| The cue-width count is preferred to a growing list of common words (A1) | Indirect meaning is one rule, because listing every meaning would never end | A name only. |

### G-b. Seven candidates

| # | Idea in the book | Stage, PRD | Candidate (proposed) | Plain baseline | Verdict |
|---|---|---|---|---|---|
| G1 | **The hidden condition, with an exact test.** A condition U spoils the rule "A, so B" when U is present in every case of B and absent from at least one case of A. (Fire does not always give smoke. Wet fuel is in every smoky fire and missing from some fires.) | P05 | B2 says one counter-case blocks promotion. This gives a second outcome. If a recorded field (task scope, repository, audience) is present in every success and absent from the counter-case, the rule is promoted scoped to that field. No model is needed: it is a comparison of stored fields. | B2 as written; and "never promote" | **Candidate. The strongest in Part G.** Risk: with few episodes many fields match by accident, so it needs a floor on the counts. |
| G2 | **Looking at one's own thought is sure about what the thought said, not about whether it was true.** That look also names the kind of source, which tells one what to check. | Built part (the proposed explain command); P10 | Explain states what the engine matched and which channel wrote the record. It never states that the reminder's text is true, and its output says so. The table of kinds (redo plan, rule 7) gains one column: what to check for this kind. | Explain with no such line | **Note on A3.** No new command. |
| G3 | **Trust by default, check on doubt.** The default is "unless there is a defeater". Checking is a separate, later act. It is done by naming the source or by an action that worked. A doubt ends where the doubter's own regular action contradicts it. | P04, P05, P07 | Gaṅgeśa's own answer to E2, as a third rule. A record stands. A doubt is itself a stored event (a defeater, or a question). Only a doubted record is checked. A check is one of two events: source named, or a verified outcome that used the record. A record that verified outcomes already rest on is not re-checked. | The two rules of E2 | **Candidate rival for the P05 proof test.** It differs from E2's mixed rule: that one splits by trust label, this one by whether a doubt was recorded. |
| G4 | **Four circular supports:** a thing resting on itself, two things resting on each other, a ring, and a chain with no end. | P05, P04 | One property test: the support of every derived record ends in events that are not derived, and no record is in its own support. If a support link may only point to an earlier sequence number, this holds by construction and the test only states it. | Source links with no such test | **Small.** Read P05 when it is written. |
| G5 | **Four things a sentence needs to be understood:** nothing left hanging, parts that fit ("watering with fire" does not), parts kept together, and the speaker's intent where a word has two meanings. | P11 | A seventh kind of mistake beside the six of F1: stored correctly, fired correctly, and not understandable by the reader ("fix that after this"). Two of the four are already served: a cut text is marked, and task scope is stored. No check at create is proposed; finding a dangling reference needs a model. | Six kinds | **Candidate for the evaluation set only.** |
| G6 | **A mark in the thing, and a pointer to it.** "The house with the crow on it" finds the house. The crow may be gone tomorrow and the house is the same house. | P01, P10 | Cue words and the context at creation are pointers. Storage already keeps cue words apart from the text. What is shown at fire time from the moment of creation is labelled as "at creation". | No label | **Supports step 10 of the redo plan.** No new step. |
| G7 | **Fresh news, or a replay.** A memory gives nothing new. | P05 | An event whose text repeats what the engine itself served earlier is marked as an echo of that record and does not count as agreement from a second channel. (An agent reads a reminder, writes it into a file, and a tool later prints the file.) | E3's count per channel | **Candidate.** Not checked: whether the engine records what it served. |

### What Part G changes in earlier rows

- **E5, marked addition.** The Stanford article gives Gaṅgeśa's own five: deviation (three kinds), the contradictory, the counter-inference, the unestablished (three kinds), and the defeated. The disagreement recorded under Sources is between this list and an older one.
- **E6, marked addition.** The section on postulation sits inside the inference chapter. That supports the caution already in E6: this school does not count postulation as a way of knowing of its own.
- **Not changed:** the redo plan and the PRD index. No step or row moves.

### The modern projects in the owner's notes, checked live

- The paper (arXiv 2604.04937, one author, submitted 2026-02-14) fine-tunes two small models on 55 logic problems set out in six steps. It calls the method "2,500-year-old"; the Stanford article dates Gaṅgeśa to the 14th century.
- On 2026-12-01 the four repositories had 1, 0, 0, and 16 stars. The newest push was 2026-05-02.
- All of them shape how a model reasons. None is about memory, and FAUNA v1 calls no model. **Nothing is taken from them.**

## Looked at and not proposed

- **Fuller recitation patterns** (forward-back-forward and denser ones). They multiply the same cross-check as D2 at much higher cost. Nothing is proposed beyond D1 to D3.
- **Stating shared context once and carrying it forward**, as Pāṇini's rules do, to shorten the step tickets. Not measured: how much of [`../steps.md`](../steps.md) (about 1.6 MB) is repeated context. No proposal.
- **A classical source as a new "species".** The mechanism map says biology proposes a rule. Whether a non-biological source may do the same is the owner's call. These notes sit under prior art so that nothing in the species roster changes.

## Disposition

- **Not needed now.** No built or ticketed step depends on anything here.
- **Nothing before the launch decision** the owner set for 2026-12-10 (memo O-046). The F-51 build line is untouched.
- **If the owner wants any of it:** A1 and A3 first, because they serve the daily-use counts of gate 2; D1 with D3 next, because the check reads only what is already built; the Hindi fixture when O-036 is planned; D2 only inside R-12's decision; B1, B2, and D5 when P07 and P05 are written. Part E adds nothing to this order for the built engine: E1 folds into the explain command and into B1; E2, E3, and E5 go with B2 into the P05 proof test; E4 and E6 wait for P04; E7 and E8 wait for P12 and P09. From Part F: F1 goes to P11 when the evaluation harness is planned; F2 goes with D1 and D5; F3 waits for P08.
- **Part G adds nothing to this order for the built engine.** G2 and G6 are notes on the proposed explain command and on step 10 of the redo plan. G1, G3, G4, and G7 wait for P05. G5 waits for P11.
- **Owner decisions this raises (proposed):**
  1. May a non-biological source propose a rival rule at all, or does FAUNA stay biology-only?
  2. Whether A1 is worth a ticket, and what the warning limit would be.
  3. Whether the evaluation harness (P11) is designed to serve both projects.
- **Risks.** These are analogies. A classical name can make a rule sound more settled than it is. Every item above needs its proof test against the named baseline, and each number would be fitted on FAUNA fixtures, as for the animal studies.
