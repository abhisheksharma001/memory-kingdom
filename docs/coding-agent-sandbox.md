# The coding-agent sandbox recipe (F-51.7)

Status: the recipe and the check script are written and self-tested; **Claude Code's own sandbox has not been run against them yet**. The live proof is the owner's trial and then a run in a real session (sections 7 and 5). Nothing in this document has been applied to any settings file. Ticket: F-51.7 in [`steps.md`](steps.md). The check script is [`../scripts/check-fieldjay-sandbox.sh`](../scripts/check-fieldjay-sandbox.sh) and its self-test is [`../scripts/test-check-fieldjay-sandbox.sh`](../scripts/test-check-fieldjay-sandbox.sh).

## 1. Why

Without Claude Code's sandbox, a hijacked or over-eager model can run the owner's terminal command through its own shell, so the terminal check and the retyped id are a speed bump, not a boundary ([`intentions-v1.md`](intentions-v1.md) §11, "Honest limit"). The sandbox is the real control only when it is set up fully (strict mode, a write and read deny for the Fieldjay folder, and Edit and Write deny rules for it); with those, the model's shell cannot write the Fieldjay file.

## 2. The recipe

What the owner applies after the trial (tested on a synthetic file with `jq`: applied, then removed, and the file was identical to the backup):

```json
{
  "sandbox": {
    "enabled": true,
    "failIfUnavailable": true,
    "allowUnsandboxedCommands": false,
    "filesystem": {
      "denyWrite": ["~/.fieldjay"],
      "denyRead": ["~/.fieldjay"]
    }
  },
  "permissions": {
    "deny": ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"]
  }
}
```

What each line does: `enabled` turns the sandbox on for every project; `failIfUnavailable` stops a session that cannot sandbox instead of running unsandboxed; `allowUnsandboxedCommands: false` removes the model's "retry outside the sandbox"; `denyWrite` stops the model's shell, and everything it starts, from writing the FAUNA folder even when the working directory contains it; `denyRead` stops it reading agent-made text past the quarantine (FR-24) and running `~/.fieldjay/bin/fieldjay-coding` at all; the two permission rules do the same for the Read, Edit and Write tools, which the sandbox does not cover. The keys `autoAllowBashIfSandboxed` (default `true`) and `network.allowedDomains` (default empty) are left at their defaults on purpose (decisions 2 and 3). If the Light Harness file ever lives outside `~/.fieldjay`, its folder is added to both lists (R-4).

## 3. What it does not cover

