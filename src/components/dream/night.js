// Dream at night: once a night the companion dreams by itself. The switch is off until the member turns
// it on, because a dream spends their plan. It asks for a Castle left alone the same way "Update by
// itself" does (autoupdate.js, busy.js): nothing busy, and no key, click or wheel for IDLE_MS. A dream
// only proposes, so nothing in the memory changes until the member accepts it.
import { IDLE_MS } from '../autoupdate.js'
import { watchBackground } from '../busy.js'

/** The night's hours: from 3 until 6 in the morning, on this computer's clock. */
export const NIGHT_FROM = 3
export const NIGHT_UNTIL = 6
/** While this many changes wait unanswered (one whole dream's worth), another dream would only spend. */
export const ENOUGH_WAITING = 5

/** The night a moment belongs to, as its day: "2026-12-30". */
export function nightOf(date) {
  const two = (n) => String(n).padStart(2, '0')
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`
}

/** Whether a dream may begin now. `last` is the night of the newest one, `quietSince` is busy.js's. */
export function nightDue({ on, now, last, busy, quietSince = 0 }) {
  if (on !== true || busy || last === nightOf(now)) return false
  const hour = now.getHours()
  return hour >= NIGHT_FROM && hour < NIGHT_UNTIL && now.getTime() - quietSince >= IDLE_MS
}

/**
 * Whether anything runs that Castle only knows by asking (pictures, automations, a provider switch, a
 * brain, downloads). Read once into a list of its own: the update chip keeps its own flags in busy.js.
 */
export async function anythingRuns(sources, watch = watchBackground) {
  const on = {}
  const look = watch(sources, { report: (key, flag) => (on[key] = flag) })
  try {
    await look.refresh()
    return Object.values(on).some(Boolean)
  } finally {
    look.stop()
  }
}

/**
 * The night's watch; call `tick` once a minute. `state()` gives { on, last, busy, quietSince }, `runs`
 * and `waiting` are asked only when a dream is due, and `keep(night)` marks the night BEFORE the dream
 * begins: one that fails is not tried again until the next night, so it never spends twice.
 */
export function createNight({ state, runs, waiting, keep, dream, clock = () => new Date() }) {
  let looking = false
  const due = () => nightDue({ ...state(), now: clock() })
  return async function tick() {
    if (looking || !due()) return false
    looking = true
    try {
      if (await runs()) return false
      if ((await waiting()) >= ENOUGH_WAITING) return false
      // something may have begun while Castle was asking
      if (!due()) return false
      keep(nightOf(clock()))
      await dream()
      return true
    } catch {
      // no memory database tonight: nothing was spent, and the next minute asks again
      return false
    } finally {
      looking = false
    }
  }
}
