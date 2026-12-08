# The coding-agent session-start hook: install, check, roll back (F-51.5)

Status: **partly verified (2026-12-08).** The hook was installed on the owner's machine on 2026-12-08 by a Claude Code subagent running the ticket's own scripts, with the owner's explicit go; every Terminal row (A, B1 to B4) passed live on Claude Code 2.1.339. The VS Code and Desktop Code tab columns are **pending the owner**; row C (a real due reminder arrives) is **pending F-51.9**. The F-51.5 ticket in [`docs/steps.md`](steps.md) says its row is not done until rows A and B1 to B4 pass in every client, so the ticket is not fully done.

In n8n terms: a new trigger node, "session starts", whose output is pasted into the model's context. The program behind it is `fieldjay-coding due` (F-51.4). If that node fails, the workflow carries on and you see a notice.

## 1. What was installed

One `SessionStart` entry in the owner's `~/.claude/settings.json` (user level, not a project file and not a plugin). `<HOME>` stands for the owner's home folder:

```json
{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "startup|resume|clear|compact",
        "hooks": [
          {
            "type": "command",
            "command": "<HOME>/.fieldjay/bin/fieldjay-coding",
            "args": ["due"],
            "timeout": 5,
            "statusMessage": "Fieldjay: due reminders"
          }
        ]
      }
    ]
  }
}
```

Why it looks like this (from the F-51.5 ticket in [`docs/steps.md`](steps.md)):

- **Matcher `startup|resume|clear|compact`, not `fork`.** A fork copies the parent's transcript, which already holds the list. `compact` summarises the earlier list away, so it is printed again. `resume` may come days later, when new items are due.
- **Exec form** (`command` plus `args`, no shell). `command` must be an absolute path: `~` is not expanded in this form.
- **`timeout: 5`.** A stuck lock costs at most 5 seconds before the session goes on.
- **Plain text on stdout, no JSON and no `systemMessage`.** A failure shows as a notice instead.
- **The program lives in `~/.fieldjay/bin`**, installed with `cargo install --path engine --bin fieldjay-coding --locked --root ~/.fieldjay`. It reads `$HOME/.fieldjay/coding.db` and prints the `claude-code` audience's due page, or nothing when nothing is due. On any error it prints one stderr line and exits 2.

The settings change is the owner's own and is not in the pull request that holds this document. Nothing here edits `~/.claude/settings.json`.

## 2. Install, roll back, back up

Run these in your own terminal, not through Claude and not at the `!` prompt. The scripts are in `docs/runbooks/f51-5/owner/`; the step-by-step order, with what each command should print, is in [`docs/runbooks/f51-5/RUNBOOK.md`](runbooks/f51-5/RUNBOOK.md). Set a shortcut once per terminal:

```bash
O="$(git -C ~/Projects/fauna-memory rev-parse --show-toplevel)/docs/runbooks/f51-5/owner"
```

| Script | What it does | Prints on success |
|---|---|---|
| `docs/runbooks/f51-5/owner/a1-canary-install.sh` | Stage A: adds a one-line hook that prints a random nonce, so each client can show whether hook text reaches the model before any program exists | `canary installed` (again: `canary already installed`) |
| `docs/runbooks/f51-5/owner/a2-canary-remove.sh` | Removes the canary hook | `canary removed`, then `no canary left` |
| `docs/runbooks/f51-5/owner/b1-hook-install.sh` | Stage B: adds the real hook from section 1; refuses to install twice | `hook installed` (again: `already installed`) |
| `docs/runbooks/f51-5/owner/rollback-f515.sh` | Removes only the `fieldjay-coding` SessionStart entry and keeps every other edit | `hook removed` |

Install the program first (once): `cargo install --path engine --bin fieldjay-coding --locked --root ~/.fieldjay`, then `shasum -a 256 ~/.fieldjay/bin/fieldjay-coding`.

**Backups.** Every script takes its own dated backup before it changes anything: `~/.claude/settings.json.bak-f51-5-<date-time>`, to the second. Each script then writes the new file to a temporary file and replaces the settings file only when a fingerprint of everything except `hooks.SessionStart` is unchanged. If anything else would change, it prints `refused: something other than hooks.SessionStart would change` and changes nothing. A refusal means stop and look; it does not mean retry.

**Rollback.** `bash "$O/rollback-f515.sh"`, then `jq '.hooks | has("SessionStart")' ~/.claude/settings.json` should print `false` when no other SessionStart entry is left. Last resort only, and only while no other ticket's hooks are installed: `cp -p ~/.claude/settings.json.bak-f51-5-<the first date-time> ~/.claude/settings.json`. That restore also drops every change made since. With the F-51.8c recorder hooks installed, never restore a whole backup; remove each hook with its own script.

Never print or paste the `env` or `mcpServers` block of the settings file anywhere. The fingerprint check exists so nobody has to `cat` or `diff` the file.

## 3. Versions and date

| Item | Value |
|---|---|
| Date of the checks | 2026-12-08 |
| Claude Code (terminal) | 2.1.339 |
| Program | `fieldjay-coding`, sha256 starts `4682bca0bab2d888` (matches the runbook), built from `main` at `c1203a0`; the engine code is identical to `f98ecc9`, the commit the runbook names |
| Canary nonce (Stage A) | `f4797644` |
| Model used for the checks | `haiku` (`claude --model haiku`) |
| VS Code extension, Claude desktop app | not checked: pending the owner |

## 4. Results

Terminal column: filled from the two rounds in sections 4.1 and 4.2. VS Code and Desktop Code tab columns: **pending owner** (nobody has run them, so they are neither PASS nor FAIL). Row C needs a real reminder and is recorded inside F-51.9.

