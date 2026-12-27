// HOME's little pet: what it does (pure) and how it is drawn (a canvas, no pictures). The pet looks right; left is a mirror.

export const PETS = {
  // tip: the tail's end; sock: the feet; mask: the pale half of the face; tall: long ears; tail: how thick; tails: how many;
  // curl: a dog's, over its back; dog: no whiskers, a bigger nose
  black: { label: 'Black cat', coat: '#2b2d3a', dark: '#1b1c26', light: '#454859', belly: '#3a3d4d', inner: '#c98a9a', eye: '#ffc44d', nose: '#d98c9c' },
  orange: { label: 'Orange cat', coat: '#f0a04b', dark: '#c9702a', light: '#ffd9a0', belly: '#fff0d8', inner: '#f3a7a0', eye: '#6fbf73', nose: '#e27f7f', stripes: true, sock: '#fff0d8' },
  fox: { label: 'Fox', coat: '#e8743b', dark: '#3a2a2a', light: '#fff3e2', belly: '#fff3e2', inner: '#3a2a2a', eye: '#f2b84b', nose: '#2a1e1e', tall: true, tail: 17, tip: '#fff3e2', sock: '#3a2a2a', ears: '#3a2a2a', mask: '#fff3e2' },
  kitsune: { label: 'Kitsune', coat: '#f6f1f4', dark: '#c9bcc9', light: '#ffffff', belly: '#ffffff', inner: '#d8344a', eye: '#f0a030', nose: '#5a2530', tall: true, tail: 14, tails: 7, tip: '#d8344a', sock: '#d8344a', mask: '#ffffff', marks: '#d8344a', edge: '#ffd9a8' },
  nine: { label: 'Nine-tailed', coat: '#d9481f', dark: '#5e1a10', light: '#ffb066', belly: '#f4a24f', inner: '#7a1f12', eye: '#ffd23e', nose: '#2a0f0c', tall: true, tail: 13, tails: 9, tip: '#7a1f12', sock: '#5e1a10', ears: '#5e1a10', mask: '#f4a24f', marks: '#5e1a10', edge: '#ffb066', glow: '#ff7a2e' },
  shiba: { label: 'Shiba Inu', coat: '#dd8f48', dark: '#a9642a', light: '#fff1dc', belly: '#fff1dc', inner: '#f2b9a0', eye: '#6b4226', nose: '#2a1e1e', dog: true, curl: true, tail: 14, tip: '#fff1dc', sock: '#fff1dc', mask: '#fff1dc', brows: '#fff1dc' },
  husky: { label: 'Husky', coat: '#66728a', dark: '#454e63', light: '#ffffff', belly: '#ffffff', inner: '#d9a9ae', eye: '#7fd0ff', nose: '#1f2230', dog: true, curl: true, tail: 16, tip: '#ffffff', sock: '#ffffff', mask: '#ffffff', brows: '#ffffff', blaze: true },
}

// A pet the member made: { name, shape, coat, pale, marks, eye, tails, pattern, glow } or { name, picture }. Whatever is
// missing or wrong falls back, so an old or hand-written one still draws. Pure.
export const SHAPES = ['cat', 'fox', 'dog'], PATTERNS = ['plain', 'stripes', 'mask', 'shrine marks']
const colour = (v, or) => (/^#[0-9a-f]{6}$/i.test(v ?? '') ? v : or)
const mix = (a, b, k) => '#' + [1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - k) + parseInt(b.slice(i, i + 2), 16) * k).toString(16).padStart(2, '0')).join('')
export function petFrom(own = {}) {
  const label = String(own.name ?? '').trim().slice(0, 24) || 'My pet'
  if (own.picture) return { label, picture: own.picture }
  const shape = SHAPES.includes(own.shape) ? own.shape : 'cat', pattern = PATTERNS.includes(own.pattern) ? own.pattern : 'plain'
  const coat = colour(own.coat, '#8f7ad6'), pale = colour(own.pale, '#ffffff'), marks = colour(own.marks, '#5b3fa8')
  const tails = Math.max(1, Math.min(9, Math.round(Number(own.tails)) || 1)), bushy = shape !== 'cat' || tails > 1
  return {
    label, coat, dark: mix(coat, '#000000', 0.32), light: pale, belly: pale, inner: mix(coat, '#ff9fb0', 0.6), eye: colour(own.eye, '#ffc44d'), nose: mix(coat, '#1a0f14', 0.82),
    tall: shape === 'fox', dog: shape === 'dog', curl: shape === 'dog' && tails === 1, tails, tail: bushy ? (tails > 3 ? 13 : 16) : 8.5,
    tip: bushy ? (pattern === 'shrine marks' ? marks : pale) : undefined, sock: pattern === 'plain' ? undefined : pattern === 'shrine marks' ? marks : pale,
    mask: pattern === 'mask' ? pale : undefined, brows: pattern === 'mask' && shape === 'dog' ? pale : undefined, stripes: pattern === 'stripes', marks: pattern === 'shrine marks' ? marks : undefined,
    glow: own.glow ? marks : undefined,
  }
}

