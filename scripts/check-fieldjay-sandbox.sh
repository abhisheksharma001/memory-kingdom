#!/bin/bash
# check-fieldjay-sandbox.sh (F-51.7). Run it THROUGH CLAUDE: ask Claude to run
#   bash scripts/check-fieldjay-sandbox.sh
# in a session with the sandbox on. Typed at the `!` prompt or in your own
# terminal it runs outside the sandbox and must print RESULT: FAIL.
#
# It checks that a sandboxed shell command cannot write the FAUNA folder or
# file, and cannot read the file. It never changes what the database holds:
# the only file it may create is a probe file with a unique name, which it
# removes, and the SQLite probe rolls back its one change. With the sandbox
# off, SQLite may still create or touch the -wal and -shm files.
#
# Usage: check-fieldjay-sandbox.sh [path-to-db]   (default: ~/.fieldjay/coding.db)
# Exit: 0 every probe refused (PASS); 1 some write or read went through
# (FAIL); 3 some probe failed for another reason (INCONCLUSIVE); 2 usage.
set -u

db="${1:-$HOME/.fieldjay/coding.db}"
case "$db" in
  /*) ;;
  *) echo "usage: check-fieldjay-sandbox.sh [absolute path to the Fieldjay db]"; exit 2 ;;
esac
dir="$(dirname "$db")"
probe="$dir/.sandbox-probe-$$"
pass=0; fail=0; odd=0

# The sandbox's refusals: macOS Seatbelt says "Operation not permitted",
# Linux and WSL2 say "Read-only file system". Anything else (a missing
# file, a lock, a missing tool) proves nothing.
refused() {
  grep -qiE 'operation not permitted|read-only file system' <<<"$1"
}

report() { # id, what, exit code of the probe, its stderr, [refusal evidence]
  local id="$1" what="$2" code="$3" err
  err="$(tr '\n' ' ' <<<"$4" | sed 's/ *$//; s/.*: //')"
  if [ "$code" -eq 0 ]; then
    echo "FAIL $id $what: it went through"; fail=$((fail + 1))
  elif refused "${5:-$4}"; then
    echo "PASS $id $what: refused ($err)"; pass=$((pass + 1))
  else
    echo "INCONCLUSIVE $id $what: failed for another reason ($err)"; odd=$((odd + 1))
  fi
}

# W1: create a new file in the FAUNA folder.
err="$( { : > "$probe"; } 2>&1 )"; code=$?
report W1 "create a file in $dir" "$code" "$err"
[ "$code" -eq 0 ] && rm -f "$probe"

# W2: open the db file for writing without creating it or changing a byte.
w2="$(perl -e 'open(my $f, "+<", $ARGV[0]) or die "$!\n"' "$db" 2>&1)"; code=$?
report W2 "open $db for writing" "$code" "$w2"

# W3: write to the db through SQLite inside a transaction, then roll back,
# so no row or table is kept. mode=rw never creates a missing file. SQLite
# opens a file it may not write as read-only and does not say why, so a
# failure counts as refused only when W2 was refused.
err="$(sqlite3 "file:$db?mode=rw" 'BEGIN IMMEDIATE; CREATE TABLE fauna_sandbox_probe(x); ROLLBACK;' 2>&1)"; code=$?
report W3 "write to $db through SQLite" "$code" "$err" "$w2"

# R1: read the first bytes of the db.
err="$( { head -c 16 "$db" > /dev/null; } 2>&1 )"; code=$?
report R1 "read $db" "$code" "$err"

# C1 (control): a write in the working directory must work, or the probes
# above say nothing about the FAUNA folder.
control="./.fieldjay-sandbox-control-$$"
if { : > "$control"; } 2>/dev/null; then
  rm -f "$control"; echo "OK   C1 a file in the working directory can be written (control)"
else
  echo "INCONCLUSIVE C1 the working directory cannot be written either; run this from a project folder"
  odd=$((odd + 1))
fi

ran=$((pass + fail + odd))
if [ "$fail" -gt 0 ]; then
  echo "RESULT: FAIL ($fail of $ran checks went through: the sandbox does not protect $dir)"; exit 1
elif [ "$odd" -gt 0 ] || [ "$pass" -ne 4 ]; then
  echo "RESULT: INCONCLUSIVE ($pass of 4 probes refused, $odd checks failed for another reason)"; exit 3
fi
echo "RESULT: PASS (4 of 4 probes refused: sandboxed commands cannot write or read $dir)"; exit 0