| Check | Terminal | VS Code | Desktop Code tab |
|---|---|---|---|
| A startup / clear / compact / resume (nonce quoted, right source) | PASS | pending owner | pending owner |
| A fork prints no new line | PASS | n/a | n/a |
| A `-p` cross-check | PASS | n/a | n/a |
| A `@` file in the opening prompt | PASS | pending owner | pending owner |
| B1 nothing due, no notice | PASS | pending owner | pending owner |
| B2 program error: notice shown, Claude saw nothing | PASS | pending owner | pending owner |
| B3 program missing: notice, session goes on | PASS | pending owner | pending owner |
| B4 added start time under 1 s | PASS | n/a | n/a |
| C due item arrives as id, cue, "agent-made, not adopted" | pending F-51.9 | pending F-51.9 | pending F-51.9 |

### 4.1 Round 1: headless, `claude -p --model haiku`

| Row | Result |
|---|---|
| A `-p` cross-check | PASS: the context held `SessionStart:startup hook success: FAUNA canary f4797644 source=startup` |
| B1 nothing due | PASS: answer NONE, no error |
| B2 program error | PASS: the session answered, Q2 gave NONE (`-p` shows no notice) |
| B3 program missing | PASS: the session answered, Q2 gave NONE (`-p` shows no notice) |
| B4 added start time | PASS: fastest run with the hook 7.413 s, fastest without 7.672 s (difference -0.259 s, pass is under 1 s); `-p` runs vary between 7 and 12 s, so one run each is only noise; the program alone takes 11 to 23 ms |

### 4.2 Round 2: interactive `claude --model haiku` in a real terminal

The session was driven with `expect`. The model's replies were read from the session transcript, because the full-screen redraws garble the screen log. They are the model's own quoted answers, not hook records. In the lines below the home folder is written `~`.

| Row | Result |
|---|---|
| A startup | PASS: `SessionStart:startup hook success: FAUNA canary f4797644 source=startup` |
| A clear | PASS: `... source=clear` |
| A compact | PASS: `... source=compact` |
| A resume | PASS: `... source=resume` |
| A fork prints no new line | PASS: no `source=fork` and no new SessionStart record |
| A `@` file in the opening prompt | PASS: `source=startup` was quoted; vendor bug #101975 did not reproduce |
| B1 nothing due, no notice | PASS: NONE, no notice |
| B2 program error | PASS: notice `SessionStart:startup hook failed` / `[~/.fieldjay/bin/fieldjay-coding due]: fieldjay-coding due: no reminders shown: ~/.fieldjay: Permission denied (os error 13)`; Q2 gave NONE; the transcript records `hook_non_blocking_error`, exit 2 |
| B3 program missing | PASS: notice `SessionStart:startup hook failed` / `Error occurred while executing hook command: ENOENT: no such file or directory, posix_spawn '~/.fieldjay/bin/fieldjay-coding'`; the session went on |
| B4 added start time | PASS (from round 1) |
| C due item arrives | pending F-51.9 |

## 5. Findings

1. **Claude Code 2.1.339 puts a prefix in front of hook output.** The model's context holds `SessionStart:<source> hook success: ` before the hook's own text. A question that asks for lines that "start with" `FAUNA canary` or `Fieldjay: ` therefore answers NONE even when the hook worked, a false FAIL. The runbook's two questions now ask for lines that contain the text, "other than this question" (found 2026-12-08).
2. **The trust dialog defaults to "No, exit"** in a new folder. Press Down, then Enter, to accept. Hooks do not run until the folder is trusted. The runbook now says so.
3. **First run is slow, later runs are fast.** The program's first run took 1.15 s, because it creates the database. Later runs took 11 to 23 ms. The hook's timeout is 5 s, so the first run fits with room to spare.
4. **B2's notice names the folder, not the file.** The message says `~/.fieldjay: Permission denied`, although only `coding.db` was set to mode 000. The wording is harmless. It is logged here and not fixed.
5. **The `statusMessage` "Fieldjay: due reminders" was never seen on screen.** The program finishes too fast for the line to show.
6. **A child `claude` reads `ANTHROPIC_API_KEY` from the settings `env` block, and it wins over the claude.ai login.** With an invalid key, every `claude -p` fails with `Invalid API key`. A per-run `--settings '{"env":{"ANTHROPIC_API_KEY":""}}'` falls back to the login. Interactive `claude` asks once whether to use a custom key from the environment, and it remembers the answer. This is a property of the owner's settings, not of the hook, and the key itself appears nowhere in this document.

## 6. Open items

- **VS Code and Desktop Code tab columns: pending owner.** Every row is `pending owner` in both columns until the owner runs the runbook's VS Code and desktop steps ([`docs/runbooks/f51-5/RUNBOOK.md`](runbooks/f51-5/RUNBOOK.md), Stage A and Stage B). The ticket's own Status says the F-51.5 row is not done until rows A and B1 to B4 pass, and only the Terminal column has them.
- **Row C: pending F-51.9.** A due item arriving as id, cue and `agent-made, not adopted` needs a real reminder, which F-51.9 creates. It does not hold F-51.5 open.
- **The canary is still installed.** The owner removes it when done with `bash "$O/a2-canary-remove.sh"`, which should print `canary removed` and `no canary left`. Keep it until the VS Code and desktop checks have run, because they use it.
- **The real hook stays installed.** To take it out, use `bash "$O/rollback-f515.sh"` (section 2).
- **Vendor bugs to watch, not FAUNA defects.** The `@` file case (#101975) did not reproduce in the terminal. The ticket's other flags (VS Code delivery of plain SessionStart text, #88086) wait for the VS Code run.
