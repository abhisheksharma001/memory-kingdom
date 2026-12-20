#!/usr/bin/env python3
"""Check that every README sentence is backed by a test row or marked as no claim.

Reads README.md and docs/claims.md (P13 feature 7, rule 1). Fails (exit 1)
when a README sentence is in none of the three tables of docs/claims.md; a
Claims row names no test; a named test does not exist; a row's sentence is no
longer in the README (a stale row); two Claims rows share an id; a "last
passed" date is not a real YYYY-MM-DD date; or a code fence in the README is
never closed. Standard library only. Run from anywhere:
python3 scripts/check_claims.py [--strict] [--root DIR]

The three tables of docs/claims.md:
  Claims     | id | claim | where | test | last passed |
  Not claims | sentence | reason |         no behaviour stated (a link, an
                                           instruction, a heading, a limit)
  Unbacked   | sentence | why no test backs it | follow-up |
                                           states behaviour, but no test shows
                                           it. Accepted so the sentence is
                                           accounted for, and printed as
                                           "WARN unbacked". With --strict an
                                           unbacked sentence fails (exit 1).

How README sentences are found (a script cannot tell by itself which sentence
is a claim, so every sentence must be in one of the tables):
  - Skipped: fenced code blocks, blank lines, the |---| separator row of a
    table, lines that hold only badges or images, and horizontal rules.
  - A fence is closed only by a line of the same character, at least as long as
    the opener, with nothing after it. A fence that is never closed fails.
  - Heading text (only a true ATX heading, 1 to 6 # then a space) is a
    sentence. "#1 fastest" is prose.
  - Each cell of a table row (header cells too) is its own block.
  - A paragraph, or one list item, is one block; its lines are joined.
  - A block is cut after . ! or ? (and any closing bracket, quote or
    emphasis mark) when whitespace and then a capital letter, a bracket or a
    backtick follows. A full stop before a lowercase word does not cut.
  - A fragment of fewer than 3 words (a bold label such as "Delete.") is
    joined to the sentence after it.
  - Both sides are compared after removing backticks and asterisks, turning
    [text](url) into text, and collapsing whitespace. In a table cell, write a
    pipe as \\|.
  Not covered: the alt text of an image, setext headings (underlined with ===),
  and a sentence cut wrongly after an abbreviation such as "e.g." (it makes a
  false alarm, never a miss).

A Claims row's test cell is one or more of these, separated by <br>:
  engine/<path>.rs::<fn_name>        a #[test] fn in that file
  canary:<owner>/<repo>@<hex sha>    a deletion-canary run (form checked only,
                                     no network call)
The "where" cell must be README.md (the only place checked so far). The script
checks that a named test exists, not that it passed: the date is the author's
word that they ran it.

How a Rust test is looked for: the file is read as text. Line comments, block
comments (not nested ones), string literals, raw strings and char literals are
blanked first, so a fn named inside them does not count. Then the fn is found,
and the attributes in front of it are read (they may span lines, and a blank
line or a `pub` / `async` before the fn is fine): one of them must be `test`
(or `<path>::test`), and none may be `ignore`. Gaps that stay: a fn under
`#[cfg(...)]` that is compiled out, a test made by a macro, and a nested block
comment. Only `cargo test -- --list` closes these; that is a follow-up.
"""

import argparse
import re
import sys
from collections import namedtuple
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

LINK = re.compile(r"!?\[([^\]]*)\]\([^)]*\)")
BADGES = re.compile(r"\[?!\[[^\]]*\]\([^)]*\)(\]\([^)]*\))?")
LIST_ITEM = re.compile(r"\s*(?:[-*+]|\d+[.)])\s+")
RULE = re.compile(r"\s*(?:-{3,}|\*{3,}|_{3,})\s*$")
HEADING = re.compile(r"\s{0,3}#{1,6}(?:\s+(?P<text>.*?))?(?:\s+#+)?\s*$")
FENCE = re.compile(r"(`{3,}|~{3,})(.*)$")
SEPARATOR_CELL = re.compile(r"\s*:?-+:?\s*$")
SENTENCE_END = re.compile(r"[.!?][)\]\"'*`_]*(?=\s|$)")
SENTENCE_START = re.compile(r"[A-Z(\[`\"*_]")
CELL_SPLIT = re.compile(r"(?<!\\)\|")
RUST_TEST = re.compile(r"(?P<path>[\w./-]+\.rs)::(?P<name>[A-Za-z_]\w*)")
CANARY = re.compile(r"canary:[\w.-]+/[\w.-]+@[0-9a-f]{7,40}")
CLAIM_ID = re.compile(r"C-\d+")
MIN_WORDS = 3

