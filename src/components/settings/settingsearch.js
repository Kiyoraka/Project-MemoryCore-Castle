// Search settings (his redesign, Nov 28 2026): every group title and row label, read from the panes'
// own files, so a new setting is found without a list to keep. A result opens its row through the
// deep link (page#anchor), the same way other rooms open Settings.
import { SETTINGS_PAGES, pageOf } from './settingsnav.js'

// the file a pane lives in -> the page it shows on (a file that holds several pages names them per group)
export const PANE_PAGES = {
  'settings/CompanionPane.vue': 'companion',
  'settings/LaunchPane.vue': 'companion',
  'settings/ChatPane.vue': 'chat',
  'settings/VideoPane.vue': 'keys',
  'settings/KeysPane.vue': 'keys',
  'settings/VoicePane.vue': 'keys',
  'settings/EnvironmentPane.vue': 'environment',
  'AlertsPane.vue': 'alerts',
  'SentinelSettings.vue': 'sentinel',
  'ComfySettings.vue': 'comfy',
  'WidgetsView.vue': 'widgets',
}

// files holding groups of several pages: the group's id -> its page
export const GROUP_PAGES = {
  // RoomsPane.vue
  library: 'rooms',
  groups: 'groups',
  'top-bar': 'look',
  look: 'look',
  link: 'link',
  // SettingsView.vue
  programs: 'automations',
  buttons: 'quick',
  add: 'quick',
  helpers: 'database',
  'memory-db': 'database',
  backup: 'backup',
  start: 'startup',
  clock: 'startup',
  drawing: 'startup',
  castle: 'about',
  credits: 'about',
}

const attr = (tag, name) => tag.match(new RegExp(`\\s${name}="([^"]+)"`))?.[1] ?? ''

/** The tags of one file in order: [{ kind: 'group' | 'row', id, text, more }]. Static words only. */
export function tagsOf(source) {
  const out = []
  const start = /<Setting(Group|Row)\b/g
  let m
  while ((m = start.exec(source))) {
    const rest = source.slice(m.index, m.index + 1200)
    // the tag ends at a '>' that is not part of '=>', followed by a line end or another tag
    const end = rest.search(/[^=]>(\s*\n|\s*<)/)
    const tag = end < 0 ? rest : rest.slice(0, end + 2)
    const kind = m[1] === 'Group' ? 'group' : 'row'
    out.push({ kind, id: attr(tag, 'id'), text: attr(tag, kind === 'group' ? 'title' : 'label'), more: attr(tag, kind === 'group' ? 'note' : 'description') })
  }
  return out
}

/** The index of every searchable setting: [{ page, anchor, label, group, more }]. `files`: path -> source, or its tags. */
export function buildIndex(files) {
  const index = []
  for (const [path, source] of Object.entries(files)) {
    const name = Object.keys(PANE_PAGES).find((k) => path.endsWith(k)) ?? ''
    const filePage = PANE_PAGES[name] ?? ''
    let group = { id: '', text: '', page: filePage }
    for (const t of typeof source === 'string' ? tagsOf(source) : source) {
      if (t.kind === 'group') {
        group = { id: t.id, text: t.text, page: GROUP_PAGES[t.id] ?? filePage }
        if (group.page && t.text) index.push({ page: group.page, anchor: t.id, label: t.text, group: '', more: t.more })
      } else if (group.page && t.text) {
        index.push({ page: group.page, anchor: t.id || group.id, label: t.text, group: group.text, more: t.more })
      }
    }
  }
  return index.filter((e) => SETTINGS_PAGES.some((p) => p.id === e.page))
}

/** The best matches for a search: every word must be found; a label match ranks above its group or line. */
export function searchSettings(index, query, limit = 8) {
  const words = String(query ?? '').toLowerCase().split(/\s+/).filter(Boolean)
  if (!words.length) return []
  const scored = []
  for (const e of index) {
    const page = pageOf(e.page).label
    const hay = `${e.label} ${e.group} ${page} ${e.more}`.toLowerCase()
    if (!words.every((w) => hay.includes(w))) continue
    const label = e.label.toLowerCase()
    const score = words.reduce((n, w) => n + (label.startsWith(w) ? 4 : label.includes(w) ? 2 : 0), 0)
    scored.push({ ...e, page: e.page, pageLabel: page, score })
  }
  return scored.sort((a, b) => b.score - a.score || a.label.localeCompare(b.label)).slice(0, limit)
}
