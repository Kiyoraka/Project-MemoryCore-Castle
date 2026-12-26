// The machine stands in the free columns between the chat and the right-hand cards, its head just under the
// top row, and the picture always covers the screen. The cards stay on Castle's own grid.
import { GAP_PX, ROW_PX } from '../../../components/widgets/widgetgrid.js'
const inside = (v, lo, hi) => Math.min(hi, Math.max(lo, v))
export function frame(w, h, grid, img, unit) {
  const scale = Math.max(w, (h * img.w) / img.h) * 1.001, tall = (scale * img.h) / img.w
  return { scale, x: inside(w * 0.505 - unit.head * scale, w - scale, 0), y: inside((grid?.y ?? 24) + ROW_PX + GAP_PX / 2 - unit.top * scale, h - tall, 0) }
}
// The show: calm flight, and one event in every loop: a far shot, the hit, the explosion, the enemy's friend turns up.
export const LOOP = 32
export function act(t) {
  if (t < 2.4) return 'ignite'
  const s = t % LOOP
  if (s >= 9 && s < 14) return 'strike'
  if (s >= 22 && s < 25) return 'gleam'
  return 'fly'
}
// The strike by its own clock: the shot flies, the light lands on the armour, then each drawing holds as long as
// an animator would hold it: the flash is over at once, the fire is quick, the smoke takes its time.
export const SHOT = 0.42
const HOLD = [1, 1, 2, 2, 3, 4, 5, 6, 7, 8, 8, 7].map((n) => n / 12)
export function drawing(s) { if (s < 0) return -1; for (let i = 0; i < HOLD.length; i++) { if (s < HOLD[i]) return i; s -= HOLD[i] } return -1 }
// A session that wakes makes the eyes burn and the blade surge; while the companion rests the eyes idle low.
export function step(s, dt, now, { asleep } = {}) {
  s.clock = (s.clock ?? 0) + dt; if (s.asleep && !asleep) s.wake = 2.4
  s.asleep = asleep; s.wake = Math.max(0, (s.wake ?? 0) - dt)
  const go = (k, to, rate) => (s[k] += (to - s[k]) * (1 - Math.exp(-dt * rate))), woke = s.wake > 0
  go('eyes', asleep && now !== 'ignite' ? 0.72 + 0.2 * Math.sin(s.clock * 1.15) : 1, 3)
  go('flare', woke || now === 'ignite' ? 1 : 0, woke ? 6 : 2); go('blade', woke || now === 'ignite' ? 1 : 0, 2.6)
  s.since = now === 'strike' ? (s.since ?? 0) + dt : 0; const after = s.since - SHOT, landed = s.since > 0 && after >= 0
  s.shot = now === 'strike' ? Math.min(1, s.since / SHOT) : 0; s.burst = landed ? drawing(after) : -1
  s.hit = landed ? (after < 0.17 ? 1 : Math.exp(-(after - 0.17) * 3.2)) : 0
  s.foeB = 1; if (landed) s.gone = 7; s.gone = Math.max(0, (s.gone ?? 0) - dt); s.foeA = s.gone > 0 ? 0 : Math.min(1, (s.foeA ?? 1) + dt / 3.5)
  s.gleam = now === 'gleam' ? Math.min(1, s.gleam + dt / 1.7) : 0
}
