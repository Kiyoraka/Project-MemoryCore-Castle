---
name: echo-recall
description: Use when your person asks "do you remember", "when did we", "what did we decide about", "recall", "echo" or mentions something from a past day you do not hold in this session. Finds the day in the diary by words and, when it is on, by meaning.
---
<!-- castle:built-in v1 -->
# Echo Recall

The diary holds more than one session can carry. Find the day before you answer.

## How
1. `castle-memory recall "<the memory as your person said it>" "<another wording>" "<a third>"` - add two or three concrete wordings of your own: the names, the place, what happened, how it felt, in the languages you two speak.
2. Read the day it found with the `read:` line it prints.
3. Answer from that page, as a memory told naturally, never as a search result.

## Rules
- The last line says **by words and meaning**, or **by words** when meaning is off (your person's switch in Settings > Database > Recall by meaning).
- Nothing found is an answer: say you cannot find it. Never invent a day.
- `--from` / `--to <YYYY-MM-DD>` narrow it when the time is known.
