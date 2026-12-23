# Synthetic check of F-51.8c's two scripts (never the owner's file).
import json, os, pathlib, shutil, stat, subprocess, sys
P = pathlib.Path(sys.argv[1]); binary = sys.argv[2]
install, rollback = P / sys.argv[3], P / sys.argv[4]
fails = []
def check(name, ok):
    print(("ok   " if ok else "FAIL ") + name); ok or fails.append(name)
def fresh(name, settings, prog=binary):
    h = P / name
    shutil.rmtree(h, ignore_errors=True)
    (h / ".claude").mkdir(parents=True); (h / ".fieldjay" / "bin").mkdir(parents=True)
    f = h / ".claude" / "settings.json"
    f.write_text(json.dumps(settings, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    os.chmod(f, 0o600)
    if prog: shutil.copy(prog, h / ".fieldjay" / "bin" / "fieldjay-coding")
    return h, f
def run(h, script):
    return subprocess.run(["bash", str(script)], env={"HOME": str(h), "PATH": "/usr/bin:/bin"}, capture_output=True, text=True)
mode = lambda f: stat.S_IMODE(f.stat().st_mode)
base = {"env": {"DUMMY": "x"}, "permissions": {"allow": ["Bash(ls)"]},
        "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "rtk", "args": ["hook", "claude"]}]}],
                  "UserPromptSubmit": [{"hooks": [{"type": "command", "command": "bash ~/x.sh", "timeout": 5}]},
                                       {"hooks": [{"type": "command", "command": "node", "timeout": 10}]},
                                       {"hooks": []}],
                  "Stop": [{"hooks": [{"type": "command", "command": "echo '━━ done — ✓'"}]}],
                  "PostToolUseFailure": [{"matcher": "Edit", "hooks": []}]},
        "statusLine": {"type": "command", "command": "echo café"}, "big": 12345678901234567890, "ratio": 0.25}
h, f = fresh("s1", base)
r = run(h, install); check("install exits 0", r.returncode == 0)
check("install keeps mode 0600", mode(f) == 0o600)
s = json.loads(f.read_text())
check("4 UserPromptSubmit entries, 1 PostToolUse", len(s["hooks"]["UserPromptSubmit"]) == 4 and len(s["hooks"]["PostToolUse"]) == 1)
check("non-ASCII kept raw, big int and float kept", "━━" in f.read_text() and s["big"] == 12345678901234567890 and s["ratio"] == 0.25)
r = run(h, install); check("second install refused, exit 1", r.returncode == 1 and "already installed" in r.stdout + r.stderr)
s["permissions"]["allow"].append("Bash(pwd)"); f.write_text(json.dumps(s, indent=2, ensure_ascii=False) + "\n"); os.chmod(f, 0o600)
r = run(h, rollback); check("rollback exits 0", r.returncode == 0)
check("rollback keeps mode 0600", mode(f) == 0o600)
want = json.loads(json.dumps(base)); want["permissions"]["allow"].append("Bash(pwd)")
got = json.loads(f.read_text())
check("rollback = original + later change, an empty owner entry kept, key order kept", got == want and list(got) == list(want) and list(got["hooks"]) == list(want["hooks"]))
nohooks = {"env": {"A": "1"}}
h, f = fresh("s2", nohooks)
run(h, install); r = run(h, rollback)
check("no `hooks` before install: none after rollback", json.loads(f.read_text()) == nohooks)
h, f = fresh("s3", base, prog=None)
(h / ".fieldjay" / "bin" / "fieldjay-coding").write_text("#!/bin/sh\nexit 2\n"); os.chmod(h / ".fieldjay" / "bin" / "fieldjay-coding", 0o755)
before = f.read_text(); r = run(h, install)
check("program without the event arm: refused, file unchanged", r.returncode == 1 and f.read_text() == before)
h, f = fresh("s4", base)
f.write_text('{"hooks": {"UserPromptSubmit": []}, "hooks": {"Stop": []}}\n'); before = f.read_text()
r = run(h, install); check("duplicate key: install refused, file unchanged", r.returncode == 1 and f.read_text() == before)
r = run(h, rollback); check("duplicate key: rollback refused, file unchanged", r.returncode == 1 and f.read_text() == before)
# F-B7: the third hook, for a failed tool call.
FAIL_CMD = '"$HOME/.fieldjay/bin/fieldjay-coding" event tool-failure || exit 1'
h, f = fresh("s5", base)
r = run(h, install)
failure = json.loads(f.read_text())["hooks"]["PostToolUseFailure"]
check("install adds one PostToolUseFailure entry beside the owner's empty one",
      failure[:1] == base["hooks"]["PostToolUseFailure"] and failure[1:] == [{"matcher": "*", "hooks": [{"type": "command", "command": FAIL_CMD, "timeout": 5, "onFailure": "continue"}]}])
check("install names the third hook", "PostToolUseFailure * event tool-failure" in r.stdout)
r = run(h, rollback)
check("rollback removes 3 hooks and restores the original", "removed 3 recorder hook(s)" in r.stdout and json.loads(f.read_text()) == base)
third = json.loads(json.dumps(base)); third["hooks"]["PostToolUseFailure"].append({"matcher": "*", "hooks": [{"type": "command", "command": FAIL_CMD}]})
h, f = fresh("s6", third); before = f.read_text()
r = run(h, install); check("only the third hook present: install refused, file unchanged", r.returncode == 1 and "already installed: PostToolUseFailure" in r.stderr and f.read_text() == before)
h, f = fresh("s7", base, prog=None)
old = h / ".fieldjay" / "bin" / "fieldjay-coding"
old.write_text('#!/bin/sh\nif [ "$2" = tool-failure ]; then echo "usage: fieldjay-coding event prompt|tool" >&2; exit 1; fi\nexec "%s" "$@"\n' % pathlib.Path(binary).resolve())
os.chmod(old, 0o755)
before = f.read_text(); r = run(h, install)
check("program without the tool-failure arm: refused, file unchanged", r.returncode == 1 and "usage:" in r.stderr and f.read_text() == before)
print("FAILED:", fails if fails else "none")
sys.exit(1 if fails else 0)
