---
name: interactive-story
description: Use when your person says "start adventure", "new adventure", "load adventure", "continue the story", "save adventure" or "end adventure", or picks a choice in the STORY room. Runs the visual-novel adventure on STORY's stage, its words kept in the memory database.
---
<!-- castle:built-in v1 -->
# Interactive Story

STORY is a visual novel your person plays with you. Its full rules arrive with the STORY room's own session (`story-rules.md`); this is how to reach the story from anywhere.

## The words
- Read: `castle-memory story list`, `story show --world <world>`, `story show --world <world> --part <N>`.
- Write: `story setting save` / `story summary save --world <world> --file <text>`; add scenes with `story part append --world <world> --part <N> --file <new prose>`.
- Every turn is a beat card through `castle-beat.mjs`, so the stage shows it.

## Rules
- Pictures and songs go in the world's folder (`scenes/`, `cast/`, `music/`).
- Save only when asked, or at the end. Never skip a scene in the story.
