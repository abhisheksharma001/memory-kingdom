#!/usr/bin/env python3
"""Check the PRD set in docs/prd/ against its index.

Fails (exit 1) when a PRD file is missing from the index table, its front
matter disagrees with the table, the mermaid drawing disagrees with the
table, the dependency graph has a cycle, or a required field or section is
missing. Standard library only. Run from anywhere: python3 scripts/check_prd.py
"""

import re
import sys
from pathlib import Path

PRD_DIR = Path(__file__).resolve().parent.parent / "docs" / "prd"
INDEX = PRD_DIR / "index.md"
FIELDS = ["id", "title", "status", "depends_on", "blocks", "serves",
          "mechanism", "research", "confidence", "updated"]
STATUSES = {"draft", "ready", "building", "done"}
SECTIONS = ["Goal", "Mechanism logic", "Rules", "Data", "API",
            "Acceptance (EARS)", "Proof test and falsifier", "Out of scope",
            "Slices", "Open decisions"]
ID = re.compile(r"P\d\d")


def ids_in(text):
    return set(ID.findall(text))


def read_index():
    text = INDEX.read_text(encoding="utf-8")
    deps = {}
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("|") and len(cells) >= 4 and ID.fullmatch(cells[0]):
            deps[cells[0]] = ids_in(cells[3])
    edges = set()
    for line in text.splitlines():
        m = re.match(r"\s*(P\d\d)\b.*-->\s*(P\d\d)\b", line)
        if m:
            edges.add((m.group(1), m.group(2)))
    return deps, edges


def front_matter(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    fm = {}
    for line in lines[1:]:
        if line.strip() == "---":
            return fm
        key, sep, value = line.partition(":")
        if sep:
            value = value.split("#", 1)[0].strip()
            if value.startswith("[") and value.endswith("]"):
                value = [v.strip() for v in value[1:-1].split(",") if v.strip()]
            fm[key.strip()] = value
    return None


def find_cycle(deps):
    state = {}

    def visit(node, trail):
        state[node] = "open"
        for nxt in sorted(deps.get(node, ())):
            if state.get(nxt) == "open":
                return trail + [node, nxt]
            if nxt not in state:
                found = visit(nxt, trail + [node])
                if found:
                    return found
        state[node] = "done"
        return None

    for node in sorted(deps):
        if node not in state:
            found = visit(node, [])
            if found:
                return found
    return None


def main():
    errors = []
    deps, edges = read_index()
    if not deps:
        errors.append(f"{INDEX.name}: no PRD rows found in the table")

    for pid, needs in sorted(deps.items()):
        for need in sorted(needs - deps.keys()):
            errors.append(f"index: {pid} depends on {need}, which has no row")
    table_edges = {(need, pid) for pid, needs in deps.items() for need in needs}
    for a, b in sorted(table_edges - edges):
        errors.append(f"index: table has {a} -> {b} but the drawing does not")
    for a, b in sorted(edges - table_edges):
        errors.append(f"index: drawing has {a} -> {b} but the table does not")
    cycle = find_cycle(deps)
    if cycle:
        errors.append("index: dependency cycle " + " -> ".join(cycle))

    files = sorted(PRD_DIR.glob("P[0-9][0-9]-*.md"))
    for path in files:
        name = path.name
        fm = front_matter(path)
        if fm is None:
            errors.append(f"{name}: no front matter between --- lines")
            continue
        for field in FIELDS:
            if field not in fm:
                errors.append(f"{name}: missing front-matter field {field}")
        pid = fm.get("id", "")
        if pid != name[:3]:
            errors.append(f"{name}: id {pid!r} does not match the file name")
        if pid not in deps:
            errors.append(f"{name}: {pid} is not in the index table")
            continue
        if fm.get("status") not in STATUSES:
            errors.append(f"{name}: status must be one of {sorted(STATUSES)}")
        try:
            if not 0 <= float(fm.get("confidence", "")) <= 1:
                raise ValueError
        except ValueError:
            errors.append(f"{name}: confidence must be a number from 0 to 1")
        if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", str(fm.get("updated", ""))):
            errors.append(f"{name}: updated must be YYYY-MM-DD")
        for field in ("depends_on", "blocks", "serves", "research"):
            if field in fm and not isinstance(fm[field], list):
                errors.append(f"{name}: {field} must be a [list]")
        if set(fm.get("depends_on") or []) != deps[pid]:
            errors.append(f"{name}: depends_on {sorted(fm.get('depends_on') or [])}"
                          f" but the table says {sorted(deps[pid])}")
        blocked = {other for other, needs in deps.items() if pid in needs}
        if set(fm.get("blocks") or []) != blocked:
            errors.append(f"{name}: blocks {sorted(fm.get('blocks') or [])}"
                          f" but the table implies {sorted(blocked)}")
        mech = fm.get("mechanism", "")
        if mech != "none" and not (path.parent / mech).is_file():
            errors.append(f"{name}: mechanism {mech!r} is not 'none' or an existing file")
        heads = [l for l in path.read_text(encoding="utf-8").splitlines()
                 if re.match(r"## \d+\. ", l)]
        want = [f"## {i}. {s}" for i, s in enumerate(SECTIONS, 1)]
        if heads != want:
            errors.append(f"{name}: sections must be exactly {want}, found {heads}")

    for e in errors:
        print("FAIL", e)
    if errors:
        return 1
    print(f"ok: {len(files)} PRD files checked against {len(deps)} index rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
