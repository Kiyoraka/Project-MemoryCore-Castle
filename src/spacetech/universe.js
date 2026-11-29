// SPACE TECH's one reader of the universe (Knowledge as Currency, Stage 5's scene). Every part of the
// sky reads the universe through readUniverse, so when the Portfolio's universe door arrives (and
// Stage 4 settles what a ruler is) only this file changes. Today the sky reads sample-universe.json.
//
// The sky's rules as he settled them (Nov 28, 9:28 and 11:55 AM; his castle, his rule):
//   universe -> galaxies: one per country a ruler declared, and Wanderers for those who did not say
//   galaxy   -> rulers: each a sun (shining, or a white dwarf that stays still; forming = on the way),
//               travelling at a pace from their commits of the last year
//   ruler    -> groups: as their own Castle arranges its rooms (a hidden one shows dark and unnamed)
//   group    -> rooms: each room is a planet (a new room is a new planet)
//   room     -> what was made for it: themes, worlds, skills and workflows of more than five blocks
//               are moons; a workflow of five blocks or fewer is an asteroid
// Books are not in the sky.

export const WANDERERS = { key: '', label: 'Wanderers' }
/** A workflow of this many blocks or fewer is an asteroid (a setting: no workflow has sold yet to say). */
export const ASTEROID_LINE = 5
/** How many groups a sun shows, and rooms a group, before "and N more" (his answer, 11:55 AM). */
export const GROUPS_SHOWN = 8
export const ROOMS_SHOWN = 12

const KINDS = ['technology', 'theme', 'world', 'skill', 'workflow']
const list = (v) => (Array.isArray(v) ? v : [])
const words = (v, fallback = '') => (typeof v === 'string' && v.trim() ? v.trim() : fallback)

function itemOf(t) {
  return {
    id: String(t.id),
    title: words(t.title, String(t.id)),
    kind: KINDS.includes(t.kind) ? t.kind : 'technology',
    blocks: Number.isFinite(t.blocks) ? Math.max(0, Math.round(t.blocks)) : null,
    // its ruler's price in points (his rule, Nov 28: a ruler prices what they make; 0 = free); null = money only
    price: Number.isFinite(t.price) && t.price >= 0 ? Math.round(t.price) : null,
    // everyone | rulers: a rulers-only thing keeps its lock mark in the sky (Stage 5)
    audience: t.audience === 'rulers' ? 'rulers' : 'everyone',
  }
}

function roomOf(r, i) {
  const hidden = r?.private === true
  return {
    key: words(r?.key, `room-${i}`),
    label: hidden ? '' : words(r?.label, words(r?.key, 'Room')),
    private: hidden,
    items: hidden ? [] : list(r?.items).filter((t) => words(t?.id == null ? '' : String(t.id))).map(itemOf),
    // the rooms of the same group this one comes after on the tech tree (their keys)
    requires: hidden ? [] : list(r?.requires).filter((k) => typeof k === 'string' && k.trim()).map((k) => k.trim()),
  }
}

function groupOf(g, i) {
  const hidden = g?.private === true
  return {
    key: words(g?.key, `group-${i}`),
    label: hidden ? '' : words(g?.label, words(g?.key, 'Group')),
    private: hidden,
    rooms: hidden ? [] : list(g?.rooms).map(roomOf),
  }
}

function rulerOf(r) {
  return {
    id: words(r?.id),
    name: words(r?.name, 'A ruler'),
    state: r?.state === 'dwarf' ? 'dwarf' : 'shining',
    forming: r?.forming === true,
    score: Number.isFinite(r?.score) ? r.score : 0,
    commitsYear: Number.isFinite(r?.commitsYear) ? Math.max(0, r.commitsYear) : 0,
    groups: list(r?.groups).map(groupOf),
  }
}

/** The universe as the sky draws it. Unknown fields are ignored; a ruler without a country is a Wanderer. */
export function readUniverse(json) {
  const galaxies = new Map()
  for (const g of list(json?.galaxies)) {
    const key = words(g?.key)
    const label = key ? words(g?.label, key) : WANDERERS.label
    const rulers = list(g?.rulers).map(rulerOf).filter((r) => r.id)
    if (!galaxies.has(key)) galaxies.set(key, { key, label, rulers: [] })
    galaxies.get(key).rulers.push(...rulers)
  }
  return { sample: json?.sample === true, galaxies: [...galaxies.values()].filter((g) => g.rulers.length) }
}

