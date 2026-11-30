# Handoff — OpenAI-compatible endpoint (fork)

## State
Added an OpenAI-compatible chat option to the fork. **Frontend is fully verified**
(1446 tests + vite build). **Rust was NOT compiled** — this machine has no MSVC
`link.exe` and no MinGW, so `cargo check` dies in proc-macro build scripts before
reaching the new module. Verify Rust on a machine with the VS C++ build tools.

## What was added
- `src-tauri/src/openai_compat.rs` (new) — speaks `/v1/chat/completions`
  (Ollama, LM Studio, vLLM, OpenAI). Accepts base URL with or without `/v1`,
  optional bearer key (falls back to keyring `openai`), returns `choices[0].message.content`.
  4 unit tests for body shape, reply parsing, empty input, URL join.
- `src-tauri/src/lib.rs` — `mod openai_compat;` + registered `openai_chat` command.
- `src/api/castle.js` — `openaiChat(messages, base, model)` bridge.
- `src/components/OpenAICompatible.vue` (new) — small chat modal with history.
- `src/views/settings/CompanionPane.vue` — "OpenAI-compatible endpoint" row with
  Base URL + Model fields (saved in `localStorage`, key in keyring) and Open chat
  button, plus teleported modal.

## Design note
This is a **separate chat**, not a fifth CLI provider. The companion's real memory
session still runs through Claude/Codex/Gemini/Grok. A true fifth `Cli::OpenAI`
variant would require editing ~20 `match cli` arms across Rust (session, pty,
chat, oneshot, env, setup, automations) and cannot be compile-verified here — a
separate command is the smallest honest change.

## Verification
- `npm test` → 144 files, 1446 tests passed.
- `npm run build` → vite build succeeded (775 modules).
- `cargo check` → **blocked**: `link.exe` not found (no MSVC linker / MinGW).
  No Rust type-check was possible; review `openai_compat.rs` by hand before building.

## Files touched
`src-tauri/src/openai_compat.rs`, `src-tauri/src/lib.rs`, `src/api/castle.js`,
`src/components/OpenAICompatible.vue`, `src/views/settings/CompanionPane.vue`.

## Next steps
1. On a Windows box with VS Build Tools: `cd src-tauri && cargo test openai_compat`
   then `npm run tauri build`.
2. Fix any compiler error in the new module (none expected but unverified).
3. Optional: promote to a real CLI provider once a build environment is available.
