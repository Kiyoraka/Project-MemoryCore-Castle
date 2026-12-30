// A room in a window of its own has a page, and so a busy.js, of its own. It says there what is at work,
// what is unsaved and when it was last touched; the main window counts it as its own (UpdateChip).
import { watch } from 'vue'
import { busyFlags, busyNow, busyTimes, noteInput, reportBusy } from '../components/busy.js'

/** Said again this often, so a main window that loads again soon knows, and typing here counts there. */
export const SAY_EVERY_MS = 10 * 1000

/** In the room's window: `send({ room, reasons, lastInput })` now, at every change and every few seconds. */
export function sayBusy(room, send, every = SAY_EVERY_MS) {
  const say = () => Promise.resolve(send({ room, reasons: busyNow().reasons, lastInput: busyTimes.lastInput })).catch(() => {})
  const stop = watch(() => busyNow().reasons.join('\n'), say, { immediate: true })
  const timer = setInterval(say, every)
  return () => {
    stop()
    clearInterval(timer)
  }
}

const prefix = (room) => `window:${room}:`

/** In the main window: what one room's window said replaces what it said before. */
export function hearBusy(said) {
  if (!said?.room || !Array.isArray(said.reasons)) return
  const now = new Set(said.reasons.map((reason) => prefix(said.room) + reason))
  for (const key of Object.keys(busyFlags)) if (key.startsWith(prefix(said.room)) && !now.has(key)) reportBusy(key, false)
  for (const key of now) reportBusy(key, true)
  if (said.lastInput > busyTimes.lastInput) noteInput(said.lastInput)
}

/** The room came back: its window has nothing more to say. */
export const windowGone = (room) => hearBusy({ room, reasons: [] })
