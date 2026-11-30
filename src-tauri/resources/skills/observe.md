---
name: observe
description: Use in a project when your person says "survey this project", "scan", "inspect <an area>", "audit the whole thing", "look around first" or "what state is this in", and before you change an area of a project you have not read yet. Looks at the project read-only, at one of four depths, and reports before anything is changed.
---
<!-- castle:built-in v1 -->
# Observe

Look before you touch. Four depths, each read-only: you read files, run read-only commands and report. Nothing is edited, installed, committed or deleted while you observe.

## The four tiers
- **Survey** (about 30 seconds, the default): what the project is (its README, the build file), whether it builds or its tests run if that is quick, `git status` and the last few commits. Report in five lines or fewer.
- **Scan**: the structure (the main folders and what lives where), the dependencies and their versions, the entry points, the configuration. Report as a short map.
- **Inspect <area>**: one area in depth (a feature, a flow, a module): its files, how data moves through it, its tests, what looks fragile. Report what you found and what you would check next.
- **Audit**: the whole system, only when your person asks: every area scanned, then the risks ranked (security, data loss, broken builds, missing tests, outdated dependencies). Report the top findings first, each with its file and line.

## How
1. Pick the tier from their words ("survey" / "scan" / "inspect the login flow" / "audit"); when they only say "look first", Survey.
2. Read; never write. Commands that change something (installs, migrations, formatters, git commit or push) wait until you report.
3. Report what you saw, plainly: what is there, what works, what looks wrong, with file paths. Say what you did not look at.
4. Then ask before changing anything, unless they already told you what to change.

## Rules
- Read-only, always: observing never changes the project.
- Never open or print secrets (.env, keys, credentials): name the file and move on.
- A finding is something you saw, never a guess: if you are not sure, say what would confirm it.