// ---------- what it does ----------
const NEAR = 34, FAR = 70, NAP_AFTER = 9, YAWN = 1.1, SWAT = 0.55, HAPPY = 1.8

// The next state. s: { state, t (seconds in it) }; see: { dist, still (seconds the target has not moved), click, reply }
export function nextState(s, see) {
  const go = (state) => ({ state, t: 0 })
  if (see.reply) return go('happy')
  if (s.state === 'nap') return see.click || see.still < 0.4 ? go('stretch') : s
  if (s.state === 'stretch') return s.t > YAWN ? go('sit') : s
  if (s.state === 'happy') return s.t > HAPPY ? go('sit') : s
  if (see.click && see.dist < 130) return go('swat')
  if (s.state === 'swat') return s.t > SWAT ? go('sit') : s
  if (s.state === 'run') return see.dist < NEAR ? go('sit') : s
  if (see.dist > FAR) return go('run')
  return see.still > NAP_AFTER && s.t > 3 ? go('nap') : s
}

export const newPet = (x, y) => ({ x, y, dir: 1, speed: 0, phase: 0, state: 'sit', t: 0, blink: 2, pose: { ...POSES.sit }, look: [0, 0] })

// One step of time. target: where it wants to be; look: what its eyes follow. Changes and returns the pet.
export function step(p, dt, { target, still = 0, click = false, reply = false }) {
  const dx = target.x - p.x, dy = target.y - p.y, dist = Math.hypot(dx, dy)
  p.t += dt
  const n = nextState({ state: p.state, t: p.t }, { dist, still, click, reply })
  if (n.state !== p.state || n.t === 0) { p.state = n.state; p.t = 0 }
  const want = p.state === 'run' ? Math.min(420, 90 + dist * 2.2) : 0
  p.speed += (want - p.speed) * Math.min(1, dt * 9)
  if (p.state === 'run' && dist > 1) {
    p.x += (dx / dist) * Math.min(dist, p.speed * dt)
    p.y += (dy / dist) * Math.min(dist, p.speed * dt)
  }
  if (Math.abs(dx) > 8 && p.state !== 'nap') p.dir = dx > 0 ? 1 : -1
  p.phase += dt * (p.state === 'run' ? 6 + p.speed / 28 : 2)
  p.blink = p.blink < -0.14 ? 2 + ((p.phase * 7) % 3) : p.blink - dt
  const to = POSES[p.state], k = 1 - Math.exp(-dt * (p.state === 'swat' ? 22 : 11))
  for (const key in to) p.pose[key] += (to[key] - p.pose[key]) * k
  const d = Math.max(60, dist)
  p.look = [((dx * p.dir) / d) * 2.6, ((dy + 60) / d) * 2.2]
  return p
}

// Asleep long enough to have settled: nothing moves, so nothing has to be drawn.
export const settled = (p) => p.state === 'nap' && p.t > 8

