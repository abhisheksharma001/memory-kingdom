# Fieldjay

Memory for AI agents. Today it does two things for Claude Code: it keeps reminders across sessions, and it deletes the prompts and tool results it recorded, then compacts the database file (`VACUUM` and a checkpoint). It is two programs, both written in Rust: `fieldjay-coding` for Claude Code, and `fieldjay-file`. (Older documents in this repository call it FAUNA, its internal name.)

## Status

Early and pre-release. The version is 0.0.0, there are no releases, no installer and no published package. You build it yourself.

What works today:

- **Reminders.** An agent creates one through a local MCP server (text, plus 1 to 5 cue words or a due time). It fires when a later prompt or tool result contains all the cue words, or when the time comes. Matching is on whole words and ignores letter case.
- **Session-start list.** `fieldjay-coding due` prints what is due, for a Claude Code session-start hook.
- **Owner-only closing.** Only you close a reminder, from a terminal. A reminder the model made shows only its id and cue until you `adopt` it. Without Claude Code's sandbox this is a speed bump, not a boundary: a model with shell access can type the commands itself.
- **Recorder.** Hook commands store each prompt (secrets removed, long ones cut) and each tool result (as a list of its words) so cue words can match them.
- **Delete.** See below.
- **Facts file.** `fieldjay-file record` writes one fact into a file you name. A later fact for the same subject becomes the current one, and the older value stays in the file. `fieldjay-file ask` takes one word and, when one current fact has it in its subject, prints that fact's value and date.

Not built: searching the prompts and tool results it recorded, and any agent other than Claude Code. Secret removal covers a fixed list of formats and nothing else. Hook setup was checked in the terminal. In the VS Code extension and the Claude desktop app, hook error notices were checked in session transcripts and logs, not by looking at the screen. Details: [`docs/coding-agent-setup.md`](docs/coding-agent-setup.md).

It uses Unix file permissions, so it does not support Windows. It has been built and run on Linux, in Docker, by the deletion-canary repo linked below.

## Build

You need a Rust toolchain (built here with Rust 1.98). From the repository root:

```bash
cd engine
cargo build --release --locked --bin fieldjay-coding
```

The program is `engine/target/release/fieldjay-coding`. Add `--features mcp` to include the MCP server (`fieldjay-coding mcp`). Both builds were checked. The data file is `$HOME/.fieldjay/coding.db`; no flag changes it.

## Commands

`fieldjay-coding --help` prints a one-line usage and exits 2, and that line leaves some commands out. The list below is read from the source.

- `due`: print the reminders that are due. Prints nothing when none are.
- `waiting`: list open reminders (terminal only).
- `ack`, `cancel`, `rearm`, `adopt`, `unadopt <id>`: change a reminder. Each needs a terminal and asks you to type the id again.
- `event prompt|tool`: the recorder. Reads one Claude Code hook input on standard input and stores at most one event.
- `event tool-failure`: the same recorder for a failed tool call. It stores the error text of the call, as a list of its words.
- `growth`: read-only report of how many events are stored and how big the files are.
- `mcp`: the MCP server with three tools, `create`, `list` and `get`. It cannot close a reminder. Only in a `--features mcp` build.
- `delete recorded|<event-id>` and `delete recorded --older-than <days>`: see the next section.

## Deleting data

`delete recorded` removes the prompts and tool results that `fieldjay-coding` recorded. `delete <event-id>` removes one. It needs a terminal and asks you to type the argument again. In one transaction it turns on SQLite's `secure_delete`, deletes the events, and works out the reminders again from what is left. Then it runs `VACUUM` and `PRAGMA wal_checkpoint(TRUNCATE)`. Then it reads `coding.db`, `coding.db-wal` and `coding.db-shm` back and searches them for 16-byte pieces of the deleted events' stored text and of their session, folder and trace values. It prints counts per file, never the text, and exits 0 only if both steps finished, nothing was found and the search's own checks held.

`delete recorded --older-than <days>` removes only the recorded prompts and tool results stored more than that many days ago, and asks you to type the number again. It refuses a missing number, and anything but a whole number from 1 to 36500, and deletes nothing: there is no default. It keeps an old prompt or tool result that fired a reminder that is still open, so that reminder stays due, and prints how many it kept.

A deleted text under 16 bytes, or a piece that a kept row also holds, is not searched for, and the command prints how many. When it searched for no piece of the deleted prompts and tool results themselves, it says so instead of saying the text is gone. The deletion-canary repo, linked below, does it in Docker.

Last, it prints a fixed-format receipt block, from the line `fieldjay-coding delete receipt v1` to the line `end of delete receipt v1`, in every form and also when nothing was left to delete. The block holds a random id, the time the run started, the counts deleted, each file's size and what the search found (or that the file was not scanned), the result, the program version and the file layout number, the redaction limit, and what the command cannot reach. It holds none of the deleted text, no deleted event id, and no run of 16 or more hex digits but its own random id.

Limits, stated plainly:

- If another program has the database open, for example a running Claude Code session, the compaction or the checkpoint can fail. The command tries up to three times in all before it gives up. The text may then still be in the file, the command says so and exits 1. Close the sessions and run the same command again.
- A rerun with nothing left to delete has no deleted text to search for: it says the search did not run and never says the text is gone. It cannot know what an earlier failed run left behind.
- The text of reminders is not deleted. The command names, by id and state and never with its text, each kept reminder and fact that holds a copy of 23 bytes or more of the deleted text as it was stored (a tool result is stored as its list of words); a shorter or reworded copy can be missed.
- It reaches nothing outside its own database: Claude Code's own session transcripts, the copy already sent to the model provider, backups and snapshots, and old disk blocks the filesystem keeps.
- The receipt block is not signed, and the command does not store it: copy it from the terminal to keep it.

Tested in https://github.com/abhisheksharma001/deletion-canary, a Docker test that scans the files after a delete. It was written by the same author and covers the prompt channel only.

## More

[`PRD.md`](PRD.md) is the product requirements document, and [`docs/steps.md`](docs/steps.md) records each built step and its proof. Parts of these documents describe planned work.

## Licence

MIT. See [`LICENSE`](LICENSE).
