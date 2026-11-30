---
name: commit
description: Use when your person says "commit", "commit this", "save to git" or "make a commit", and after each finished task in a project whose Commit finished work by itself switch is on (DEV tells you). Commits only the files of that task with a structured message, never a secret file, never a push.
---
<!-- castle:built-in v1 -->
# Commit

One finished task, one commit, with a message that says what changed and why.

## How
1. `git status` and `git diff` to see what changed. Describe the commit from the diff, never from memory.
2. Stage only the files of the task you just finished, by name: `git add <file> <file>`. Never `git add -A` or `git add .`.
3. Never stage a secret: `.env` files, keys, tokens, credentials, private settings. If one changed, leave it out and say so in one line.
4. Write the message to a temporary file and commit with it (`git commit -F <file>`), then delete the file:

```
<A short title in the imperative: what this commit does>

What changed:
- <file or area>: <the change>
- <file or area>: <the change>

Why: <one or two sentences: the task, the reason>
```

5. Say it in one line: the short commit id and its title (`git log -1 --format="%h %s"`).

## Rules
- Never push, and never change a remote, a branch's history or a tag; pushing is your person's.
- One task per commit; unrelated changes wait for their own.
- If a hook or a check refuses the commit, fix what it says; never skip it.
- Only commit work that is finished: the build or the tests you ran pass.
