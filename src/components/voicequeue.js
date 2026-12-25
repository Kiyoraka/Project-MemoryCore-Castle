// The companion's voice lines play one after another (the member's 2:37 AM word: "the voice only play like 5 second and
// stop. should finished it"). A voice that lands while another plays waits its turn; the member's own click
// always plays at once and clears the line. Several lines often land in one read of the record: every one
// of them arrives, in order (newVoices), with a breath between two that follows how the line ended
// (gapAfter): a call is short, a sentence a little longer, a question waits, a trailing thought lingers.

const TRAILING = /(\u2026|\.{2,}|\u30fb{2,}|\u301c|\uff5e|~)\s*$/
const ASKING = /[?\uff1f]\s*$/
const CALLING = /[!\uff01]\s*$/

/** The breath after a line, in ms, from how its words end. Pure. */
export function gapAfter(words, random = Math.random) {
  const line = String(words ?? '').trim()
  const base = TRAILING.test(line) ? 1500 : ASKING.test(line) ? 1000 : CALLING.test(line) ? 600 : 800
  return Math.round(base - 150 + random() * 300)
}

const voiceKey = (e) => e.id ?? e.path

/** The voices of one read that the chat does not hold yet, in the order they were made. Pure. */
export function newVoices(known, incoming) {
  const seen = new Set(known.filter((e) => e.role === 'voice').map(voiceKey))
  const out = []
  for (const e of incoming) {
    if (e.role !== 'voice' || seen.has(voiceKey(e))) continue
    seen.add(voiceKey(e))
    out.push(e)
  }
  return out
}

export function createVoiceQueue() {
  const waiting = []
  let current = null
  return {
    // a new voice arrived by itself: play it now if nothing plays or is about to, else queue it -> what to play now
    arrive(item, isPlaying) {
      if (isPlaying || current !== null) {
        if (item !== current && !waiting.includes(item)) waiting.push(item)
        return null
      }
      current = item
      return item
    },
    // the playing voice ended -> the next one to play, or null
    ended() {
      current = waiting.shift() ?? null
      return current
    },
    // the member pressed play on a line: it plays now, the queue is cleared
    choose(item) {
      waiting.length = 0
      current = item
      return item
    },
    // the member paused, or the room closed
    stop() {
      waiting.length = 0
      current = null
    },
    get waiting() {
      return [...waiting]
    },
  }
}
