// Which Castle this is (edition.rs): the public Castle, or a client's edition built with its own
// name. Read once from the core; until then (and in tests) it is the public Castle.
import { ref } from 'vue'
import { editionInfo } from '../api/castle.js'

export const PUBLIC_EDITION = Object.freeze({ slug: '', name: 'MemoryCore Castle', public: true, gate: false, colours: null, door: 'public' })

export const edition = ref(PUBLIC_EDITION)

let asked = null
/** Reads the edition once; every caller shares the answer. */
export function loadEdition() {
  if (!asked) {
    // a test's mocked api may have no editionInfo: still the public Castle
    asked = Promise.resolve()
      .then(() => editionInfo())
      .then((info) => { if (info?.name) edition.value = { ...PUBLIC_EDITION, ...info } })
      .catch(() => {})
  }
  return asked
}

/** The wordmark's URL from what import.meta.glob found in src/brand/: '' when there is none (the public Castle). */
export function wordmarkOf(pictures) {
  const url = Object.values(pictures ?? {})[0]
  return typeof url === 'string' ? url : ''
}

// A client edition's wordmark, shown in the top bar in place of "MEMORYCORE <word>". The picture is
// copied in only while scripts/edition-build.mjs or edition-try.mjs runs (--brand); without it this is ''.
export const wordmark = wordmarkOf(import.meta.glob('../brand/edition-wordmark.png', { eager: true, query: '?url', import: 'default' }))

/** The words after MEMORYCORE in the top bar: "" for the public Castle, "IZWAN" for "MemoryCore Castle Izwan",
 *  "DEMO" for an edition named without "Castle" ("MemoryCore Demo"). */
export function titleSuffix(info) {
  if (!info || info.public) return ''
  const rest = info.name.replace(/^MemoryCore(\s+Castle)?\s*/i, '').trim()
  return rest.toUpperCase()
}

/**
 * Whether this Castle's account holds a feature that is not a room (`research`, a pack's id): only an
 * edition's account can, read from the gate entitlement.rs answers ({ gate, rooms }).
 */
export function hasFeature(gate, id) {
  return !!gate?.gate && Array.isArray(gate.rooms) && gate.rooms.includes(id)
}

/** Research, buy and install on the Tech tree: always in the public Castle; in an edition only when its account holds `research`. */
export function canResearch(gate) {
  return !gate?.gate || hasFeature(gate, 'research')
}

/** An edition with its own database: its people sign in there, its CEO with Google (edition.rs `door`). */
export function hasDatabaseDoor(info) {
  return info?.door === 'database'
}

/** The edition's colours ("#1d2433,#c9a24b") as { ground, accent }, or null. */
export function editionColours(info) {
  const [ground, accent] = String(info?.colours ?? '').split(',').map((c) => c.trim())
  const ok = (c) => /^#[0-9a-f]{3,8}$/i.test(c ?? '')
  return ok(ground) ? { ground, accent: ok(accent) ? accent : null } : null
}
