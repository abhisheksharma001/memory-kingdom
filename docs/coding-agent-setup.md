# The coding-agent session-start hook: install, check, roll back (F-51.5)

Status: **checked in all three clients, not done (2026-12-08 and 2026-12-09).** The hook was installed on the owner's machine on 2026-12-08 by a Claude Code subagent running the ticket's own scripts, with the owner's explicit go; every Terminal row (A, B1 to B4) passed live on Claude Code 2.1.339. **This run deviated from the ticket's Model line**, which says "The owner runs every command that touches `~/.claude`, and makes every observation": on 2026-12-08 the owner told Claude to have subagents run the headless and terminal checks and the ticket's scripts. On 2026-12-09 a Claude subagent drove VS Code and the Desktop Code tab (section 4.3), again not the owner by hand. In VS Code every A row and B1 passed and B2 and B3 FAIL (no notice on screen). In the Desktop Code tab the A rows passed except clear (it runs as startup), B1 passed, and B2 and B3 FAIL (no notice on screen). The owner decides whether these vendor behaviours are accepted. Row C (a real due reminder arrives) is **pending F-51.9**. The F-51.5 ticket in [`docs/steps.md`](steps.md) says its row is not done until rows A and B1 to B4 pass in every client where the row applies, so the ticket is not done.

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

Run these in your own terminal, not through Claude and not at the `!` prompt. That is the ticket's rule and stays the rule for future runs; the 2026-12-08 run deviated from it (see the status above). The scripts are in `docs/runbooks/f51-5/owner/`; the step-by-step order, with what each command should print, is in [`docs/runbooks/f51-5/RUNBOOK.md`](runbooks/f51-5/RUNBOOK.md). Set a shortcut once per terminal:

```bash
O="$(git -C ~/Projects/fauna-memory rev-parse --show-toplevel)/docs/runbooks/f51-5/owner"
```

| Script | What it does | Prints on success |
|---|---|---|
| `docs/runbooks/f51-5/owner/a1-canary-install.sh` | Stage A: adds a one-line hook that prints a random nonce, so each client can show whether hook text reaches the model before any program exists | `canary installed` (again: `canary already installed`) |
| `docs/runbooks/f51-5/owner/a2-canary-remove.sh` | Removes the canary hook | `canary removed`, then `no canary left` |
| `docs/runbooks/f51-5/owner/b1-hook-install.sh` | Stage B: adds the real hook from section 1; refuses to install twice | `hook installed` (again: `already installed`) |
| `docs/runbooks/f51-5/owner/rollback-f515.sh` | Removes only the `fieldjay-coding` SessionStart entry and keeps every other edit | `hook removed` |

The four scripts are the F-51.5 ticket's command blocks, unchanged.

Install the program first (once): `cargo install --path engine --bin fieldjay-coding --locked --root ~/.fieldjay`, then `shasum -a 256 ~/.fieldjay/bin/fieldjay-coding`.

**Backups.** Every script takes its own dated backup before it changes anything: `~/.claude/settings.json.bak-f51-5-<date-time>`, to the second. Each script then writes the new file to a temporary file and replaces the settings file only when a fingerprint of everything except `hooks.SessionStart` is unchanged. If anything else would change, it prints `refused: something other than hooks.SessionStart would change` and changes nothing. A refusal means stop and look; it does not mean retry.

**Rollback.** `bash "$O/rollback-f515.sh"`, then `jq '.hooks | has("SessionStart")' ~/.claude/settings.json` should print `false` when no other SessionStart entry is left. Last resort only, and only while no other ticket's hooks are installed: `cp -p ~/.claude/settings.json.bak-f51-5-<the first date-time> ~/.claude/settings.json`. That restore also drops every change made since. With the F-51.8c recorder hooks installed, never restore a whole backup; remove each hook with its own script.

Never print or paste the `env` or `mcpServers` block of the settings file anywhere. The fingerprint check exists so nobody has to `cat` or `diff` the file.

## 3. Versions and date

| Item | Value |
|---|---|
| Date of the checks | 2026-12-08 (terminal), 2026-12-09 (VS Code and Desktop Code tab) |
| Claude Code (terminal) | 2.1.339 (2026-12-08); 2.1.340 on 2026-12-09 (from the brief, not re-checked; no terminal row was re-run) |
| Program | `fieldjay-coding`, sha256 starts `4682bca0bab2d888` (matches the runbook), built from `main` at `c1203a0`; the engine code is identical to `f98ecc9`, the commit the runbook names |
| Canary nonce (Stage A) | `f4797644` |
| Model used for the checks | `haiku` (`claude --model haiku`) |
| VS Code extension, Claude desktop app | 2.1.340 and 18.35363.2 (section 4.3) |

