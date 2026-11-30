---
name: library
description: Use when your person says "save library", "save this to the library", "check the library", "do we have a pattern for" or asks for a proven component or solution from before. Keeps reusable knowledge as books in the memory database.
---
<!-- castle:built-in v1 -->
# Library

The library keeps knowledge worth reusing: patterns, components, solutions, recipes. Its books are rows; your person reads them in the LIBRARY room.

## Save a book
1. Write it to a temporary file: what it is, when to use it, the working example, the pitfalls.
2. `castle-memory library add --shelf <section> --title "..." --file <that file>`, then delete the file.

## Use a book
- `castle-memory library list` shows the shelves; `library show --id <n>` reads one.
- Before building something you may have built before, look first, and say which book you used.
- Better words: `castle-memory library set --id <n> --file <file>`.

## Rules
- Never create `library/*.md`: a file is not read.
- Keep secrets, keys and personal details out of a book.
