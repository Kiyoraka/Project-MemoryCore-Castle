// The machine stands in the free columns between the chat and the right-hand cards, its head just under the
// top row, and the picture always covers the screen. The cards stay on Castle's own grid.
import { COLS, GAP_PX, ROW_PX } from '../../../components/widgets/widgetgrid.js'
const ROW = ROW_PX + GAP_PX, inside = (v, lo, hi) => Math.min(hi, Math.max(lo, v))
export function frame(w, h, grid, img, unit) {
  const cover = Math.max(w, (h * img.w) / img.h)
  if (!grid?.w || grid.w < 700) return { scale: cover, x: (w - cover) / 2, y: (h - (cover * img.h) / img.w) / 2 }
  const free = ((grid.w + GAP_PX) * 4) / COLS - GAP_PX, scale = cover * 1.12, tall = (scale * img.h) / img.w
  return { scale, x: inside(grid.x + free / 2 - unit.head * scale, w - scale, 0), y: inside(grid.y + ROW * 1.12 - unit.top * scale, h - tall, 0) }
}
// The show: it wakes, then mostly stands there; now and then it vents, or the beacons pick up.
export const LOOP = 36
export function act(t) {
  if (t < 1.2) return 'dark'
  if (t < 4) return 'ignite'
  const s = t % LOOP
  if (s >= 9 && s < 13) return 'vent'
  if (s >= 21 && s < 27) return 'alert'
  if (s >= 30 && s < 31.6) return 'flare'
  return 'quiet'
}
// Power in the eyes: full while a session is awake, a slow standby pulse while the companion rests.
export function step(s, dt, now, { asleep } = {}) {
  s.clock = (s.clock ?? 0) + dt; if (s.asleep && !asleep) s.wake = 2.2 // a session just woke: the eyes answer
  s.asleep = asleep; s.wake = Math.max(0, (s.wake ?? 0) - dt)
  const go = (k, to, rate) => (s[k] += (to - s[k]) * (1 - Math.exp(-dt * rate))), lit = now === 'ignite' || now === 'flare' || s.wake > 0
  const stand = asleep ? 0.62 + 0.2 * Math.sin(s.clock * 1.15) : 1
  if (now === 'ignite' && s.eyes < 0.55 && Math.sin(s.clock * 41) > 0.2) s.eyes = Math.min(1, s.eyes + 0.12) // it catches in flickers
  go('eyes', now === 'dark' ? 0 : lit ? 1 : stand, now === 'ignite' ? 1.7 : 3); go('flare', lit && s.eyes > 0.7 ? 1 : 0, lit ? 5 : 1.6)
  go('steam', now === 'vent' ? 1 : now === 'ignite' ? 0.75 : 0.1, 1.5); go('alert', now === 'alert' ? 1 : 0, 1.6); go('weld', now === 'alert' || now === 'dark' ? 0 : 1, 2)
}
