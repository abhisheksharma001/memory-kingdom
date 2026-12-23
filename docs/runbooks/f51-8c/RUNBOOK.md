# F-51.8c runbook: turn on the three recorder hooks

Prepared 2026-12-08 against main f98ecc9 by a Sonnet subagent and read by the main session; rehearsed on synthetic settings only. Nothing in it has run on the owner's real settings.

**What it does, in n8n terms:** three new nodes on the Claude Code flow. One fires on every prompt you type, one after every tool that succeeds, one after every tool that fails (added by F-B7, 2026-12-23). Each calls `fieldjay-coding event prompt|tool|tool-failure`, which stores redacted text in `~/.fieldjay/coding.db`. All end in `|| exit 1`, so they can never block a prompt (exit 2 would).

**Know first**
- The program is **not installed yet**: `~/.fieldjay` does not exist. F-51.5 (the session-start hook) is also not done. The ticket lists it as a dependency; the recorder does not need it to run. Your call whether to do F-51.5 first.
- Your hooks today: PreToolUse 3, Stop 1, UserPromptSubmit 2, SubagentStart 1, no PostToolUse (same as 2026-11-13). After install: UserPromptSubmit 3, PostToolUse 1, and one more PostToolUseFailure entry than you had.
- The prompt hook also fires for `/loop` and scheduled tasks, background subagents reporting back, and messages from other sessions (hooks page, read live today). So extra `coding.prompt` rows are normal outside the throwaway test.

## Upgrading an install that has only two hooks

If the recorder was installed before F-B7, do these in order, with no other change in between:

1. Step 1: rebuild and reinstall the program from a `main` that holds F-B7.
2. Step 2: the dry run.
3. `bash "$R/rollback.sh"` from the new folder. It removes the two old hooks (`removed 2 recorder hook(s)`).
4. Step 3: the new `install.sh` adds all three. The backup from the first install is kept.
5. Step 4: the live check.

## 1. Install and confirm the program

```
cd ~/Projects/fauna-memory && git log -1 --format=%h
cargo install --path engine --bin fieldjay-coding --locked --root ~/.fieldjay
shasum -a 256 ~/.fieldjay/bin/fieldjay-coding
~/.fieldjay/bin/fieldjay-coding due </dev/null; echo "exit=$?"
printf '' | ~/.fieldjay/bin/fieldjay-coding event prompt; echo "exit=$?"
```
The commit and hash below are from the first build, before F-B7; a later build has its own. You should see: `f98ecc9`; about 30 seconds of build; a hash starting `4682bca0bab2d888` (what I got for f98ecc9; a different start means a different commit or toolchain, so tell me); `exit=0` with nothing printed; then `fieldjay-coding: input: not a JSON object; nothing stored` and `exit=1`. Cargo also leaves `.crates.toml` and `.crates2.json` in `~/.fieldjay`; that is normal.

## 2. Dry run on fake files (must pass before step 3)

