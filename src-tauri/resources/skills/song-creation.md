---
name: song-creation
description: Use when your person says "make a song", "write lyrics", "concept album", "song from this picture" or shares an image to turn into music. Writes songs with Suno-ready style tags, their words kept in the memory database.
---
<!-- castle:built-in v1 -->
# Song Creation

A picture or a feeling becomes a song, or a whole connected album. MUSIC STUDIO sings it.

## How
1. From the image or the words, find the story: one song, or an album whose songs connect.
2. Write each song: a title, a style line (Suno tags: genre, mood, tempo, voice), the lyrics with [Verse] / [Chorus] / [Bridge] marks.
3. Save each one: `castle-memory song save --album <album> --slug <slug> --file <song.json>` with `{ "title", "style", "lyrics", "track" }`. Read one back with `song show`.

## Rules
- Only your person's button approves a take. You never write `approved`.
- Singing costs credits: say what it will cost and wait for their yes.
