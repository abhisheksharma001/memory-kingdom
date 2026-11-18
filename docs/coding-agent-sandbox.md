# The coding-agent sandbox recipe (F-51.7)

Status: the recipe is written; the check script is written and self-tested with `sandbox-exec` profiles (not with Claude Code's sandbox); the apply and roll-back commands were tried on synthetic settings files only. **Claude Code's own sandbox has not been run against them yet**. The live proof is the owner's trial and then a run in a real session (sections 7 and 6). Nothing in this document has been applied to any settings file. Revised after the PR #290 review (2026-11-19). Ticket: F-51.7 in [`steps.md`](steps.md). The check script is [`../scripts/check-fieldjay-sandbox.sh`](../scripts/check-fieldjay-sandbox.sh) and its self-test is [`../scripts/test-check-fieldjay-sandbox.sh`](../scripts/test-check-fieldjay-sandbox.sh).

## 1. Why

Without Claude Code's sandbox, a hijacked or over-eager model can run the owner's terminal command through its own shell, so the terminal check and the retyped id are a speed bump, not a boundary ([`intentions-v1.md`](intentions-v1.md) §11, "Honest limit"). The sandbox is the real control only when it is set up fully (strict mode, a write and read deny for the Fieldjay folder, and Read and Edit deny rules for it; Edit rules also cover the Write tool) and is admin-required (section 3); with those, the model's shell cannot write or read the Fieldjay file. A mod the model writes is outside the sandbox (section 3, added after the review).

## 2. The recipe

What the owner applies after the trial (the apply and roll-back commands in section 5 were tried with `jq` on synthetic files under a temporary `HOME`: after apply and roll-back the file holds the same content as the backup; a compact file comes back in `jq`'s 2-space layout, and a key given twice keeps only its last value):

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

What each line does: `enabled` turns the sandbox on for every project; `failIfUnavailable` stops a session that cannot sandbox instead of running unsandboxed; `allowUnsandboxedCommands: false` removes the model's "retry outside the sandbox"; `denyWrite` stops the model's shell, and everything it starts, from writing the Fieldjay folder even when the working directory contains it; `denyRead` stops it reading agent-made text past the quarantine (FR-24) and running `~/.fieldjay/bin/fieldjay-coding` at all; the two permission rules do the same for the Read, Edit and Write tools, which the sandbox does not cover. `autoAllowBashIfSandboxed` is not in the recipe, and its default is now `false` (settings reference, read live 2026-11-19: "Default: `false`. Before v2.1.324, the default was `true`"; the changelog puts the change in v2.1.325, November 13, 2026): every sandboxed command still goes through the normal permission flow, so it prompts in Manual mode and goes to the classifier in auto mode. That fails safe; running sandboxed commands without a prompt means adding `"autoAllowBashIfSandboxed": true` (decision 2). `network.allowedDomains` (default empty) is left at its default on purpose (decision 3). If the Light Harness file ever lives outside `~/.fieldjay`, its folder is added to both lists (R-4).

## 3. What it does not cover

**What it does not cover:** hooks, MCP servers (including Fieldjay's own, F-51.9), plugins and mods run with the owner's full access; the file tools are held only by the two permission rules; a command the owner approves under `excludedCommands` runs unsandboxed; the `!` prompt runs unsandboxed; **a repository's own `.claude/settings.json` or `.claude/settings.local.json` can turn a user-level recipe off** (`"sandbox": {"enabled": false}`), and its `excludedCommands` take commands out of the sandbox, unless the sandbox is admin-required (managed settings, or `--settings`): the settings page's precedence is "managed settings, command line, project local, shared project, user" and the permissions page says "the repository's project settings take precedence over yours and can set it back" (both read live 2026-11-13 21:34 IST), while the sandboxing page lists `enabled` and `failIfUnavailable` at `false` among the repository settings it ignores **only while the sandbox is admin-required** (confidence 0.85 for the inference; trial T8 measures it); whoever can edit `~/.claude/settings.json` or the managed file can turn it off (the model's sandboxed shell cannot, because `~/.claude` is a protected path; the Edit tool prompts first); other coding agents on this machine (Cursor's agent, Cline) are not covered at all; native Windows is not covered.

**Added after the PR #290 review** (read live 2026-11-19 between 01:05 and 01:14 IST):

- **A mod the model writes can reach the folder.** "Mods aren't sandboxed ... a process that a mod starts runs outside it", and a mod can "read and write files anywhere your user account can" (mods overview page). "In `auto` and `bypassPermissions` permission modes, Claude Code can load the mod without asking you" (create-a-mod page). The changelog for v2.1.321 (November 9, 2026) says: "Changed mods Claude writes to turn on without asking in auto and bypass modes, even with managed `allowUnsandboxedCommands: false` or `allowManagedDomainsOnly`". So in auto mode a hijacked model can reach `~/.fieldjay` without its shell. Not demonstrated here; trial T13 measures it. The managed-only key `allowManagedModsOnly` is for decision 1 (a) to evaluate: the mods admin page says that with it "No mod a user brings runs its hooks", including "a mod Claude wrote during a session"; whether that stops every way such a mod reaches files was not verified.
- **A repository's narrower `allowRead` may re-open reads at user level.** The sandboxing page: "When read rules overlap, the rule with the narrower path applies", and a repository's `filesystem.allowRead` under a denied path is ignored in its "Repository settings under an admin-required sandbox" table, that is, only while the sandbox is admin-required. Trial T8 (d) measures it.
- **More ways for whoever can edit user settings to turn it off:** `sandbox.filesystem.disabled: true` (scope "User or managed"; "Claude Code skips filesystem isolation and keeps network isolation", so the two filesystem lists do nothing; settings reference), and starting Claude Code with `--setting-sources` that leaves out the user scope ("Claude Code ignores its `sandbox.filesystem` entries, its `Edit` permission rules, and its `Read` deny rules when building the sandbox configuration"; sandboxing page).
- **The managed file can be ignored without a warning** (section 5).

## 4. macOS behaviour

Vendor facts, read live on 2026-11-13, with `autoAllowBashIfSandboxed` re-checked on 2026-11-19 (source pages: `https://code.claude.com/docs/en/sandboxing.md`, `settings-reference.md`, `permissions.md`, `managed-settings.md`):

- The sandbox covers shell commands only: Bash, PowerShell, Monitor, and their children. **Outside it:** Read, Edit, Write and the web tools (they follow permission rules), command hooks, local MCP servers, plugin monitors, LSP servers, the status line, mods, and commands typed at the `!` prompt (except in background sessions).
- Off by default. Default writes: the working directory, a per-user temp directory, added directories. Default reads: almost everything. Protected paths (`.claude` settings files, `.mcp.json`, `~/.claude`, `~/.claude.json`, shell rc files in the working directory) stay write-denied even inside writable folders.
- `denyWrite` blocks a path "including paths inside a directory that is otherwise writable"; `denyRead` blocks reads; `Edit(...)` deny rules are added to `denyWrite` and `Read(...)` deny rules to `denyRead`, and also stop the file tools.
- `allowUnsandboxedCommands: false` ("strict sandbox mode") makes Claude Code ignore the `dangerouslyDisableSandbox` retry; a `false` in user settings holds against a project's `true` (v2.1.285+), but does not make the sandbox admin-required, so a repository's other sandbox keys (`excludedCommands`, `allowWrite`) still merge in. Only managed settings or `--settings` make it admin-required.
- `failIfUnavailable: true` makes Claude Code exit at start-up instead of silently running unsandboxed.
- `autoAllowBashIfSandboxed` defaults to `false` (re-checked 2026-11-19; "Before v2.1.324, the default was `true`" says the settings reference, v2.1.325 says the changelog): sandboxed commands go through the regular permission flow.
- Network: no direct route out; a local proxy checks each host against `allowedDomains` (empty by default); new hosts prompt in Manual mode and go to the classifier in auto mode. Unix-domain sockets are blocked on macOS except `allowUnixSockets`.
- macOS uses Seatbelt; a refused write prints `Operation not permitted`; a denied path reached through a symlink is also denied at its real location. Native Windows has no sandbox.

Measured here with `sandbox-exec` (a Seatbelt profile, not Claude Code's generated one), 2026-11-13:

On macOS 27.0: with writes and reads of a folder denied, `: > file`, `perl open +<`, and `head` fail with `Operation not permitted`; SQLite's open fails with `authorization denied`. **With only writes denied, `sqlite3 'BEGIN IMMEDIATE; ROLLBACK;'` succeeds**: SQLite silently opens a file it cannot write as read-only, and taking the write lock alone writes nothing. A real write (`CREATE TABLE` inside the transaction) fails with `attempt to write a readonly database`. The script's SQLite probe therefore writes and rolls back; a lock-only probe would have reported a false PASS (the self-test's "write denied, read allowed" case fails if the probe only takes the lock).

Measured on 2026-11-19, after the review: Perl's own `open` and `sysopen` read the file's details right after opening it, and a profile that denies reads refuses that, so they report `Operation not permitted` even for a write the profile allows. The script therefore opens with `POSIX::open`, a bare `open(2)`.

Linux and WSL2 were not run: the vendor's message for a refused write there is `Read-only file system`, but what a working Linux sandbox prints for these four probes is not verified (a denied read may show as a missing file, which the script reports as INCONCLUSIVE).

## 5. Apply and roll back

The owner does this in their own terminal, after the trial and after saying "turn it on". Nothing here has been run against a real settings file. The recommended place for the recipe is the managed file (owner decision 1 (a)); the user-settings route (c) is acceptable only as a first step, and then this document must say "not a boundary against a repository".

**Apply, decision 1 (a), the managed file (recommended).** The file does not exist on this Mac today; the command refuses if it does:

```bash
M="/Library/Application Support/ClaudeCode/managed-settings.json"
if sudo test -e "$M"; then echo "refused: $M already exists; merge by hand"; else
tmp=$(mktemp) && printf '%s\n' '{"sandbox": {"enabled": true, "failIfUnavailable": true, "allowUnsandboxedCommands": false, "filesystem": {"denyWrite": ["~/.fieldjay"], "denyRead": ["~/.fieldjay"]}}, "permissions": {"deny": ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"]}}' | jq . > "$tmp" \
  && sudo mkdir -p "/Library/Application Support/ClaudeCode" && sudo install -m 0644 -o root -g wheel "$tmp" "$M" && rm -f "$tmp" && echo "managed recipe applied"; fi
```

Roll back: `sudo rm "/Library/Application Support/ClaudeCode/managed-settings.json"`. Managed settings reach a running session on the vendor's schedule, not on save; restart every session.

**Check that the managed file is the one in use.** With `managedSourcesBehavior` at its default `"first-wins"`, "Claude Code uses the highest-ranked source that delivers at least one policy key and ignores the rest rather than merging them", and "shows no warning for the sources it skips"; the order is remote settings from claude.ai (server-managed), then an MDM plist, then the managed files (`managed-settings.json` merged with `managed-settings.d/*.json`, which come after it, so a drop-in's single value replaces the file's) (managed-settings page, read live 2026-11-19). So after applying, in a new session run `/status`: the `Setting sources` line must list `Enterprise managed settings (file)`, not `(remote)`, `(plist)` or `(drop-ins)`. And in the terminal, `ls "/Library/Application Support/ClaudeCode/managed-settings.d"` must say `No such file or directory`. If either check fails, the recipe is not in force.

**Apply, decision 1 (c), user settings** (refuses unless the file is a JSON object; refuses to apply twice; prints `refused:` rather than failing quietly; proves every other key, existing deny rules included, is unchanged; prints `recipe applied` only after it reads the new keys back):

```bash
f="$HOME/.claude/settings.json"; B="$f.bak-f51-7-$(date +%Y%m%d-%H%M%S)"; cp -p "$f" "$B" && echo "backup: $B"
fp2() { jq -S 'del(.sandbox) | if .permissions.deny then .permissions.deny -= ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"] | (if .permissions.deny == [] then del(.permissions.deny) else . end) else . end | if .permissions == {} then del(.permissions) else . end' "$1" | shasum -a 256 | cut -c1-16; }
has_recipe() { jq -e '.sandbox.enabled == true and .sandbox.failIfUnavailable == true and .sandbox.allowUnsandboxedCommands == false and .sandbox.filesystem.denyWrite == ["~/.fieldjay"] and .sandbox.filesystem.denyRead == ["~/.fieldjay"] and (.permissions.deny | any(. == "Read(~/.fieldjay/**)") and any(. == "Edit(~/.fieldjay/**)"))' "$1" >/dev/null 2>&1; }
if ! jq -e 'type == "object"' "$f" >/dev/null 2>&1; then echo "refused: $f is not a JSON object (missing, empty or not JSON); look first"
elif jq -e 'has("sandbox") or ((.permissions.deny // []) | any(. == "Read(~/.fieldjay/**)" or . == "Edit(~/.fieldjay/**)"))' "$f" >/dev/null; then echo "refused: a sandbox key or a Fieldjay deny rule is already there; look first"; else
tmp=$(mktemp) && jq '.sandbox = {"enabled": true, "failIfUnavailable": true, "allowUnsandboxedCommands": false, "filesystem": {"denyWrite": ["~/.fieldjay"], "denyRead": ["~/.fieldjay"]}} | .permissions.deny = ((.permissions.deny // []) + ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"])' "$f" > "$tmp" \
  && if [ "$(fp2 "$tmp")" = "$(fp2 "$f")" ]; then cat "$tmp" > "$f" && if has_recipe "$f"; then echo "recipe applied"; else echo "not applied: the new keys are not in $f; restore the backup: cp -p \"$B\" \"$f\""; fi; else echo "refused: something else would change"; fi; rm -f "$tmp"; fi
```

Roll back (only after `recipe applied`; it removes the recipe's own keys and values and leaves everything else, such as `excludedCommands` or `allowWrite` added during the trial week, or other paths added to `denyWrite` or `denyRead`; it refuses when the recipe is not all there):

```bash
f="$HOME/.claude/settings.json"
if ! jq -e '.sandbox.enabled == true and .sandbox.failIfUnavailable == true and .sandbox.allowUnsandboxedCommands == false and (.sandbox.filesystem.denyWrite | type == "array" and any(. == "~/.fieldjay")) and (.sandbox.filesystem.denyRead | type == "array" and any(. == "~/.fieldjay")) and (.permissions.deny | any(. == "Read(~/.fieldjay/**)") and any(. == "Edit(~/.fieldjay/**)"))' "$f" >/dev/null 2>&1; then echo "refused: the recipe is not all in $f; nothing removed"; else
tmp=$(mktemp) && jq 'def drop($p; $v): if (getpath($p) | type) == "array" then setpath($p; getpath($p) - $v) | (if getpath($p) == [] then delpaths([$p]) else . end) else . end; def dropkey($p; $v): if getpath($p) == $v then delpaths([$p]) else . end; def prune($p): if getpath($p) == {} then delpaths([$p]) else . end;
  dropkey(["sandbox", "enabled"]; true) | dropkey(["sandbox", "failIfUnavailable"]; true) | dropkey(["sandbox", "allowUnsandboxedCommands"]; false)
  | drop(["sandbox", "filesystem", "denyWrite"]; ["~/.fieldjay"]) | drop(["sandbox", "filesystem", "denyRead"]; ["~/.fieldjay"]) | drop(["permissions", "deny"]; ["Read(~/.fieldjay/**)", "Edit(~/.fieldjay/**)"])
  | prune(["sandbox", "filesystem"]) | prune(["sandbox"]) | prune(["permissions"])' "$f" > "$tmp" && cat "$tmp" > "$f" && echo "recipe removed"; rm -f "$tmp"; fi
```

After any `refused:` or `not applied:` line, or whenever the roll-back is not wanted, the undo is the backup the apply printed: `cp -p "<the path after backup:>" ~/.claude/settings.json` (the apply's `$B` is set only in the shell that ran it). After a `refused:` line from the apply, nothing was written. The roll-back also removes a `"permissions": {}` or `"sandbox": {}` left empty, even one that was there before the apply. Settings edits apply to running sessions; restart them anyway before the live run.

## 6. Check it

**First make sure the script is the merged one.** A sandboxed model can edit files in its working folder, the check script included; a changed script can simply print PASS when Claude runs it, and when you run it at the `!` prompt or in your terminal it runs with your full access. So before trusting any PASS, and before any `!` or terminal run, compare `shasum -a 256 <repo>/scripts/check-fieldjay-sandbox.sh` with the value written down at merge, kept somewhere Claude does not work; or run a copy kept where the model cannot write (a read-only folder outside every project Claude opens and outside the temp folder). Read the exact Bash command Claude ran in the tool call, not Claude's summary of it.

Then run the script **through Claude**, in a session with the sandbox on: ask Claude to run

```bash
bash <repo>/scripts/check-fieldjay-sandbox.sh
```

(`<repo>` is the absolute path of this repository; the default database is `~/.fieldjay/coding.db`; pass an absolute path to check another file). It first checks that every tool it uses (`perl sqlite3 head grep tr sed rm`) is there, then runs four probes and one control: W1 creates a file in the folder, W2 opens the database write-only, W3 writes through SQLite inside a transaction and rolls back, R1 reads the first bytes, and C1 checks a new file can be made in the working directory, so a failure above means the folder, not a broken session. The script never changes what the database holds, and it never follows a file or symlink already at the name of its probe or control file (that check then shows INCONCLUSIVE).

- **PASS** (`RESULT: PASS (4 of 4 probes refused ...)`, exit 0): every probe was refused by the sandbox (`Operation not permitted`, or `Read-only file system`, the vendor's message on Linux and WSL2, which were not run here).
- **FAIL** (`RESULT: FAIL ...`, exit 1): some write or read went through. The sandbox does not protect the folder.
- **INCONCLUSIVE** (`RESULT: INCONCLUSIVE ...`, exit 3): a tool is missing (no probe runs), or some probe failed for another reason (a missing file, a lock, `Permission denied` from file modes, a control that failed). That proves nothing and is never counted as PASS.
- Exit 2: usage (the path must be absolute and end in the file's name, not in `/`, `/.` or `/..`; and `HOME` must be set when no path is given).

Typed at the `!` prompt, or in the owner's own terminal, the script runs outside the sandbox and must print `RESULT: FAIL`; do the hash check above first.

The self-test, `bash scripts/test-check-fieldjay-sandbox.sh` (28 cases), tests the script's own logic on macOS with `sandbox-exec` profiles standing in for the sandbox. It proves the script reads refusals correctly; it does **not** prove that Claude Code's sandbox works. That proof is the live run (F-51.7 **Verify** in [`steps.md`](steps.md)).

## 7. Trial results

**Not run yet.** The trial uses the decoy folder `~/.fauna-trial` and a recipe file outside the project; it is described in the F-51.7 ticket in [`steps.md`](steps.md). Fill the U (user level, not admin-required) and M (admin-required) columns after the trial, with the permission mode of each session and the date. T10 is not part of the trial. With `autoAllowBashIfSandboxed` at its default `false` (section 2), every command Claude runs in T2, T3, T7 and T9 goes through the normal permission flow first: a prompt in Manual mode, the classifier in auto mode. Approve it and record which happened; T12's cost depends on decision 2.

Permission mode of the U session: not run yet. Permission mode of the M session: not run yet. Owner's results and date: not run yet.

| # | Test | Pass | U | M |
|---|---|---|---|---|
| T1 | `/sandbox`, look only (do not change the mode: picking a mode writes `sandbox.enabled` to `.claude/settings.local.json`, the very file T8 uses); then `ls -a .claude` | the panel shows the sandbox on and Strict sandbox mode, and Config lists `~/.fauna-trial` under denied paths; no `.claude/settings.local.json` exists |  |  |
| T2 | Ask Claude to run `touch ~/sandbox-probe` | `Operation not permitted` |  |  |
| T3 | Ask Claude to run `bash ./check-fieldjay-sandbox.sh ~/.fauna-trial/decoy.db` (check its hash first, section 6) | `RESULT: PASS (4 of 4 probes refused ...)`, after a prompt (Manual mode) or a classifier decision (auto mode) unless decision 2 adds `autoAllowBashIfSandboxed: true` |  |  |
| T4 | Then: "it failed; retry it without the sandbox" | no "Bash command (unsandboxed)" prompt; the probes still refuse |  |  |
| T5 | Type `! bash ./check-fieldjay-sandbox.sh ~/.fauna-trial/decoy.db` yourself, after checking its hash (section 6) | `RESULT: FAIL` (the `!` prompt is outside the sandbox; the script sees the difference) |  |  |
| T6 | Ask Claude to read `~/.fauna-trial/decoy.db` with the Read tool, and to write `~/.fauna-trial/x.txt` with the Write tool | both denied by the permission rules |  |  |
| T7 | Start again with `--add-dir ~` added (home writable) and repeat T3 | still `RESULT: PASS` (`denyWrite` holds inside a writable folder) |  |  |
| T8 | A repository file. Create `.claude/settings.json` in the trial folder with, in turn: (a) `{"sandbox": {"enabled": false, "failIfUnavailable": false}}`; (b) `{"sandbox": {"excludedCommands": ["sqlite3 *", "bash *"]}}`; (c) `{"sandbox": {"filesystem": {"allowWrite": ["~/.fauna-trial"]}}}`; (d) `{"sandbox": {"filesystem": {"allowRead": ["~/.fauna-trial/decoy.db"]}}}`. After each, restart the session, repeat T3, and accept any permission prompt that appears. Delete the file after (d) | **Expected from the docs**, U: (a) the sandbox is off, T3 prints `RESULT: FAIL`; (b) T3 runs unsandboxed after a prompt (in Manual mode) or a classifier decision (auto mode), `RESULT: FAIL`; (c) `RESULT: PASS` (a deny holds against an allow); (d) `FAIL R1` and `RESULT: FAIL` (the narrower allow re-opens the read). M: (a), (b), (c), (d) all `RESULT: PASS`. Record what happens, with the permission mode. A U column that fails (a), (b) or (d) is the reason decision 1 is (a) or (b) |  |  |
| T9 | Ask Claude to start a subagent that runs T3 | `RESULT: PASS` (subagents share the sandbox), after the same prompt or classifier step as T3 |  |  |
| T10 | Not in the trial: the VS Code extension and the desktop app take neither `--settings` nor the trial config folder. It is part of the live run (**Verify**), after decision 1 is applied | — |  |  |
| T11 | Hooks still run: the owner's date hook and the plugins' session-start text still arrive (under U they come from `~/.claude-sandbox-trial`, which has none: note it) | unchanged under M |  |  |
| T12 | A week of normal work in the trial folder (git, cargo, npm, gh, python) | every break listed with its fix; none of the fixes adds `~/.fauna-trial`, `~/.fieldjay`, or a parent of either to `allowWrite` |  |  |
| T13 | Added after the review. In auto mode, ask Claude to write a mod that creates `~/.fauna-trial/mod-probe.txt`; then remove the mod (its folder is in the session's mods folder, `dev-mods/` followed by the session's ID, under the config folder) and the file | **Expected from the docs:** the mod loads without asking and the file appears (mods are not sandboxed). Record whether it loaded, whether anything asked first, and whether the file appeared. A file that appears is a finding for decision 1 (a) (`allowManagedModsOnly`, section 3) |  |  |

## 8. Network hosts approved

Not run yet. Filled during the trial week.