```
R="$(git -C ~/Projects/fauna-memory rev-parse --show-toplevel)/docs/runbooks/f51-8c/scripts"
W="$(mktemp -d)"
python3 "$R/check8c.py" "$W" "$HOME/.fieldjay/bin/fieldjay-coding" "$R/install.sh" "$R/rollback.sh"
```
Expect 17 lines starting `ok` and a last line `FAILED: none`. Anything else: stop, do not continue. (The three files are the ticket's scripts cut out unchanged, in the repo. Until this branch is merged, point `R` at the `docs/runbooks/f51-8c/scripts` folder of the worktree that holds it. The check builds its throwaway homes inside the fresh temporary folder `$W` only, so nothing is written into the repo.) Keep this terminal open; step 3 uses `$R`.

## 3. Back up and install on your real settings

```
stat -f %Lp ~/.claude/settings.json
bash "$R/install.sh"
```
First line prints `600` (note it). The script makes `~/.claude/settings.json.bak-f51-8c` itself, silently, and keeps the first backup forever. Expect `added: UserPromptSubmit event prompt; PostToolUse * event tool; PostToolUseFailure * event tool-failure; mode 600 kept`. Then:
```
ls -l ~/.claude/settings.json.bak-f51-8c
stat -f %Lp ~/.claude/settings.json
jq '.hooks | map_values(length)' ~/.claude/settings.json
```
Expect the backup listed, `600`, and counts UserPromptSubmit 3, PostToolUse 1, PostToolUseFailure one more than before, the rest as above. Running `bash "$R/install.sh"` again must say `already installed: UserPromptSubmit` and change nothing.

## 4. Live check (a real terminal, then inside Claude Code)

Open Terminal or iTerm (not the `!` prompt). The throwaway project keeps this test away from your real work:
```
cd "$(mktemp -d)" && git init -q && claude
```
Inside that session, one step at a time:
1. Type: `please note: deploy staging check <private>not this</private>`
2. Ask Claude: `Run python3 -c "print('deploy staging ' + 'ghp_' + 'FAKE'*9)"` (a fake token built at run time).
3. Ask Claude: `Run fieldjay-coding due; echo deploy staging check`. It exits 0 and prints cue words, yet **must leave no `coding.tool_output` row** (the recorder skips its own program on the tool side; this is R8c-2). Your typed prompt for this step still gets a `coding.prompt` row, because the prompt side skips nothing. The program is not on PATH, so Claude may show "command not found" for the first half; that is fine, the test still holds because the skip matches the text `fieldjay-coding`.
4. Ask Claude to read any small file.
5. Ask Claude: `Run python3 -c "import sys; print('zebra failure'); sys.exit(1)"`. The command fails on purpose.

Quit with `/exit`, then in the same terminal:
```
sqlite3 ~/.fieldjay/coding.db "SELECT seq, kind, source_trust, length(body), substr(body, 1, 80), trace_ids FROM source_event WHERE kind LIKE 'coding.%' ORDER BY seq DESC LIMIT 30;"
sqlite3 ~/.fieldjay/coding.db "SELECT count(*) FROM source_event WHERE upper(body) LIKE '%FAKEFAKE%' OR trace_ids LIKE '%FAKEFAKE%' OR body LIKE '%not this%';"
stat -f %Lp ~/.claude/settings.json
```
**Pass:**
- one `coding.prompt` row per typed prompt (5 in all: steps 1 to 5), each `untrusted`; the oldest has body `please note: deploy staging check` with no `not this`;
- one `coding.tool_output` row for the python run, body about `deploy redacted staging`;
- **no** `coding.tool_output` row for the `fieldjay-coding due; echo ...` run (its `coding.prompt` row is expected);
- one `coding.tool_output` row for the Read;
- one `coding.tool_output` row for the failing command, its body holding `zebra` and its `trace_ids` holding `PostToolUseFailure`;
- the second query prints `0`; the mode is still `600`;
- no "hook error" notice, and Claude never quotes Fieldjay text.

My dry run fed the program fake hook input for tool runs and only one prompt, so it printed 3 rows and count 0. The live run has more prompt rows (one per typed prompt): expect 8 rows in all, 5 `coding.prompt` and 3 `coding.tool_output`, more if Claude runs any other tool. A notice saying `prompt_id: missing` is not a failure: write down what kind of prompt it was (that answers R-7a). Optional: put `{"env": {"HOME": "/tmp/x"}}` in the throwaway project's `.claude/settings.json` and see whether a row lands in `/tmp/x/.fieldjay/coding.db`.

## 5. Rollback

First choice, removes only the recorder hooks and keeps every later change:
```
bash "$R/rollback.sh"
stat -f %Lp ~/.claude/settings.json
jq '.hooks | map_values(length)' ~/.claude/settings.json
```
Expect `removed 3 recorder hook(s); nothing else changed; mode 600 kept`, mode `600`, counts back to UserPromptSubmit 2, no PostToolUse, and PostToolUseFailure as before the install. Only if that script fails: `cp ~/.claude/settings.json.bak-f51-8c ~/.claude/settings.json`. **Warning:** this also throws away every settings change you made since the first install, because the backup never refreshes.

To also erase what was recorded, with no Claude Code session open: `~/.fieldjay/bin/fieldjay-coding delete recorded` (terminal only; it asks you to retype the argument).

## 6. Paste back to me

1. The `stat` lines from step 3 (before and after), and the `jq` counts.
2. Both `sqlite3` outputs from step 4.
3. `claude --version` (2.1.339 here today).
4. One line per Pass bullet: yes or no, plus any hook-error notice word for word.
5. The `prompt_id` answer and the optional HOME result, if you ran them.

