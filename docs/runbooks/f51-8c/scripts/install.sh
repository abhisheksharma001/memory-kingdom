FAUNA="$HOME/.fieldjay/bin/fieldjay-coding"   # the path F-51.5 installs to
# -n: an existing backup is kept, so after an install, a rollback, later
# edits, and a reinstall it is the first install's backup, not a fresh one.
cp -n ~/.claude/settings.json ~/.claude/settings.json.bak-f51-8c
python3 - "$FAUNA" <<'PY'
import json, os, pathlib, stat, subprocess, sys
fauna = sys.argv[1]
home = pathlib.Path.home()
p = home / ".claude" / "settings.json"
if not (home / ".claude" / "settings.json.bak-f51-8c").is_file():
    sys.exit("no backup at ~/.claude/settings.json.bak-f51-8c: not installed")
# The hooks run in shell form and end in `|| exit 1`, so they can never
# return 2 (exit 2 on UserPromptSubmit blocks the prompt), even if the
# program at that path is later replaced by one without the `event` arm.
CMD = {kind: f'"$HOME/.fieldjay/bin/fieldjay-coding" event {kind} || exit 1' for kind in ("prompt", "tool", "tool-failure")}
for kind in ("prompt", "tool", "tool-failure"):
    run = subprocess.run([fauna, "event", kind], input=b"", capture_output=True)
    direct = run.returncode
    # An older program answers an event it does not know with its usage line
    # and exit 1, which the exit codes below cannot tell apart.
    if run.stderr.startswith(b"usage:"):
        sys.exit(f"event {kind}: the program answered usage: (an older build): not installed")
    wrapped = subprocess.run(["sh", "-c", CMD[kind]], input=b"", capture_output=True).returncode
    if (direct, wrapped) != (1, 1):
        sys.exit(f"event {kind}: program exited {direct}, hook command {wrapped}; both must be 1: not installed")
def no_duplicates(pairs):
    keys = [key for key, _ in pairs]
    if len(keys) != len(set(keys)):
        sys.exit("settings.json has a duplicate key: not installed")
    return dict(pairs)
s = json.loads(p.read_text(encoding="utf-8"), object_pairs_hook=no_duplicates)
hooks = s.setdefault("hooks", {})
EVENTS = (("UserPromptSubmit", "prompt"), ("PostToolUse", "tool"), ("PostToolUseFailure", "tool-failure"))
for event, kind in EVENTS:
    if any(h.get("command") == CMD[kind] for e in hooks.get(event, []) for h in e.get("hooks", [])):
        sys.exit(f"already installed: {event}")
for event, kind in EVENTS:
    handler = {"type": "command", "command": CMD[kind], "timeout": 5, "onFailure": "continue"}
    entry = {"hooks": [handler]} if event == "UserPromptSubmit" else {"matcher": "*", "hooks": [handler]}
    hooks.setdefault(event, []).append(entry)
# Atomic write that keeps the file's mode (the owner's file is 0600): the
# temporary file is made 0600, given the original's mode, then moved over.
mode = stat.S_IMODE(p.stat().st_mode)
tmp = p.with_name(".settings.json.f51-8c.tmp")
fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
with os.fdopen(fd, "w", encoding="utf-8") as out:
    out.write(json.dumps(s, indent=2, ensure_ascii=False) + "\n")
os.chmod(tmp, mode)
os.replace(tmp, p)
print(f"added: UserPromptSubmit event prompt; PostToolUse * event tool; PostToolUseFailure * event tool-failure; mode {mode:o} kept")
PY