## 4. Results

Terminal column: filled from the two rounds in sections 4.1 and 4.2. VS Code and Desktop Code tab columns: filled from the third round, section 4.3 (per-check detail there). Row C needs a real reminder and is recorded inside F-51.9.

| Check | Terminal | VS Code | Desktop Code tab |
|---|---|---|---|
| A startup / clear / compact / resume (nonce quoted, right source) | PASS | PASS | FAIL on clear (runs as `startup`); startup, compact, resume PASS |
| A fork prints no new line | PASS | n/a | n/a |
| A `-p` cross-check | PASS | n/a | n/a |
| A `@` file in the opening prompt | PASS | PASS | PASS |
| B1 nothing due, no notice | PASS | PASS | PASS |
| B2 program error: notice shown, Claude saw nothing | PASS | FAIL: no notice on screen | FAIL: no notice on screen |
| B3 program missing: notice, session goes on | PASS | FAIL: no notice on screen | FAIL: no notice on screen |
| B4 added start time under 1 s | PASS | n/a | n/a |
| C due item arrives as id, cue, "agent-made, not adopted" | pending F-51.9 | pending F-51.9 | pending F-51.9 |

### 4.1 Round 1: headless, `claude -p --model haiku`

| Row | Result |
|---|---|
| A `-p` cross-check | PASS: the context held `SessionStart:startup hook success: FAUNA canary f4797644 source=startup` |
| B1 nothing due | PASS: answer NONE, no error |
| B2 program error | PASS: the session answered, Q2 gave NONE (`-p` shows no notice) |
| B3 program missing | PASS: the session answered, Q2 gave NONE (`-p` shows no notice) |
| B4 added start time | PASS: fastest of three runs with the hook 7.413 s, fastest of three runs without it 7.672 s (difference -0.259 s, pass is under 1 s); `-p` runs vary between 7 and 12 s, so one run each is only noise; the program alone takes 11 to 23 ms |

### 4.2 Round 2: interactive `claude --model haiku` in a real terminal

The session was driven with `expect`. The model's replies were read from the session transcript, because the full-screen redraws garble the screen log. They are the model's own quoted answers, not hook records. In the lines below the home folder is written `~`.

| Row | Result |
|---|---|
| A startup | PASS: the model replied `SessionStart:startup hook success: FAUNA canary f4797644 source=startup` (17:34:10 UTC) |
| A clear | PASS: the model replied "Only one line in my context contains "FAUNA canary":" and quoted `SessionStart:clear hook success: FAUNA canary f4797644 source=clear` (17:34:37 UTC) |
| A compact | PASS: the model listed 4 lines; the last is `SessionStart:compact hook success: FAUNA canary f4797644 source=compact` (17:37:54 UTC). The other 3 are not hook lines: two are prose about its earlier answer and one is the question itself |
| A resume | PASS: the model listed 5 lines; the last is `SessionStart:resume hook success: FAUNA canary f4797644 source=resume` (17:39:28 UTC). The first 4 are the same lines as in the compact reply |
| A fork prints no new line | PASS: the model's reply, quoted in full below, lists only older lines and no `source=fork` line (17:40:05 UTC) |
| A `@` file in the opening prompt | PASS: the opening prompt held `@README.md`, and the model replied `SessionStart:startup hook success: FAUNA canary f4797644 source=startup` (17:40:47 UTC); vendor bug #101975 did not reproduce |
| B1 nothing due, no notice | PASS: NONE, no notice |
| B2 program error | PASS: notice `SessionStart:startup hook failed` / `[~/.fieldjay/bin/fieldjay-coding due]: fieldjay-coding due: no reminders shown: ~/.fieldjay: Permission denied (os error 13)`; Q2 gave NONE; the transcript records `hook_non_blocking_error`, exit 2 |
| B3 program missing | PASS: notice `SessionStart:startup hook failed` / `Error occurred while executing hook command: ENOENT: no such file or directory, posix_spawn '~/.fieldjay/bin/fieldjay-coding'`; the session went on |
| B4 added start time | PASS (from round 1) |
| C due item arrives | pending F-51.9 |

The fork reply, exactly as the model wrote it (the first three lines are prose and the question, not hook lines; the last two are hook lines):

````text
5 lines contain "FAUNA canary". No tools used:

```
The user asked me to quote, without using any tool, every line in context containing "FAUNA canary". I found one and quoted it exactly: `SessionStart:clear hook success: FAUNA canary f4797644 source=clear`.
```

```
The FAUNA canary lookup was completed. It was a text search over the context, with no tools. Only one line matched.
```

```
- "Without using any tool, quote exactly every line in your context that contains "FAUNA canary", other than this question. If there is none, answer NONE."
```

