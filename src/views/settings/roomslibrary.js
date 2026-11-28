// Settings > Rooms > Library (his redesign, Nov 28 2026; the look is game-library-2): every room in one
// list - the rooms that come with Castle and the packs - each saying what it is. The pure parts.

/** Rooms that always stay and have no switch: the core of Castle. */
export const CORE_ROOMS = [
  { id: 'home', label: 'HOME', line: 'Your home screen. It always stays.' },
  { id: 'launcher', label: 'APPS', line: 'Every room, in your groups. It always stays.' },
  { id: 'browser', label: 'BROWSER', line: 'The web, inside Castle. It always stays.' },
  { id: 'artifacts', label: 'ARTIFACTS', line: 'The pages your companion makes. It always stays.' },
]

// the member's own keys a pack may say it needs (packs.rs SERVICE_KEYS)
const KEY_LABELS = { openai: 'ChatGPT (OpenAI)', seedance: 'Seedance', suno: 'Suno', elevenlabs: 'ElevenLabs', 'google-safe-browsing': 'Google Safe Browsing' }

/**
 * Every room as the library lists it: [{ key, kind: 'core' | 'builtin' | 'pack', id, label, line, tip,
 * shown (true/false for a room with a switch, null otherwise), pack }]. Core first, then Castle's own
 * rooms, then the packs.
 */
export function libraryEntries(builtIn = [], packs = [], rooms = {}) {
  return [
    ...CORE_ROOMS.map((r) => ({ key: `core:${r.id}`, kind: 'core', id: r.id, label: r.label, line: r.line, tip: '', shown: null, pack: null })),
    ...builtIn.map((r) => ({ key: `room:${r.id}`, kind: 'builtin', id: r.id, label: r.label, line: r.line ?? '', tip: r.tip ?? '', shown: rooms?.[r.id] !== false, pack: null })),
    ...packs.map((p) => ({ key: `pack:${p.id}`, kind: 'pack', id: p.id, label: p.room?.label || p.name, line: '', tip: '', shown: null, pack: p })),
  ]
}

/** What a room is, on its row and its panel: { text, tone }. */
export function badgeOf(entry) {
  if (!entry) return { text: '', tone: '' }
  if (entry.kind === 'carried') return entry.pack.sealed ? { text: 'Sealed by Kiyo', tone: 'sealed' } : { text: '', tone: '' }
  if (entry.kind !== 'pack') return { text: 'Part of Castle', tone: 'core' }
  const p = entry.pack
  if (p.holdsData) return { text: 'Locked - holds your data', tone: 'locked' }
  if (!p.ok) return { text: 'Needs attention', tone: 'problem' }
  if (p.sealed) return { text: 'Sealed by Kiyo', tone: 'sealed' }
  return { text: '', tone: '' }
}

/** A pack that may come off: not one that holds the member's records. */
export function canRemove(entry) {
  return entry?.kind === 'pack' && !entry.pack.holdsData
}

/** One thing a pack needs, in words: "Your Suno key", "Technology: calendar", "Castle 0.9.0". */
export function needWords(need) {
  if (need?.key) return `Your ${KEY_LABELS[need.key] ?? need.key} key`
  if (need?.technology) return `Technology: ${need.technology}`
  if (need?.castle) return `Castle ${need.castle}`
  return ''
}

/** What removing a room means for the rooms that lean on it, one line each. */
export function removeWarnings(dependents, name) {
  const lines = []
  for (const n of dependents?.need ?? []) lines.push(`${n} needs ${name}. ${n} will stop opening until ${name} is back.`)
  for (const u of dependents?.uses ?? []) lines.push(`${u} uses ${name}. It keeps working, with less.`)
  return lines
}

/** "2.1 MB", "84 KB"; "" when unknown. */
export function sizeWords(bytes) {
  if (!bytes) return ''
  return bytes >= 1024 * 1024 ? `${(bytes / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`
}

/** A newer version than the one installed: '1.2.0' over '1.1.9'. */
export function isNewer(version, than) {
  const parts = (v) => String(v ?? '').split('.').map((n) => parseInt(n, 10) || 0)
  const a = parts(version)
  const b = parts(than)
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    if ((a[i] ?? 0) !== (b[i] ?? 0)) return (a[i] ?? 0) > (b[i] ?? 0)
  }
  return false
}

/** A carried pack as a library entry: one that can be installed, or updated. */
function carriedEntry(c, update) {
  const pack = { ...c, ok: true, holdsData: false, problem: null }
  return { key: `${update ? 'update' : 'carried'}:${c.id}`, kind: 'carried', id: c.id, label: c.room?.label || c.name, line: '', tip: '', shown: null, pack, update }
}

/** The list for one tab: Installed holds every room; Available the carried packs not installed; Updates the newer ones. */
export function entriesFor(tab, entries, carried = []) {
  if (tab === 'installed') return entries
  if (tab === 'available') return carried.filter((c) => !c.installed).map((c) => carriedEntry(c, false))
  return carried.filter((c) => c.installed && isNewer(c.version, c.installed)).map((c) => carriedEntry(c, true))
}
