// The Cockpit's flight, kept pure so it is tested: when it runs, the roll waves, where the sun's
// flare sits on screen, the hull after a hit, and the gaps between the automatic events.

// Runs only while Moving wallpapers is on, HOME is showing, the window is visible AND in front (the
// one being used: typing in another window must not share the graphics card with the flight), the
// graphics card has its context, and Windows is not asking for less motion. Otherwise the cockpit
// holds one still frame and the GPU rests.
export function shouldRun({ enabled = false, visible = false, awake = false, focused = false, calm = false, lost = false } = {}) {
  return Boolean(enabled && visible && awake && focused && !calm && !lost)
}

// Whether the cards may turn their pages on their own: only while HOME is showing and the window is
// visible and in front, so nothing changes behind the member's back.
export function shouldTurn({ visible = false, awake = false, focused = false } = {}) {
  return Boolean(visible && awake && focused)
}

// Roll manoeuvres come in waves: mostly straight flight, then a 10-16 s roll that eases in and out,
// then 18-38 s of straight flight again. Returns the new state and how strong the roll is now (0..1).
export function rollWave(state, t, rand = Math.random) {
  let { on, next, t0, dur, dir } = state
  if (!on && t > next) {
    on = true
    t0 = t
    dur = 10 + rand() * 6
    dir = rand() < 0.5 ? -1 : 1
  }
  let env = 0
  if (on) {
    const q = (t - t0) / dur
    if (q >= 1) {
      on = false
      next = t + 18 + rand() * 20
    } else env = Math.sin(Math.PI * q) ** 2
  }
  return { state: { on, next, t0, dur, dir }, env }
}

export const FIRST_WAVE = { on: false, next: 6, t0: 0, dur: 12, dir: 1 }

// The sun sits just past the right edge (screen units: the centre is 0,0, the height is 1). It is
// fixed in space, so on screen it turns with the sky.
export const SUN = [1.02, 0.4]
export function sunOnScreen(angle, yaw) {
  const vx = SUN[0] - yaw * 0.01
  const vy = SUN[1]
  const c = Math.cos(angle)
  const s = Math.sin(angle)
  return [c * vx - s * vy, s * vx + c * vy]
}

// An asteroid takes 1-4 % off the hull, never below 62 %.
export function hullAfterHit(hull, rand = Math.random) {
  return Math.max(62, hull - 1 - Math.round(rand() * 3))
}

// Seconds until the next automatic event of each kind.
export const EVENT_GAPS = { accelerate: [25, 55], impact: [70, 140], yaw: [12, 24] }
export function nextGap(kind, rand = Math.random) {
  const [low, high] = EVENT_GAPS[kind]
  return low + rand() * (high - low)
}

// Turning to a new heading (degrees). A spring that eases the turn in AND out: the turn rate starts
// from 0 and returns to 0, never jumping. (The bank comes from the turn rate, so a rate that jumped
// tilted the whole view at once - the jump every 12-24 s.)
export function steer({ yaw, rate }, target, s, k = 0.35) {
  const accel = (target - yaw) * k * k - rate * 2 * k
  const next = rate + accel * s
  return { yaw: yaw + next * s, rate: next }
}
