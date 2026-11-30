---
name: work-plan
description: Use when a plan was approved and work begins, when your person says "start the plan", "continue the plan", "resume plan" or "pick up where we left off", or after a reset in the middle of planned work. Tracks each step of a plan in the memory database and commits as it goes.
---
<!-- castle:built-in v1 -->
# Work Plan

A plan approved in plan mode becomes tracked work that survives any reset.

## Start
1. `castle-memory plan copy [--plan <file.md>] [--folder <project folder>]` takes the approved plan into the project's rows.
2. `castle-memory plan next` names the one step in turn.

## Walk it
- Do that step, then `castle-memory plan mark --next --note "<what was done>"`. The next step is named back.
- Commit each finished step with a clear message (named files only, never a secret file, never a push unless asked).
- A blocked step: `plan mark --item N --state flagged --note "<why>"`, tell your person once, and go on to the next.

## After a reset
`castle-memory plan status` shows where it stopped. Never work from memory of the plan: read the next step first.
