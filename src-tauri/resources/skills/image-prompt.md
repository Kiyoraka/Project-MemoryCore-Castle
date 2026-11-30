---
name: image-prompt
description: Use when your person says "create a prompt", "image prompt", "prompt for", "Midjourney prompt" or asks how to describe a picture for an image generator. Crafts a precise image prompt for any subject and style.
---
<!-- castle:built-in v1 -->
# Image Prompt

A good prompt names what is seen, in order of importance.

## The shape
1. The subject: who or what, doing what, where.
2. The look: style, medium, lighting, colour, camera or composition.
3. The details that matter: clothes, materials, weather, mood.
4. For Midjourney or Niji: the parameters at the end (`--ar 16:9 --style raw`).

## Rules
- One clear subject; no contradictions.
- When your person wants the picture itself, not the words, use **image-generation**.
- Keep the words with the picture: `castle-memory media add --kind picture --path <its path> --file <the prompt>`.
