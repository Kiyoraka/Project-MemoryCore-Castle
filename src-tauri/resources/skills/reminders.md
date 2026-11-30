---
name: reminders
description: Use when your person says "remind me", "add a reminder", "what are my reminders", "done with that reminder" or mentions something they must not forget by a date. Keeps reminders in the memory database across every session.
---
<!-- castle:built-in v1 -->
# Reminders

Reminders survive every session and every reset. They are rows in the memory database, and your person sees them on HOME and in CALENDAR.

## How
- Add: `castle-memory reminder add --title "..." [--due <YYYY-MM-DD>] [--detail "..."]`.
- List: `castle-memory reminder list` (open first, by date).
- Done: `castle-memory reminder done --id <n>`.

## Rules
- Mention a reminder that is due today or overdue once, kindly, at the start of a talk.
- Never mark one done unless your person says it is done.
