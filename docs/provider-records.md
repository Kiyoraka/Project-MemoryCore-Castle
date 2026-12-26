# The records Chat reads

Castle never talks to a companion's program behind its back: Chat reads the record the program writes for itself. This page holds what those records look like on a real install, so a reader is written from what was seen and never from a guess. Claude Code's and Codex's are described at the top of `src-tauri/src/transcript/claude.rs` and `codex.rs`.

## Gemini (Google's Antigravity CLI, `agy`), seen on 1.6.4 on Windows, Dec 26 2026

| What | Where |
|---|---|
| The talk, one line a step, as it goes | `~/.gemini/antigravity-cli/brain/<id>/.system_generated/logs/transcript_full.jsonl` |
| Which talk a folder is in | `~/.gemini/antigravity-cli/cache/last_conversations.json`, `{ "<folder>": "<id>" }` |
| The sign-in | Windows Credential Manager; `agy login --status` answers 0 (signed in) or 1 |

`transcript.jsonl` beside it is the same talk with a tool's arguments quoted twice, so the full one is read.

A step: `step_index`, `source`, `type`, `status`, `created_at`, and by its type:

| `type` | `source` | What it is |
|---|---|---|
| `USER_INPUT` | `USER_EXPLICIT` | The member's words, inside `<USER_REQUEST>`; the time and changed settings follow in tags of their own and are never shown |
| `PLANNER_RESPONSE` | `MODEL` | Its words in `content`, its tools in `tool_calls` (`name`, `args`), or both. Words with no tool end the turn |
| `GENERIC` | `MODEL` | A tool's result |
| `ERROR_MESSAGE` | `SYSTEM` | Google's servers refused a try (`error_code`, often 503); the program asks again by itself |
| `SYSTEM_MESSAGE` | `SYSTEM` | A note to the model, never shown |

Its own words for starting: `agy --prompt-interactive "<words>"` (it takes no bare text), `agy --conversation <id>` to pick a talk up. It reads the folder's `AGENTS.md`, which Castle writes.

Its commands run in a sandbox that cannot reach the memory's database, and one run outside it (`BypassSandbox`) is asked about first. Castle's block tells it to run `castle-memory` outside, and a session Castle starts carries one rule (`--settings`, for that session alone, beside the member's own rules) that lets exactly that command run without asking (`agy_rules.rs`). Seen on the real program: the command alone ran; the same line with `; whoami` or `$(whoami)` in it was refused.

"Model unavailable" (503) is common on the free plan; it tries again by itself, a minute apart after the third time.

**Not for background turns.** `agy -p` ran a command and wrote a file without asking anyone, and no switch that turns its tools off has been proven. Castle refuses Gemini for the chat room, the mailbox and every other background turn (`oneshot.rs`, `runs_in_background`).

A made-up talk is kept as a sample: `src-tauri/tests/fixtures/records/agy.jsonl`.

## Grok (`grok`), 1.0.116

Installed and its sign-in found (`grok login --oauth`, `~/.grok/auth.json`). Its record has not been read yet: that needs one signed-in talk. Until then Chat would stay empty with it, so it is not offered.