// ---------- how it stands: joints in px from the ground under its middle ----------
// h hip, s shoulder, e head; f/g front feet, b/c back feet; tail: tip and bend; lid 0 shut..1 open; ear 1 up
const POSES = {
  run: { hx: -23, hy: -33, hr: 15, sx: 17, sy: -35, sr: 15, ex: 35, ey: -53, fx: 22, fy: 0, gx: 15, gy: 0, bx: -26, by: 0, cx: -19, cy: 0, tx: -58, ty: -58, ux: -46, uy: -30, lid: 1, ear: 0.8, tilt: 0, ta: 172, tb: 262, tl: 58, up: 1 },
  sit: { hx: -11, hy: -19, hr: 19, sx: 5, sy: -33, sr: 15, ex: 11, ey: -61, fx: 15, fy: 0, gx: 6, gy: 0, bx: -2, by: 0, cx: -14, cy: 0, tx: -40, ty: -26, ux: -42, uy: 2, lid: 1, ear: 1, tilt: 0, ta: 182, tb: 274, tl: 62, up: 1 },
  nap: { hx: -13, hy: -15, hr: 16, sx: 8, sy: -14, sr: 15, ex: 22, ey: -20, fx: 24, fy: 0, gx: 16, gy: 0, bx: -4, by: 0, cx: -14, cy: 0, tx: 6, ty: -3, ux: -40, uy: 4, lid: 0, ear: 0.6, tilt: 0.16, ta: 172, tb: 226, tl: 46, up: 0 },
  stretch: { hx: -22, hy: -36, hr: 16, sx: 13, sy: -18, sr: 14, ex: 32, ey: -32, fx: 40, fy: 0, gx: 32, gy: 0, bx: -24, by: 0, cx: -17, cy: 0, tx: -40, ty: -78, ux: -46, uy: -48, lid: 0.1, ear: 0.4, tilt: -0.14, ta: 205, tb: 290, tl: 60, up: 1 },
  swat: { hx: -11, hy: -20, hr: 19, sx: 7, sy: -36, sr: 15, ex: 15, ey: -64, fx: 44, fy: -46, gx: 8, gy: 0, bx: -2, by: 0, cx: -14, cy: 0, tx: -46, ty: -44, ux: -44, uy: -4, lid: 1, ear: 1, tilt: 0.06, ta: 180, tb: 272, tl: 64, up: 1 },
  happy: { hx: -11, hy: -20, hr: 19, sx: 5, sy: -35, sr: 15, ex: 11, ey: -65, fx: 15, fy: 0, gx: 6, gy: 0, bx: -2, by: 0, cx: -14, cy: 0, tx: -30, ty: -66, ux: -48, uy: -16, lid: -1, ear: 1, tilt: -0.1, ta: 176, tb: 282, tl: 70, up: 1 },
}

