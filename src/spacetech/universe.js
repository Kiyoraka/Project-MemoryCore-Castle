// SPACE TECH's one reader of the universe (Knowledge as Currency, Stage 5's scene). Every part of the
// sky reads the universe through readUniverse, so when the Portfolio's universe door arrives (and
// Stage 4 settles what a ruler is) only this file changes. Today the sky reads sample-universe.json.
//
//   universe  -> galaxies: one per country a ruler declared, and Wanderers for those who did not say
//   galaxy    -> rulers: each a star (shining, or a white dwarf that stays still; forming = on the way)
//   ruler     -> planets: one per category; a private one shows dark and unnamed
//   planet    -> books (its asteroid belt) and technologies (its moons)

export const WANDERERS = { key: '', label: 'Wanderers' }

const list = (v) => (Array.isArray(v) ? v : [])
const words = (v, fallback = '') => (typeof v === 'string' && v.trim() ? v.trim() : fallback)

function planetOf(p, i) {
  const isPrivate = p?.private === true
  return {
    key: words(p?.key, `planet-${i}`),
    label: isPrivate ? '' : words(p?.label, words(p?.key, 'Planet')),
    private: isPrivate,
    books: isPrivate ? [] : list(p?.books).filter((b) => words(b?.ref)).map((b) => ({ ref: b.ref, title: words(b.title, b.ref.split('/').pop()) })),
    technologies: isPrivate ? [] : list(p?.technologies).filter((t) => words(t?.id)).map((t) => ({ id: t.id, title: words(t.title, t.id) })),
  }
}

function rulerOf(r) {
  return {
    id: words(r?.id),
    name: words(r?.name, 'A ruler'),
    state: r?.state === 'dwarf' ? 'dwarf' : 'shining',
    forming: r?.forming === true,
    score: Number.isFinite(r?.score) ? r.score : 0,
    planets: list(r?.planets).map(planetOf),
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

/** How brightly a planet glows: 0.25 for an empty one up to 1 for one that holds a great deal. */
export function glowOf(planet) {
  const held = (planet?.books?.length ?? 0) + 2 * (planet?.technologies?.length ?? 0)
  return planet?.private ? 0.12 : Math.min(1, 0.25 + Math.log2(1 + held) / 6)
}

/** What a planet holds, for its orbit: each book counts 1, each technology 2; a private planet 0. */
export function weightOf(planet) {
  return planet?.private ? 0 : (planet?.books?.length ?? 0) + 2 * (planet?.technologies?.length ?? 0)
}

/**
 * The planets in orbit order (his rule, Nov 28): the fuller a planet, the closer it circles its star
 * and so the faster it goes round, as the inner planets of a real solar system do. Ties keep their
 * first order. A new array; the ruler's own list is untouched.
 */
export function orbitOrder(planets = []) {
  return planets.map((p, i) => ({ p, i })).sort((a, b) => weightOf(b.p) - weightOf(a.p) || a.i - b.i).map(({ p }) => p)
}

/** Everything a ruler holds, all planets together (books 1, technologies 2). */
export function rulerWeight(ruler) {
  return (ruler?.planets ?? []).reduce((n, p) => n + weightOf(p), 0)
}

/** How much bigger a ruler's sun is drawn for what it holds: from 1 up to the cap of 1.5 (his word, Nov 28: the size is capped). */
export function sunGrowth(total) {
  return Math.min(1.5, 1 + 0.15 * Math.log10(1 + Math.max(0, total)))
}

/**
 * How fast a ruler's sun travels for what it holds (his word, Nov 28: no cap on speed): an easy pace
 * at 10, twice that at 100, three times at 1,000, four at 10,000 - it never stops growing, but each
 * book adds a little less, so a great library never streaks the sun across the galaxy.
 */
export function sunSpeed(total) {
  const t = Math.max(0, total)
  return t < 10 ? 0.5 + t / 20 : Math.log10(t)
}

/**
 * Search the universe by keyword (every word must appear in a book's or a technology's title, or in
 * its planet's or ruler's name). Answers the keys to keep lit - `galaxy:<key>`, `ruler:<id>`,
 * `planet:<key>` - and the matches themselves, books first, at most `limit`. A private planet is
 * never searched. Pure.
 */
export function searchUniverse(universe, query, limit = 8) {
  const words = String(query ?? '').toLowerCase().split(/\s+/).filter(Boolean)
  if (!words.length) return { lit: null, matches: [] }
  const lit = new Set()
  const books = []
  const techs = []
  for (const galaxy of universe?.galaxies ?? []) {
    for (const ruler of galaxy.rulers) {
      for (const planet of ruler.planets) {
        if (planet.private) continue
        const around = `${planet.label} ${ruler.name}`.toLowerCase()
        const hits = (title) => {
          const hay = `${title} ${around}`.toLowerCase()
          return words.every((w) => hay.includes(w))
        }
        const found = (kind, item, list) => {
          list.push({ kind, item, planet, ruler, galaxy })
          lit.add(`galaxy:${galaxy.key}`).add(`ruler:${ruler.id}`).add(`planet:${planet.key}`)
        }
        for (const b of planet.books) if (hits(b.title)) found('book', b, books)
        for (const t of planet.technologies) if (hits(t.title)) found('tech', t, techs)
      }
    }
  }
  return { lit, matches: [...books, ...techs].slice(0, limit), total: books.length + techs.length }
}

/** The ruler count a galaxy's card says, the forming members left out. */
export function rulersIn(galaxy) {
  return (galaxy?.rulers ?? []).filter((r) => !r.forming).length
}

export const QUALITIES = {
  still: { stars: 1500, swirl: 9000, trails: false, belts: 0.4, motion: false },
  low: { stars: 2500, swirl: 18000, trails: false, belts: 0.5, motion: true },
  medium: { stars: 3800, swirl: 36000, trails: true, belts: 0.8, motion: true },
  high: { stars: 6000, swirl: 70000, trails: true, belts: 1, motion: true },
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
