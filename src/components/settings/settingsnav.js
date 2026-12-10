// Settings' map (his redesign, Nov 28 2026, design settings-redesign-1): five sections in the sidebar -
// You · Rooms · Connect · Data · App - each holding a few pages shown as tabs on top. A page's
// subtitle is one line saying what lives there; `{companion}` is replaced with the companion's name.
// Every page id Castle opened before still opens (the ids are kept; a group that moved to another
// page is found through MOVED). See docs/settings-standard.md.

export const SETTINGS_SECTIONS = [
  {
    id: 'you',
    label: 'You',
    pages: [
      { id: 'companion', label: 'Companion', subtitle: 'Who {companion} is, what it thinks with, and its daily life.' },
      { id: 'chat', label: 'Chat', subtitle: 'The CHAT room, and {companion} in it.' },
      { id: 'quick', label: 'Quick actions', subtitle: "Your own buttons beside Save diary, typed into {companion}'s session." },
      { id: 'models', label: 'Models', subtitle: 'The model and effort each kind of session runs on.' },
    ],
  },
  {
    id: 'rooms',
    label: 'Rooms',
    pages: [
      { id: 'rooms', label: 'Library', subtitle: 'Every room: install, remove and update, and which ones show.' },
      { id: 'groups', label: 'Groups', subtitle: 'How APPS orders your rooms, and what your star shows.' },
      { id: 'look', label: 'Look', subtitle: 'The top bar, the look and the tabs.' },
      { id: 'widgets', label: 'Home', subtitle: 'What HOME shows, and how big.' },
    ],
  },
  {
    id: 'connect',
    label: 'Connect',
    pages: [
      { id: 'keys', label: 'Keys', subtitle: 'The keys for pictures, voice, songs and video.' },
      { id: 'comfy', label: 'ComfyUI', subtitle: 'Draw pictures with your own ComfyUI.' },
      { id: 'automations', label: 'Automations', subtitle: 'Programs your scheduled jobs may run.' },
      { id: 'link', label: 'Neural Link', subtitle: 'Notes your terminals leave each other on this computer.' },
    ],
  },
  {
    id: 'data',
    label: 'Data',
    pages: [
      { id: 'database', label: 'Database', subtitle: "Where {companion}'s memory lives, and the helpers." },
      { id: 'backup', label: 'Backup', subtitle: "{companion}'s memory kept safe on GitHub." },
      { id: 'environment', label: 'Environment', subtitle: "This computer's environment variables, yours and the machine's." },
    ],
  },
  {
    id: 'app',
    label: 'App',
    pages: [
      { id: 'startup', label: 'Start-up', subtitle: 'How Castle starts, minimises, draws and shows the time.' },
      { id: 'alerts', label: 'Alerts', subtitle: 'What Castle tells you about while you look elsewhere.' },
      { id: 'sentinel', label: 'Sentinel', subtitle: '{companion} keeping watch over this computer.' },
      { id: 'about', label: 'About', subtitle: 'The version, the licence and the people who made Castle.' },
    ],
  },
]

/** A group that moved to another page in the redesign: an old link 'rooms#top-bar' lands on 'look#top-bar'. */
export const MOVED = { 'rooms#groups': 'groups', 'rooms#top-bar': 'look', 'rooms#look': 'look', 'rooms#link': 'link' }

/** A group that was folded into another on its page: its old anchor opens the one that holds it now. */
export const FOLDED = { packs: 'library', 'your-rooms': 'library', 'make-rooms': 'library' }

export const SETTINGS_PAGES = SETTINGS_SECTIONS.flatMap((section) => section.pages.map((page) => ({ ...page, section: section.id })))

export const FIRST_PAGE = SETTINGS_PAGES[0].id

export function pageOf(id) {
  return SETTINGS_PAGES.find((page) => page.id === id) ?? SETTINGS_PAGES[0]
}

export function subtitleOf(id, companion = 'your companion') {
  return pageOf(id).subtitle.replaceAll('{companion}', companion)
}

/**
 * A deep link into Settings: 'chat#pictures' is the Chat page, scrolled to the row or group with the
 * id 'pictures'. A plain page id ('keys') opens the page at its top; anything unknown opens the
 * first page.
 */
export function parseTarget(target) {
  if (typeof target !== 'string' || !target.trim()) return { page: FIRST_PAGE, anchor: '' }
  const [rawPage, ...rest] = target.trim().split('#')
  const anchor = FOLDED[rest.join('#')] ?? rest.join('#')
  const page = MOVED[`${rawPage}#${anchor}`] ?? rawPage
  const known = SETTINGS_PAGES.some((p) => p.id === page)
  return { page: known ? page : FIRST_PAGE, anchor: known ? anchor : '' }
}

/** The section a page sits in. */
export function sectionOf(pageId) {
  return SETTINGS_SECTIONS.find((section) => section.pages.some((page) => page.id === pageId)) ?? SETTINGS_SECTIONS[0]
}

/** The section the sidebar moves to for a key (ArrowUp/ArrowDown wrap, Home/End), or null. */
export function stepSection(current, key) {
  return stepIn(SETTINGS_SECTIONS.map((section) => section.id), current, key)
}

/** The tab a section's tab row moves to for a key, within that section, or null. */
export function stepPage(current, key) {
  return stepIn(sectionOf(current).pages.map((page) => page.id), current, key)
}

function stepIn(ids, current, key) {
  const index = Math.max(0, ids.indexOf(current))
  if (key === 'ArrowDown' || key === 'ArrowRight') return ids[(index + 1) % ids.length]
  if (key === 'ArrowUp' || key === 'ArrowLeft') return ids[(index + ids.length - 1) % ids.length]
  if (key === 'Home') return ids[0]
  if (key === 'End') return ids[ids.length - 1]
  return null
}