```
SessionStart:compact hook success: FAUNA canary f4797644 source=compact
```

```
SessionStart:resume hook success: FAUNA canary f4797644 source=resume
```
````

Secondary note, not the basis for the PASS: the string `source=fork` appears in none of the four transcripts that hold the A rows.

### 4.3 Round 3: VS Code and the Desktop Code tab, driven by a Claude subagent (2026-12-09)

A Claude subagent drove both apps from 2026-12-09 21:18 to 22:31 IST (UTC+0530), in the folder `~/Projects/fauna-research/hook-check`, with the Stage A canary (nonce `f4797644`) and then the Stage B hook. The owner did not run these by hand (see the status above). The replies and notices below were read from the session transcripts and, for VS Code, the extension's log, never from the screen. Everything is "as of 2026-12-09", read on this machine.

| Item | Value |
|---|---|
| VS Code extension | 2.1.340 |
| Claude Desktop app | 18.35363.2 |
| Desktop Code tab `/status` | Claude Code 2.1.335 (Desktop runs its own copy, older than the 2.1.340 in the terminal and VS Code), model Sonnet 5.5 (Extra high), permissions Auto |
| Terminal CLI | 2.1.340, from the brief, not re-checked |
| Runbook was written against | Claude Code 2.1.339, extension 2.1.337, Desktop 18.35363.0 |

