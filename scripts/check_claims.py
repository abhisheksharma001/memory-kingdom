#!/usr/bin/env python3
"""Check that every README sentence is backed by a test row or marked as no claim.

Reads README.md and docs/claims.md (P13 feature 7, rule 1). Fails (exit 1)
when a README sentence is in neither table of docs/claims.md; a Claims row
names no test; a named test does not exist; a row's sentence is no longer in
the README (a stale row); two Claims rows share an id; or a "last passed" date
is not a real YYYY-MM-DD date. Standard library only. Run from anywhere:
python3 scripts/check_claims.py

How README sentences are found (a script cannot tell by itself which sentence
is a claim, so every prose sentence must be in one of the two tables):
  - Skipped: fenced code blocks, headings, blank lines, table lines, lines that
    hold only badges or images, and horizontal rules.
  - A paragraph, or one list item, is one block; its lines are joined.
  - A block is cut after . ! or ? (and any closing bracket, quote or
    emphasis mark) when whitespace and then a capital letter, a bracket or a
    backtick follows. A full stop before a lowercase word does not cut.
  - A fragment of fewer than 3 words (a bold label such as "Delete.") is
    joined to the sentence after it.
  - Both sides are compared after removing backticks and asterisks, turning
    [text](url) into text, and collapsing whitespace. In a table cell, write a
    pipe as \\|.

A Claims row is: | id | claim | where | test | last passed |. The test cell is
one or more of these, separated by <br>:
  engine/<path>.rs::<fn_name>        a #[test] fn in that file (not #[ignore])
  canary:<owner>/<repo>@<hex sha>    a deletion-canary run (form checked only,
                                     no network call)
The "where" cell must be README.md (the only place checked so far). The script
checks that a named test exists, not that it passed: the date is the author's
word that they ran it.
"""

import argparse
import re
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

LINK = re.compile(r"!?\[([^\]]*)\]\([^)]*\)")
BADGES = re.compile(r"\[?!\[[^\]]*\]\([^)]*\)(\]\([^)]*\))?")
LIST_ITEM = re.compile(r"\s*(?:[-*+]|\d+[.)])\s+")
RULE = re.compile(r"\s*(?:-{3,}|\*{3,}|_{3,})\s*$")
SENTENCE_END = re.compile(r"[.!?][)\]\"'*`_]*(?=\s|$)")
SENTENCE_START = re.compile(r"[A-Z(\[`\"*_]")
CELL_SPLIT = re.compile(r"(?<!\\)\|")
RUST_TEST = re.compile(r"(?P<path>[\w./-]+\.rs)::(?P<name>[A-Za-z_]\w*)")
CANARY = re.compile(r"canary:[\w.-]+/[\w.-]+@[0-9a-f]{7,40}")
CLAIM_ID = re.compile(r"C-\d+")
MIN_WORDS = 3


def normalise(text):
    text = text.replace("\\|", "|")
    text = LINK.sub(r"\1", text)
    text = text.replace("`", "").replace("*", "")
    return " ".join(text.split())


def shorten(text, n=60):
    return text if len(text) <= n else text[:n] + "..."


def readme_blocks(text):
    """Return (text, line_of_char) for each prose block of the README."""
    blocks, buf, lines, fence = [], "", [], None

    def flush():
        nonlocal buf, lines
        if buf.strip():
            blocks.append((buf, lines))
        buf, lines = "", []

    for number, line in enumerate(text.splitlines(), 1):
        stripped = line.strip()
        if fence:
            if stripped.startswith(fence):
                fence = None
            continue
        if stripped.startswith(("```", "~~~")):
            flush()
            fence = stripped[:3]
            continue
        if (not stripped or stripped.startswith(("#", "|")) or RULE.match(line)
                or not BADGES.sub("", stripped).strip()):
            flush()
            continue
        item = LIST_ITEM.match(line)
        if item:
            flush()
            line = line[item.end():]
        piece = line.strip() + " "
        buf += piece
        lines.extend([number] * len(piece))
    flush()
    return blocks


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
    out = []
    for block, lines in readme_blocks(text):
        out.extend(split_sentences(block, lines))
    return out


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
    lines = file.read_text(encoding="utf-8").splitlines()
    for i, line in enumerate(lines):
        if re.search(rf"\bfn\s+{re.escape(name)}\b", line):
            attrs, j = [], i - 1
            while j >= 0 and lines[j].strip().startswith(("#[", "//")):
                attrs.append(lines[j].strip())
                j -= 1
            if any(re.match(r"#\[(\w+::)?test\b", a) for a in attrs):
                if any("ignore" in a for a in attrs if a.startswith("#[")):
                    return f"{path}::{name} is #[ignore]d, so it does not run"
                return None
    if re.search(rf"\bfn\s+{re.escape(name)}\b", "\n".join(lines)):
        return f"{path} has fn {name}, but it is not a #[test]"
    return f"{path} has no fn {name}"


def check(root):
    """Return (errors, n_claims, n_not_claims, n_readme_sentences)."""
    errors = []
    readme_path, claims_path = root / "README.md", root / "docs" / "claims.md"
    for p in (readme_path, claims_path):
        if not p.is_file():
            errors.append(f"{p.relative_to(root)}: file not found")
    if errors:
        return errors, 0, 0, 0

    sentences = readme_sentences(readme_path.read_text(encoding="utf-8"))
    if not sentences:
        return ["README.md: no sentences found, so the check would see nothing"], 0, 0, 0
    in_readme = {normalise(s) for _, s in sentences}
    text = claims_path.read_text(encoding="utf-8")
    claims, not_claims, ids = {}, {}, set()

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
        if key in claims or key in not_claims:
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
        if key in claims or key in not_claims:
            errors.append(f"docs/claims.md: not-claim repeats a sentence already in a table: {shorten(key)}")
        not_claims[key] = cells[1]
        if key not in in_readme:
            errors.append(f"docs/claims.md: not-claim is stale, its sentence is not in README.md: {shorten(key)}")

    for number, sentence in sentences:
        key = normalise(sentence)
        if key not in claims and key not in not_claims:
            errors.append(f"README.md:{number}: sentence is in neither table of docs/claims.md: {shorten(key)}")
    return errors, len(claims), len(not_claims), len(sentences)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=ROOT,
                        help="folder holding README.md and docs/claims.md (default: this repository)")
    errors, claims, not_claims, total = check(parser.parse_args(argv).root.resolve())
    for e in errors:
        print("FAIL", e)
    if errors:
        return 1
    print(f"ok: {claims} claims, {not_claims} not-claims, {total} README sentences checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
