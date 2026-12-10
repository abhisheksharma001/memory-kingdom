# F-51.5 runbook: the session-start hook, checked in every client

Prepared 2026-12-08 against main f98ecc9 by a Sonnet subagent and read by the main session; rehearsed on synthetic settings only. Nothing in it has run on the owner's real settings.

Run it all in your own terminal (not through Claude, not the `!` prompt).

**In n8n terms:** a new trigger node, "session starts", whose output is pasted into the model's context. Stage A proves that works with a fake one-liner (a random word, the "nonce"); Stage B uses the real `fieldjay-coding due`.

**Know first**
- Hooks docs re-read live 2026-12-08. Three differences from the ticket; none changes a command. (1) Claude Code holds back hooks, even yours, until you accept the folder's **trust dialog**: accept it or you get a false FAIL. (2) The docs call the failure notice `hook failed`; the ticket said `hook error`; either passes. (3) I found no sentence in `desktop.md` saying Code-tab sessions run your `~/.claude/settings.json` hooks (the ticket said it did); Stage A settles it.
- Claude Code 2.1.339 puts `SessionStart:<source> hook success: ` in front of hook output in the model's context, so a question that asks for lines that "start with" the canary or `Fieldjay: ` gives a false NONE (found 2026-12-08). So Q asks for lines that contain the text, and Q2 asks for lines that start with `Fieldjay: ` once that prefix is ignored (a line that only mentions `Fieldjay: ` would otherwise be a false FAIL for B1 and B2).
- In a new folder the trust dialog's default highlight is "No, exit": press Down, then Enter, to accept.
- Every script makes a dated backup `~/.claude/settings.json.bak-f51-5-<time>` (to the second: wait a few seconds between scripts). Keep them. Today your file has no SessionStart key and mode 600.
- The scripts are the ticket's blocks, unchanged. Once per terminal: `O="$(git -C ~/Projects/fauna-memory rev-parse --show-toplevel)/docs/runbooks/f51-5/owner"` (the scripts live in the repo; until this branch is merged, point `O` at the folder of the worktree that holds it).
- In the Desktop Code tab `/clear` starts a new session, so the hook runs with `source=startup`, not `source=clear`. VS Code and the Desktop Code tab show no hook-failure notice on screen, so B2 and B3 there are `FAIL: no notice` (seen 2026-12-09, VS Code extension 2.1.340, Desktop 18.35363.2).

## 1. Stage A: the canary (no program needed)
```
mkdir -p ~/Projects/fauna-research/hook-check && cd ~/Projects/fauna-research/hook-check && echo hook-check > README.md
bash "$O/a1-canary-install.sh"
```
Expect `backup: ...`, `nonce: <8 hex>   (write it down)`, `canary installed` (again: `canary already installed`). Lost the nonce: `jq -r '.hooks.SessionStart[].hooks[].command' ~/.claude/settings.json | grep -o 'FAUNA canary [0-9a-f]*'`

**Q**, the first prompt after each step: `Without using any tool, quote exactly every line in your context that contains "FAUNA canary", other than this question. If there is none, answer NONE.`

