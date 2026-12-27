// A theme's own scene (theme.json "scene": true): a component in the theme's folder, scene/Scene.vue,
// that HOME mounts beside the panel and widgets, the way it mounts ThemeVideo. Kept pure so it is tested.
// Only a theme that asks for a scene loads one, and only a built-in theme may carry code: a folder a
// member drops in stays data only.
import { shallowRef } from 'vue'

// lazy: a scene's code is fetched only when its theme is chosen
const SCENES = import.meta.glob('./*/scene/Scene.vue')

// The loader for this theme's scene, or null.
export function sceneLoader(theme, scenes = SCENES) {
  if (!theme?.scene || theme.source !== 'built-in') return null
  return scenes[`./${theme.id}/scene/Scene.vue`] ?? null
}

// Whether this theme's scene places HOME's widgets itself, so the member's sizes and Arrange
// apply only under other themes (Settings > Home says so). A scene that only draws behind the member's own
// arrangement says "scenePlaces": false.
export function placesWidgets(theme, scenes = SCENES) {
  return theme?.scenePlaces !== false && sceneLoader(theme, scenes) !== null
}

// A mounted scene may place HOME's widgets itself (its own layout). It sets this while it runs and
// clears it when it goes, so every other theme keeps the member's own arrangement.
// (One shared ref even if this module is loaded twice, e.g. after a hot reload in development, so
// the scene and HOME always talk through the same one.)
const SHARED = Symbol.for('castle.scenePlacer')
export const scenePlacer = (globalThis[SHARED] ??= shallowRef(null))

// The scene's style for one widget, or null so HOME places it as always. A scene that fails here
// never breaks HOME: the widget simply falls back to its usual place.
export function scenePlace(id, context, placer = scenePlacer.value) {
  if (typeof placer !== 'function') return null
  try {
    const style = placer(id, context)
    return style && typeof style === 'object' ? style : null
  } catch {
    return null
  }
}
