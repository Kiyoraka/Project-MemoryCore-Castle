# Provider switching and image jobs

The selector below the companion's name switches the main conversation between Claude Code, Codex and (on Windows) Gemini. Refresh providers after installing or signing in. The selector uses the installed CLI's own authentication-status command; it does not equate a credential file with a usable session. Model choice remains each CLI's configured default.

## Switching

A live switch queues until an explicit native end-of-turn event. Silence is not an idle signal. Unknown record formats leave the request pending. A session that wrote no record at all within 30 seconds of its last words never began a turn (it stands at a question of its own, such as a folder to trust), so a switch does not wait for it; no words are ever typed into such a session. Switch now is the member's own choice not to wait; Cancel switch returns control without terminating the session. Settings uses the same handoff flow.

Castle preserves normalized messages and attachment references in its own application-data directory, partitioned by MemoryCore folder and room. Native CLI records are never rewritten. A bounded handoff carries recent dialogue and the canonical master-memory.md route to a fresh target CLI session. This transfers conversation context, not private model state or an entire context window.

The running session retains its own provider identity. Existing Story sessions continue with their original provider; future sessions use the selected default. Settings cannot move the memory folder while sessions or image work are active.

Main-chat messages submitted during switching/image work are saved in a private queue. Queued messages can be cancelled. Interrupted messages are held after restart and require a deliberate retry after checking the visible history, avoiding blind replay of an action that might already have run. Drafts remain in the composer when acceptance fails.

## Room turns

The companion's replies in the Foundation chat room (section 13 of the user guide) do not need HOME's main session: a new line runs the member's selected CLI once, in its own folder holding only the room rules and the companion's public card, no tools, no MCP servers, no project settings, no memory folder. It answers once in plain text and that run ends; the main session, if any, is untouched. Model choice is the same as the main chat: each CLI's own configured default, since Castle never passes a model flag to this run either. At most one turn a minute; lines that arrive mid-turn or too soon stay owed for the next one. The emotion engine's own proposals (not covered here) use the same one-shot mechanism in a separate folder.

## Dream brains and Reality

HOME > BRAIN lets another brain answer while the main companion rests (`brain.rs`, `cmd_brain.rs`). A dream brain never joins the handoff above: it is no provider switch, it writes no conversation journal, and the main session is untouched. Each brain has a database of its own, `<memory database>_dream_<brain>`, reached by a database user that has no right on the memory database. When the main answers again it is told who answered and how many lines; the words only when the member ticked that.

Codex's background turns run behind Windows' process isolation with every tool switched off and the member's own Codex settings ignored (`codex_wall.rs`). Where that isolation is missing, a turn runs only with its tools off; it is refused when they cannot be switched off.

Reality (Codex on Windows, off at first) is the one road with a tool. In DEV, Codex has its shell inside a full copy of the project with no remote, writing only there, with an environment emptied but for an allow-list: what a program inherits is readable behind the isolation, so nothing of Castle's may be in it. Castle commits the work with git hooks off and brings only the branch home; Merge and Drop are the member's own presses and neither pushes (`cmd_reality.rs`, `dream_dev.rs`). In STORY, Codex has no tools at all: it answers one beat card, Castle checks its shape, asks once more when it is broken, and keeps it in the brain's own `rooms` table (`dream_room.rs`). The member's `adventures/` is only read.

## Images

Appearance and Studio route image requests to a separate Codex process. Requests are serialized and wait for a safe main-chat boundary. The process receives the image brief and selected image attachments rather than the Castle conversation handoff. It uses normal Codex permissions, strips inherited API keys, and requires ChatGPT authentication; the stored OpenAI API key never reaches Codex. An Appearance request names its parts (kind, outfit, hairstyle, changes, quality) and `castle-look.mjs --prompt-only` writes its prompt from the member's notes, so Codex receives finished words. A Claude Code companion never draws through Codex: with an OpenAI key stored Castle runs `castle-look.mjs` (or `castle-image.mjs` for a Studio picture) itself as a hidden PowerShell child given only that key. A Codex companion draws on the ChatGPT plan when Codex is signed in, otherwise with the key the same way; with no way open, the prompt is saved (`env::picture_way`). Only a Codex job waits for a safe main-chat boundary and holds messages while it draws (`ImageJob::holds_session`); a key drawing never touches the conversation. Capability, sign-in, permission, or output failures retain a prompt and provide Retry, which draws the way open at that moment. Model-generated instructions are not a security sandbox; normal CLI filesystem permissions still apply.

Image-job status and prompts survive restart. Interrupted jobs become saved prompts rather than running automatically. A completed job must produce a changed, decodable image. Existing output is backed up before replacement. No Windows startup entry, shared memory identity, or provider configuration file is changed by these features.

## Verification boundaries

Automated coverage includes explicit end-of-turn detection, bounded handoffs, tool-output exclusion, journal deduplication and separation, corruption preservation, multiline message packaging, and fake-CLI image success/unchanged-output/failure behaviour. Frontend tests verify the three picture ways: Codex jobs never write to the main terminal, the companion way keeps the cost question, and no way still saves the prompt.

Browser checks use the actual served header/Appearance components with a mocked Tauri bridge: provider selection/cancellation, output and reference routing, saved-prompt retry, and no main-terminal image writes. This is component verification, not a real model-session smoke test.

Real Claude-to-Codex and Codex-to-Claude handoffs, actual image generation, permissions/sign-in failure UX in a packaged app, and installed-app replacement remain explicit live validation gates. Do not call these end-to-end verified based only on unit tests or a successful build. No paid API request or model inference was used for automated verification.

Reference: [Codex CLI session commands](https://learn.chatgpt.com/docs/cli/reference). Castle uses its own handoff rather than converting another provider's native session to a Codex resume record.
