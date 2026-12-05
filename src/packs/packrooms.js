// Rooms that came as packs (the loader): each installed pack becomes a tab of its own, after Castle's
// built-in rooms; the launcher puts a room it does not group under More. Pure, tested.

const PREFIX = 'pack-'

/** The tabs the installed packs make: [{ id: 'pack-<id>', label, pack }]; one that will not start still shows, so its room can say why. */
export function packTabsOf(list = []) {
  return (list ?? [])
    .filter((p) => p && typeof p.id === 'string' && p.id)
    .map((p) => ({ id: PREFIX + p.id, label: String(p.room?.label || p.name || p.id).toUpperCase(), pack: p.id, ...(p.room?.group ? { group: p.room.group } : {}) }))
}

/** Is this room a pack's? */
export function isPackRoom(id) {
  return typeof id === 'string' && id.startsWith(PREFIX) && id.length > PREFIX.length
}

/** The pack's own id from its room's id. */
export function packIdOf(room) {
  return isPackRoom(room) ? room.slice(PREFIX.length) : ''
}

/**
 * The shelf packs a client edition fetches by itself at sign-in (his word, Dec 5 2026: "when izwan sign
 * in, also show it"): held by the account (its id in the account's list), owned or free, and not
 * installed here at the shelf's version. A priced or locked pack stays a choice in Settings. Pure.
 */
export function packsToFetch(shelf = [], rooms = []) {
  const held = new Set(rooms ?? [])
  return (shelf ?? [])
    .filter((p) => p && typeof p.id === 'string' && held.has(p.id) && ['owned', 'free'].includes(p.state) && p.installed !== p.version)
    .map((p) => p.id)
}
