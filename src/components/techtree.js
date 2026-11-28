// TECH TREE's pure parts (Knowledge as Currency, Stage 2): where each book sits on the board, the
// lines between them, and what a chip says. A book's row comes only from what it needs first (no
// level numbers): the roots on top, each book one row below the deepest book it needs.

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

/** What a chip's state is called on the legend and in the panel. */
export const STATE_LABELS = { owned: 'Yours', free: 'Free', available: 'Ready', locked: 'Waiting', unpriced: 'Not in the tree yet', signin: 'Sign in' }

/**
 * Whether RESEARCH can be pressed for `book`, and if not, why: { can, why }.
 * `tree` = { researchOpen, balance, signedIn }; `byRef` = ref -> book (for the waited-for titles).
 */
export function researchState(book, tree = {}, byRef = new Map()) {
  if (!book) return { can: false, why: '' }
  const title = (r) => byRef.get(r)?.title || String(r).split('/').pop()
  switch (book.state) {
    case 'owned':
      return { can: false, why: 'This book is yours.' }
    case 'free':
      return { can: false, why: 'This book is free - read it in the Spiral Library.' }
    case 'signin':
      return { can: false, why: 'Sign in with your Library card to research.' }
    case 'unpriced':
      return { can: false, why: 'This book is not in the tree yet.' }
    case 'locked': {
      const waits = book.waitingFor?.length ? book.waitingFor : book.requires ?? []
      return { can: false, why: waits.length ? `Research ${waits.map(title).join(' and ')} first.` : 'This book is waiting.' }
    }
  }
  if (!tree.researchOpen) return { can: false, why: 'Research opens soon.' }
  if (typeof tree.balance === 'number' && typeof book.pointsPrice === 'number' && tree.balance < book.pointsPrice) {
    return { can: false, why: `You need ${(book.pointsPrice - tree.balance).toLocaleString('en-US')} more points.` }
  }
  return { can: true, why: '' }
}

/** The shelves that have books in the tree, in the Portfolio's order: [{ key, label, count }]. */
export function shelfTabs(books = [], shelves = []) {
  const counts = new Map()
  for (const b of books) counts.set(b.shelf, (counts.get(b.shelf) ?? 0) + 1)
  const known = shelves.filter((s) => counts.has(s.key)).map((s) => ({ key: s.key, label: s.label || s.key, count: counts.get(s.key) }))
  const rest = [...counts.keys()].filter((k) => !shelves.some((s) => s.key === k)).map((k) => ({ key: k, label: String(k || 'general').replace(/[-_]/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase()), count: counts.get(k) }))
  return [...known, ...rest]
}

/** "1.2 MB", "84 KB" from bytes; "" when unknown. */
export function sizeWords(bytes) {
  if (!bytes) return ''
  return bytes >= 1024 * 1024 ? `${(bytes / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`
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
