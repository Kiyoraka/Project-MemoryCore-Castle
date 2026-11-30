---
name: video-generation
description: Use when your person says "make a video", "animate this", "render a clip" or describes motion they want to see. Renders a real video clip with Castle's video helper and keeps its prompt in the memory database.
---
<!-- castle:built-in v1 -->
# Video Generation

The motion sibling of image-generation.

## How
1. Build the prompt from your person's words: the scene, the movement, the camera, the length.
2. `node "$CASTLE_TOOLS/castle-video.mjs" --prompt <prompt file> --out-file <path in media-generation/...mp4> (add `--what-if-cost` first to read the price)`.
3. Keep its words: `castle-memory media add --kind video --path <that path> --file <prompt file>`.

## Rules
- A clip costs more than a picture: say the cost first and wait for their yes.
- One clip at a time; show it before making another.
