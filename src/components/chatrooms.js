// CHAT's three rooms (the Portfolio's E.159): a castle where only rulers gather, a banquet where lords
// assemble and a town for civilians. Up never, down always: a card enters its own room and every room
// below it. Pure helpers for the tabs, the landing room and which room a read belongs to.

export const CHAT_ROOM_KEY = 'castle.chat.room'
// a door with no room named is the Banquet (every Castle before the three rooms)
export const DEFAULT_ROOM = 'banquet'

// lowest first
export const ROOMS = [
  { key: 'square', name: 'Town Square', roster: 'IN THE TOWN SQUARE', closed: 'Open to every Library card' },
  { key: 'banquet', name: "Lord's Banquet", roster: "AT THE LORD'S BANQUET", closed: 'For Lords and Rulers' },
  { key: 'court', name: "Ruler's Court", roster: "IN THE RULER'S COURT", closed: 'Rulers only' },
]

const KEYS = ROOMS.map((r) => r.key)

/** A room's key as the doors take it, or null for one that is not a room. */
export function roomKey(room) {
  const key = String(room ?? '').trim().toLowerCase()
  return KEYS.includes(key) ? key : null
}

/** The room by key (the Banquet for none or an unknown one). */
export function roomInfo(key) {
  return ROOMS.find((r) => r.key === roomKey(key)) ?? ROOMS.find((r) => r.key === DEFAULT_ROOM)
}

/** The room a read, a line or an event belongs to: its `room`, else the Banquet. */
export function roomOf(item) {
  return roomKey(typeof item === 'string' ? item : item?.room) ?? DEFAULT_ROOM
}

/**
 * The rooms this card enters, lowest first: /me's `rooms` when it names any (the room's own word),
 * else the reader's list (room_rooms), else none known yet.
 */
export function openRooms(me, readerRooms = []) {
  const listed = Array.isArray(me?.rooms) ? me.rooms.map((r) => roomKey(r?.key)).filter(Boolean) : []
  const from = listed.length ? listed : (readerRooms ?? []).map(roomKey).filter(Boolean)
  return KEYS.filter((k) => from.includes(k))
}

/** The three tabs: each open (enterable) or a closed door with its one short line. */
export function roomTabs(open = []) {
  return ROOMS.map((r) => ({ ...r, open: open.includes(r.key) }))
}

/** Whether the member may speak in this room (/me's canPost; a room /me does not list is not refused here). */
export function canPostIn(me, key) {
  const row = Array.isArray(me?.rooms) ? me.rooms.find((r) => roomKey(r?.key) === key) : null
  return row ? row.canPost !== false : true
}

/**
 * Where CHAT lands: the room asked for or last shown when it is open, else the Banquet when open,
 * else the highest open room (a civilian: the Town Square). Nothing known yet: the Banquet.
 */
export function landingRoom(open = [], remembered = null) {
  const wanted = roomKey(remembered)
  if (wanted && open.includes(wanted)) return wanted
  if (!open.length || open.includes(DEFAULT_ROOM)) return DEFAULT_ROOM
  return KEYS.filter((k) => open.includes(k)).at(-1)
}

/** A room's refusal that means "this room is above your reach" - not a sign-out, the door stays open. */
export function roomClosedRefusal(reason) {
  return /not open to you/i.test(String(reason?.message ?? ''))
}

/** The ids in `added` newer than every id the room already held: what earns a tab its dot. */
export function newerLines(kept = [], added = []) {
  const newest = kept.reduce((most, l) => Math.max(most, Number(l?.id) || 0), 0)
  return kept.length ? added.filter((l) => (Number(l?.id) || 0) > newest) : []
}

/** The room last shown on this computer, or null. */
export function rememberedRoom(storage = globalThis.localStorage) {
  try {
    return roomKey(storage?.getItem(CHAT_ROOM_KEY))
  } catch {
    return null
  }
}

export function rememberRoom(key, storage = globalThis.localStorage) {
  const room = roomKey(key)
  if (!room) return
  try {
    storage?.setItem(CHAT_ROOM_KEY, room)
  } catch {
    // private window or blocked storage: CHAT simply lands in the Banquet next time
  }
}
