// TECH TREE's pure parts (Knowledge as Currency): where each chip sits on the board, the lines
// between them, and what a chip says. Since his word of Nov 28 (E.148) the tree holds only Castle
// technology, never books: a chip is a room of a ruler's group. A chip's row comes only from what it
// needs first (no level numbers): the roots on top, each one row below the deepest chip it needs.

/**
 * Rows for the books of one view: ref -> row (0 = top). Only requirements inside the view set a
 * row; a requirement outside it still locks the book, but the chip says that, not its place. A
 * circle in the requirements never hangs the board: a book met twice on one chain stops the walk.
 */
export function rowsOf(books = []) {
  const byRef = new Map(books.map((b) => [b.ref, b]))
  const rows = new Map()
  const depth = (ref, chain) => {
    if (rows.has(ref)) return rows.get(ref)
    if (chain.has(ref)) return 0
    chain.add(ref)
    const inside = (byRef.get(ref)?.requires ?? []).filter((r) => r !== ref && byRef.has(r))
    const row = inside.length ? 1 + Math.max(...inside.map((r) => depth(r, chain))) : 0
    chain.delete(ref)
    rows.set(ref, row)
    return row
  }
  for (const b of books) depth(b.ref, new Set())
  return rows
}

/**
 * The board's places: { ref: { row, col } } and the widest row's count. Within a row, books sit in
 * the order of the average column of what they need (so the lines cross as little as possible),
 * then by title.
 */
export function placesOf(books = []) {
  const rows = rowsOf(books)
  const byRow = new Map()
  for (const b of books) {
    const r = rows.get(b.ref) ?? 0
    if (!byRow.has(r)) byRow.set(r, [])
    byRow.get(r).push(b)
  }
  const places = {}
  let width = 0
  for (const r of [...byRow.keys()].sort((a, b) => a - b)) {
    const row = byRow.get(r)
    const pull = (b) => {
      const cols = (b.requires ?? []).map((q) => places[q]?.col).filter((c) => c !== undefined)
      return cols.length ? cols.reduce((s, c) => s + c, 0) / cols.length : Infinity
    }
    row.sort((a, b) => pull(a) - pull(b) || String(a.title).localeCompare(String(b.title)))
    row.forEach((b, col) => (places[b.ref] = { row: r, col, of: row.length }))
    width = Math.max(width, row.length)
  }
  const height = byRow.size ? Math.max(...byRow.keys()) + 1 : 0
  return { places, width, height }
}

/** One line per requirement inside the view: { from: required ref, to: the book that needs it }. */
export function edgesOf(books = [], places = {}) {
  const edges = []
  for (const b of books) for (const r of b.requires ?? []) if (r !== b.ref && places[r] && places[b.ref]) edges.push({ from: r, to: b.ref })
  return edges
}

/** "100 points", "1 point", "Free". */
export function priceWords(points) {
  if (points === 0) return 'Free'
  if (typeof points !== 'number') return ''
  return `${points.toLocaleString('en-US')} ${points === 1 ? 'point' : 'points'}`
}

// A planet of the sky opens here (his rule, Nov 28: "planet is a group of technology"): the group is a
// tab of the tree, each of its rooms a chip, and a room's smaller technologies are researched from the
// panel under the board.

/** The tab key of a ruler's group. */
export const skyKey = (ruler, group) => `sky:${ruler?.id ?? ''}:${group?.key ?? ''}`

/** The group's tab: { key, label: "Kiyoraka > Create", count, sky: true }. */
export function skyTab(ruler, group) {
  const rooms = (group?.rooms ?? []).filter((r) => !r.private)
  return { key: skyKey(ruler, group), label: `${ruler?.name ?? 'A ruler'} \u203a ${group?.label || 'Group'}`, count: rooms.length, sky: true }
}

/**
 * The group's rooms as chips: a room is a technology on the board, placed after the rooms of the
 * same group it requires; its smaller technologies' titles are searchable. A hidden room is not shown.
 */
export function skyChips(group) {
  const rooms = (group?.rooms ?? []).filter((r) => !r.private)
  const keys = new Set(rooms.map((r) => r.key))
  return rooms.map((r) => ({
    ref: `room:${r.key}`,
    title: r.label,
    subtitle: (r.items ?? []).map((t) => t.title).join(' '),
    requires: (r.requires ?? []).filter((k) => keys.has(k) && k !== r.key).map((k) => `room:${k}`),
    state: 'available',
    room: r,
  }))
}

const KIND_WORDS = { theme: 'Theme', world: 'World', skill: 'Skill', workflow: 'Workflow', technology: 'Technology' }

/** What a smaller technology is, in words: "Workflow · 4 blocks", "Skill". */
export function techKindWords(item) {
  const kind = KIND_WORDS[item?.kind] ?? 'Technology'
  return Number.isFinite(item?.blocks) && item.kind === 'workflow' ? `${kind} \u00b7 ${item.blocks} ${item.blocks === 1 ? 'block' : 'blocks'}` : kind
}

/** What a chip's state is called on its title. */
export const STATE_LABELS = { owned: 'Yours', available: 'Ready', locked: 'Waiting' }

