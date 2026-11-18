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
mkdir -p "$work/fauna" "$work/project"; chmod 700 "$work/fauna"
db="$work/fauna/coding.db"
sqlite3 "$db" 'PRAGMA journal_mode=WAL; CREATE TABLE t(x); INSERT INTO t VALUES (1);' > /dev/null
content() { sqlite3 "file:$db?mode=ro" .sha3sum; }
before="$(content)"
passed=0; failed=0

profile() { # $1 = write | readwrite
  printf '(version 1)\n(allow default)\n(deny file-write* (subpath "%s"))\n' "$work/fauna" > "$work/p.sb"
  [ "$1" = readwrite ] && printf '(deny file-read* (subpath "%s"))\n' "$work/fauna" >> "$work/p.sb"
}

expect() { # name, expected exit, expected PASS/FAIL/INCONCLUSIVE ids (sorted, space-joined), command...
  local name="$1" want_code="$2" want_ids="$3"; shift 3
  local out code ids
  out="$(cd "$work/project" && "$@" 2>&1)"; code=$?
  ids="$(grep -oE '^(PASS|FAIL|INCONCLUSIVE) [WRC][0-9]' <<<"$out" | sort | tr '\n' ' ' | sed 's/ $//')"
  if [ "$code" = "$want_code" ] && [ "$ids" = "$want_ids" ] && [ "$(content)" = "$before" ] \
     && [ -z "$(find "$work/fauna" -name '.sandbox-probe-*')" ] \
     && [ -z "$(find "$work/project" -name '.fieldjay-sandbox-control-*')" ]; then
    echo "ok   $name"; passed=$((passed + 1))
  else
    echo "FAIL $name: exit $code (want $want_code), [$ids] (want [$want_ids])"; failed=$((failed + 1))
  fi
}

expect "no sandbox: every probe goes through" 1 "FAIL R1 FAIL W1 FAIL W2 FAIL W3" bash "$check" "$db"
profile readwrite
expect "read and write denied: PASS" 0 "PASS R1 PASS W1 PASS W2 PASS W3" sandbox-exec -f "$work/p.sb" bash "$check" "$db"
profile write
expect "write denied, read allowed: FAIL on R1" 1 "FAIL R1 PASS W1 PASS W2 PASS W3" sandbox-exec -f "$work/p.sb" bash "$check" "$db"
expect "missing db: INCONCLUSIVE, not PASS" 3 "INCONCLUSIVE R1 INCONCLUSIVE W2 INCONCLUSIVE W3 PASS W1" sandbox-exec -f "$work/p.sb" bash "$check" "$work/fauna/missing.db"
expect "relative path: usage" 2 "" bash "$check" "fieldjay/coding.db"

echo "tests: $passed passed, $failed failed"
[ "$failed" -eq 0 ]