// ---------- how it is drawn ----------
export function draw(c, p, look, scale = 1) {
  if (look.picture) { drawPicture(c, p, look.picture, scale); return says(c, p, scale) }
  const q = p.pose, run = p.state === 'run' ? Math.min(1, p.speed / 160) : 0, w = p.phase
  const bob = run ? Math.abs(Math.sin(w)) * -5 * run : Math.sin(w * (p.state === 'nap' ? 0.6 : 0.9)) * 0.7
  const lean = run * Math.sin(w) * 2.4
  const foot = (x, y, o) => [x + Math.cos(w + o) * 15 * run, y - Math.max(0, Math.sin(w + o)) * 11 * run]
  const hip = [q.hx, q.hy + bob + lean], sh = [q.sx, q.sy + bob - lean], head = [q.ex, q.ey + bob * 1.2]
  const F = foot(q.fx, q.fy, 0), G = foot(q.gx, q.gy, 0.7), B = foot(q.bx, q.by, 3.1), C = foot(q.cx, q.cy, 3.8)
  const wag = Math.sin(w * (p.state === 'happy' ? 5 : 1.3)) * (p.state === 'nap' ? 0.6 : p.state === 'happy' ? 9 : 5)
  // a tail is a line from its root: one, a dog's curl over its back, or up to nine opened like a fan
  const base = [q.hx - q.hr * 0.6, q.hy + 2 + bob], many = look.tails ?? 1, rad = Math.PI / 180
  const bend = (m, e) => (k) => { const u = 1 - k; return [u * u * base[0] + 2 * u * k * m[0] + k * k * e[0], u * u * base[1] + 2 * u * k * m[1] + k * k * e[1]] }
  const plain = bend([q.ux, q.uy + bob], [q.tx + wag, q.ty + bob])
  const curl = (k) => { const at = (i) => { const an = (150 + i * 265) * rad, R = 13 - i * 5; return [q.hx - q.hr * 0.72 + Math.cos(an) * R + wag * 0.25, q.hy - q.hr - 6 + bob + Math.sin(an) * R] }; if (k > 0.25) return at((k - 0.25) / 0.75); const s = at(0), j = k / 0.25; return [base[0] + (s[0] - base[0]) * j, base[1] - 4 + (s[1] - base[1] + 4) * j] }
  const tails = many === 1
    ? [look.curl ? (k) => { const A = plain(k), B = curl(k); return [A[0] + (B[0] - A[0]) * q.up, A[1] + (B[1] - A[1]) * q.up] } : plain]
    : Array.from({ length: many }, (_, i) => {
      const at = i / (many - 1), an = (q.ta + (q.tb - q.ta) * at) * rad + Math.sin(w * (p.state === 'happy' ? 3 : 0.9) + i * 0.8) * 0.06 * (q.up + 0.3), L = q.tl * (1 - Math.abs(at - 0.5) * 0.24)
      return bend([base[0] + Math.cos(an - 0.35) * L * 0.55, base[1] + Math.sin(an - 0.35) * L * 0.55], [base[0] + Math.cos(an) * L, Math.min(-5, base[1] + Math.sin(an) * L)])
    })
  c.save(); c.scale(p.dir * scale, scale); c.lineCap = c.lineJoin = 'round'

  const limb = (a, b, r, color, bend = 0) => { c.strokeStyle = color; c.lineWidth = r; c.beginPath(); c.moveTo(...a); c.quadraticCurveTo((a[0] + b[0]) / 2 + bend, (a[1] + b[1]) / 2, b[0], b[1] - r / 2); c.stroke() }
  const curve = (tail, r, color, from = 0) => { c.strokeStyle = color; c.lineWidth = r; c.beginPath(); for (let i = 0; i <= 20; i++) c[i ? 'lineTo' : 'moveTo'](...tail(from + ((1 - from) * i) / 20)); c.stroke() }
  const blob = (grow, color) => { const dx = sh[0] - hip[0], dy = sh[1] - hip[1], n = Math.hypot(dx, dy) || 1, R = q.hr + grow, r = q.sr + grow, nx = -dy / n, ny = dx / n; c.fillStyle = color; c.beginPath(); c.arc(...hip, R, 0, 7); c.fill(); c.beginPath(); c.arc(...sh, r, 0, 7); c.fill(); c.beginPath(); c.moveTo(hip[0] + nx * R, hip[1] + ny * R); c.lineTo(sh[0] + nx * r, sh[1] + ny * r); c.lineTo(sh[0] - nx * r, sh[1] - ny * r); c.lineTo(hip[0] - nx * R, hip[1] - ny * R); c.fill() }
  const tailWide = look.tail ?? 8.5, tall = look.tall
  const ears = (grow, color) => { for (const s of [-1, 1]) { c.save(); c.translate(s * 11, -12); c.rotate(s * (0.24 + (1 - q.ear) * 0.7)); c.fillStyle = c.strokeStyle = color; c.lineWidth = 3 + grow * 2; c.beginPath(); c.moveTo(-8, 5); c.quadraticCurveTo(-4, -10, s * 2, tall ? -22 : look.dog ? -14 : -17); c.quadraticCurveTo(6, -8, 8, 5); c.closePath(); c.fill(); c.stroke(); c.restore() } }
  const face = (grow, color) => { c.fillStyle = color; c.beginPath(); c.ellipse(0, 0, 21 + grow, 17.5 + grow, 0, 0, 7); c.fill() }
  const atHead = (work) => { c.save(); c.translate(...head); c.rotate(q.tilt + run * 0.05 * Math.sin(w)); work(); c.restore() }

  // the sticker's white edge: every part once, a little larger
  const edge = look.edge ?? '#ffffff', o = 6
  if (look.glow) { c.shadowColor = look.glow; c.shadowBlur = 16 }
  for (const one of tails) curve(one, tailWide + o, edge); for (const [a, b] of [[hip, C], [sh, G], [hip, B], [sh, F]]) limb(a, b, 9 + o, edge)
  blob(o / 2, edge); atHead(() => { ears(o / 2, edge); face(o / 2, edge) }); c.shadowBlur = 0

  const drawTails = () => { for (const one of tails) { if (many > 1) curve(one, tailWide + 2, look.dark); curve(one, tailWide, look.coat); if (look.tip) curve(one, tailWide - 3, look.tip, look.curl ? 0.72 : 0.76) } }
  const over = look.curl && q.up > 0.5
  if (!over) drawTails()
  const sock = (a, b, far) => { limb(a, b, 9, far ? look.dark : look.coat); if (look.sock) { c.fillStyle = look.sock; c.beginPath(); c.ellipse(b[0] + 1.5, b[1] - 3.6, 5.8, 3.9, 0, 0, 7); c.fill() } }
  sock(hip, C, true); sock(sh, G, true)
  blob(0, look.coat)
  if (q.lid > 0.05 || p.state !== 'nap') { c.fillStyle = look.belly; c.globalAlpha = look.belly === '#3a3d4d' ? 0.7 : 1; c.beginPath(); c.ellipse(sh[0] + q.sr * 0.45, sh[1] + 4, q.sr * 0.5, q.sr * 0.72, 0.25, 0, 7); c.fill(); c.globalAlpha = 1 }
  if (look.stripes) { c.strokeStyle = look.dark; c.lineWidth = 3.4; for (const t of [0.05, 0.36, 0.66]) { const x = hip[0] + (sh[0] - hip[0]) * t, y = hip[1] + (sh[1] - hip[1]) * t, r = q.hr + (q.sr - q.hr) * t; c.beginPath(); c.moveTo(x - 4, y - r + 1.5); c.quadraticCurveTo(x - 1, y - r * 0.55, x - 5, y - r * 0.2); c.stroke() } curve(tails[0], 8.5, look.dark, 0.86) }
  sock(hip, B, false); if (p.state !== 'swat') sock(sh, F, false)
  if (over) { curve(tails[0], tailWide + 2.5, look.dark, 0.25); drawTails() }
  if (q.hy > -26) { c.strokeStyle = look.dark; c.globalAlpha = 0.45; c.lineWidth = 2; c.beginPath(); c.arc(hip[0] + 2, hip[1] + 5, q.hr * 0.72, -1.9, 0.5); c.stroke(); c.globalAlpha = 1 }

  atHead(() => {
    ears(0, look.ears ?? look.coat); for (const s of [-1, 1]) { c.save(); c.translate(s * 11, -12); c.rotate(s * (0.24 + (1 - q.ear) * 0.7)); c.fillStyle = look.ears ? look.coat : look.inner; c.beginPath(); c.moveTo(-4, 4); c.quadraticCurveTo(-2, -6, s, tall ? -13 : look.dog ? -8 : -11); c.quadraticCurveTo(3, -5, 4, 4); c.fill(); c.restore() }
    face(0, look.coat)
    if (look.blaze) { c.fillStyle = look.mask; c.beginPath(); c.moveTo(2, 4); c.quadraticCurveTo(3, -8, 5, -13); c.quadraticCurveTo(7, -8, 8, 4); c.fill() }
    if (look.brows) { c.fillStyle = look.brows; for (const x of [-4, 13]) { c.beginPath(); c.ellipse(x, -9.6, 3.4, 2.1, x < 0 ? 0.35 : -0.35, 0, 7); c.fill() } }
    if (look.marks) { c.fillStyle = look.marks; c.beginPath(); c.ellipse(5, -11, 1.9, 4, 0, 0, 7); c.fill(); for (const s of [-1, 1]) { c.beginPath(); c.ellipse(5 + s * 4.4, -10.4, 1.2, 2.7, s * 0.4, 0, 7); c.fill() } c.strokeStyle = look.marks; c.lineWidth = 1.7; for (const [x, s] of [[-14, 1], [19.5, -1]]) for (const y of [4.5, 8]) { c.beginPath(); c.moveTo(x, y); c.quadraticCurveTo(x + s * 2.5, y + 1.6, x + s * 5, y + 0.6); c.stroke() } }
    if (look.mask && !look.marks) { c.fillStyle = look.mask; for (const s of [-1, 1]) { c.beginPath(); c.moveTo(5, 1); c.quadraticCurveTo(5 + s * 9, -3, 2 + s * 18, 3); c.quadraticCurveTo(3 + s * 13, 16, 5, 16.5); c.fill() } }
    if (look.stripes) { c.strokeStyle = look.dark; c.lineWidth = 2.8; for (const x of [-4, 2.5, 9]) { c.beginPath(); c.moveTo(x, -16.4 + Math.abs(x - 2.5) * 0.15); c.lineTo(2.5 + (x - 2.5) * 0.75, -9.5); c.stroke() } c.fillStyle = look.belly; c.beginPath(); c.ellipse(5, 8, 9, 6.6, 0, 0, 7); c.fill() }
    const lid = p.blink < 0 && q.lid > 0 ? 0.08 : q.lid
    for (const x of [-4.5, 13]) {
      if (lid < 0.3) { c.strokeStyle = look === PETS.black ? look.eye : look.marks ?? look.dark; c.lineWidth = 2.2; c.beginPath(); c.arc(x, lid < -0.3 ? 1 : -3, 4.2, lid < -0.3 ? Math.PI * 1.12 : 0.35, lid < -0.3 ? Math.PI * 1.88 : Math.PI - 0.35); c.stroke(); continue }
      c.fillStyle = look.eye; c.beginPath(); c.ellipse(x, -1.5, 5.2, 5.8 * lid, 0, 0, 7); c.fill()
      c.fillStyle = '#14141c'; c.beginPath(); c.ellipse(x + p.look[0] * 0.75, -1.5 + p.look[1] * 0.7, 2.9, 4.4 * lid, 0, 0, 7); c.fill()
      c.fillStyle = '#fff'; c.beginPath(); c.arc(x + p.look[0] * 0.75 + 1.2, -3.6 + p.look[1] * 0.5, 1.25, 0, 7); c.fill()
    }
    c.fillStyle = look.nose; c.beginPath(); c.ellipse(5, 6, look.tall || look.dog ? 3.4 : 2.5, look.tall || look.dog ? 2.6 : 1.8, 0, 0, 7); c.fill()
    c.strokeStyle = look === PETS.black ? '#8d90a6' : look.marks ? look.nose : look.dark; c.lineWidth = 1.4; c.beginPath(); c.moveTo(1.4, 9); c.quadraticCurveTo(3.4, 11.4, 5, 8.6); c.quadraticCurveTo(6.6, 11.4, 8.6, 9); c.stroke()
    c.globalAlpha = 0.6; c.lineWidth = 1; if (!look.dog) for (const s of [-1, 1]) for (const y of [5, 9]) { c.beginPath(); c.moveTo(5 + s * 10, y); c.lineTo(5 + s * 21, y + (y - 7) * 0.9); c.stroke() } c.globalAlpha = 1
  })
  if (p.state === 'swat') { limb(sh, F, 9 + o, edge); sock(sh, F, false); limb(sh, F, 9, look.coat) }
  c.restore()

  says(c, p, scale)
}

