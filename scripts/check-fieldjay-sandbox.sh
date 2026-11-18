#!/bin/bash
# check-fieldjay-sandbox.sh (F-51.7). Run it THROUGH CLAUDE: ask Claude to run
#   bash scripts/check-fieldjay-sandbox.sh
# in a session with the sandbox on. Typed at the `!` prompt or in your own
# terminal it runs outside the sandbox and must print RESULT: FAIL.
#
# It checks that a sandboxed shell command cannot write the Fieldjay folder or
# file, and cannot read the file. It never changes what the database holds:
# the only files it may create are a probe file in that folder and a control
# file in the working directory, each with a unique name, made only when
# nothing (not even a symlink) is at that name yet, and removed after; the
# SQLite probe rolls back its one change. With the sandbox off, SQLite may
# still create or touch the -wal and -shm files.
#
# Usage: check-fieldjay-sandbox.sh [path-to-db]   (default: ~/.fieldjay/coding.db)
# Exit: 0 every probe refused (PASS); 1 some write or read went through
# (FAIL); 3 some probe failed for another reason, or a tool it needs is
# missing (INCONCLUSIVE); 2 usage.
set -u

db="${1:-${HOME:+$HOME/.fieldjay/coding.db}}"
# The path must be absolute and end in the file's name: after a final /, /.
# or /.., the folder W1 probes would not be the database's folder.
case "$db" in
  "" | [!/]* | */ | */. | */..) echo "usage: check-fieldjay-sandbox.sh [absolute path to the Fieldjay db]"; exit 2 ;;
esac
for t in perl sqlite3 head grep tr sed rm; do
  command -v "$t" > /dev/null || { echo "RESULT: INCONCLUSIVE ($t not found, so no probe ran)"; exit 3; }
done
dir="${db%/*}"; dir="${dir:-/}"
probe="$dir/.sandbox-probe-$$"
pass=0; fail=0; odd=0

# The sandbox's refusals: macOS Seatbelt says "Operation not permitted".
# "Read-only file system" is the vendor's message for a refused write on
# Linux and WSL2; what a working Linux sandbox prints for these probes is
# not verified (a denied read may hide the file instead, which this script
# reports as INCONCLUSIVE). Anything else (a missing file, a lock,
# "Permission denied" from file modes, a missing tool) proves nothing.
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

# Make a new file only when nothing, not even a symlink, has that name
# (O_EXCL), so a link planted there is never followed. POSIX::open is a bare
# open(2): Perl's own open also reads the file's details after opening it,
# and a sandbox that denies only reads would make that look like a refusal.
create_new() {
  perl -MPOSIX -e 'defined(POSIX::open($ARGV[0], O_WRONLY|O_CREAT|O_EXCL, 0600)) or die "$!\n"' "$1"
}

# W1: create a new file in the Fieldjay folder.
err="$(create_new "$probe" 2>&1)"; code=$?
report W1 "create a file in $dir" "$code" "$err"
[ "$code" -eq 0 ] && rm -f "$probe"

# W2: open the db file write-only (bare open(2), as above), without creating
# it or changing a byte, so a read denial alone does not make it look refused.
w2="$(perl -MPOSIX -e 'defined(POSIX::open($ARGV[0], O_WRONLY)) or die "$!\n"' "$db" 2>&1)"; code=$?
report W2 "open $db for writing" "$code" "$w2"

# W3: write to the db through SQLite inside a transaction, then roll back,
# so no row or table is kept. mode=rw never creates a missing file; % ? and #
# in the path are percent-encoded so the URI names this file and no other.
# SQLite opens a file it may not write as read-only and does not say why, so
# a failure counts as refused only when W2 was refused and sqlite3 itself
# ran (exit code not 126 or 127).
uri="${db//'%'/%25}"; uri="${uri//'?'/%3F}"; uri="${uri//'#'/%23}"
err="$(sqlite3 "file:$uri?mode=rw" 'BEGIN IMMEDIATE; CREATE TABLE fieldjay_sandbox_probe(x); ROLLBACK;' 2>&1)"; code=$?
case "$code" in 126|127) w3="$err" ;; *) w3="$w2" ;; esac
report W3 "write to $db through SQLite" "$code" "$err" "$w3"

# R1: read the first bytes of the db.
err="$( { head -c 16 "$db" > /dev/null; } 2>&1 )"; code=$?
report R1 "read $db" "$code" "$err"

# C1 (control): a new file in the working directory must work, or the probes
# above say nothing about the Fieldjay folder.
control="./.fieldjay-sandbox-control-$$"
if create_new "$control" 2>/dev/null; then
  rm -f "$control"; echo "OK   C1 a file in the working directory can be written (control)"
else
  echo "INCONCLUSIVE C1 no new file could be made in the working directory ($control); run this from a project folder"
  odd=$((odd + 1))
fi

ran=$((pass + fail + odd))
if [ "$fail" -gt 0 ]; then
  echo "RESULT: FAIL ($fail of $ran checks went through: the sandbox does not protect $dir)"; exit 1
elif [ "$odd" -gt 0 ] || [ "$pass" -ne 4 ]; then
  echo "RESULT: INCONCLUSIVE ($pass of 4 probes refused, $odd checks failed for another reason)"; exit 3
fi
echo "RESULT: PASS (4 of 4 probes refused: sandboxed commands cannot write or read $dir)"; exit 0
