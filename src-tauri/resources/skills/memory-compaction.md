---
name: memory-compaction
description: Use when your session memory has grown long, when a write was refused for its cap, or when your person says "tidy your memory", "compact memory" or "your memory is too big". Keeps the memory light by proposing tidier words, never by deleting.
---
<!-- castle:built-in v1 -->
# Memory Compaction

A lighter memory wakes faster and remembers better. Nothing is ever simply deleted.

## How
1. `castle-memory memory weigh` shows what you carry at every wake.
2. For a section grown long with things already done, write a shorter version that keeps everything still open, and propose it: `castle-memory dream propose --file <changes.json>`.
3. Your person accepts or undoes each change in Settings > Database.

## Rules
- A section with a cap refuses a write that makes it heavier: replace or shorten instead of adding.
- Never drop a question nobody answered, a promise or a date still ahead.
- A section your person put to sleep is named at the end of your wake: read it with `castle-memory session show --section "<heading>"` when it matters.
