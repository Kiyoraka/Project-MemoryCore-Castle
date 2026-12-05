// A star's own facts for the sky (Stage 5, the Portfolio's E.151): the country its ruler declares and
// the groups their own Castle arranges. Pure parts.
import { GROUPS, groupOfRoom, groupsOf } from '../launcher.js'

// a room's public name where its id is not enough
const ROOM_LABELS = { myprofile: 'My profile', apps: 'Desktop', music: 'Music studio', home: 'Home', chat: 'Chat' }
const NOT_COUNTRIES = new Set(['EU', 'EZ', 'UN', 'QO', 'XA', 'XB', 'ZZ', 'AA', 'XK'])

/** Every country (ISO 3166-1 alpha-2) with its name in `lang`, sorted by name. */
export function countries(lang = 'en') {
  let names
  try {
    names = new Intl.DisplayNames([lang, 'en'], { type: 'region', fallback: 'none' })
  } catch {
    return []
  }
  const out = []
  const A = 65
  for (let i = 0; i < 26; i++) {
    for (let j = 0; j < 26; j++) {
      const code = String.fromCharCode(A + i, A + j)
      if (NOT_COUNTRIES.has(code)) continue
      const name = names.of(code)
      if (name && name !== code) out.push({ code, name })
    }
  }
  return out.sort((a, b) => a.name.localeCompare(b.name))
}

/** The computer's own region, as its locale says ("en-MY" -> MY), or '' (nothing leaves the computer). */
export function regionOf(locales = []) {
  for (const l of locales) {
    const m = /[-_]([A-Z]{2})(?:$|[-_.@])/.exec(String(l ?? ''))
    if (m && !NOT_COUNTRIES.has(m[1])) return m[1]
  }
  return ''
}

const keyOf = (id) => String(id ?? '').toLowerCase().replace(/[^a-z0-9_-]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 64) || 'room'

/** A label the sky may show: plain text, 1 to 40 letters, no markup and no web address (the contract's rule). */
export function skyLabel(label, fallback) {
  const plain = String(label ?? '').replace(/[<>]/g, '').trim()
  const bad = !plain || /https?:|www\.|\.[a-z]{2,}\//i.test(plain)
  const words = bad ? String(fallback ?? 'Room') : plain
  return words.slice(0, 40)
}

function roomLabel(id) {
  return ROOM_LABELS[id] ?? String(id).charAt(0).toUpperCase() + String(id).slice(1)
}

/**
 * The arrangement the sky shows for a ruler: their groups (Castle's five when they arranged none), each
 * with its rooms, hidden ones private. `packRooms`: [{ id, label, group }] of installed packs. `only`: an
 * edition's star carries only the rooms its account holds (HOME and its list), and a group left empty
 * is not sent; without it every room is there, as before.
 */
export function starArrangement(arrangement = {}, packRooms = [], only = null) {
  const hidden = new Set(arrangement?.hidden ?? [])
  const held = Array.isArray(only) ? new Set(only) : null
  const rooms = [
    ...GROUPS.flatMap((g) => g.rooms.map((id) => ({ id, label: roomLabel(id) }))),
    ...packRooms.map((p) => ({ id: p.id, label: p.label, group: p.group })),
  ]
    .filter((r, i, all) => all.findIndex((x) => x.id === r.id) === i)
    .filter((r) => !held || held.has(r.id))
  return {
    groups: groupsOf(arrangement)
      .filter((g) => !held || rooms.some((r) => groupOfRoom(r, arrangement) === g.id))
      .slice(0, 50)
      .map((g) => ({
        key: keyOf(g.id),
        label: skyLabel(g.label, roomLabel(g.id)),
        private: hidden.has(g.id),
        rooms: rooms
          .filter((r) => groupOfRoom(r, arrangement) === g.id)
          .map((r) => ({ key: keyOf(r.id), label: skyLabel(r.label, roomLabel(r.id)), private: hidden.has(r.id), requires: [] })),
      })),
  }
}

let editionStarSent = false
/**
 * An edition account is a star whether or not it is a ruler (his word, Dec 5 2026): once a session, when
 * LIBRARY's Tech tree or Space tech opens, it sends the rooms it holds and, when it never declared a
 * country, this computer's region. `api`: { techStar, techStarCountry, techStarArrangement, getSettings }.
 */
export async function sendEditionStar(only, api, locales = []) {
  if (editionStarSent || !Array.isArray(only)) return false
  editionStarSent = true
  try {
    const star = await api.techStar().catch(() => null)
    const declared = star && typeof star.country === 'string' && (star.country || star.savedAt)
    if (!declared) {
      const region = regionOf(locales)
      if (region) await api.techStarCountry(region).catch(() => {})
    }
    const settings = await api.getSettings().catch(() => null)
    await api.techStarArrangement(starArrangement(settings?.roomGroups ?? {}, [], only))
    return true
  } catch {
    return false
  }
}

/** For tests: forget that this session already sent the star. */
export function resetEditionStar() {
  editionStarSent = false
}