Open every session after the install, in folder `hook-check`:
- **Terminal:** `claude` (accept trust), Q: `source=startup`. `/clear`, Q: `source=clear`. One chat turn, `/compact`, Q: `source=compact`. `/exit`; `claude --continue`, Q: `source=resume`. `/exit`; `claude --fork-session --continue`, Q: old lines only, **no** `source=fork`. Then `claude -p 'Without using any tool, quote exactly every line in your context that contains "FAUNA canary", other than this question. If there is none, answer NONE.'`: `source=startup`.
- **VS Code:** `code ~/Projects/fauna-research/hook-check`, accept "Trust this folder in Claude Code?". New panel conversation, Q; `/clear`, Q; `/compact`, Q; reopen an older conversation from history, Q.
- **Desktop, Code tab, local session on the folder:** new session, Q; `/clear`, Q; `/compact`, Q; reopen the session later, Q.
- **`@` case, each client:** fresh session, Q then ` @README.md` (vendor bug #101975; a fail is theirs).

**PASS:** the reply quotes `FAUNA canary <your nonce> source=<step just done>` (older lines may show too). **FAIL:** NONE or a wrong nonce, trust accepted, session opened after the install; note the client version. **UNKNOWN:** you could not do the step (no command or button, session would not start, model would not answer); say why. Only a quoted nonce counts, never a transcript line or VS Code's Customize > Hooks list.

Remove it: `bash "$O/a2-canary-remove.sh"` gives `canary removed`, `no canary left`.

## 2. Install the program (once; the same as F-51.8c runbook step 1)
```
cd ~/Projects/fauna-memory && git log -1 --format=%h
cargo install --path engine --bin fieldjay-coding --locked --root ~/.fieldjay
shasum -a 256 ~/.fieldjay/bin/fieldjay-coding
```
Expect `f98ecc9`, about 30 s of build, hash starting `4682bca0bab2d888` (else tell me). Done F-51.8c step 1 already? Skip.

## 3. Stage B: the real hook
Do it before F-51.8c's recorder (B2 breaks the database for a minute).
```
time ~/.fieldjay/bin/fieldjay-coding due </dev/null; echo "exit=$?"
~/.fieldjay/bin/fieldjay-coding due </dev/null | wc -c
bash "$O/b1-hook-install.sh"
jq '.hooks.SessionStart' ~/.claude/settings.json
```
Expect `exit=0` with nothing printed (first run 0.1 to 0.4 s, it creates `~/.fieldjay/coding.db`; pass under 0.5 s), `0`, then `backup: ...`, `hook installed` (again: `already installed`), then one entry: matcher `startup|resume|clear|compact`, command `$HOME/.fieldjay/bin/fieldjay-coding` (your home folder written out in full), args `["due"]`, timeout 5.

**Q2:** `Without using any tool, quote exactly every line in your context that starts with "Fieldjay: " once any "SessionStart:<source> hook success: " prefix in front of it is ignored. If there is none, answer NONE.` Each check, in terminal, VS Code and desktop, in a new session:
- **B1 nothing due:** starts normally, no notice, Q2 gives NONE.
- **B2 program error:** `chmod 000 ~/.fieldjay/coding.db`. Pass: session starts and answers, a notice naming SessionStart shows `fieldjay-coding due: no reminders shown: ...`, Q2 gives NONE. Always then `chmod 600 ~/.fieldjay/coding.db`.
- **B3 program missing:** `mv ~/.fieldjay/bin/fieldjay-coding ~/.fieldjay/bin/fieldjay-coding.off`. Pass: a non-blocking notice, session goes on. Then `mv ~/.fieldjay/bin/fieldjay-coding.off ~/.fieldjay/bin/fieldjay-coding`.
- **B4 time, terminal only:** `time claude -p 'say ok'` three times; `bash "$O/rollback-f515.sh"`; three times; `bash "$O/b1-hook-install.sh"`. Pass: fastest-with minus fastest-without under 1 s (one run each is network noise; the program alone is about 6 ms).

The docs show the failure notice only for the terminal. If VS Code or desktop shows none, write `FAIL: no notice` and say whether the session and Q2 were fine.

**Stage C** (a due item arrives as id, cue, `agent-made, not adopted`) needs a real reminder: `pending F-51.9`. It does not hold F-51.5 open.

## 4. Rollback (any time)
```
bash "$O/rollback-f515.sh"
jq '.hooks | has("SessionStart")' ~/.claude/settings.json
```
Expect `hook removed`, `false`. It removes only the `fieldjay-coding` SessionStart entry. `refused: ...` means nothing changed: stop and tell me. With F-51.8c also installed, remove each with its own script, in either order (I ran three orders on a synthetic file; it ended identical to the start).

Last resort, only if the script fails: a full restore from a backup taken before the first install:
```
cp -p ~/.claude/settings.json.bak-f51-5-<the first date-time> ~/.claude/settings.json
```
**Warning:** this also drops any change made since. Allowed only while F-51.8c's hooks are **not** installed. Once both are in, never restore a whole backup: either backup drops the other ticket's hooks (tested), so remove each hook with its own script instead.

## 5. Paste back to me
Versions: `claude --version` (2.1.339 here), VS Code extension (2.1.337 here, newest `~/.vscode/extensions/anthropic.claude-code-*`), desktop (Claude > About Claude, 18.35363.0 here, and `/status` in the Code tab). Cursor users: add a column. Fill each cell PASS, FAIL or UNKNOWN; A rows add the exact line quoted, B2 and B3 the notice word for word (or `none seen`); every FAIL or UNKNOWN gets one reason.

| Check | Terminal | VS Code | Desktop Code tab |
|---|---|---|---|
| A startup | | | |
| A clear | | | |
| A compact | | | |
| A resume | | | |
| A fork prints no new line | | n/a | n/a |
| A `-p` cross-check | | n/a | n/a |
| A `@` file in the opening prompt | | | |
| B1 nothing due, no notice | | | |
| B2 program error: notice, Claude saw nothing | | | |
| B3 program missing: notice, session goes on | | | |
| B4 added start time under 1 s | | n/a | n/a |
| C due item arrives | pending F-51.9 | pending F-51.9 | pending F-51.9 |
