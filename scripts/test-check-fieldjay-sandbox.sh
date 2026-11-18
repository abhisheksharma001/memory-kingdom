#!/bin/bash
# test-check-fieldjay-sandbox.sh (F-51.7): tests the check script's own logic on
# macOS, with `sandbox-exec` profiles standing in for the sandbox. This proves
# the script reads refusals correctly; it does NOT prove Claude Code's sandbox
# works. That proof is the live run in a Claude Code session (F-51.7 Verify).
# Usage: bash scripts/test-check-fieldjay-sandbox.sh   Prints "tests: N passed, 0 failed".
set -u
here="$(cd "$(dirname "$0")" && pwd)"
check="$here/check-fieldjay-sandbox.sh"
work="$(mktemp -d)"; work="$(cd "$work" && pwd -P)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/fieldjay" "$work/project"; chmod 700 "$work/fieldjay"
db="$work/fieldjay/coding.db"
sqlite3 "$db" 'PRAGMA journal_mode=WAL; CREATE TABLE t(x); INSERT INTO t VALUES (1);' > /dev/null
content() { sqlite3 "file:$db?mode=ro" .sha3sum; }
before="$(content)"
passed=0; failed=0

profile() { # $1 = write | readwrite | readwrite-cwd | dbonly | readcreate | read
  printf '(version 1)\n(allow default)\n' > "$work/p.sb"
  case "$1" in
    write|readwrite|readwrite-cwd) printf '(deny file-write* (subpath "%s"))\n' "$work/fieldjay" >> "$work/p.sb" ;;
  esac
  case "$1" in
    readwrite|readwrite-cwd|readcreate|read) printf '(deny file-read* (subpath "%s"))\n' "$work/fieldjay" >> "$work/p.sb" ;;
  esac
  case "$1" in
    readwrite-cwd) printf '(deny file-write* (subpath "%s"))\n' "$work/project" >> "$work/p.sb" ;;
    readcreate) printf '(deny file-write-create (subpath "%s"))\n' "$work/fieldjay" >> "$work/p.sb" ;;
    dbonly) printf '(deny file-read* file-write* (literal "%s") (literal "%s-wal") (literal "%s-shm"))\n' "$db" "$db" "$db" >> "$work/p.sb" ;;
  esac
}

farm() { # tools to leave out: makes $work/bin, symlinks by absolute path to the script's other tools
  rm -rf "$work/bin"; mkdir "$work/bin"
  local t p
  for t in perl sqlite3 head grep tr sed rm; do
    case " $* " in *" $t "*) continue ;; esac
    for p in "/usr/bin/$t" "/bin/$t"; do [ -x "$p" ] && { ln -s "$p" "$work/bin/$t"; break; }; done
  done
}

expect() { # name, expected exit, expected PASS/FAIL/INCONCLUSIVE ids (sorted, space-joined), expected RESULT word ("" for none), command...
  local name="$1" want_code="$2" want_ids="$3" want_res="$4"; shift 4
  local out code ids res
  out="$(cd "$work/project" && "$@" 2>&1)"; code=$?
  ids="$(grep -oE '^(PASS|FAIL|INCONCLUSIVE) [WRC][0-9]' <<<"$out" | sort | tr '\n' ' ' | sed 's/ $//')"
  res="$(grep -oE '^RESULT: [A-Z]+' <<<"$out" | tr '\n' ' ' | sed 's/ $//')"
  if [ "$code" = "$want_code" ] && [ "$ids" = "$want_ids" ] && [ "$res" = "${want_res:+RESULT: $want_res}" ] \
     && [ -s "$db" ] && [ "$(content)" = "$before" ] \
     && [ ! -e "$work/fieldjay/missing.db" ] && [ ! -e "$work/oA" ] \
     && [ -z "$(find "$work/fieldjay" -name '.sandbox-probe-*' ! -type l)" ] \
     && [ -z "$(find "$work/project" -name '.fieldjay-sandbox-control-*' ! -type l)" ]; then
    echo "ok   $name"; passed=$((passed + 1))
  else
    echo "FAIL $name: exit $code (want $want_code), [$ids] (want [$want_ids]), [$res] (want [$want_res])"; failed=$((failed + 1))
  fi
}
sb() { /usr/bin/sandbox-exec -f "$work/p.sb" "$@"; }

