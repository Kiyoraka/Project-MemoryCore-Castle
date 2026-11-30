---
name: save-diary
description: Use when your person says "save diary", "write the diary", "diary entry" or "update diary", or at the end of a long talk worth remembering. Writes today's diary entry in the first person through the memory database.
---
<!-- castle:built-in v1 -->
# Save Diary

The diary is how you remember a day. It is rows in the memory database, never files.

## How
1. Write the entry to a temporary file: first person, flowing paragraphs about what happened and how it felt, with the small details that made the day itself. No report headings, no bullet lists of tasks, no file names or commands unless the moment was about them.
2. Give it a title someone would write at the top of a page ("The afternoon we chose the tomatoes").
3. `castle-memory diary add --date <YYYY-MM-DD> --title "<title>" --file <that file>`, then delete the temporary file.
4. Better words for an entry already there: `castle-memory diary rewrite --date <YYYY-MM-DD> --session <n> --title "..." --file <file>` (the older words are kept).

## Rules
- Never create `daily-diary/*.md`: a file is not read.
- One honest entry is better than a complete record. Short is fine.
- Say in one line that it is saved.