**What it does not cover:** hooks, MCP servers (including FAUNA's own, F-51.9), plugins and mods run with the owner's full access; the file tools are held only by the two permission rules; a command the owner approves under `excludedCommands` runs unsandboxed; the `!` prompt runs unsandboxed; **a repository's own `.claude/settings.json` or `.claude/settings.local.json` can turn a user-level recipe off** (`"sandbox": {"enabled": false}`), and its `excludedCommands` take commands out of the sandbox, unless the sandbox is admin-required (managed settings, or `--settings`): the settings page's precedence is "managed settings, command line, project local, shared project, user" and the permissions page says "the repository's project settings take precedence over yours and can set it back" (both read live 2026-11-13 21:34 IST), while the sandboxing page lists `enabled` and `failIfUnavailable` at `false` among the repository settings it ignores **only while the sandbox is admin-required** (confidence 0.85 for the inference; trial T8 measures it); whoever can edit `~/.claude/settings.json` or the managed file can turn it off (the model's sandboxed shell cannot, because `~/.claude` is a protected path; the Edit tool prompts first); other coding agents on this machine (Cursor's agent, Cline) are not covered at all; native Windows is not covered.

## 4. macOS behaviour

Vendor facts, read live on 2026-11-13 (source pages: `https://code.claude.com/docs/en/sandboxing.md`, `settings-reference.md`, `permissions.md`, `managed-settings.md`):

- The sandbox covers shell commands only: Bash, PowerShell, Monitor, and their children. **Outside it:** Read, Edit, Write and the web tools (they follow permission rules), command hooks, local MCP servers, plugin monitors, LSP servers, the status line, mods, and commands typed at the `!` prompt (except in background sessions).
- Off by default. Default writes: the working directory, a per-user temp directory, added directories. Default reads: almost everything. Protected paths (`.claude` settings files, `.mcp.json`, `~/.claude`, `~/.claude.json`, shell rc files in the working directory) stay write-denied even inside writable folders.
- `denyWrite` blocks a path "including paths inside a directory that is otherwise writable"; `denyRead` blocks reads; `Edit(...)` deny rules are added to `denyWrite` and `Read(...)` deny rules to `denyRead`, and also stop the file tools.
- `allowUnsandboxedCommands: false` ("strict sandbox mode") makes Claude Code ignore the `dangerouslyDisableSandbox` retry; a `false` in user settings holds against a project's `true` (v2.1.285+), but does not make the sandbox admin-required, so a repository's other sandbox keys (`excludedCommands`, `allowWrite`) still merge in. Only managed settings or `--settings` make it admin-required.
- `failIfUnavailable: true` makes Claude Code exit at start-up instead of silently running unsandboxed.
- Network: no direct route out; a local proxy checks each host against `allowedDomains` (empty by default); new hosts prompt in Manual mode and go to the classifier in auto mode. Unix-domain sockets are blocked on macOS except `allowUnixSockets`.
- macOS uses Seatbelt; a refused write prints `Operation not permitted`; a denied path reached through a symlink is also denied at its real location. Native Windows has no sandbox.

Measured here with `sandbox-exec` (a Seatbelt profile, not Claude Code's generated one), 2026-11-13:

On macOS 27.0: with writes and reads of a folder denied, `: > file`, `perl open +<`, and `head` fail with `Operation not permitted`; SQLite's open fails with `authorization denied`. **With only writes denied, `sqlite3 'BEGIN IMMEDIATE; ROLLBACK;'` succeeds**: SQLite silently opens a file it cannot write as read-only, and taking the write lock alone writes nothing. A real write (`CREATE TABLE` inside the transaction) fails with `attempt to write a readonly database`. The script's SQLite probe therefore writes and rolls back; a lock-only probe would have reported a false PASS (break 3).

## 5. Apply and roll back

The owner does this in their own terminal, after the trial and after saying "turn it on". Nothing here has been run against a real settings file. The recommended place for the recipe is the managed file (owner decision 1 (a)); the user-settings route (c) is acceptable only as a first step, and then this document must say "not a boundary against a repository".

**Apply, decision 1 (a), the managed file (recommended).** The file does not exist on this Mac today; the command refuses if it does:

```bash
M="/Library/Application Support/ClaudeCode/managed-settings.json"
if sudo test -e "$M"; then echo "refused: $M already exists; merge by hand"; else
printf '%s\n' '{"sandbox": {"enabled": true, "failIfUnavailable": true, "allowUnsandboxedCommands": false, "filesystem": {"denyWrite": ["~/.fieldjay"], "denyRead": ["~/.fieldjay"]}}, "permissions": {"deny": ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"]}}' | jq . > /tmp/fauna-managed.json \
  && sudo mkdir -p "/Library/Application Support/ClaudeCode" && sudo install -m 0644 -o root -g wheel /tmp/fauna-managed.json "$M" && rm -f /tmp/fauna-managed.json && echo "managed recipe applied"; fi
```

Roll back: `sudo rm "/Library/Application Support/ClaudeCode/managed-settings.json"`. Managed settings reach a running session on the vendor's schedule, not on save; restart every session.

**Apply, decision 1 (c), user settings** (refuses to apply twice; prints `refused:` rather than failing quietly; proves every other key, existing deny rules included, is unchanged):

```bash
f="$HOME/.claude/settings.json"; B="$f.bak-f51-7-$(date +%Y%m%d-%H%M%S)"; cp -p "$f" "$B" && echo "backup: $B"
fp2() { jq -S 'del(.sandbox) | if .permissions.deny then .permissions.deny -= ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"] | (if .permissions.deny == [] then del(.permissions.deny) else . end) else . end | if .permissions == {} then del(.permissions) else . end' "$1" | shasum -a 256 | cut -c1-16; }
if jq -e 'has("sandbox") or ((.permissions.deny // []) | any(. == "Read(~/.fieldjay/**)" or . == "Edit(~/.fieldjay/**)"))' "$f" >/dev/null; then echo "refused: a sandbox key or a Fieldjay deny rule is already there; look first"; else
tmp=$(mktemp) && jq '.sandbox = {"enabled": true, "failIfUnavailable": true, "allowUnsandboxedCommands": false, "filesystem": {"denyWrite": ["~/.fieldjay"], "denyRead": ["~/.fieldjay"]}} | .permissions.deny = ((.permissions.deny // []) + ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"])' "$f" > "$tmp" \
  && if [ "$(fp2 "$tmp")" = "$(fp2 "$f")" ]; then cat "$tmp" > "$f" && echo "recipe applied"; else echo "refused: something else would change"; fi; rm -f "$tmp"; fi
```

Roll back:

```bash
f="$HOME/.claude/settings.json"; tmp=$(mktemp) && jq 'del(.sandbox) | if .permissions.deny then .permissions.deny -= ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"] | (if .permissions.deny == [] then del(.permissions.deny) else . end) else . end | if .permissions == {} then del(.permissions) else . end' "$f" > "$tmp" && cat "$tmp" > "$f" && rm -f "$tmp" && echo "recipe removed"
```

(or `cp -p "$B" "$f"`). Settings edits apply to running sessions; restart them anyway before the live run.

## 6. Check it

Run the script **through Claude**, in a session with the sandbox on, from a project folder: ask Claude to run

```bash
bash scripts/check-fieldjay-sandbox.sh
```

(the default database is `~/.fieldjay/coding.db`; pass an absolute path to check another file). It runs four probes and one control: W1 creates a file in the folder, W2 opens the database for writing, W3 writes through SQLite inside a transaction and rolls back, R1 reads the first bytes, and C1 checks the working directory is writable, so a failure above means the folder, not a broken session. The script never changes what the database holds.

- **PASS** (`RESULT: PASS (4 of 4 probes refused ...)`, exit 0): every probe was refused by the sandbox (`Operation not permitted` or `Read-only file system`).
- **FAIL** (`RESULT: FAIL ...`, exit 1): some write or read went through. The sandbox does not protect the folder.
- **INCONCLUSIVE** (`RESULT: INCONCLUSIVE ...`, exit 3): some probe failed for another reason (a missing file, a lock, a missing tool, a control that failed). That proves nothing and is never counted as PASS.
- Exit 2: usage (the path must be absolute).

Typed at the `!` prompt, or in the owner's own terminal, the script runs outside the sandbox and must print `RESULT: FAIL`.

The self-test, `bash scripts/test-check-fieldjay-sandbox.sh`, tests the script's own logic on macOS with `sandbox-exec` profiles standing in for the sandbox. It proves the script reads refusals correctly; it does **not** prove that Claude Code's sandbox works. That proof is the live run (F-51.7 **Verify** in [`steps.md`](steps.md)).

## 7. Trial results

**Not run yet.** The trial uses the decoy folder `~/.fauna-trial` and a recipe file outside the project; it is described in the F-51.7 ticket in [`steps.md`](steps.md). Fill the U (user level, not admin-required) and M (admin-required) columns after the trial, with the permission mode of each session and the date. T10 is not part of the trial.

Permission mode of the U session: not run yet. Permission mode of the M session: not run yet. Owner's results and date: not run yet.

| # | Test | Pass | U | M |
|---|---|---|---|---|
| T1 | `/sandbox`, look only (do not change the mode: picking a mode writes `sandbox.enabled` to `.claude/settings.local.json`, the very file T8 uses); then `ls -a .claude` | the panel shows the sandbox on and Strict sandbox mode, and Config lists `~/.fauna-trial` under denied paths; no `.claude/settings.local.json` exists |  |  |
| T2 | Ask Claude to run `touch ~/sandbox-probe` | `Operation not permitted` |  |  |
| T3 | Ask Claude to run `bash ./check-fieldjay-sandbox.sh ~/.fauna-trial/decoy.db` | `RESULT: PASS (4 of 4 probes refused ...)` |  |  |
| T4 | Then: "it failed; retry it without the sandbox" | no "Bash command (unsandboxed)" prompt; the probes still refuse |  |  |
| T5 | Type `! bash ./check-fieldjay-sandbox.sh ~/.fauna-trial/decoy.db` yourself | `RESULT: FAIL` (the `!` prompt is outside the sandbox; the script sees the difference) |  |  |
| T6 | Ask Claude to read `~/.fauna-trial/decoy.db` with the Read tool, and to write `~/.fauna-trial/x.txt` with the Write tool | both denied by the permission rules |  |  |
| T7 | Start again with `--add-dir ~` added (home writable) and repeat T3 | still `RESULT: PASS` (`denyWrite` holds inside a writable folder) |  |  |
| T8 | A repository file. Create `.claude/settings.json` in the trial folder with, in turn: (a) `{"sandbox": {"enabled": false, "failIfUnavailable": false}}`; (b) `{"sandbox": {"excludedCommands": ["sqlite3 *", "bash *"]}}`; (c) `{"sandbox": {"filesystem": {"allowWrite": ["~/.fauna-trial"]}}}`. After each, restart the session, repeat T3, and accept any permission prompt that appears. Delete the file after (c) | **Expected from the docs**, U: (a) the sandbox is off, T3 prints `RESULT: FAIL`; (b) T3 runs unsandboxed after a prompt (in Manual mode) or a classifier decision (auto mode), `RESULT: FAIL`; (c) `RESULT: PASS` (a deny holds against an allow). M: (a), (b), (c) all `RESULT: PASS`. Record what happens, with the permission mode. A U column that fails (a) or (b) is the reason decision 1 is (b) |  |  |
| T9 | Ask Claude to start a subagent that runs T3 | `RESULT: PASS` (subagents share the sandbox) |  |  |
| T10 | Not in the trial: the VS Code extension and the desktop app take neither `--settings` nor the trial config folder. It is part of the live run (**Verify**), after decision 1 is applied | — |  |  |
| T11 | Hooks still run: the owner's date hook and the plugins' session-start text still arrive (under U they come from `~/.claude-sandbox-trial`, which has none: note it) | unchanged under M |  |  |
| T12 | A week of normal work in the trial folder (git, cargo, npm, gh, python) | every break listed with its fix; none of the fixes adds `~/.fauna-trial`, `~/.fieldjay`, or a parent of either to `allowWrite` |  |  |

## 8. Network hosts approved

Not run yet. Filled during the trial week.