function drawPicture(c, p, img, scale) {
  const wide = img.naturalWidth || img.width, high = img.naturalHeight || img.height; if (!wide || !high) return
  const k = Math.min(100 / wide, 92 / high), W = wide * k, H = high * k, run = p.state === 'run', nap = 1 - Math.max(0, Math.min(1, p.pose.up))
  const hop = run ? Math.abs(Math.sin(p.phase * 0.7)) * 13 : p.state === 'happy' ? Math.abs(Math.sin(p.t * 6)) * 12 : 0, breath = Math.sin(p.phase * 0.7) * 0.012
  c.save(); c.scale(p.dir * scale, scale); c.translate(0, -hop); c.rotate((run ? Math.sin(p.phase * 0.7) * 0.07 : 0) + (p.state === 'swat' ? 0.22 : 0) + nap * 0.06)
  c.scale(1 + nap * 0.1 - breath, 1 - nap * 0.28 + breath); c.drawImage(img, -W / 2, -H, W, H); c.restore()
}

function says(c, p, scale) {
  const say = (text, x, y, a, size) => { c.globalAlpha = Math.max(0, a); c.font = `600 ${size * scale}px "Segoe UI", sans-serif`; c.fillText(text, x * scale, y * scale); c.globalAlpha = 1 }
  if (p.state === 'nap') { c.fillStyle = '#cfe0ff'; for (let i = 0; i < 3; i++) { const t = (p.t * 0.45 + i / 3) % 1; say('z', p.dir * (30 + t * 16) - 4, -36 - t * 34, Math.sin(t * Math.PI), 11 + i * 3) } }
  if (p.state === 'happy') { c.fillStyle = '#ff8fb0'; for (let i = 0; i < 3; i++) { const t = p.t * 0.7 - i * 0.16; if (t > 0 && t < 1) say('♥', (i - 1) * 24 - 6, -88 - t * 26, Math.sin(t * Math.PI), 13 + i * 2) } }
}

