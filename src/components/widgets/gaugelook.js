// How HOME's meters are drawn (CPU, RAM, the graphics cards and the drives): the theme says it with
// "gaugeLook" in its theme.json - "ring" (Castle's own round meter, the default), "speedometer" (a
// needle dial with a redline arc, like a motorcycle's) or "energy" (a ring that fills with a glow).
// The look is set once from the theme (App.vue) and read by every meter. Pure parts are tested.
import { ref } from 'vue'

// digital (his pick, Dec 5 2026, the showroom garage): a dash dial - a coloured arc, 0-100 marks, a big number
export const LOOKS = ['ring', 'speedometer', 'energy', 'digital']

/** The look a theme asks for, or the ring. */
export function lookOf(theme) {
  return LOOKS.includes(theme?.gaugeLook) ? theme.gaugeLook : 'ring'
}

/** The look in use now (App.vue sets it when the theme changes). */
export const gaugeLook = ref('ring')
export function setGaugeLook(theme) {
  gaugeLook.value = lookOf(theme)
}

// The dial sweeps 240 degrees, from 8 o'clock round to 4 o'clock; 0 degrees points straight up.
export const SWEEP = 240
export const START = -SWEEP / 2
/** Where the redline begins, in percent. */
export const REDLINE = 80

const clamp = (v) => Math.max(0, Math.min(100, Number.isFinite(Number(v)) ? Number(v) : 0))

/** The needle's angle for a value 0-100, in degrees (0 = straight up). */
export function needleAngle(value) {
  return START + (clamp(value) / 100) * SWEEP
}

/** A point on a circle of radius r around (cx, cy) at an angle in degrees (0 = up, clockwise). */
export function pointAt(cx, cy, r, angle) {
  const rad = (angle * Math.PI) / 180
  return { x: +(cx + r * Math.sin(rad)).toFixed(2), y: +(cy - r * Math.cos(rad)).toFixed(2) }
}

/** The SVG path of the dial's arc between two values (0-100). */
export function arcPath(cx, cy, r, from, to) {
  const a = needleAngle(from)
  const b = needleAngle(to)
  const p = pointAt(cx, cy, r, a)
  const q = pointAt(cx, cy, r, b)
  const large = b - a > 180 ? 1 : 0
  return `M ${p.x} ${p.y} A ${r} ${r} 0 ${large} 1 ${q.x} ${q.y}`
}

/** The dial's tick marks: `count` + 1 short lines, every fifth one long. [{ x1, y1, x2, y2, major }] */
export function ticks(cx, cy, r, count = 10) {
  const out = []
  for (let i = 0; i <= count; i++) {
    const angle = needleAngle((i / count) * 100)
    const major = i % 5 === 0
    const inner = pointAt(cx, cy, r - (major ? 9 : 5), angle)
    const outer = pointAt(cx, cy, r, angle)
    out.push({ x1: inner.x, y1: inner.y, x2: outer.x, y2: outer.y, major })
  }
  return out
}

// The big stand-alone dials (theme.json standDials, his reference Dec 5 2026: the chosen superbike
// design): each meter has its own scale - CPU a speedometer 0-100, RAM a tachometer 0-10 (x10%), DISK a
// fuel gauge E to F.
export const SCALES = {
  cpu: { marks: [0, 20, 40, 60, 80, 100].map((v) => ({ at: v, text: String(v) })), caption: '%' },
  memory: { marks: [0, 2, 4, 6, 8, 10].map((v) => ({ at: v * 10, text: String(v) })), caption: 'x10%' },
  disk: { marks: [{ at: 0, text: 'E' }, { at: 50, text: '½' }, { at: 100, text: 'F' }], caption: '' },
  digital: { marks: [0, 25, 50, 75, 100].map((v) => ({ at: v, text: String(v) })), caption: '%' },
}

/** Where each number or letter of a big dial's scale sits: [{ x, y, text }], inside the ticks. Pure. */
export function scaleMarks(kind, cx, cy, r) {
  const scale = SCALES[kind] ?? SCALES.cpu
  return scale.marks.map((m) => ({ ...pointAt(cx, cy, r, needleAngle(m.at)), text: m.text }))
}
