// Settings > Rooms > Library (his redesign, Nov 28 2026; the look is game-library-2): every room in one
// list - the rooms that come with Castle and the packs - each saying what it is. The pure parts.
// Every room but the house can be removed (his word, Nov 30 2026): a room that needs it goes too,
// after a popup that lists everything first; the member's things in a room always stay.

/** The house: rooms that always stay and have no Remove (Settings is the page itself). */
export const CORE_ROOMS = [
  { id: 'home', label: 'HOME', line: 'Your home screen. It is always part of Castle.' },
  { id: 'launcher', label: 'APPS', line: 'Every room, in your groups. It is always part of Castle.' },
]

/** What Focus on development keeps besides the house. */
export const FOCUS_KEEP = ['dev', 'projects']

/** The line every built-in room's panel says about the member's things. */
export const STAYS_LINE = 'Your pages, songs and pictures stay. Adding a room back finds them.'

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
/** The words on a room this member's type does not open (the Portfolio's E.154): "Not open for Lords". */
export function closedWords(type, traveller) {
  const who = traveller ? 'Travellers' : { CIVILIAN: 'Civilians', LORD: 'Lords', RULER: 'Rulers' }[type] ?? 'your type'
  return `Not open for ${who}`
}

/** Whose seal a pack carries (packs.rs Tier): Kiyo's, a ruler's he approved, or none (its maker's own test). */
export function sealOf(p) {
  if (p?.sealed || p?.sealedBy === 'kiyo') return { text: 'Sealed by Kiyo', tone: 'sealed' }
  if (p?.sealedBy) return { text: `Sealed by ${p.sealedBy}`, tone: 'ruler' }
  return { text: 'Unsealed - yours only', tone: 'unsealed' }
}

export function badgeOf(entry) {
  if (!entry) return { text: '', tone: '' }
  if (entry.kind === 'carried') return sealOf(entry.pack)
  if (entry.kind !== 'pack') return { text: 'Part of Castle', tone: 'core' }
  const p = entry.pack
  if (p.holdsData) return { text: 'Locked - holds your data', tone: 'locked' }
  if (!p.ok) return { text: 'Needs attention', tone: 'problem' }
  return sealOf(p)
}

/** A room that may come off: any built-in room still installed, or a pack that holds no records. */
export function canRemove(entry) {
  if (entry?.kind === 'builtin') return entry.shown !== false
  return entry?.kind === 'pack' && !entry.pack.holdsData
}

/** A built-in room the member removed: it waits under Available with Add back. */
export function isRemovedRoom(entry) {
  return entry?.kind === 'builtin' && entry.shown === false
}

/**
 * The popup's words for one removal (rooms.rs Effect): what goes too, what keeps working with less,
 * the downloads deleted, the title and the button. `labelOf(id)` names a room.
 */
export function removalWords(effect, labelOf = (id) => String(id).toUpperCase()) {
  const name = (t) => (t.pack ? `${t.label} (pack)` : labelOf(t.id))
  const room = labelOf(effect?.room ?? '')
  const goes = (effect?.goes ?? []).map((t) => `${name(t)} needs ${labelOf(t.because)}, so it goes too.`)
  const uses = (effect?.uses ?? []).map((t) => `${name(t)} uses ${labelOf(t.because)}. It keeps working, with less.`)
  const downloads = (effect?.downloads ?? []).map((d) => [d.what, sizeWords(d.bytes)].filter(Boolean).join(', '))
  const count = 1 + (effect?.goes ?? []).length
  return { title: `Remove ${room}?`, goesTitle: 'Also removed', goes, uses, downloads, stays: STAYS_LINE, button: count === 1 ? `Remove ${room}` : `Remove ${count} rooms` }
}

/** The popup's words for adding a room back that needs others: they come back with it. */
export function additionWords(effect, labelOf = (id) => String(id).toUpperCase()) {
  const room = labelOf(effect?.room ?? '')
  const goes = (effect?.goes ?? []).map((t) => `Adding ${room} also adds back ${labelOf(t.id)}.`)
  const count = 1 + goes.length
  return { title: `Add ${room} back?`, goesTitle: 'Also added back', goes, uses: [], downloads: [], stays: '', button: count === 1 ? `Add ${room} back` : `Add ${count} rooms back` }
}

/** The ids everything that goes (the member confirms exactly these). */
export function confirmedIds(effect) {
  return (effect?.goes ?? []).map((t) => t.id)
}

/** Focus on development: every installed built-in room except DEV, PROJECTS and the house. */
export function focusRooms(builtIn = [], rooms = {}) {
  return builtIn.map((r) => r.id).filter((id) => !FOCUS_KEEP.includes(id) && rooms?.[id] !== false)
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

/** The list for one tab: Installed holds every room still there; Available the built-in rooms removed and the carried packs not installed; Updates the newer ones. */
export function entriesFor(tab, entries, carried = []) {
  if (tab === 'installed') return entries.filter((e) => !isRemovedRoom(e))
  if (tab === 'available') return [...entries.filter(isRemovedRoom), ...carried.filter((c) => !c.installed).map((c) => carriedEntry(c, false))]
  return carried.filter((c) => c.installed && isNewer(c.version, c.installed)).map((c) => carriedEntry(c, true))
}

/**
 * The rooms that can come down: the shelf's packs (from the Portfolio) and, in a developer build, the
 * carried folders - one per id, the shelf's first. A shelf pack keeps its price, state and waits.
 */
export function downloadable(shelf = [], carried = []) {
  const fromShelf = shelf.map((p) => ({ ...p, size: p.sizeBytes ?? p.size ?? 0, source: 'shelf' }))
  const ids = new Set(fromShelf.map((p) => p.id))
  return [...fromShelf, ...carried.filter((c) => !ids.has(c.id)).map((c) => ({ ...c, source: 'carried' }))]
}

/**
 * What the button of a room that can come down does: { act: 'install' | 'research' | 'none', label, why }.
 * Owned or free: install (or update). Points not yet owned: research, then it comes down. Waiting for
 * another technology: nothing until that one is researched. Money waits for Stage 4.
 */
export function downAction(c, update = false) {
  const go = update ? 'Update' : 'Install'
  if (!c || c.source !== 'shelf') return { act: 'install', label: go, why: '' }
  if (c.state === 'locked' || (c.waitingFor ?? []).length) {
    const first = (c.waitingFor ?? []).join(' and ') || 'another technology'
    return { act: 'none', label: go, why: `Research ${first} first.` }
  }
  if (c.owned || c.state === 'owned' || c.state === 'free' || c.price?.kind === 'free') return { act: 'install', label: go, why: '' }
  if (c.price?.kind === 'points') return { act: 'research', label: `Research (${Number(c.price.points ?? 0).toLocaleString('en-US')} points)`, why: '' }
  return { act: 'none', label: go, why: 'Selling with money opens later.' }
}
