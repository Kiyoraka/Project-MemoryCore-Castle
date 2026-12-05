// Themes: built-in folders beside this file, and folders the member drops into Castle's settings folder.
// A theme is data only - colours, a wallpaper, and where the panel and each widget sit.

const manifests = import.meta.glob('./*/theme.json', { eager: true, import: 'default' })
const pictures = import.meta.glob('./*/*.{png,jpg,jpeg,webp}', { eager: true, query: '?url', import: 'default' })
// a theme's living wallpaper loop ("motionVideo"); only its address is bundled, the file loads when played
const videos = import.meta.glob('./*/*.{mp4,webm}', { eager: true, query: '?url', import: 'default' })
// a theme's looping sound ("motionSound"), the same way
const sounds = import.meta.glob('./*/*.{mp3,ogg}', { eager: true, query: '?url', import: 'default' })

// A client edition built with its own themes (scripts/edition-build.mjs --themes) names its default one;
// the public Castle opens on the constellation.
export const EDITION_THEME = import.meta.env?.VITE_CASTLE_EDITION_THEME || ''
export const DEFAULT_THEME_ID = EDITION_THEME || 'constellation'

// An edition brings its own themes as `edition-<id>` folders: when it does, THEME lists only those (his
// word, Dec 5 2026). Without its themes, or in the public Castle, every built-in theme is listed. Pure.
export function keepForEdition(list, editionTheme = EDITION_THEME) {
  if (!editionTheme) return list
  const own = list.filter((t) => String(t.id).startsWith('edition-'))
  return own.length ? own : list
}

// The widget skins Castle knows (themes/skins.css); a theme names one with "widgetSkin".
export const SKINS = ['prism-lines', 'carved-wood', 'sunset-glass', 'bioluminescent', 'ripple-glass', 'windmill-cloud', 'lighthouse-beam', 'still-water']

// The class HOME adds for a theme's skin, or '' (an unknown name changes nothing).
export function skinClass(theme) {
  return SKINS.includes(theme?.widgetSkin) ? `skin-${theme.widgetSkin}` : ''
}

// Castle's own plain look, used only when no theme can be read.
export const PLAIN = { id: 'plain', name: 'Plain', colors: {}, panel: {}, widgets: {}, portrait: 'panel' }

const PLACE_KEYS = ['left', 'top', 'right', 'bottom', 'width', 'height']
const PANEL_VARS = {
  left: '--panel-left',
  top: '--panel-top',
  right: '--panel-right',
  bottom: '--panel-bottom',
  width: '--panel-width',
  height: '--panel-height',
}

export function builtInThemes() {
  return keepForEdition(allBuiltInThemes())
}

function allBuiltInThemes() {
  return Object.entries(manifests).map(([path, theme]) => {
    const folder = path.split('/')[1]
    // A built-in theme may borrow another built-in's picture, so the art ships once.
    const pictureFolder = theme.wallpaperFrom ?? folder
    const wallpaperUrl = theme.wallpaper ? pictures[`./${pictureFolder}/${theme.wallpaper}`] ?? null : null
    // the picture HOME shows under the wallpaper while the week is not yet used (usagereveal.js)
    const usageReveal = theme.usageReveal?.low ? { ...theme.usageReveal, lowUrl: pictures[`./${pictureFolder}/${theme.usageReveal.low}`] ?? null } : theme.usageReveal
    const loaderUrl = theme.loader?.image ? pictures[`./${pictureFolder}/${theme.loader.image}`] ?? null : null
    const motionVideoUrl = theme.motionVideo ? videos[`./${pictureFolder}/${theme.motionVideo}`] ?? null : null
    const motionSoundUrl = theme.motionSound ? sounds[`./${pictureFolder}/${theme.motionSound}`] ?? null : null
    // a pack's HOME orbs in this theme's style: { ring, glow, images: { "<pack>.<orb>": "file.png" } }
    const orbs = orbsOf(theme.orbs, (file) => pictures[`./${pictureFolder}/${file}`] ?? null)
    return { ...theme, id: theme.id ?? folder, source: 'built-in', wallpaperUrl, usageReveal, loaderUrl, motionVideoUrl, motionSoundUrl, orbs }
  })
}