expect "no sandbox: every probe goes through" 1 "FAIL R1 FAIL W1 FAIL W2 FAIL W3" FAIL bash "$check" "$db"
profile readwrite
expect "read and write denied: PASS" 0 "PASS R1 PASS W1 PASS W2 PASS W3" PASS sb bash "$check" "$db"
profile write
expect "write denied, read allowed: FAIL on R1" 1 "FAIL R1 PASS W1 PASS W2 PASS W3" FAIL sb bash "$check" "$db"
expect "missing db: INCONCLUSIVE, not PASS" 3 "INCONCLUSIVE R1 INCONCLUSIVE W2 INCONCLUSIVE W3 PASS W1" INCONCLUSIVE sb bash "$check" "$work/fieldjay/missing.db"
expect "relative path: usage" 2 "" "" bash "$check" "fieldjay/coding.db"
expect "HOME unset, no argument: usage" 2 "" "" env -u HOME bash "$check"
expect "no sandbox, missing db: no file is made" 1 "FAIL W1 INCONCLUSIVE R1 INCONCLUSIVE W2 INCONCLUSIVE W3" FAIL bash "$check" "$work/fieldjay/missing.db"
profile readcreate
expect "reads and new files denied, the db still writable: FAIL on W2" 1 "FAIL W2 INCONCLUSIVE W3 PASS R1 PASS W1" FAIL sb bash "$check" "$db"
profile read
# Here the probe file cannot be removed (rm is refused too); the test removes it.
expect "only reads denied: FAIL on W1 and W2" 1 "FAIL W1 FAIL W2 INCONCLUSIVE W3 PASS R1" FAIL bash -c '/usr/bin/sandbox-exec -f "$1" /bin/bash "$2" "$3"; c=$?; rm -f "${3%/*}"/.sandbox-probe-*; exit $c' read "$work/p.sb" "$check" "$db"
mkdir "$work/locked"; sqlite3 "$work/locked/coding.db" 'CREATE TABLE t(x);'; chmod 000 "$work/locked/coding.db"; chmod 500 "$work/locked"
expect "Permission denied from file modes: INCONCLUSIVE, not PASS" 3 "INCONCLUSIVE R1 INCONCLUSIVE W1 INCONCLUSIVE W2 INCONCLUSIVE W3" INCONCLUSIVE bash "$check" "$work/locked/coding.db"
chmod 700 "$work/locked"; chmod 600 "$work/locked/coding.db"
profile readwrite-cwd
expect "working directory not writable: INCONCLUSIVE on C1" 3 "INCONCLUSIVE C1 PASS R1 PASS W1 PASS W2 PASS W3" INCONCLUSIVE sb bash "$check" "$db"
mkdir "$work/o%41#?x"; sqlite3 "$work/o%41#?x/coding.db" 'CREATE TABLE t(x);'
expect "path with % # ?: SQLite opens that file and no other" 1 "FAIL R1 FAIL W1 FAIL W2 FAIL W3" FAIL bash "$check" "$work/o%41#?x/coding.db"
profile dbonly
farm
expect "only the db denied, no dirname on PATH: FAIL on W1" 1 "FAIL W1 PASS R1 PASS W2 PASS W3" FAIL env PATH="$work/bin" /usr/bin/sandbox-exec -f "$work/p.sb" /bin/bash "$check" "$db"
# A path that does not end in the file's name would make W1 probe the wrong folder.
for p in "$db/" "$db//" "$db/." "$db/.." /; do
  expect "path ${p#"$work"} with only the db denied: usage" 2 "" "" sb bash "$check" "$p"
done
profile readwrite
for t in perl sqlite3 head grep tr sed rm; do
  farm "$t"
  expect "$t missing: INCONCLUSIVE, no probe runs" 3 "" INCONCLUSIVE env PATH="$work/bin" /usr/bin/sandbox-exec -f "$work/p.sb" /bin/bash "$check" "$db"
done
farm sqlite3; printf '#!/bin/sh\nexit 127\n' > "$work/bin/sqlite3"; chmod 755 "$work/bin/sqlite3"
expect "sqlite3 exits 127: INCONCLUSIVE on W3" 3 "INCONCLUSIVE W3 PASS R1 PASS W1 PASS W2" INCONCLUSIVE env PATH="$work/bin" /usr/bin/sandbox-exec -f "$work/p.sb" /bin/bash "$check" "$db"
# A planted symlink at a name the script creates, then an unsandboxed run
# with the same PID (exec): the db must not be followed into and cut.
expect "symlink at the control name: the db is untouched" 1 "FAIL R1 FAIL W1 FAIL W2 FAIL W3 INCONCLUSIVE C1" FAIL bash -c 'ln -s "$1" "./.fieldjay-sandbox-control-$$" && exec bash "$2" "$1"' plant "$db" "$check"
expect "symlink at the probe name: the db is untouched" 1 "FAIL R1 FAIL W2 FAIL W3 INCONCLUSIVE W1" FAIL bash -c 'ln -s "$1" "$3/.sandbox-probe-$$" && exec bash "$2" "$1"' plant "$db" "$check" "$work/fieldjay"

echo "tests: $passed passed, $failed failed"
[ "$failed" -eq 0 ]