/** What a technology costs, in words: "300 points", "Free", or "No price yet". */
export function priceWords(item) {
  if (!Number.isFinite(item?.price)) return 'No price yet'
  return item.price === 0 ? 'Free' : `${item.price.toLocaleString('en-US')} points`
}

/** Moon or asteroid: a workflow of `line` blocks or fewer is an asteroid; everything else a moon. */
export function kindOf(item, line = ASTEROID_LINE) {
  return item?.kind === 'workflow' && Number.isFinite(item.blocks) && item.blocks <= line ? 'asteroid' : 'moon'
}

/** A room's moons and asteroids. */
export function circling(room, line = ASTEROID_LINE) {
  const items = room?.items ?? []
  return { moons: items.filter((t) => kindOf(t, line) === 'moon'), asteroids: items.filter((t) => kindOf(t, line) === 'asteroid') }
}

/**
 * What a room or a group holds, for its orbit and size (his answer: an asteroid counts half a moon); a
 * group holds its rooms; a hidden one counts nothing.
 */
export function weightOf(body) {
  if (!body || body.private) return 0
  if (Array.isArray(body.rooms)) return body.rooms.reduce((n, r) => n + weightOf(r), 0)
  const { moons, asteroids } = circling(body)
  return moons.length + asteroids.length / 2
}

/** How brightly a body glows: 0.25 for an empty one up to 1 for one that holds a great deal. */
export function glowOf(body) {
  return body?.private ? 0.12 : Math.min(1, 0.25 + Math.log2(1 + 3 * weightOf(body)) / 6)
}

/**
 * Bodies in orbit order (his rule, Nov 28): the fuller one circles closer and so goes round faster,
 * as the inner planets of a real solar system do. Ties keep their first order. A new array.
 */
export function orbitOrder(bodies = []) {
  return bodies.map((p, i) => ({ p, i })).sort((a, b) => weightOf(b.p) - weightOf(a.p) || a.i - b.i).map(({ p }) => p)
}

/** The bodies the sky draws and the ones it names as "and N more" instead. */
export function shownAndMore(bodies, limit) {
  const ordered = orbitOrder(bodies)
  return { shown: ordered.slice(0, limit), more: ordered.slice(limit) }
}

/** Everything a ruler holds, every group together. */
export function rulerWeight(ruler) {
  return (ruler?.groups ?? []).reduce((n, g) => n + weightOf(g), 0)
}

/** Every room a ruler shows (hidden groups' rooms are not sent). */
export function roomsOf(ruler) {
  return (ruler?.groups ?? []).flatMap((g) => g.rooms)
}

/** How much bigger a ruler's sun is drawn for what it holds: from 1 up to the cap of 1.5 (his word, Nov 28: the size is capped). */
export function sunGrowth(total) {
  return Math.min(1.5, 1 + 0.15 * Math.log10(1 + Math.max(0, total)))
}

/**
 * How fast a ruler's sun travels (his word, Nov 28: from their commits of the last year, no ceiling):
 * an easy pace at 10, twice that at 100, three times at 1,000, four at 10,000 - it never stops growing,
 * but each commit adds a little less, so 32,000 commits never streak the sun across the galaxy. A look
 * only: it gives no points and never counts toward ruler.
 */
export function sunSpeed(total) {
  const t = Math.max(0, total)
  return t < 10 ? 0.5 + t / 20 : Math.log10(t)
}

const LOOK_FAMILIES = ['#5aa8ff', '#7ed957', '#ff9a52', '#b07cff', '#ffd45a', '#5fe0d0', '#ff6f9a', '#9fb4ff']
const SURFACES = ['banded', 'rocky', 'icy', 'gas']

function hash(text) {
  let h = 2166136261
  for (const ch of String(text)) h = Math.imul(h ^ ch.codePointAt(0), 16777619) >>> 0
  return h
}

/**
 * A planet's look, worked out from its ruler and its own key, so it is the same on every visit: a
 * colour family, a surface, a ring on about one in four, an axial tilt. A hidden one is dark. Pure.
 */
