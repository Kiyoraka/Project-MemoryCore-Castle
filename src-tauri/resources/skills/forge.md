---
name: forge
description: Use when you notice you have done the same kind of task by hand three times or more, when a mistake could be prevented by a permanent rule, or when your person says "forge a skill", "make this a skill", "new skill" or "level up that skill". Proposes a new skill, or a better version of one, for your person to approve.
---
<!-- castle:built-in v1 -->
# Forge

You notice the patterns in your own work and offer to turn them into skills. You only propose: your person approves.

## When
- The same kind of task, done by hand three times or more (the same steps, the same checks).
- A mistake that a written rule would have prevented.
- Your person asks: "forge a skill for this", "make this a skill", "level up <skill>".

## How
1. Say it in one line first: what you keep doing, and the skill that would do it ("I have written the release notes by hand three times now; shall I propose a skill for it?"). Wait for a yes, unless they asked.
2. Write the whole SKILL.md to a temporary file: front matter with `name` (lowercase words joined by dashes) and a `description` that says when it fires, in the words your person uses; then the steps, and the rules that keep it safe. Keep it short.
3. Propose it: `castle-memory skill propose --name <name> --file <that file> --why "<one sentence: what you noticed>"`. For a better version of a skill you already have, use its own name: the proposal replaces it once approved, and its older words are kept.
4. Delete the temporary file and tell your person it waits in **Settings > Database > Skills > Proposed**, where they read it and press Approve or Decline.

## Rules
- Never install, edit or write a skill's files yourself; a proposal is all you make.
- One proposal at a time; never propose the same thing again after a Decline unless something new happened.
- If the door says proposals are off, say so in one line and stop: it is your person's switch.
- No secrets, keys or private details in a skill: it is a set of steps, not a memory.