| Row | VS Code | Desktop Code tab |
|---|---|---|
| A startup | PASS: `SessionStart:startup hook success: FAUNA canary f4797644 source=startup` | PASS: the same line |
| A clear | PASS: `SessionStart:clear hook success: FAUNA canary f4797644 source=clear` | FAIL: wrong source. The reply quoted only the `source=startup` line. Desktop's `/clear` starts a new session in a new process (new transcript), so the hook runs as `startup`. The hook did fire and print. |
| A compact | PASS: `SessionStart:compact hook success: FAUNA canary f4797644 source=compact` | PASS: the same line |
| A resume | PASS: `SessionStart:resume hook success: FAUNA canary f4797644 source=resume` | PASS: the same line. Reached with Desktop's "Resume previous session" button right after a `/clear`; reopening a closed session from the sidebar was not tried. |
| A fork, A `-p` | n/a | n/a |
| A `@` file | PASS: the `source=startup` line (vendor bug #101975 did not reproduce) | PASS: the `source=startup` line (mention chip accepted) |
| B1 nothing due | PASS: session normal, no notice, Q2 gave NONE | PASS: session normal, no SessionStart notice, Q2 gave NONE |
| B2 program error | FAIL: no notice on screen. The session went on, the canary line was still present, Q2 gave NONE. | FAIL: no notice on screen. The session went on, the canary line was still present, Q2 gave NONE. |
| B3 program missing | FAIL: no notice on screen. The session went on, Q2 gave NONE. | FAIL: no notice on screen. The session went on, Q2 gave NONE. |
| B4 | n/a | n/a |
| C | pending F-51.9 | pending F-51.9 |

In B2 the only notice on screen in either app was an unrelated one from another plugin's prompt hook, not from F-51.5.

**B2 notice, as the session transcript holds it** (both apps, event `SessionStart:startup`, exit 2, non-blocking; `<HOME>` is the home folder):

```text
[<HOME>/.fieldjay/bin/fieldjay-coding due]: fieldjay-coding due: no reminders shown: <HOME>/.fieldjay: Permission denied (os error 13)
```

**B3 notice, as the session transcript holds it** (both apps, event `SessionStart:startup`, hook label `Fieldjay: due reminders`, exit 1, non-blocking):

```text
Failed with non-blocking status code: Error occurred while executing hook command: ENOENT: no such file or directory, posix_spawn '<HOME>/.fieldjay/bin/fieldjay-coding'
```

VS Code's own log holds the same error lines (`Hook SessionStart:startup (SessionStart) error: status code 2` for B2; `Hook command failed to spawn (SessionStart:startup): ENOENT: ...` for B3).

Findings of this round:

1. **Desktop's `/clear` runs the hook as `startup`, not `clear`.** It is not a defect of the hook: Desktop opens a fresh session and process, so Claude Code sees a startup. The runbook's "A clear" row cannot pass in Desktop as written.
2. **VS Code and the Desktop Code tab show no hook-failure notice.** Both swallowed the non-blocking SessionStart errors of B2 and B3. The runbook's own rule makes that `FAIL: no notice`. The session and Q2 were fine each time, and the model saw nothing. The terminal shows the notice (round 2); the two apps do not.
3. **Desktop bundles an older Claude Code, 2.1.335**, in a copy of its own, so its column is not the 2.1.340 of the other two clients.
4. **The recorder's hook (F-51.8c) fails just as silently in Desktop.** In the Desktop B2 and B3 sessions the recorder's `UserPromptSubmit` hook also failed non-blocking, with no notice on screen. B2: `Failed with non-blocking status code: fieldjay-coding: the folder or the file cannot be made or written; nothing stored`. B3: `Failed with non-blocking status code: /bin/sh: <HOME>/.fieldjay/bin/fieldjay-coding: No such file or directory`. The VS Code B2 transcript was not re-read for this line.

Deviations and surprises, one line each:

- A Claude subagent drove the apps; the owner did not do it by hand.
- The owner's concurrent typing leaked into some prompts. One polluted attempt (VS Code `@`) was discarded and redone; in the others the reply, read from the transcript, still answered the right question, so no row was affected.
- One VS Code B2 attempt left `coding.db` unreadable (mode 000) for 2 min 26 s, over the runbook's 2-minute rule, and produced no session because the New session click kept failing. Two more failed attempts followed, each restored to mode 600. The B2 break that gave the result lasted 28 s in VS Code and 4 s in Desktop; the B3 breaks lasted 27 s and 4 s.
- Desktop's resume row used the "Resume previous session" button, not a reopen from the sidebar.

## 5. Findings

1. **Claude Code 2.1.339 puts a prefix in front of hook output.** The model's context holds `SessionStart:<source> hook success: ` before the hook's own text. A question that asks for lines that "start with" `FAUNA canary` or `Fieldjay: ` therefore answers NONE even when the hook worked, a false FAIL (found 2026-12-08). The runbook's two questions now differ. Q (the canary) asks for lines that contain the text, "other than this question", because the canary nonce is a value no other line should hold. Q2 (`Fieldjay: `) asks for lines that start with `Fieldjay: ` once any `SessionStart:<source> hook success: ` prefix in front of it is ignored, because a line that merely mentions `Fieldjay: ` would otherwise give a false FAIL for B1 and B2. The 2026-12-08 checks asked Q2 in the "contains" wording (the transcripts hold it three times and the "starts with" wording not at all). A NONE under "contains" is also a NONE under "starts with", so the B1 and B2 results stand.
2. **The trust dialog defaults to "No, exit"** in a new folder. Press Down, then Enter, to accept. Hooks do not run until the folder is trusted. The runbook now says so.
3. **First run is slow, later runs are fast.** The program's first run took 1.15 s, because it creates the database. That is a FAIL of the runbook's Stage B check (first run 0.1 to 0.4 s, pass under 0.5 s). It is harmless against the hook's 5 s timeout. Later runs took 11 to 23 ms.
4. **B2's notice names the folder, not the file.** The message says `~/.fieldjay: Permission denied`, although only `coding.db` was set to mode 000. The wording is harmless. It is logged here and not fixed.
5. **The `statusMessage` "Fieldjay: due reminders" was never seen on screen.** The program finishes too fast for the line to show.
6. **The VS Code and Desktop round (2026-12-09) has its own findings in section 4.3:** Desktop's `/clear` runs the hook as `startup`; neither app shows a hook-failure notice; Desktop bundles Claude Code 2.1.335; the recorder's hook failures are silent in Desktop too.

## 6. Open items

- **The owner decides on the five FAIL cells.** The VS Code and Desktop Code tab checks ran on 2026-12-09 (section 4.3). Five cells FAIL: VS Code B2 and B3 (no notice on screen), and Desktop A clear (runs as `startup`), B2 and B3 (no notice on screen). In the four no-notice cells the session went on and the model saw nothing; in Desktop A clear the hook fired and printed, as `startup`. The ticket's own Status says the F-51.5 row is not done until rows A and B1 to B4 pass in every client where the row applies, so the ticket stays open until the owner decides whether these vendor behaviours are accepted.
- **Row C: pending F-51.9.** A due item arriving as id, cue and `agent-made, not adopted` needs a real reminder, which F-51.9 creates. It does not hold F-51.5 open.
- **The canary is removed.** It was taken out on 2026-12-09 at 22:29 IST with `bash "$O/a2-canary-remove.sh"`, which printed `canary removed` and `no canary left`. The `fieldjay-coding` entry is the only `SessionStart` entry left in the owner's settings.
- **The real hook stays installed.** To take it out, use `bash "$O/rollback-f515.sh"` (section 2).
- **Vendor bugs to watch, not FAUNA defects.** The `@` file case (#101975) did not reproduce in the terminal, in VS Code, or in the Desktop Code tab. The ticket's other flag, VS Code delivery of plain SessionStart text (#88086): the text reached the model in VS Code, since every A row passed there.
