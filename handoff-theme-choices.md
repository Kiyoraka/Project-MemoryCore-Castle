# Handoff — MemoryCore Castle fork: theme choices

## Final state
Forked `Kiyoraka/Project-MemoryCore-Castle` into `hxxrith/Project-MemoryCore-Castle`,
added three new built-in themes plus a direct theme chooser in the THEME room,
tested, built, committed and pushed. PR opened upstream as **#120**.

## Links
- Fork: https://github.com/hxxrith/Project-MemoryCore-Castle
- Local clone: `C:\oc-test-nogit\memorycore-castle`
- Branch: `add-theme-choices` (tracks `fork/add-theme-choices`)
- Commits: `66eb336` (themes + chooser + tests), `30b4a48` (docs + this handoff)
  — both pushed to `fork/add-theme-choices`; PR #120 updates automatically.
- PR: https://github.com/Kiyoraka/Project-MemoryCore-Castle/pull/120

## What was added
Three data-only built-in themes (auto-discovered via `import.meta.glob('./*/theme.json')`,
no Rust or hardcoded list change):

| id | name | skin | borrowed wallpaper |
|---|---|---|---|
| `ember-archive` | The Ember Archive | `carved-wood` | `sunset-shore` |
| `verdant-signal` | The Verdant Signal | `bioluminescent` | `green-river` |
| `violet-frequency` | The Violet Frequency | `ripple-glass` | `star-shore` |

Each `theme.json` has full 10-var color palette, panel/widget placement, twinkle
motion, and `wallpaperFrom` pointing at an existing built-in picture (image
generation was unavailable — Invalid credential — so no new binary art ships;
the themes borrow already-bundled wallpapers instead).

## UI change
`src/views/ThemeView.vue`:
- imported `GlassSelect` (repo convention: native `<select>` is forbidden — a
  test enforces this; the first attempt with `<select>` failed 1 test).
- added `themeOptions` computed + `chooseById(id)` that sets `shownAt` and calls
  existing `use(theme)` (which saves `settings.theme` via `saveSettings` and emits
  `changed` so App.vue re-applies CSS vars).
- added a `.choose` row in the MAIN case under the arrows, styled with glass.
- Carousel arrows, dots and per-case controls remain untouched.

## Tests / verification (all green)
- `npm test` → 144 files, 1446 tests passed.
- `npm run build` → vite build succeeded (772 modules; only pre-existing chunk-size
  and BrowserWindow dynamic-import warnings).
- `src/themes/loader.test.js` extended with a case asserting the three new ids,
  names, skins, `wallpaperFrom`, resolved `wallpaperUrl`, and twinkle motion.

## Root cause of the one failure hit
`themedcontrols.test.js` rejects any page rendering a plain `<select>` — Castle
uses `GlassSelect` so Windows cannot draw a grey list that ignores the theme.
Fixed by swapping the native select for GlassSelect; no test was weakened.

## File paths touched
- `src/themes/ember-archive/theme.json` (new)
- `src/themes/verdant-signal/theme.json` (new)
- `src/themes/violet-frequency/theme.json` (new)
- `src/views/ThemeView.vue` (modified)
- `src/themes/loader.test.js` (modified)

## How to re-run / verify
```
cd C:/oc-test-nogit/memorycore-castle
npm test
npm run build
git log -1 --oneline        # 66eb336
git status --short          # clean
```

## Notes / decisions
- PR was created against upstream `Kiyoraka/main` with `gh pr create --fill`;
  merge is up to Kovak. The branch is pushed to the fork so it survives locally.
- No new binary wallpaper art was generated (image tool credential invalid);
  `wallpaperFrom` is a supported loader feature and keeps themes valid.
- Docs updated in `30b4a48`: `docs/user-guide.md` §7 now lists twelve built-ins,
  names the three new moods, mentions the Choose a theme list, and describes
  their borrowed wallpapers + card skins.
- No Rust changes: built-in discovery is frontend-only.
