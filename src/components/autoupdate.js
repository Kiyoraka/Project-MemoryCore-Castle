// "Update by itself" (Settings > About): when it may start, kept apart from UpdateChip so it can be
// tested. An update restarts Castle, and a restart stops whatever runs, so it waits for a Castle
// left alone: switched on, an official build with an update ready that has not failed before,
// nothing busy (busy.js) and no key, click or wheel for IDLE_MS. Then a countdown chip shows for
// COUNTDOWN_MS with Not now; any input or busy source stops it. It never types anything anywhere.

/** How long Castle must be left alone (no input, nothing busy) before it updates by itself. */
export const IDLE_MS = 10 * 60 * 1000
/** The countdown chip: this long to say Not now (or touch Castle) before the update starts. */
export const COUNTDOWN_MS = 60 * 1000

/** Switched on, an update this build can install, and it has not failed before. */
export function armed({ status, on, failed }) {
  return !!(on && status?.available && status.canInstall && !failed)
}

/**
 * True when Castle may begin the countdown (or carry it on) now. `quietSince` is busy.js's: the
 * later of the last input and the end of the last busy source. `postponedAt`: when the member said
 * Not now; it holds until input or busy comes after it, and then a fresh IDLE_MS is needed.
 */
export function mayUpdateByItself({ status, on, failed, step, busy, quietSince = 0, postponedAt = null, now = Date.now() }) {
  if (!armed({ status, on, failed }) || step || busy) return false
  if (postponedAt !== null && quietSince <= postponedAt) return false
  return now - quietSince >= IDLE_MS
}

/**
 * The countdown, driven by UpdateChip once a second and on every change. `install` is called once,
 * when the countdown ends with the gate still open; it resolves to false when the last look found
 * Castle busy after all, and the wait starts over. Returns { counting, secondsLeft } from step().
 */
export function createCountdown({ install, now = () => Date.now(), ms = COUNTDOWN_MS }) {
  let endsAt = null
  let quietAt = null
  let postponedAt = null
  let installing = false
  const view = () => ({
    counting: endsAt !== null && !installing,
    secondsLeft: endsAt === null ? 0 : Math.max(0, Math.ceil((endsAt - now()) / 1000)),
    installing,
  })

  function step(input) {
    if (installing) return view()
    const t = now()
    const open = mayUpdateByItself({ ...input, postponedAt, now: t })
    if (endsAt !== null) {
      // any input or busy (the quiet starting over) or the gate closing stops it
      if (!open || input.quietSince !== quietAt) {
        endsAt = null
        quietAt = null
        return view()
      }
      if (t >= endsAt) {
        installing = true
        Promise.resolve()
          .then(() => install())
          .then((started) => {
            if (started === false) {
              installing = false
              endsAt = null
              quietAt = null
            }
          })
          .catch(() => {
            installing = false
            endsAt = null
            quietAt = null
          })
      }
      return view()
    }
    if (open) {
      endsAt = t + ms
      quietAt = input.quietSince
    }
    return view()
  }

  /** Not now: the countdown stops, and none starts again until after the next input or busy. */
  function notNow() {
    postponedAt = now()
    endsAt = null
    quietAt = null
    return view()
  }

  return { step, notNow, view, postponed: () => postponedAt }
}
