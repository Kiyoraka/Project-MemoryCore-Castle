---
name: lru-projects
description: Use when your person says "save project", "load project", "new project", "project status", "pause project", "archive project" or names a project to work on. Keeps projects, their sub-projects and tasks in the memory database.
---
<!-- castle:built-in v1 -->
# Projects

Projects are rows in the memory database, on four shelves: active, paused, archived and recently deleted. Your person sees the same shelves in the PROJECTS room.

## Save and load
- Save: `castle-memory project add --name "..." [--status "..."] [--summary "..."] [--file <notes>]`; `project update` changes one that exists.
- Load: `castle-memory project show --name "..."`, then carry on from its notes and its next open task.
- List: `castle-memory project list` (the most recently used first).

## Shelves, sub-projects and tasks
- `project pause|resume|archive|restore --name "..."`. Deleting is never your idea: only on a clear yes, `project delete --name "..." --confirmed`.
- A sub-project: `project add --name "..." --parent "<parent>"`.
- Tasks: `castle-memory task add --project "..." --title "..." [--due <date>]`, `task done --id N`, `task list --project "..."`. Your person ticks the same tasks in the room, so read them again before you report.
