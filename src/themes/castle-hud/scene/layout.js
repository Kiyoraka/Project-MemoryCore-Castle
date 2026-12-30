// The Cockpit's layout, kept pure so it is tested: HOME's widgets on a curved monitor around the
// pilot (a cylinder seen from its centre: the outer edges come closer, so they look bigger), the
// MFD pages that share a card, and the CSS that puts a real widget onto its curved card.

export const FOV = 46 // degrees, vertical: a gentle curve, little slant on the outer text
export const GAP = 22 // px between cards
export const MARGIN = 18 // px to the edge of HOME
export const BEZEL = 30 // px strip at the foot of a card with more than one page
export const CHAMFER = 12 // px cut off each card corner
const R = 10

// The cards. side: L = text widgets, R = readouts. cap = widgets per page. home = the widgets that
// belong to the card, in order (widget ids from Castle's widgetplaces.js).
export const FLEX = {
  LOUT: { side: 'L', cap: 1, home: ['today', 'notes', 'calendar'] },
  LIN: { side: 'L', cap: 1, home: ['automations', 'projects', 'diary', 'dreams'] },
  LCOL: { side: 'L', cap: 2, home: ['sentinel', 'growth', 'backup', 'database'] },
  LBOT: { side: 'L', cap: 1, home: ['weather', 'solat', 'pet'] },
  RIN: { side: 'R', cap: 1, home: ['usage'] },
  ROUT: { side: 'R', cap: 1, home: ['disks'] },
  RBOT: { side: 'R', cap: 1, home: ['music', 'credit-openai', 'credit-seedance', 'credit-suno', 'credit-elevenlabs'] },
}
// One widget each, always in the same place: the clock, the gauges under it, the Sweep ring.
export const FIXED = { clock: 'CLOCK', gauges: 'GAUGE', sweep: 'RCOL' }
export const BARE = new Set(['RCOL']) // no card: the Sweep ring floats
export const FLAT = new Set(['CLOCK']) // a curved card with flat text

// Which card each widget lives on.
export function cardOf(id) {
  if (FIXED[id]) return FIXED[id]
  return Object.keys(FLEX).find((k) => FLEX[k].home.includes(id)) ?? null
}

// The view: a camera at the cylinder's centre. a/e below are screen positions as a fraction of the
// half view (-1..1).
// A small window (Castle's Left/Right Half, a dragged Free window): the cockpit is laid out at this
// design size and shrunk as a whole, like a smaller monitor, so no widget is squeezed out of its card.
export const DESIGN_W = 1280
export const DESIGN_H = 760
export function fitScale(w, h) {
  if (!(w > 0) || !(h > 0)) return 1
  return Math.min(1, w / DESIGN_W, h / DESIGN_H)
}
// a quad (from quad()) laid out at the design size, shrunk by k toward the top-left corner
export function scaleQuad(q, k) {
  return k === 1 ? q : q.map(([x, y]) => [x * k, y * k])
}

// A narrow window (under NARROW_W, e.g. Castle's Left/Right Half): only the middle cards stay on
// the monitor, enlarged to fill it (laid out on a view CENTRE_SHARE as wide, its middle shown); the
// outer columns fold into side drawers (SIDE). Returns the view to lay out on and how it reaches the
// screen: screen = virtual * k - [off, 0].
export const NARROW_W = 1200
export const CENTRE_SHARE = 0.64
export const SIDE = { LOUT: 'L', LCOL: 'L', LBOT: 'L', ROUT: 'R', RCOL: 'R', RBOT: 'R' }
export function frameOf(w, h) {
  const narrow = w < NARROW_W
  const wc = narrow ? w / CENTRE_SHARE : w
  const k = fitScale(wc, h)
  return { narrow, k, off: (wc - w) / 2, v: view(wc / k, h / k) }
}
export function toScreen(q, f) {
  return f.k === 1 && f.off === 0 ? q : q.map(([x, y]) => [x * f.k - f.off, y * f.k])
}

export function view(w, h) {
  const tanV = Math.tan((FOV / 2) * (Math.PI / 180))
  return { w, h, tanV, tanH: (tanV * w) / h }
}

// Where every card sits: one spacing system (GAP between cards, MARGIN to the edge, the outer
// columns the same width; rows 30 / 31 / 39 %). Mirrored left and right.
export function layout(v) {
  const { w, h, tanH } = v
  const ga = GAP / (w / 2)
  const ge = GAP / (h / 2)
  const ma = MARGIN / (w / 2)
  const me = MARGIN / (h / 2)
  const xo = 1 - ma
  const xi = xo - 0.36
  const c = 0.19
  // how much taller the outer edge of a column looks than its middle
  const k = (a0, a1) => Math.cos(Math.atan(((a0 + a1) / 2) * tanH)) / Math.cos(Math.atan(Math.max(Math.abs(a0), Math.abs(a1)) * tanH))
  const kc = k(xi, xo)
  const top = (1 - me) / kc
  const bot = -(1 - me) / kc
  const tot = top - bot - 2 * ge
  const r1 = [top - tot * 0.3, top]
  const r2 = [r1[0] - ge - tot * 0.31, r1[0] - ge]
  const r3 = [bot, r2[0] - ge]
  const kin = k(xi - ga, c + ga)
  const tin = (1 - me) / kin
  const L = {
    LOUT: { a: [-xo, -xi], e: r1 },
    LCOL: { a: [-xo, -xi], e: r2 },
    LBOT: { a: [-xo, -xi], e: r3 },
    ROUT: { a: [xi, xo], e: r1 },
    RCOL: { a: [xi, xo], e: [r2[0] - ge * 0.5, r2[1] + ge * 0.5] },
    RBOT: { a: [xi, xo], e: r3 },
    LIN: { a: [-(xi - ga), -(c + ga)], e: [(r1[0] * kc) / kin, tin] },
    RIN: { a: [c + ga, xi - ga], e: [(r1[0] * kc) / kin, tin] },
    CLOCK: { a: [-c, c], e: [(1 - me) / k(-c, c) - 0.23, (1 - me) / k(-c, c)] },
  }
  // the gauges: 10 px under the clock, their foot level (on screen) with the foot of LIN / RIN
  const f = (a, ac) => Math.cos(Math.atan(ac * tanH)) / Math.cos(Math.atan(a * tanH))
  const linFoot = L.LIN.e[0] * f(c + ga, (xi - ga + c + ga) / 2)
  L.GAUGE = { a: [-c, c], e: [linFoot / f(c, 0), L.CLOCK.e[0] - 10 / (h / 2)] }
  return L
}