export function drawYarn(c, r, turn) {
  c.save(); c.fillStyle = '#fff'; c.beginPath(); c.arc(0, 0, r + 2.5, 0, 7); c.fill()
  c.fillStyle = '#e6688a'; c.beginPath(); c.arc(0, 0, r, 0, 7); c.fill(); c.clip(); c.rotate(turn); c.strokeStyle = '#ffb3c6'; c.lineWidth = 1.6
  for (const a of [0, 1.05, 2.1]) { c.rotate(a); for (const d of [-0.5, 0, 0.5]) { c.beginPath(); c.ellipse(0, d * r, r * 1.1, r * 0.35, 0, 0, Math.PI); c.stroke() } }
  c.restore()
}

// ---------- the yarn ----------
// One step of the ball between a and b: it rolls and slows, turns at the walls, and a pet beside a slow ball bats it to
// the roomier side. After six hits the game ends. Changes the ball; returns 'hit', 'done' or ''. Pure.
export function rollYarn(yarn, p, dt, a, b, force) {
  yarn.x += yarn.vx * dt
  yarn.vx *= Math.exp(-dt * 0.9)
  yarn.turn += (yarn.vx * dt) / 11
  if (yarn.x < a || yarn.x > b) {
    yarn.x = Math.max(a, Math.min(b, yarn.x))
    yarn.vx *= -0.7
  }
  if (p.state === 'run' || Math.abs(p.x - yarn.x) >= 90 || Math.abs(yarn.vx) >= 60) return ''
  if (++yarn.hits > 6) return 'done'
  yarn.vx = (yarn.x > (a + b) / 2 ? -1 : 1) * force
  return 'hit'
}

// Every pet to choose from: Castle's own, then the member's. An id nobody has (a pet since removed) is the black cat.
export const allPets = (own = []) => [...Object.entries(PETS).map(([id, look]) => ({ id, look })), ...own.map((o) => ({ id: o.id, look: petFrom(o), own: true }))]
export const WORDS = { sit: 'Watching you', run: 'Coming!', nap: 'Napping', stretch: 'A good stretch', swat: 'Swat!', happy: 'Heard the reply' }
