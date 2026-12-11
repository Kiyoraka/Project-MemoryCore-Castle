// The sign-in gate's pure parts for an edition with its own database (edition_db.rs): which step it
// shows, and a chosen password checked before it is sent (the core checks it again).

/** The shortest password a person may choose (edition_db.rs LEAST_PASSWORD). */
export const LEAST_PASSWORD = 10

/** The core's answer when this PC holds no CEO key yet (edition_db.rs CEO_KEY_NEEDED). */
export const CEO_KEY_NEEDED = 'CEO_KEY_NEEDED'

/** Whether a refusal from the CEO door only means "type the CEO key once". */
export function needsCeoKey(error) {
  return String(error?.message ?? error ?? '').includes(CEO_KEY_NEEDED)
}

/** The step after a sign-in: a first password is changed before anything opens. */
export function stepAfter(answer) {
  return answer?.member?.mustChange ? 'change' : 'open'
}

/** A chosen password's problem, in a sentence, or '' when it may be sent. */
export function passwordProblem(name, password, again) {
  const p = String(password ?? '')
  if (p.length < LEAST_PASSWORD) return `A password needs at least ${LEAST_PASSWORD} characters.`
  if (!/\p{L}/u.test(p) || !/[0-9]/.test(p)) return 'A password needs a letter and a digit.'
  if (/['"`\\]/.test(p) || /\p{Cc}/u.test(p)) return 'A password may not hold \' " ` or \\.'
  if (name && p.toLowerCase().includes(String(name).toLowerCase())) return 'A password may not hold your sign-in name.'
  if (p !== String(again ?? '')) return 'The two passwords are not the same.'
  return ''
}
