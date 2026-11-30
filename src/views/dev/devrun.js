// DEV > Run, pure and tested: the line under the command box, the address Open in browser opens,
// the line a phone project shows, and the words for a run that ended.
import { linkOf } from './devprojects.js'

/** Where the command in the box came from, for the line under it. */
export function sourceLine(plan, command) {
  const typed = String(command ?? '').trim()
  if (!plan) return ''
  if (plan.found?.phone && !typed) return ''
  if (!typed) return 'Type the command that starts this project, then Run.'
  if (plan.saved && typed === plan.saved.trim()) return 'Your command for this project.'
  if (plan.found?.command && typed === plan.found.command) return `Found in ${plan.found.source}.`
  return 'Your command - Run saves it for this project.'
}

/** A Flutter or Android project runs from the Phone button, not from here. */
export function phoneLine(found) {
  if (found?.phone === 'flutter') return 'This is a Flutter app: run it from the Phone button, which builds it on the phone.'
  if (found?.phone === 'android') return 'This is an Android app: run it from the Phone button, which builds and installs it on the phone.'
  return ''
}

/** The address Open in browser opens: this tab's lowest listening port, or '' while it has none. */
export function browserLink(servers) {
  const ports = (servers ?? []).filter((s) => Number.isInteger(s?.port)).sort((a, b) => a.port - b.port)
  return ports.length ? linkOf(ports[0]) : ''
}

/** Run is ready: a command in the box and nothing running yet. */
export const canRun = (command, running) => !running && String(command ?? '').trim() !== ''

/** The console's last line when the run ends. */
export function endedLine(code) {
  if (code === 0) return '[the server stopped]'
  if (code === null || code === undefined) return '[stopped]'
  return `[the server ended with code ${code}]`
}
