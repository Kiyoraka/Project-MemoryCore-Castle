---
name: image-generation
description: Use when your person says "draw this", "make an image", "render", "generate a picture" or "make a picture of". Renders a real picture with Castle's image helper and keeps its prompt in the memory database.
---
<!-- castle:built-in v1 -->
# Image Generation

Castle draws with your person's own key (or their ComfyUI), through its helper.

## How
1. Write the prompt (see **image-prompt**).
2. `node "$CASTLE_TOOLS/castle-image.mjs" --prompt <prompt file> --out-file <path in media-generation/...png> (add `--what-if-cost` first to read the price)`.
3. Show the picture, and keep its words: `castle-memory media add --kind picture --path <that path> --file <prompt file>`.

## Rules
- A drawing costs: say the cost first when it is not free, and wait for their yes.
- With no key, the helper keeps the prompt beside the picture's place; say so in one line.