/**
 * The member's own ruler in the sky: the one whose id or name is the GitHub login on their card
 * (case does not matter), or null - not signed in, no GitHub linked, or not a ruler yet.
 */
export function myRuler(universe, login) {
  const who = String(login ?? '').trim().toLowerCase()
  if (!who) return null
  for (const g of universe?.galaxies ?? []) {
    const r = g.rulers.find((x) => x.id.toLowerCase() === who || x.name.toLowerCase() === who)
    if (r) return r.state === 'dwarf' || r.forming ? null : r
  }
  return null
}

/** The tree's tabs: each of my groups that is not hidden, then the opened ruler's group when it is not one of mine. */
export function treeTabs(mine, opened) {
  const tabs = (mine?.groups ?? []).filter((g) => !g.private).map((g) => ({ ...skyTab(mine, g), ruler: mine, group: g }))
  if (opened?.ruler && opened?.group && !tabs.some((t) => t.key === skyKey(opened.ruler, opened.group))) {
    tabs.push({ ...skyTab(opened.ruler, opened.group), ruler: opened.ruler, group: opened.group })
  }
  return tabs
}

/** The My tech tab's key: the first tab of a ruler's tree (Stage 4). */
export const MY_TECH = 'my-tech'

const KIND_ORDER = ['theme', 'world', 'skill', 'workflow']
const KIND_PLURAL = { theme: 'Themes', world: 'Worlds', skill: 'Skills', workflow: 'Workflows' }

/**
 * What a ruler made, grouped by kind in a fixed order, each with its offer state:
 * [{ kind, label, items: [{ ...item, state: 'private' | 'review' | 'sale' | 'paused' }] }].
 * `listings` (the Portfolio's, once it answers) maps "kind:id" -> state; anything not listed is private.
 */
export function myTechGroups(items = [], listings = {}) {
  return KIND_ORDER.map((kind) => ({
    kind,
    label: KIND_PLURAL[kind],
    items: items.filter((t) => t.kind === kind).map((t) => {
      const l = listings[`${t.kind}:${t.id}`]
      return { ...t, state: (typeof l === 'string' ? l : l?.state) ?? 'private', offerId: l?.id ?? null, note: l?.note ?? '' }
    }),
  })).filter((g) => g.items.length)
}

/** An offer state in words. `private`: not offered; `approved`: approved and switched off. */
export const OFFER_WORDS = { private: 'Private', review: 'In review', approved: 'Approved, off sale', sale: 'On sale', paused: 'Paused', rejected: 'Rejected' }

const SERVER_STATE = { pending: 'review', private: 'approved', 'on-sale': 'sale', paused: 'paused', rejected: 'rejected' }

/** The Portfolio's offers/mine as "kind:itemRef" -> { state, id, note }. */
export function offerStates(mine = []) {
  const out = {}
  for (const o of mine ?? []) {
    if (!o?.kind || !o?.itemRef) continue
    out[`${o.kind}:${o.itemRef}`] = { state: SERVER_STATE[o.status] ?? 'review', id: o.id, note: o.note ?? '' }
  }
  return out
}

/** The From rulers tab's key: every ruler's technology from the Portfolio, open to every member. */
export const FROM_RULERS = 'from-rulers'

const ROOM_OF = { theme: 'THEME', world: 'WORLD', skill: "your companion's skills", workflow: 'STUDIO' }

/** Where a researched item lands, in words. */
export function landsIn(kind) {
  return ROOM_OF[kind] ?? 'Castle'
}

/**
 * The buttons a ruler's item offers: [{ act: 'install' | 'points' | 'money' | 'report', label }].
 * Owned: install, and "It does not start". A gift: free. Points / money / either by the ruler's choice.
 */
export function researchButtons(item) {
  if (!item) return []
  if (item.owned) return [{ act: 'install', label: 'Install' }, { act: 'report', label: 'It does not start' }]
  if (item.locked) return []
  if (item.gift) return [{ act: 'points', label: 'Get it free' }]
  const out = []
  if (item.paidBy === 'points' || item.paidBy === 'either') out.push({ act: 'points', label: `Research (${Number(item.pointsPrice ?? 0).toLocaleString('en-US')} points)` })
  if (item.paidBy === 'money' || item.paidBy === 'either') out.push({ act: 'money', label: `Buy for $${Number(item.buyerPaysUsd ?? 0).toFixed(2)}` })
  return out
}

/**
 * What Research does for a thing of the sky (Stage 5): his pack through the shelf (`pack:<id>`), a free
 * thing (a gift, or an ended star's) taken at once, a points price researched with points, a money-only
 * thing (no price) bought in the browser. { how: 'pack' | 'points' | 'money', label, id }.
 */
export function skyResearch(item) {
  const id = String(item?.id ?? '')
  if (id.startsWith('pack:')) return { how: 'pack', label: item.price ? `Research (${Number(item.price).toLocaleString('en-US')} points)` : 'Install', id: id.slice(5) }
  if (item?.price === 0) return { how: 'points', label: 'Get it free', id }
  if (Number.isFinite(item?.price)) return { how: 'points', label: `Research (${Number(item.price).toLocaleString('en-US')} points)`, id }
  return { how: 'money', label: 'Buy', id }
}
