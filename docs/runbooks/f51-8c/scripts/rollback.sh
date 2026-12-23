python3 - <<'PY'
import json, os, pathlib, stat, sys
home = pathlib.Path.home()
p = home / ".claude" / "settings.json"
backup = home / ".claude" / "settings.json.bak-f51-8c"
def no_duplicates(pairs):
    keys = [key for key, _ in pairs]
    if len(keys) != len(set(keys)):
        sys.exit("settings.json has a duplicate key: nothing changed")
    return dict(pairs)
s = json.loads(p.read_text(encoding="utf-8"), object_pairs_hook=no_duplicates)
mine = {f'"$HOME/.fieldjay/bin/fieldjay-coding" event {kind} || exit 1' for kind in ("prompt", "tool", "tool-failure")}
hooks = s.get("hooks", {})
removed = 0
backup_s = json.loads(backup.read_text(encoding="utf-8")) if backup.is_file() else {}
backup_hooks = backup_s.get("hooks", {})
for event in ("UserPromptSubmit", "PostToolUse", "PostToolUseFailure"):
    entries = hooks.get(event)
    if entries is None:
        continue
    kept_entries = []
    for entry in entries:
        handlers = entry.get("hooks", [])
        kept = [h for h in handlers if h.get("command") not in mine]
        removed += len(handlers) - len(kept)
        if len(kept) < len(handlers):
            entry["hooks"] = kept
            if not kept:
                continue  # an entry that held only a recorder handler goes
        kept_entries.append(entry)  # every other entry stays, an empty one too
    entries[:] = kept_entries
    if not entries and event not in backup_hooks:
        del hooks[event]  # only an event the install added
# Drop `hooks` only when it is now empty and the backup had none.
if "hooks" in s and not s["hooks"] and "hooks" not in backup_s:
    del s["hooks"]
mode = stat.S_IMODE(p.stat().st_mode)
tmp = p.with_name(".settings.json.f51-8c.tmp")
fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
with os.fdopen(fd, "w", encoding="utf-8") as out:
    out.write(json.dumps(s, indent=2, ensure_ascii=False) + "\n")
os.chmod(tmp, mode)
os.replace(tmp, p)
print(f"removed {removed} recorder hook(s); nothing else changed; mode {mode:o} kept")
PY