# What is blanked out of Rust source before a test is looked for.
RUST_NOISE = re.compile(r"""
    (?P<line>//[^\n]*)
  | (?P<block>/\*.*?\*/)
  | (?P<raw>(?<!\w)b?r(?P<hashes>\#*)".*?"(?P=hashes))
  | (?P<string>b?"(?:\\.|[^"\\])*")
  | (?P<char>'(?:\\u\{[0-9a-fA-F_]+\}|\\x[0-9a-fA-F]{2}|\\.|[^\\'\n])')
""", re.X | re.S)
QUALIFIER = re.compile(r'(?<!\w)(?:pub(?:\s*\([^)]*\))?|async|unsafe|const|extern(?:\s*"")?)\s*$')

Result = namedtuple("Result", "errors warnings claims not_claims unbacked sentences")


def normalise(text):
    text = text.replace("\\|", "|")
    text = LINK.sub(r"\1", text)
    text = text.replace("`", "").replace("*", "")
    return " ".join(text.split())


def shorten(text, n=60):
    return text if len(text) <= n else text[:n] + "..."


def readme_blocks(text):
    """Return ([(text, line_of_char)] for each block, [problems])."""
    blocks, problems = [], []
    buf, lines, fence = "", [], None

    def flush():
        nonlocal buf, lines
        if buf.strip():
            blocks.append((buf, lines))
        buf, lines = "", []

    def add(piece, number):
        nonlocal buf, lines
        piece = piece.strip() + " "
        buf += piece
        lines.extend([number] * len(piece))

    for number, line in enumerate(text.splitlines(), 1):
        stripped = line.strip()
        if fence:
            char, size, _ = fence
            if re.fullmatch(rf"{re.escape(char)}{{{size},}}\s*", stripped):
                fence = None
            continue
        opener = FENCE.match(stripped)
        if opener and not (opener.group(1)[0] == "`" and "`" in opener.group(2)):
            flush()
            fence = (opener.group(1)[0], len(opener.group(1)), number)
            continue
        heading = HEADING.fullmatch(line)
        if heading:
            flush()
            if heading.group("text"):
                add(heading.group("text"), number)
                flush()
            continue
        if stripped.startswith("|"):
            flush()
            body = stripped[1:]
            if body.endswith("|") and not body.endswith("\\|"):
                body = body[:-1]
            cells = CELL_SPLIT.split(body)
            if not all(SEPARATOR_CELL.match(c) for c in cells):
                for cell in cells:
                    if cell.strip():
                        add(cell, number)
                        flush()
            continue
        if not stripped or RULE.match(line) or not BADGES.sub("", stripped).strip():
            flush()
            continue
        item = LIST_ITEM.match(line)
        if item:
            flush()
            line = line[item.end():]
        add(line, number)
    flush()
    if fence:
        problems.append(f"README.md:{fence[2]}: code fence opened here is never closed, "
                        "so the rest of the README would be hidden from the check")
    return blocks, problems


def split_sentences(block, lines):
    """Return [(line_number, raw sentence)] for one block."""
    cuts, start = [], 0
    for m in SENTENCE_END.finditer(block):
        rest = block[m.end():].lstrip()
        if rest and not SENTENCE_START.match(rest):
            continue
        cuts.append((start, m.end()))
        start = len(block) - len(rest)
    if block[start:].strip():
        cuts.append((start, len(block)))
    merged = []
    for begin, end in cuts:
        if merged and len(block[merged[-1][0]:merged[-1][1]].split()) < MIN_WORDS:
            merged[-1] = (merged[-1][0], end)
        else:
            merged.append((begin, end))
    return [(lines[b], block[b:e].strip()) for b, e in merged]


