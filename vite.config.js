import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { configDefaults } from 'vitest/config'
import { settingsTags } from './scripts/settings-tags.mjs'

// No strictPort: the dev UI moves to the next free port when its first choice is busy.
// scripts/dev.mjs tells Tauri which port it landed on.
export default defineConfig({
  plugins: [settingsTags(), vue()],
  clearScreen: false,
  server: { host: 'localhost' },
  // the 3D worlds' model loader is found only when a world window opens; bundling it up front
  // keeps the dev server from reloading every window at that moment
  // the engine's vendored llama.cpp has tests of its own, and so has a copy of this folder under .claude/worktrees
  test: { exclude: [...configDefaults.exclude, 'castle-engine/**', '.claude/**'] },
  optimizeDeps: { include: ['three/examples/jsm/loaders/GLTFLoader.js', 'three/examples/jsm/libs/meshopt_decoder.module.js'] },
})