// A point on the cylinder, on screen (px).
function onScreen(v, th, y) {
  const x = R * Math.sin(th)
  const z = -R * Math.cos(th)
  return [((x / -z / v.tanH + 1) / 2) * v.w, ((1 - y / -z / v.tanV) / 2) * v.h]
}

// A card's patch of the cylinder: its angles and heights.
export function patch(v, r) {
  const t0 = Math.atan(r.a[0] * v.tanH)
  const t1 = Math.atan(r.a[1] * v.tanH)
  const tc = Math.atan(((r.a[0] + r.a[1]) / 2) * v.tanH)
  return { t0, t1, p0: r.e[0] * v.tanV * R * Math.cos(tc), p1: r.e[1] * v.tanV * R * Math.cos(tc) }
}

// The card's corners on screen: top-left, top-right, bottom-right, bottom-left.
export function quad(v, P) {
  return [onScreen(v, P.t0, P.p1), onScreen(v, P.t1, P.p1), onScreen(v, P.t1, P.p0), onScreen(v, P.t0, P.p0)]
}

// The card's top and bottom edges as curves (n segments), for drawing its frame.
export function edges(v, P, n = 24) {
  const topEdge = []
  const bottomEdge = []
  for (let i = 0; i <= n; i++) {
    const th = P.t0 + ((P.t1 - P.t0) * i) / n
    topEdge.push(onScreen(v, th, P.p1))
    bottomEdge.push(onScreen(v, th, P.p0))
  }
  return { top: topEdge, bottom: bottomEdge }
}

const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1])

// The size a widget is laid out at before it is bent onto its card.
export function sizeOf(q) {
  return { w: (dist(q[0], q[1]) + dist(q[3], q[2])) / 2, h: (dist(q[0], q[3]) + dist(q[1], q[2])) / 2 }
}

// The CSS matrix3d that maps the rectangle (0, 0, w, h) onto the quad q.
export function homography(w, h, q) {
  const [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = q
  const sx = x0 - x1 + x2 - x3
  const sy = y0 - y1 + y2 - y3
  const dx1 = x1 - x2
  const dx2 = x3 - x2
  const dy1 = y1 - y2
  const dy2 = y3 - y2
  const den = dx1 * dy2 - dx2 * dy1
  const g = (sx * dy2 - dx2 * sy) / den
  const hh = (dx1 * sy - sx * dy1) / den
  let a = x1 - x0 + g * x1
  let b = x3 - x0 + hh * x3
  const c = x0
  let d = y1 - y0 + g * y1
  let e = y3 - y0 + hh * y3
  const f = y0
  a /= w
  d /= w
  const G = g / w
  b /= h
  e /= h
  const H = hh / h
  return `matrix3d(${a},${d},0,${G},${b},${e},0,${H},0,0,1,0,${c},${f},0,1)`
}

// The MFD pages: each card gets the widgets of its own that are switched on; a card left empty
// borrows one from the fullest card (the same side first), so no card sits empty while another has
// several pages. The fixed ones are never moved.
export function distribute(shown) {
  const on = new Set(shown)
  const a = {}
  for (const k in FLEX) a[k] = FLEX[k].home.filter((id) => on.has(id))
  for (const k in FLEX) {
    if (a[k].length) continue
    const pick = (same) =>
      Object.keys(a)
        .filter((d) => a[d].length > 1 && (!same || FLEX[d].side === FLEX[k].side))
        .sort((x, y) => a[y].length - a[x].length)[0]
    const donor = pick(true) || pick(false)
    if (donor) a[k].push(a[donor].pop())
  }
  return a
}

// A card's widgets cut into pages of `cap`.
export function pagesOf(ids, cap) {
  const pages = []
  for (let i = 0; i < ids.length; i += cap) pages.push(ids.slice(i, i + cap))
  return pages
}

// The patch for one widget: its share of the card (stacked when a page holds two) above the bezel.
export function share(r, v, index, count, bezel) {
  const ge = 8 / (v.h / 2)
  const foot = bezel ? BEZEL / (v.h / 2) : 0
  const low = r.e[0] + foot
  const span = (r.e[1] - low - ge * (count - 1)) / count
  const top = r.e[1] - index * (span + ge)
  return { a: r.a, e: [top - span, top] }
}

// The strip at the foot of a card for its page buttons.
export function bezelStrip(r, v) {
  return { a: r.a, e: [r.e[0], r.e[0] + BEZEL / (v.h / 2)] }
}

// The chat panel: centred at the bottom, as wide as the room between the bottom cards allows.
export function chatWidth(v, L) {
  const left = quad(v, patch(v, L.LBOT))
  const room = v.w - 2 * (Math.max(left[1][0], left[2][0]) + GAP)
  return Math.min(room, Math.max(460, v.w * 0.36))
}
