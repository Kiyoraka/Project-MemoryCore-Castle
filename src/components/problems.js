// The problems the page meets (problems.rs keeps them; a client edition sends them to Kiyo, scrubbed):
// a Vue error, an uncaught error, a promise nobody caught, and a pack that will not start. The same
// message is reported at most once a minute, so one broken loop never floods the list.
import { problemReport } from '../api/castle.js'

const QUIET_MS = 60_000
const said = new Map()
// the room in front (App.vue sets it), the place a page problem is reported from
let current = ''
export function setPlace(room) {
  current = String(room ?? '')
}

/** The words of an error, short: its name and message, never a whole object. Pure. */
export function wordsOf(error) {
  if (error == null) return 'Something went wrong.'
  if (typeof error === 'string') return error.slice(0, 500)
  const name = typeof error.name === 'string' ? error.name : 'Error'
  const message = typeof error.message === 'string' ? error.message : String(error)
  return `${name}: ${message}`.slice(0, 500)
}

/** Whether this message may be reported now (not the same one within the last minute). Pure but for its memory. */
export function mayReport(key, now = Date.now(), memory = said) {
  const last = memory.get(key)
  if (last != null && now - last < QUIET_MS) return false
  memory.set(key, now)
  if (memory.size > 200) memory.delete(memory.keys().next().value)
  return true
}

/** Reports one problem; never throws (a report must not become a problem). */
export function report(kind, error, place = '') {
  const message = wordsOf(error)
  if (!mayReport(`${kind}|${place}|${message}`)) return
  try {
    Promise.resolve(problemReport(kind, message, String(place ?? ''))).catch(() => {})
  } catch {
    // the core is not there (a test, a browser preview)
  }
}

/** Installs the catchers on the main window's app; `place()` names the room in front. */
export function catchProblems(app, place = () => current, target = window) {
  const previous = app.config.errorHandler
  app.config.errorHandler = (error, instance, info) => {
    report('page', error, place())
    if (previous) previous(error, instance, info)
    else console.error(error)
  }
  target.addEventListener('error', (e) => report('page', e.error ?? e.message, place()))
  target.addEventListener('unhandledrejection', (e) => report('page', e.reason, place()))
}