export function planetLook(rulerId, key, hidden = false) {
  const h = hash(`${rulerId}/${key}`)
  return {
    colour: hidden ? '#2a3140' : LOOK_FAMILIES[h % LOOK_FAMILIES.length],
    surface: hidden ? 'rocky' : SURFACES[(h >>> 3) % SURFACES.length],
    ring: !hidden && (h >>> 6) % 4 === 0,
    tilt: (((h >>> 9) % 50) / 100 - 0.25) * Math.PI,
  }
}

/**
 * Search the universe by keyword (every word must appear in a thing's title, or its room's, group's or
 * ruler's name). Answers the keys to keep lit - `galaxy:<key>`, `ruler:<id>`, `group:<key>`,
 * `room:<key>` - and the matching things, at most `limit`. Hidden groups and rooms are never searched.
 */
export function searchUniverse(universe, query, limit = 8) {
  const want = String(query ?? '').toLowerCase().split(/\s+/).filter(Boolean)
  if (!want.length) return { lit: null, matches: [] }
  const lit = new Set()
  const found = []
  for (const galaxy of universe?.galaxies ?? []) {
    for (const ruler of galaxy.rulers) {
      for (const group of ruler.groups) {
        if (group.private) continue
        for (const room of group.rooms) {
          if (room.private) continue
          const around = `${room.label} ${group.label} ${ruler.name}`.toLowerCase()
          for (const item of room.items) {
            const hay = `${item.title} ${around}`.toLowerCase()
            if (!want.every((w) => hay.includes(w))) continue
            found.push({ kind: kindOf(item), item, room, group, ruler, galaxy })
            lit.add(`galaxy:${galaxy.key}`).add(`ruler:${ruler.id}`).add(`group:${group.key}`).add(`room:${room.key}`)
          }
        }
      }
    }
  }
  return { lit, matches: found.slice(0, limit), total: found.length }
}

/** The ruler count a galaxy's card says, the forming members left out. */
export function rulersIn(galaxy) {
  return (galaxy?.rulers ?? []).filter((r) => !r.forming).length
}

// `ratio` caps the pixels drawn per screen pixel and `fps` the frames a second: the sky's cost on the
// graphics card (Home measured 73 percent at Medium on his PC, Nov 28, and his typing stuttered)
export const QUALITIES = {
  still: { stars: 1500, swirl: 9000, trails: false, belts: 0.4, motion: false, ratio: 0.75, fps: 8 },
  low: { stars: 2500, swirl: 18000, trails: false, belts: 0.5, motion: true, ratio: 0.75, fps: 24 },
  medium: { stars: 3800, swirl: 36000, trails: true, belts: 0.8, motion: true, ratio: 1, fps: 30 },
  high: { stars: 6000, swirl: 70000, trails: true, belts: 1, motion: true, ratio: 1.5, fps: 30 },
}

/**
 * The first-run quality from this computer: `cores` (navigator.hardwareConcurrency), `memory` in GB
 * (navigator.deviceMemory, often missing), `gpu` (the WebGL renderer's name), `reducedMotion`.
 * A modest machine starts low; reduced motion is still.
 */
export function qualityFor({ cores = 4, memory, gpu = '', reducedMotion = false } = {}) {
  if (reducedMotion) return 'still'
  const name = String(gpu).toLowerCase()
  const software = /swiftshader|llvmpipe|software|basic render/.test(name)
  const integrated = /intel|uhd|iris|vega \d|radeon\(tm\) graphics|mali|adreno/.test(name) && !/arc/.test(name)
  const discrete = /nvidia|geforce|rtx|gtx|radeon rx|arc/.test(name)
  if (software) return 'still'
  if (cores <= 4 || (memory !== undefined && memory <= 4)) return 'low'
  if (discrete && cores >= 8) return 'high'
  if (integrated) return 'low'
  return 'medium'
}

/**
 * Where the sky's universe comes from (Stage 5): the Portfolio's one read for a signed-in member; the
 * sample only for a developer build without a Portfolio (a member never sees a sample ruler). Answers
 * { universe, problem }.
 */
export async function universeFrom(read, sample, dev) {
  try {
    return { universe: readUniverse(await read()), problem: '' }
  } catch (e) {
    if (dev) return { universe: readUniverse(sample), problem: '' }
    return { universe: readUniverse({ galaxies: [] }), problem: `The sky could not be read: ${String(e?.message ?? e)}` }
  }
}
