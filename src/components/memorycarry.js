// Settings > Database > What your companion carries (Part D): the pure parts.

/** "about 1,234 tokens" */
export function tokenWords(n) {
  return `about ${Number(n ?? 0).toLocaleString('en-US')} tokens`
}

/** The cap Settings suggests beside a section (memory_weight.rs suggested_cap, the same rule). */
export function suggestedCap(tokens) {
  return Math.ceil((Math.max(tokens ?? 0, 150) * 5) / 4 / 100) * 100
}

/** "waiting for you · proof: diary 2026-11-30", "accepted", "undone". */
export function dreamLine(change) {
  const proof = String(change?.proof ?? '').replace(':', ' ')
  if (change?.state === 'proposed') return `waiting for you · proof: ${proof}`
  return change?.state ?? ''
}

/** The weights split into the files and the session sections, and what wakes with the companion. */
export function carried(weights = []) {
  const files = weights.filter((w) => w.kind === 'file')
  const sections = weights.filter((w) => w.kind === 'section')
  // a sleeping section does not wake (rust sends wakes: false for it)
  const waking = weights.filter((w) => w.wakes && !w.sleeps).reduce((sum, w) => sum + (w.tokens ?? 0), 0)
  return { files, sections, waking }
}

// The lighter wake: only the newest session notes wake, up to a number of tokens (0: everything)
export const WAKE_NOTES_FIRST = 8000
export const WAKE_NOTES_RANGE = 'Give a whole number of tokens from 1,000 to 100,000.'

/** The typed number ("8,000"), or null when it is not one in range. */
export function wakeNotesNumber(text) {
  const plain = String(text).replace(/[\s,]/g, '')
  const n = /^\d+$/.test(plain) ? Number(plain) : 0
  return n >= 1000 && n <= 100000 ? n : null
}

/** "auto", "always" or "sleep". */
export function noteChoice(w) {
  return w.sleeps ? 'sleep' : w.always ? 'always' : 'auto'
}

/** An automatic note left asleep because newer ones took the room. */
export function noRoom(w) {
  return noteChoice(w) === 'auto' && !w.wakes
}

/** Runs jobs one after another, so an older answer never lands after a newer one. */
export function inOrder() {
  let last = Promise.resolve()
  return (job) => {
    const next = last.then(job)
    last = next.catch(() => {})
    return next
  }
}
