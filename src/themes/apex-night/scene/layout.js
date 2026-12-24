// The cards stand on Castle's own grid (drag, snap, resize: the member's arrangement, as under every theme).
// The scene only decides how the picture lies: the car fills the whole screen, its near lamp in the open
// middle between the chat and the right-hand cards, and the wet road stays along the bottom for the dials.
const inside = (v, lo, hi) => Math.min(hi, Math.max(lo, v))
export function frame(w, h, grid, img, car) {
  const scale = Math.max(w, (h * img.w) / img.h) * 1.001, tall = (scale * img.h) / img.w
  return { scale, x: inside(w * 0.55 - car.lamp * scale, w - scale, 0), y: h - tall }
}
// The show: mostly quiet; now and then the lamps go to high beam, and the neon stutters.
export const LOOP = 30
export function drive(t) {
  const s = ((t % LOOP) + LOOP) % LOOP
  if (s >= 7 && s < 13) return 'high-beam'
  if (s >= 20 && s < 21.6) return 'flicker'
  return 'quiet'
}