def readme_sentences(text):
    """Return ([(line_number, raw sentence)], [problems])."""
    blocks, problems = readme_blocks(text)
    out = []
    for block, lines in blocks:
        out.extend(split_sentences(block, lines))
    return out, problems


def table_rows(text, heading):
    """Rows (list of cells) of the first table under a '## heading' line."""
    rows, inside = [], False
    for line in text.splitlines():
        if line.startswith("## "):
            inside = line[3:].strip().lower() == heading.lower()
            continue
        if inside and line.strip().startswith("|"):
            cells = [c.strip() for c in CELL_SPLIT.split(line.strip().strip("|"))]
            if not all(set(c) <= set("-: ") for c in cells):
                rows.append(cells)
    return rows[1:]  # first row is the header


def blank_rust_noise(source):
    """Blank comments, strings and char literals; keep line breaks."""
    def blank(m):
        breaks = "\n" * m.group(0).count("\n")
        return " " + breaks if m.lastgroup in ("line", "block") else '""' + breaks
    return RUST_NOISE.sub(blank, source)


def attributes_before(source, pos):
    """The attributes (text between #[ and ]) in front of the item at pos."""
    head = source[:pos].rstrip()
    while True:
        m = QUALIFIER.search(head)
        if not m:
            break
        head = head[:m.start()].rstrip()
    attrs = []
    while head.endswith("]"):
        depth, i = 0, len(head) - 1
        while i >= 0:
            if head[i] == "]":
                depth += 1
            elif head[i] == "[":
                depth -= 1
                if depth == 0:
                    break
            i -= 1
        before = head[:i].rstrip() if i >= 0 else ""
        if not before.endswith("#"):
            break
        attrs.append(head[i + 1:-1].strip())
        head = before[:-1].rstrip()
    return attrs


def test_problem(ref, root):
    """Return what is wrong with one test reference, or None."""
    ref = ref.strip("` ")
    if CANARY.fullmatch(ref):
        return None
    m = RUST_TEST.fullmatch(ref)
    if not m:
        return f"{ref!r} is not engine/<path>.rs::<fn_name> or canary:<owner>/<repo>@<sha>"
    path, name = m.group("path"), m.group("name")
    if ".." in Path(path).parts or path.startswith("/"):
        return f"{path} must be a path inside the repository"
    file = root / path
    if not file.is_file():
        return f"{path} does not exist"
    source = blank_rust_noise(file.read_text(encoding="utf-8"))
    found = [attributes_before(source, f.start())
             for f in re.finditer(rf"\bfn\s+{re.escape(name)}\b", source)]
    if not found:
        return f"{path} has no fn {name}"
    tests = [a for a in found if any(re.match(r"(?:\w+::)*test\b", x) for x in a)]
    if not tests:
        return f"{path} has fn {name}, but it is not a #[test]"
    if all(any(re.match(r"ignore\b", x) for x in a) for a in tests):
        return f"{path}::{name} is #[ignore]d, so it does not run"
    return None