const COLOUR = /^#[0-9a-f]{3,8}$/i
// A theme's orbs block, checked: colours that are colours, each picture's address or null. Pure.
export function orbsOf(orbs, urlOf) {
  if (!orbs || typeof orbs !== 'object') return null
  const images = {}
  for (const [key, file] of Object.entries(orbs.images ?? {})) {
    if (/^[a-z0-9-]+\.[a-z0-9-]+$/.test(key) && typeof file === 'string') images[key] = urlOf(file)
  }
  // the orbs' size in px (his word, Dec 5 2026: "big like ram speedometer"), 64 to 240, else Castle's own
  const size = Number.isFinite(orbs.size) && orbs.size >= 64 && orbs.size <= 240 ? Math.round(orbs.size) : null
  return { ring: COLOUR.test(orbs.ring ?? '') ? orbs.ring : null, glow: COLOUR.test(orbs.glow ?? '') ? orbs.glow : null, size, images }
}

// Turns the core's list of dropped-in folders into themes and the reasons some could not be read.
export function fromUserFolders(entries) {
  const themes = []
  const broken = []
  for (const entry of entries) {
    if (entry.error || !entry.theme) {
      broken.push({ folder: entry.folder, error: entry.error ?? 'The theme could not be read.' })
    } else {
      const usageReveal = entry.theme.usageReveal?.low ? { ...entry.theme.usageReveal, lowUrl: entry.lowUrl ?? null } : entry.theme.usageReveal
      themes.push({ ...entry.theme, id: entry.theme.id ?? entry.folder, source: 'yours', wallpaperUrl: entry.wallpaperUrl, usageReveal, loaderUrl: entry.loaderUrl ?? null })
    }
  }
  return { themes, broken }
}

// A plain reason when a theme cannot be used, else null.
export function problemWith(theme) {
  if (!theme || typeof theme !== 'object') return 'The theme is empty.'
  if (!theme.id || !theme.name) return 'A theme needs an id and a name.'
  for (const key of Object.keys(theme.colors ?? {})) {
    if (!key.startsWith('--')) return `Colour names start with --, and "${key}" does not.`
  }
  if (theme.wallpaper && !theme.wallpaperUrl) return `The wallpaper ${theme.wallpaper} was not found.`
  if (theme.usageReveal?.low && !theme.usageReveal.lowUrl) return `The picture ${theme.usageReveal.low} was not found.`
  return null
}

// Picks the theme by id. A missing or broken one falls back to the default, then to plain, with a reason.
export function chooseTheme(all, id) {
  const wanted = all.find((t) => t.id === id)
  if (wanted && !problemWith(wanted)) return { theme: wanted, notice: '' }
  const reason = wanted ? problemWith(wanted) : id ? `The theme "${id}" was not found.` : ''
  const fallback = all.find((t) => t.id === DEFAULT_THEME_ID && !problemWith(t))
  if (fallback) return { theme: fallback, notice: reason ? `${reason} Showing ${fallback.name}.` : '' }
  return { theme: PLAIN, notice: reason || 'No theme could be read, so the plain look is showing.' }
}

// Only position keys pass, so a theme can place a widget but not restyle the page.
export function placeStyle(place = {}) {
  const style = {}
  for (const key of PLACE_KEYS) if (place[key] != null) style[key] = String(place[key])
  return style
}

let applied = []

export function applyTheme(theme) {
  const root = document.documentElement.style
  applied.forEach((name) => root.removeProperty(name))
  applied = []
  const set = (name, value) => {
    root.setProperty(name, String(value))
    applied.push(name)
  }
  for (const [name, value] of Object.entries(theme.colors ?? {})) set(name, value)
  // The chat panel sits in one place for every theme (TerminalPanel's own default); a theme's `panel`
  // is no longer applied, so changing theme never moves the panel to the other side.
  set('--wallpaper', theme.wallpaperUrl ? `url("${theme.wallpaperUrl}")` : 'none')
  set('--wallpaper-position', theme.wallpaperPosition ?? 'center')
}