def check(root, strict=False):
    """Return a Result: errors, warnings and the table sizes."""
    errors, warnings = [], []
    readme_path, claims_path = root / "README.md", root / "docs" / "claims.md"
    for p in (readme_path, claims_path):
        if not p.is_file():
            errors.append(f"{p.relative_to(root)}: file not found")
    if errors:
        return Result(errors, warnings, 0, 0, 0, 0)

    sentences, problems = readme_sentences(readme_path.read_text(encoding="utf-8"))
    errors.extend(problems)
    if not sentences:
        errors.append("README.md: no sentences found, so the check would see nothing")
        return Result(errors, warnings, 0, 0, 0, 0)
    in_readme = {normalise(s) for _, s in sentences}
    text = claims_path.read_text(encoding="utf-8")
    claims, not_claims, unbacked, ids = {}, {}, {}, set()

    def seen(key):
        return key in claims or key in not_claims or key in unbacked

    for cells in table_rows(text, "Claims"):
        if len(cells) != 5:
            errors.append(f"docs/claims.md: Claims row needs 5 cells, found {len(cells)}: {shorten(cells[0])}")
            continue
        cid, claim, where, tests, passed = cells
        if not CLAIM_ID.fullmatch(cid):
            errors.append(f"docs/claims.md: id {cid!r} is not C-<number>")
        if cid in ids:
            errors.append(f"docs/claims.md: duplicate id {cid}")
        ids.add(cid)
        key = normalise(claim)
        if not key:
            errors.append(f"docs/claims.md: {cid} has an empty claim")
            continue
        if seen(key):
            errors.append(f"docs/claims.md: {cid} repeats a sentence already in a table: {shorten(key)}")
        claims[key] = cid
        if where.strip("` ") != "README.md":
            errors.append(f"docs/claims.md: {cid} where is {where!r}; only README.md is checked")
        refs = [r for r in re.split(r"<br\s*/?>", tests) if r.strip()]
        if not refs:
            errors.append(f"docs/claims.md: {cid} names no test: {shorten(key)}")
        for ref in refs:
            problem = test_problem(ref, root)
            if problem:
                errors.append(f"docs/claims.md: {cid} test {problem}")
        try:
            date.fromisoformat(passed)
            if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", passed):
                raise ValueError
        except ValueError:
            errors.append(f"docs/claims.md: {cid} last passed {passed!r} is not a YYYY-MM-DD date")
        if key not in in_readme:
            errors.append(f"docs/claims.md: {cid} is stale, its sentence is not in README.md: {shorten(key)}")

    for cells in table_rows(text, "Not claims"):
        if len(cells) != 2 or not cells[1]:
            errors.append(f"docs/claims.md: Not claims row needs a sentence and a reason: {shorten(cells[0])}")
            continue
        key = normalise(cells[0])
        if seen(key):
            errors.append(f"docs/claims.md: not-claim repeats a sentence already in a table: {shorten(key)}")
        not_claims[key] = cells[1]
        if key not in in_readme:
            errors.append(f"docs/claims.md: not-claim is stale, its sentence is not in README.md: {shorten(key)}")

    for cells in table_rows(text, "Unbacked"):
        if len(cells) != 3 or not cells[1] or not cells[2]:
            errors.append("docs/claims.md: Unbacked row needs a sentence, a reason and a follow-up: "
                          + shorten(cells[0]))
            continue
        key = normalise(cells[0])
        if seen(key):
            errors.append(f"docs/claims.md: unbacked row repeats a sentence already in a table: {shorten(key)}")
        unbacked[key] = cells[1]
        if key not in in_readme:
            errors.append(f"docs/claims.md: unbacked row is stale, its sentence is not in README.md: {shorten(key)}")

    for number, sentence in sentences:
        key = normalise(sentence)
        if key in unbacked:
            warnings.append(f"WARN unbacked: README.md:{number}: {shorten(key)}")
            if strict:
                errors.append(f"unbacked (--strict): README.md:{number}: {shorten(key)}")
        elif key not in claims and key not in not_claims:
            errors.append(f"README.md:{number}: sentence is in no table of docs/claims.md: {shorten(key)}")
    return Result(errors, warnings, len(claims), len(not_claims), len(unbacked), len(sentences))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=ROOT,
                        help="folder holding README.md and docs/claims.md (default: this repository)")
    parser.add_argument("--strict", action="store_true",
                        help="fail (exit 1) while any README sentence is in the Unbacked table")
    args = parser.parse_args(argv)
    result = check(args.root.resolve(), strict=args.strict)
    for w in result.warnings:
        print(w)
    for e in result.errors:
        print("FAIL", e)
    if result.errors:
        return 1
    print(f"ok: {result.claims} claims, {result.not_claims} not-claims, {result.unbacked} unbacked, "
          f"{result.sentences} README sentences checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
