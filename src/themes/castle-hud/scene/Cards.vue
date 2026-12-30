<script setup>
// The Cockpit's cards: Castle's real widgets bent onto a curved monitor (layout.js). Each card is a
// frame we draw (glass, a thin border, cut corners, a glow on hover); the widget itself is placed on it
// through the theme-scene placer (themes/scenes.js), so HOME keeps every widget's own behaviour.
// Cards with more than one widget turn their pages like an MFD: every 12 s, held for a minute after a
// page is picked, and only while HOME is in view in a window that is in front. The chat panel folds down at the bottom-centre. Nothing here moves the member's own
// widget arrangement, which other themes keep using.
import { computed, onBeforeUnmount, onMounted, reactive, ref, shallowRef, watch } from 'vue'
import { scenePlacer } from '../../scenes.js'
import { shouldTurn } from './cockpit.js'
import { BARE, BEZEL, CHAMFER, FIXED, FLAT, FLEX, MARGIN, SIDE, bezelStrip, cardOf, chatWidth, distribute, edges, frameOf, homography, layout, pagesOf, patch, quad, share, sizeOf, toScreen } from './layout.js'

const props = defineProps({
  width: { type: Number, default: 1 },
  height: { type: Number, default: 1 },
  hit: { type: Boolean, default: false },
  // HOME in view, the window visible and in front: the pages turn by themselves only then
  visible: { type: Boolean, default: true },
  awake: { type: Boolean, default: true },
  focused: { type: Boolean, default: true },
})

const frames = ref(null)
const drawerLayer = ref(null) // the open drawer's panel and card frames, above the view, below the drawer's widgets
const chatEdge = ref(null)
const chatUp = defineModel('chatUp', { type: Boolean, default: false })
const shown = ref([])
const pageAt = ref({}) // card -> page index
const heldUntil = {} // card -> time a picked page is held until
const cells = shallowRef({}) // widget id -> its style on HOME
const cards = shallowRef({}) // card -> { pages, idx, q, bezel }
const chatBox = ref(null)
const wide = ref(false)
// the card borders (v9's toggle; DHelm: on by default), remembered on this computer
const BORDERS_KEY = 'castle-hud:borders'
function savedBorders() {
  try {
    return localStorage.getItem(BORDERS_KEY) !== 'off'
  } catch {
    return true
  }
}
const borders = ref(savedBorders())
function toggleBorders() {
  borders.value = !borders.value
  try {
    localStorage.setItem(BORDERS_KEY, borders.value ? 'on' : 'off')
  } catch {
    // kept for this session only
  }
  drawFrames()
}
// ---------- the side drawers (a narrow window) ----------
// The outer columns fold into a drawer on each side, for a quick look: a tab at the edge opens one;
// it closes when the pointer leaves it, on a press elsewhere, on Escape, or when the chat or the
// other drawer opens; never while one of its widgets is in use (a pop-up open, typing in it).
const DRAWER_W = 300
const narrow = ref(false)
const drawer = ref(null) // 'L' | 'R' | null: the one wanted open
const slide = reactive({ L: 0, R: 0 }) // 0 shut .. 1 open
let sliding = 0
let lastSlide = 0
let shutTimer = 0
function stepSlide(now) {
  const dt = lastSlide ? Math.min(0.05, (now - lastSlide) / 1000) : 0.016
  lastSlide = now
  let moving = false
  for (const side of ['L', 'R']) {
    const target = drawer.value === side ? 1 : 0
    const next = Math.min(1, Math.max(0, slide[side] + (target ? 1 : -1) * (dt / 0.28)))
    if (next !== slide[side]) moving = true
    slide[side] = next
  }
  build()
  sliding = moving ? requestAnimationFrame(stepSlide) : 0
  if (!moving) lastSlide = 0
}
function runSlide() {
  if (!sliding) sliding = requestAnimationFrame(stepSlide)
}
function openDrawer(side) {
  clearTimeout(shutTimer)
  drawer.value = side
  chatUp.value = false
  runSlide()
}
function shutDrawer() {
  clearTimeout(shutTimer)
  if (!drawer.value) return
  drawer.value = null
  runSlide()
}
// a drawer stays while one of its widgets is in use
function drawerBusy() {
  if (document.querySelector('.gauge-panel, .weather-panel, .solat-panel, .pet-panel, .music-panel, .sweep-panel, .sweep-backdrop, .sheet-window')) return true
  const a = document.activeElement
  const id = a?.closest?.('.widget-slot')?.dataset.widget
  return !!(id && SIDE[whereIs[id]] && a.matches('input, textarea, select, [contenteditable]'))
}
function drawerRect(side, open = slide[side]) {
  const x = side === 'L' ? MARGIN - (1 - open) * (DRAWER_W + MARGIN + 8) : props.width - MARGIN - DRAWER_W + (1 - open) * (DRAWER_W + MARGIN + 8)
  // it ends above the bottom row (Manage widgets · Open chat · Borders: 32 px + 18 px + a gap)
  return { x, y: MARGIN, w: DRAWER_W, h: props.height - MARGIN - 64 }
}
function overDrawer(e) {
  if (!drawer.value || !home) return false
  const h = home.getBoundingClientRect()
  // where the drawer ends up, so a pointer that moves in while it is still sliding out counts as inside
  const r = drawerRect(drawer.value, 1)
  const x = e.clientX - h.left
  const y = e.clientY - h.top
  return x >= r.x - 6 && x <= r.x + r.w + 6 && y >= r.y - 6 && y <= r.y + r.h + 6
}
function shutSoon() {
  clearTimeout(shutTimer)
  shutTimer = setTimeout(() => {
    if (drawerBusy()) return shutSoon()
    shutDrawer()
  }, 600)
}
function onKey(e) {
  if (e.key === 'Escape' && drawer.value && !drawerBusy()) shutDrawer()
}
watch(chatUp, (up) => up && shutDrawer())
function shutWhenOpen() {
  if (drawer.value) shutSoon()
}

let whereIs = {} // widget id -> the card it is on now (a borrowed widget sits on another card)
const NAMES = { clock: 'Clock', gauges: 'Gauges', weather: 'Weather', solat: 'Solat', pet: 'Pet', music: 'Music', disks: 'Disks', sentinel: 'Sentinel', automations: 'Automations', calendar: 'Calendar', sweep: 'Sweep', usage: 'Usage', today: 'Today', projects: 'Projects', diary: 'Diary', growth: 'Growth', backup: 'Backup', database: 'Database', 'credit-openai': 'OpenAI', 'credit-seedance': 'Seedance', 'credit-suno': 'Suno', 'credit-elevenlabs': 'ElevenLabs' }

let home = null
let panel = null
let mutations = null
let panelWatch = null
let panelClass = null
let turner = 0
let hover = null
const glow = {}
let glowing = 0

// ---------- where everything goes ----------

function build() {
  if (props.width < 50 || props.height < 50) return
  // laid out at the design size at least (a smaller window shrinks the cockpit by f.k); a narrow
  // one keeps only the middle cards, enlarged, and folds the outer columns into the drawers
  const f = frameOf(props.width, props.height)
  if (narrow.value !== f.narrow) {
    narrow.value = f.narrow
    if (!f.narrow) {
      drawer.value = null
      slide.L = slide.R = 0
    }
  }
  const k0 = f.k
  const v = f.v
  const L = layout(v)
  // where a part of a card goes on screen (q) and the size its widget is laid out at (s)
  const place = (k, r) => {
    const side = f.narrow ? SIDE[k] : null
    if (!side) {
      const vq = quad(v, patch(v, r))
      return { q: toScreen(vq, f), s: sizeOf(vq), k: k0 }
    }
    // in a drawer: flat, at full size; the column's height spread over the drawer
    const top = side === 'L' ? L.LOUT.e[1] : L.ROUT.e[1]
    const bot = side === 'L' ? L.LBOT.e[0] : L.RBOT.e[0]
    const [a0, a1] = L[k].a
    const d = drawerRect(side)
    const fx = (a) => d.x + ((a - a0) / (a1 - a0)) * d.w
    const fy = (e) => d.y + ((top - e) / (top - bot)) * d.h
    const q = [[fx(r.a[0]), fy(r.e[1])], [fx(r.a[1]), fy(r.e[1])], [fx(r.a[1]), fy(r.e[0])], [fx(r.a[0]), fy(r.e[0])]]
    return { q, s: sizeOf(q), k: 1 }
  }
  const ids = shown.value
  const flex = distribute(ids)
  const nextCells = {}
  const nextCards = {}
  for (const k of Object.keys(L)) {
    const fixedId = Object.keys(FIXED).find((id) => FIXED[id] === k)
    const mine = fixedId ? (ids.includes(fixedId) ? [fixedId] : []) : flex[k] ?? []
    const whole = place(k, L[k])
    const cap = fixedId ? 1 : k === 'RBOT' && whole.s.h >= 240 ? 2 : FLEX[k].cap
    const pages = pagesOf(mine, cap)
    const idx = Math.min(pageAt.value[k] ?? 0, Math.max(0, pages.length - 1))
    const paged = pages.length > 1
    const side = f.narrow ? SIDE[k] ?? null : null
    // a middle card the open drawer reaches steps aside while the drawer is out
    // (DHelm 29 Nov) the drawer lies over the view: the cards behind stay where they are and dim
    const veil = f.narrow && !side ? Math.max(slide.L, slide.R) : 0
    const alpha = 1 - 0.55 * veil
    const shut = side && slide[side] === 0
    nextCards[k] = { pages, idx, down: !mine.length, bare: BARE.has(k), side, shut, q: whole.q, alpha }
    if (paged) {
      const { q, s } = place(k, bezelStrip(L[k], v))
      nextCards[k].bezel = { w: s.w, h: s.h, transform: homography(s.w, s.h, q), shut, alpha, side }
    }
    pages.forEach((page, p) => {
      page.forEach((id, i) => {
        const { q, s, k: sk } = place(k, share(L[k], v, i, page.length, paged))
        const here = p === idx && !shut
        const style = { left: '0px', top: '0px', width: `${s.w}px`, height: `${s.h}px`, transformOrigin: '0 0', visibility: here ? 'visible' : 'hidden', pointerEvents: here && !veil ? '' : 'none' }
        if (veil) style.opacity = alpha
        // drawer widgets sit on the drawer and stay still (the flight's zoom, shake and glitch go on behind)
        if (side) Object.assign(style, { zIndex: 3, translate: 'none', scale: 'none', animation: 'none' })
        else if (f.narrow) style.zIndex = 1
        if (FLAT.has(k)) {
          // the clock: a curved card, flat text
          const cx = (q[0][0] + q[1][0] + q[2][0] + q[3][0]) / 4
          const cy = (q[0][1] + q[1][1] + q[2][1] + q[3][1]) / 4
          style.transform = `translate(${cx - (s.w * sk) / 2}px, ${cy - (s.h * sk) / 2}px)` + (sk < 1 ? ` scale(${sk})` : '')
        } else style.transform = homography(s.w, s.h, q)
        nextCells[id] = style
      })
    })
  }
  whereIs = Object.fromEntries(Object.entries(nextCards).flatMap(([k, c]) => c.pages.flat().map((id) => [id, k])))
  cells.value = nextCells
  cards.value = nextCards
  // narrow: the chat leaves room for the two buttons beside it
  // the HUD lines stay off an open drawer
  const reachL = slide.L ? drawerRect('L').x + DRAWER_W + MARGIN : 0
  const reachR = slide.R ? props.width - drawerRect('R').x + MARGIN : 0
  home?.style.setProperty('--cockpit-drawer-l', `${Math.max(0, reachL)}px`)
  home?.style.setProperty('--cockpit-drawer-r', `${Math.max(0, reachR)}px`)
  const chatW = f.narrow ? Math.max(320, props.width - 2 * (150 + 22 + MARGIN)) : chatWidth(v, L) * k0
  home?.style.setProperty('--cockpit-chat-width', `${chatW}px`)
  drawFrames()
}

// the placer HOME asks for each widget's place (null: a widget the cockpit does not know stays as always)
const placer = (id) => cells.value[id] ?? null

// ---------- the frames ----------

function framePath(g, top, bottom) {
  const k = CHAMFER
  const n = top.length - 1
  // the curve is gentle: the corner cut is taken on the end segments of each edge
  const along = (a, b, d) => {
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
    return [a[0] + ((b[0] - a[0]) * d) / l, a[1] + ((b[1] - a[1]) * d) / l]
  }
  g.beginPath()
  g.moveTo(...along(top[0], top[1], k))
  for (let i = 1; i < n; i++) g.lineTo(...top[i])
  g.lineTo(...along(top[n], top[n - 1], k))
  g.lineTo(...along(top[n], bottom[n], k))
  g.lineTo(...along(bottom[n], top[n], k))
  g.lineTo(...along(bottom[n], bottom[n - 1], k))
  for (let i = n - 1; i > 0; i--) g.lineTo(...bottom[i])
  g.lineTo(...along(bottom[0], bottom[1], k))
  g.lineTo(...along(bottom[0], top[0], k))
  g.lineTo(...along(top[0], bottom[0], k))
  g.closePath()
  return { top, bottom }
}

function drawFrames() {
  const canvas = frames.value
  if (!canvas || props.width < 50) return
  const dpr = Math.min(window.devicePixelRatio || 1, 2)
  const W = Math.round(props.width * dpr)
  const H = Math.round(props.height * dpr)
  if (canvas.width !== W || canvas.height !== H) {
    canvas.width = W
    canvas.height = H
  }
  const g = canvas.getContext('2d')
  g.setTransform(dpr, 0, 0, dpr, 0, 0)
  g.clearRect(0, 0, props.width, props.height)
  const f = frameOf(props.width, props.height)
  const L = layout(f.v)
  const layer = drawerLayer.value
  let dg = null
  if (layer) {
    if (layer.width !== W || layer.height !== H) {
      layer.width = W
      layer.height = H
    }
    dg = layer.getContext('2d')
    dg.setTransform(dpr, 0, 0, dpr, 0, 0)
    dg.clearRect(0, 0, props.width, props.height)
  }
  // the drawer's backing: a dark panel from the edge, so its cards read as one drawer
  for (const side of f.narrow && dg ? ['L', 'R'] : []) {
    if (!slide[side]) continue
    const g = dg
    const d = drawerRect(side)
    const x0 = side === 'L' ? 0 : d.x - MARGIN
    const x1 = side === 'L' ? d.x + d.w + MARGIN : props.width
    const grad = g.createLinearGradient(side === 'L' ? x0 : x1, 0, side === 'L' ? x1 : x0, 0)
    // solid: what is behind does not show through
    grad.addColorStop(0, `rgba(2, 9, 20, ${0.97 * slide[side]})`)
    grad.addColorStop(1, `rgba(3, 13, 28, ${0.95 * slide[side]})`)
    g.fillStyle = grad
    g.fillRect(x0, 0, x1 - x0, props.height)
    // a soft shadow off the open edge
    const sx = side === 'L' ? x1 : x0
    const sh = g.createLinearGradient(sx, 0, side === 'L' ? sx + 28 : sx - 28, 0)
    sh.addColorStop(0, `rgba(0, 3, 8, ${0.55 * slide[side]})`)
    sh.addColorStop(1, 'rgba(0, 3, 8, 0)')
    g.fillStyle = sh
    g.fillRect(side === 'L' ? sx : sx - 28, 0, 28, props.height)
    g.strokeStyle = `rgba(110, 225, 255, ${0.35 * slide[side]})`
    g.lineWidth = 1
    g.beginPath()
    const edgeX = side === 'L' ? d.x + d.w + MARGIN - 0.5 : d.x - MARGIN + 0.5
    g.moveTo(edgeX, 0)
    g.lineTo(edgeX, props.height)
    g.stroke()
  }
  const g0 = g
  for (const [k, card] of Object.entries(cards.value)) {
    if (card.bare || card.shut) continue
    if (card.side && !dg) continue
    const g = card.side ? dg : g0
    g.globalAlpha = card.alpha ?? 1
    let top
    let bottom
    if (card.side) {
      // a drawer card: flat
      const [a, b, c, d] = card.q
      const line = (p, q2) => Array.from({ length: 25 }, (_, i) => [p[0] + ((q2[0] - p[0]) * i) / 24, p[1] + ((q2[1] - p[1]) * i) / 24])
      top = line(a, b)
      bottom = line(d, c)
    } else {
      const e = edges(f.v, patch(f.v, L[k]))
      top = toScreen(e.top, f)
      bottom = toScreen(e.bottom, f)
    }
    framePath(g, top, bottom)
    const x0 = top[0][0]
    const x1 = top[top.length - 1][0]
    const grad = g.createLinearGradient(x0, top[0][1], x1, bottom[bottom.length - 1][1])
    grad.addColorStop(0, card.down ? 'rgba(2, 8, 16, 0.45)' : 'rgba(6, 26, 50, 0.62)')
    grad.addColorStop(1, card.down ? 'rgba(2, 8, 16, 0.45)' : 'rgba(3, 14, 30, 0.55)')
    g.fillStyle = grad
    g.fill()
    const dim = card.down ? 0.14 : 1
    if (borders.value) {
      g.strokeStyle = `rgba(110, 225, 255, ${0.2 * dim})`
      g.lineWidth = 1
      g.stroke()
    }
    const lit = glow[k] ?? 0
    if (lit > 0.01) {
      g.save()
      g.globalAlpha = lit * (card.alpha ?? 1)
      g.strokeStyle = 'rgba(110, 225, 255, 0.85)'
      g.lineWidth = 2
      g.shadowColor = 'rgba(127, 230, 255, 0.7)'
      g.shadowBlur = 6
      g.stroke()
      g.restore()
    }
    // ticks along the top edge, between 30 % and 70 % (with the border, or while it glows)
    const n = top.length - 1
    if (borders.value || lit > 0.01) {
    g.strokeStyle = `rgba(110, 225, 255, ${(0.18 + 0.27 * lit) * dim})`
    g.lineWidth = 1
    for (let i = 0; i < 9; i++) {
      const at = Math.round(n * (0.3 + (0.4 * i) / 8))
      const [x, y] = top[at]
      g.beginPath()
      g.moveTo(x, y + 4)
      g.lineTo(x, y + (i % 4 ? 7 : 10))
      g.stroke()
    }
    }
    if (card.down) {
      const cx = (top[0][0] + top[n][0]) / 2
      const cy = (top[Math.round(n / 2)][1] + bottom[Math.round(n / 2)][1]) / 2
      g.fillStyle = 'rgba(134, 188, 208, 0.45)'
      g.textAlign = 'center'
      g.textBaseline = 'middle'
      g.font = '600 10px system-ui, -apple-system, "Segoe UI", sans-serif'
      g.letterSpacing = '3px'
      g.fillText('POWERED DOWN', cx, cy - 6)
      g.font = '400 10px system-ui, -apple-system, "Segoe UI", sans-serif'
      g.letterSpacing = '1px'
      const fixedId = Object.keys(FIXED).find((id) => FIXED[id] === k)
      g.fillText(fixedId ? `${NAMES[fixedId]} is off` : 'nothing switched on here', cx, cy + 10)
      g.letterSpacing = '0px'
    }
    g.globalAlpha = 1
  }
}

// the hover glow fades in and out over 280 ms (ease in-out)
const ease = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2)
const raw = {}
let lastGlow = 0
function fade(now) {
  const s = lastGlow ? Math.min(0.1, (now - lastGlow) / 1000) : 0.016
  lastGlow = now
  let moving = false
  for (const k of Object.keys(cards.value)) {
    const target = hover === k && !cards.value[k].down ? 1 : 0
    const r = Math.min(1, Math.max(0, (raw[k] ?? 0) + (target ? 1 : -1) * (s / 0.28)))
    raw[k] = r
    glow[k] = ease(r)
    if (r !== target) moving = true
  }
  drawFrames()
  glowing = moving ? requestAnimationFrame(fade) : 0
  if (!moving) lastGlow = 0
}
function setHover(k) {
  if (k === hover) return
  hover = k
  if (!glowing) glowing = requestAnimationFrame(fade)
}
const onLeave = () => setHover(null)
function onPointer(e) {
  if (drawer.value) {
    if (overDrawer(e)) clearTimeout(shutTimer)
    else if (!e.target?.closest?.('.drawer-tab')) shutSoon()
  }
  const slot = e.target?.closest?.('.widget-slot')
  const bezel = e.target?.closest?.('[data-cockpit-card]')
  setHover(bezel?.dataset.cockpitCard ?? (slot ? whereIs[slot.dataset.widget] ?? cardOf(slot.dataset.widget) : null))
}

// ---------- pages ----------

function pick(k, i) {
  pageAt.value = { ...pageAt.value, [k]: i }
  heldUntil[k] = performance.now() + 60000
}

function turnPages() {
  // never while HOME is hidden or the window is minimised or behind another
  if (!shouldTurn({ visible: props.visible, awake: props.awake, focused: props.focused })) return
  const now = performance.now()
  const next = { ...pageAt.value }
  let changed = false
  for (const [k, card] of Object.entries(cards.value)) {
    if (card.pages.length < 2 || (heldUntil[k] ?? 0) > now || hover === k) continue
    // never turn away from a widget the member is typing in
    const focused = document.activeElement?.closest?.('.widget-slot')?.dataset.widget
    if (focused && whereIs[focused] === k) continue
    next[k] = (card.idx + 1) % card.pages.length
    changed = true
  }
  if (changed) pageAt.value = next
}

const bezels = computed(() =>
  Object.entries(cards.value)
    .filter(([, c]) => c.bezel && !c.bezel.shut)
    .map(([k, c]) => {
      const short = c.pages.length > 3 || c.pages[0].length > 1 || c.pages.reduce((n, p) => n + NAMES[p[0]].length, 0) > 22
      return {
        k,
        style: {
          width: `${c.bezel.w}px`,
          height: `${c.bezel.h}px`,
          transform: c.bezel.transform,
          ...(c.bezel.alpha < 1 ? { opacity: c.bezel.alpha, pointerEvents: 'none' } : {}),
          ...(c.bezel.side ? { zIndex: 4, translate: 'none', scale: 'none' } : narrow.value ? { zIndex: 1 } : {}),
        },
        buttons: c.pages.map((p, i) => ({ i, on: i === c.idx, label: short ? String(i + 1) : NAMES[p[0]], title: p.map((id) => NAMES[id]).join(' + ') })),
        held: (heldUntil[k] ?? 0) > performance.now(),
      }
    }),
)

// ---------- the chat panel ----------

function placeChatEdge() {
  if (!panel || !home || !chatEdge.value) return
  wide.value = panel.classList.contains('wide')
  const h = home.getBoundingClientRect()
  const r = panel.getBoundingClientRect()
  chatBox.value = { left: r.left - h.left, top: r.top - h.top, w: r.width, h: r.height }
}
// measured on the next frame, never inside the observer's own pass (that loop is a console error)
let edgeFrame = 0
function placeChatEdgeSoon() {
  cancelAnimationFrame(edgeFrame)
  edgeFrame = requestAnimationFrame(placeChatEdge)
}
const chatPoints = computed(() => {
  const b = chatBox.value
  if (!b) return ''
  const k = CHAMFER
  const w = b.w - 1
  const h = b.h - 1
  return `${k},0.5 ${w - k},0.5 ${w},${k} ${w},${h - k} ${w - k},${h} ${k},${h} 0.5,${h - k} 0.5,${k}`
})
function onFocusIn(e) {
  if (e.target?.closest?.('.terminal-panel')) chatUp.value = true
}
// a press anywhere on the folded bar brings the chat up (WebKit does not focus a pressed button)
function onPress(e) {
  if (drawer.value && !overDrawer(e) && !e.target?.closest?.('.drawer-tab') && !drawerBusy()) shutDrawer()
  const p = e.target?.closest?.('.terminal-panel')
  if (p && !chatUp.value && !wide.value && !e.target.closest('.widen')) chatUp.value = true
}

// ---------- the life of it ----------

function readShown() {
  if (!home) return
  const now = [...home.querySelectorAll('.widget-grid .widget-slot[data-widget]')].map((el) => el.dataset.widget)
  // the observer sees every change inside the widgets too: rebuild only when the set of widgets changes
  if (now.join() !== shown.value.join()) shown.value = now
}

watch(() => [props.width, props.height, shown.value, pageAt.value], build)
watch(chatUp, () => setTimeout(placeChatEdge, 380))

onMounted(() => {
  home = frames.value?.closest('.home') ?? null
  panel = home?.querySelector(':scope > .terminal-panel') ?? null
  scenePlacer.value = placer
  readShown()
  mutations = new MutationObserver(readShown)
  // the widgets sit in HOME's widget grid (.widget-grid > .grid-canvas), so the whole subtree is watched
  if (home) mutations.observe(home, { childList: true, subtree: true })
  if (panel) {
    panelWatch = new ResizeObserver(placeChatEdgeSoon)
    panelWatch.observe(panel)
    panelClass = new MutationObserver(placeChatEdgeSoon)
    panelClass.observe(panel, { attributes: true, attributeFilter: ['class'] })
  }
  home?.addEventListener('pointermove', onPointer)
  home?.addEventListener('pointerleave', onLeave)
  home?.addEventListener('focusin', onFocusIn)
  home?.addEventListener('pointerdown', onPress)
  home?.addEventListener('pointerleave', shutWhenOpen)
  window.addEventListener('keydown', onKey)
  turner = setInterval(turnPages, 12000)
  build()
  requestAnimationFrame(placeChatEdge)
})

onBeforeUnmount(() => {
  if (scenePlacer.value === placer) scenePlacer.value = null
  mutations?.disconnect()
  panelWatch?.disconnect()
  panelClass?.disconnect()
  home?.removeEventListener('pointerleave', onLeave)
  clearInterval(turner)
  cancelAnimationFrame(edgeFrame)
  cancelAnimationFrame(glowing)
  home?.removeEventListener('pointermove', onPointer)
  home?.removeEventListener('focusin', onFocusIn)
  home?.removeEventListener('pointerdown', onPress)
  home?.removeEventListener('pointerleave', shutWhenOpen)
  window.removeEventListener('keydown', onKey)
  cancelAnimationFrame(sliding)
  clearTimeout(shutTimer)
  home?.style.removeProperty('--cockpit-chat-width')
  home?.style.removeProperty('--cockpit-drawer-l')
  home?.style.removeProperty('--cockpit-drawer-r')
})

</script>

<template>
  <canvas v-show="!wide" ref="frames" class="frames"></canvas>
  <canvas v-show="!wide && narrow" ref="drawerLayer" class="drawer-layer"></canvas>
  <div
    v-for="b in bezels"
    v-show="!wide"
    :key="b.k"
    class="bezel"
    :data-cockpit-card="b.k"
    :style="b.style"
  >
    <button
      v-for="btn in b.buttons"
      :key="btn.i"
      :class="{ act: btn.on }"
      :title="btn.title"
      :aria-label="`Show ${btn.title}`"
      @click="pick(b.k, btn.i)"
    >{{ btn.label }}</button>
    <span v-if="b.held" class="held">HELD</span>
  </div>
  <svg
    v-if="chatBox && borders && chatUp"
    ref="chatEdge"
    class="chat-edge"
    :style="{ left: `${chatBox.left}px`, top: `${chatBox.top}px`, width: `${chatBox.w}px`, height: `${chatBox.h}px` }"
    aria-hidden="true"
  >
    <polygon :points="chatPoints" />
  </svg>
  <span v-else ref="chatEdge" hidden></span>
  <template v-if="narrow && !wide">
    <button
      v-for="side in ['L', 'R']"
      v-show="drawer !== side"
      :key="side"
      class="drawer-tab"
      :class="side === 'L' ? 'left' : 'right'"
      type="button"
      :aria-expanded="drawer === side"
      :aria-label="side === 'L' ? 'Open the left widgets' : 'Open the right widgets'"
      :title="side === 'L' ? 'The left widgets' : 'The right widgets'"
      @click="drawer === side ? shutDrawer() : openDrawer(side)"
    >{{ side === 'L' ? 'Widgets ▸' : '◂ Widgets' }}</button>
  </template>
  <button
    v-if="!wide"
    class="borders-switch"
    :aria-pressed="borders"
    title="Card borders"
    @click="toggleBorders"
  >Borders: {{ borders ? 'on' : 'off' }}</button>
  <button
    v-if="!wide"
    class="chat-fold"
    :aria-label="chatUp ? 'Fold the chat down' : 'Bring the chat up'"
    :title="chatUp ? 'Fold the chat down' : 'Bring the chat up'"
    @click="chatUp = !chatUp"
  >{{ chatUp ? '▾ Fold chat' : '▴ Open chat' }}</button>
</template>

<style scoped>
.frames {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  display: block;
  translate: var(--cockpit-sx, 0px) var(--cockpit-sy, 0px);
  scale: var(--cockpit-zoom, 1);
}
.drawer-layer {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  display: block;
  z-index: 2;
  pointer-events: none;
}
.bezel {
  position: absolute;
  left: 0;
  top: 0;
  z-index: 8;
  transform-origin: 0 0;
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 14px 6px;
  pointer-events: auto;
  translate: calc(var(--cockpit-cx, 0px) * (1 - var(--cockpit-zoom, 1)) + var(--cockpit-sx, 0px)) calc(var(--cockpit-cy, 0px) * (1 - var(--cockpit-zoom, 1)) + var(--cockpit-sy, 0px));
  scale: var(--cockpit-zoom, 1);
}
.bezel button {
  all: unset;
  cursor: pointer;
  font: 400 9.5px/1.4 system-ui, -apple-system, 'Segoe UI', sans-serif;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: #86bcd0;
  padding: 2px 8px;
  border: 1px solid rgba(110, 225, 255, 0.2);
}
.bezel button.act {
  color: #001018;
  background: #7fe6ff;
  border-color: #7fe6ff;
}
.bezel button:focus-visible {
  outline: 2px solid #fff;
  outline-offset: 2px;
}
.bezel .held {
  margin-left: auto;
  color: #ffb347;
  font-size: 9.5px;
  letter-spacing: 0.14em;
}
.chat-edge {
  position: absolute;
  z-index: 7;
  overflow: visible;
  pointer-events: none;
}
.chat-edge polygon {
  fill: none;
  stroke: rgba(110, 225, 255, 0.2);
  stroke-width: 1;
}
/* the bottom row (DHelm 29 Nov): chat hidden, three buttons side by side; opening the chat lifts
   Open/Fold onto the chat's top edge and moves the other two out beside the chat */
.chat-fold {
  position: absolute;
  left: 50%;
  bottom: 18px;
  width: var(--cockpit-fold-w, 132px);
  height: 32px;
  box-sizing: border-box;
  translate: -50% 0;
  transition: bottom 0.35s ease;
  z-index: 8;
  pointer-events: auto;
  cursor: pointer;
  font: 600 10px/1 system-ui, -apple-system, 'Segoe UI', sans-serif;
  letter-spacing: 0.2em;
  text-transform: uppercase;
  color: #001018;
  background: linear-gradient(#8ff0ff, #3cc4f0);
  border: none;
  padding: 0 12px;
  box-shadow: 0 0 14px rgba(127, 230, 255, 0.45);
}
.chat-up .chat-fold {
  bottom: calc(18px + 56%);
}
.chat-fold:hover {
  background: linear-gradient(#b5f6ff, #5fd3f5);
}
/* the drawer tabs: thin, on the edges, in the middle of the height (narrow windows only) */
.drawer-tab {
  position: absolute;
  top: 50%;
  translate: 0 -50%;
  z-index: 8;
  pointer-events: auto;
  cursor: pointer;
  writing-mode: vertical-rl;
  font: 600 10px/1 system-ui, -apple-system, 'Segoe UI', sans-serif;
  letter-spacing: 0.2em;
  text-transform: uppercase;
  color: #7fe6ff;
  background: rgba(4, 16, 32, 0.78);
  border: 1px solid rgba(110, 225, 255, 0.45);
  padding: 14px 7px;
}
.drawer-tab.left {
  left: 6px;
}
.drawer-tab.right {
  right: 6px;
  rotate: 180deg;
}
.drawer-tab:hover {
  border-color: rgba(110, 225, 255, 0.9);
  box-shadow: inset 0 0 12px rgba(127, 230, 255, 0.25);
}
.drawer-tab:focus-visible {
  outline: 2px solid #fff;
  outline-offset: 2px;
}
.borders-switch {
  position: absolute;
  bottom: 18px;
  left: calc(50% + var(--cockpit-fold-w, 132px) / 2 + 10px);
  height: 32px;
  box-sizing: border-box;
  transition: left 0.35s ease;
  z-index: 8;
  pointer-events: auto;
  cursor: pointer;
  font: 600 10px/1 system-ui, -apple-system, 'Segoe UI', sans-serif;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: #7fe6ff;
  background: rgba(4, 16, 32, 0.72);
  border: 1px solid rgba(110, 225, 255, 0.35);
  padding: 0 14px;
}
.chat-up .borders-switch {
  left: calc(50% + var(--cockpit-chat-width, 46%) / 2 + 22px);
}
.borders-switch:hover {
  border-color: rgba(110, 225, 255, 0.85);
}
.borders-switch:focus-visible {
  outline: 2px solid #fff;
  outline-offset: 2px;
}
.chat-fold:focus-visible {
  outline: 2px solid #fff;
  outline-offset: 2px;
}
</style>

<style>
@font-face {
  font-family: 'Cockpit Body';
  src: url('./LatoLatin-400.woff2') format('woff2');
  font-weight: 400;
  font-display: swap;
}
@font-face {
  font-family: 'Cockpit Body';
  src: url('./LatoLatin-700.woff2') format('woff2');
  font-weight: 700;
  font-display: swap;
}
/* the hit: the glitch offsets are animatable (registered), so they add to the zoom and the shake */
@property --cockpit-gx {
  syntax: '<length>';
  inherits: false;
  initial-value: 0px;
}
@property --cockpit-gy {
  syntax: '<length>';
  inherits: false;
  initial-value: 0px;
}
/* HOME while the cockpit flies: the widgets lose their own glass (the frames are drawn behind them),
   and the chat folds down at the bottom-centre with cut corners. Only while .cockpit is on HOME. */
.home.glass:has(.cockpit) .widget-slot .widget {
  background: transparent !important;
  border: none !important;
  border-radius: 0 !important;
  -webkit-backdrop-filter: none !important;
  backdrop-filter: none !important;
  box-shadow: none !important;
  width: 100% !important;
  height: 100% !important;
  max-width: none !important;
  box-sizing: border-box;
  overflow: hidden;
}
.home:has(.cockpit.hit) .widget-slot {
  animation: cockpit-glitch 0.55s steps(1) 1;
}
.home:has(.cockpit.hit) .widget-slot:nth-child(3n) {
  animation-delay: 0.04s;
}
.home:has(.cockpit.hit) .widget-slot:nth-child(3n + 1) {
  animation-delay: 0.09s;
}
/* v9's glitch: two short pulses, a red/cyan split and a dip (no strobe) */
/* less motion asked for: the cards never glitch (the scene also never hits then) */
@media (prefers-reduced-motion: reduce) {
  .home:has(.cockpit.hit) .widget-slot {
    animation: none !important;
  }
}
@keyframes cockpit-glitch {
  0% { --cockpit-gx: 0px; --cockpit-gy: 0px; }
  8% { --cockpit-gx: -7px; --cockpit-gy: 0px; filter: drop-shadow(3px 0 0 rgba(255, 40, 60, 0.85)) drop-shadow(-3px 0 0 rgba(0, 230, 255, 0.85)); }
  18% { --cockpit-gx: 5px; --cockpit-gy: -1px; opacity: 0.65; }
  28% { --cockpit-gx: 0px; --cockpit-gy: 0px; filter: none; opacity: 1; }
  52% { --cockpit-gx: -3px; --cockpit-gy: 1px; filter: drop-shadow(2px 0 0 rgba(255, 40, 60, 0.7)) drop-shadow(-2px 0 0 rgba(0, 230, 255, 0.7)); }
  62% { --cockpit-gx: 2px; --cockpit-gy: 0px; filter: none; }
  100% { --cockpit-gx: 0px; --cockpit-gy: 0px; }
}
.home.glass:has(.cockpit) > .terminal-panel {
  border: none !important;
  border-radius: 0 !important;
  background: rgba(4, 16, 32, 0.72) !important;
  clip-path: polygon(12px 0, calc(100% - 12px) 0, 100% 12px, 100% calc(100% - 12px), calc(100% - 12px) 100%, 12px 100%, 0 calc(100% - 12px), 0 12px);
}
.home:has(.cockpit):has(> .terminal-panel.wide) .widget-slot {
  visibility: hidden !important;
  pointer-events: none !important;
}
.home.glass:has(.cockpit) > .terminal-panel:not(.wide) {
  top: auto !important;
  bottom: 18px !important;
  left: 50% !important;
  right: auto !important;
  width: var(--cockpit-chat-width, 46%) !important;
  height: 56% !important;
  translate: -50% 0;
  overflow: hidden;
  border: none !important;
  border-radius: 0 !important;
  background: rgba(4, 16, 32, 0.55) !important;
  clip-path: polygon(12px 0, calc(100% - 12px) 0, 100% 12px, 100% calc(100% - 12px), calc(100% - 12px) 100%, 12px 100%, 0 calc(100% - 12px), 0 12px);
  transition: opacity 0.3s ease, translate 0.35s ease, visibility 0s linear 0s;
}
/* folded = hidden (only the Open chat button shows); it stays mounted, so the CLI keeps running */
.home.glass:has(.cockpit:not(.chat-up)) > .terminal-panel:not(.wide) {
  opacity: 0;
  visibility: hidden;
  pointer-events: none;
  translate: -50% 24px;
  transition: opacity 0.25s ease, translate 0.3s ease, visibility 0s linear 0.3s;
}
.home:has(.cockpit) > .terminal-panel:not(.wide) .portrait {
  display: none;
}
.home:has(.cockpit:not(.chat-up)) > .terminal-panel:not(.wide) .tabs {
  border-bottom-color: transparent !important;
}
.home:has(.cockpit) {
  --cockpit-fold-w: 132px;
}
.home:has(.cockpit) > .manage-widgets {
  right: calc(50% + var(--cockpit-fold-w) / 2 + 10px);
  bottom: 18px;
  height: 32px;
  box-sizing: border-box;
  transition: right 0.35s ease;
  font: 600 10px/1 system-ui, -apple-system, 'Segoe UI', sans-serif;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: #7fe6ff;
  background: rgba(4, 16, 32, 0.72);
  border: 1px solid rgba(110, 225, 255, 0.35);
  border-radius: 0;
  padding: 0 14px;
}
.home:has(.cockpit.chat-up) > .manage-widgets {
  right: calc(50% + var(--cockpit-chat-width, 46%) / 2 + 22px);
}
.home:has(.cockpit) > .manage-widgets:hover {
  border-color: rgba(110, 225, 255, 0.85);
  box-shadow: inset 0 0 12px rgba(127, 230, 255, 0.25);
}

/* HOME's widget grid (#111) holds the widgets inside .widget-grid > .grid-canvas, placed at the grid's
   own area and clipped to it. The Cockpit places each widget against the whole of HOME, so under
   the Cockpit the grid covers HOME, does not clip or scroll, and its canvas is not their frame. */
.home:has(.cockpit) .widget-grid {
  left: 0 !important;
  top: 0 !important;
  width: 100% !important;
  height: 100% !important;
  overflow: visible !important;
}
.home:has(.cockpit) .widget-grid > .grid-canvas {
  position: static !important;
}

/* acceleration: the whole HUD is pulled back toward the centre (v9: the HUD view widens by 4 degrees);
   Scene sets --cockpit-zoom (1 at rest) and the centre of HOME each frame, with no Vue redraw */
.home:has(.cockpit) .widget-slot {
  translate: calc(var(--cockpit-cx, 0px) * (1 - var(--cockpit-zoom, 1)) + var(--cockpit-sx, 0px) + var(--cockpit-gx)) calc(var(--cockpit-cy, 0px) * (1 - var(--cockpit-zoom, 1)) + var(--cockpit-sy, 0px) + var(--cockpit-gy));
  scale: var(--cockpit-zoom, 1);
}

/* v9's type: Lato for the text, small spaced capitals for the card titles */
.home:has(.cockpit) .widget-slot,
.home:has(.cockpit) > .terminal-panel > .header,
.home:has(.cockpit) > .manage-widgets,
.home:has(.cockpit) .cockpit button,
body:has(.cockpit.shown) .sheet-window,
body:has(.cockpit.shown) .gauge-panel {
  font-family: 'Cockpit Body', system-ui, -apple-system, 'Segoe UI', sans-serif !important;
}
.home:has(.cockpit) .widget-slot h3,
.home:has(.cockpit) .widget-slot .head .title {
  font-size: 10px !important;
  font-weight: 700 !important;
  letter-spacing: 0.22em !important;
  color: #86bcd0 !important;
}

/* v9's buttons: outlined rectangles in small spaced capitals (icon buttons keep their own look) */
.home:has(.cockpit) .widget-slot .widget button:not([aria-label]):not(.gear):not(.go) {
  font: 400 10px/1.4 'Cockpit Body', system-ui, sans-serif !important;
  letter-spacing: 0.18em !important;
  text-transform: uppercase !important;
  color: #d8f6ff !important;
  background: transparent !important;
  border: 1px solid rgba(110, 225, 255, 0.6) !important;
  padding: 4px 12px !important;
  box-shadow: none !important;
}
.home:has(.cockpit) .widget-slot .widget button:not([aria-label]):not(.gear):not(.go):hover {
  background: rgba(127, 230, 255, 0.15) !important;
}
.home:has(.cockpit) .widget-slot .widget button.primary:not([aria-label]) {
  color: #001018 !important;
  background: linear-gradient(#8ff0ff, #3cc4f0) !important;
  border-color: transparent !important;
}

/* the clock as in v9: time and date close together, centred, the date in small spaced capitals */
.home:has(.cockpit) .widget.clock {
  display: grid !important;
  place-content: center !important;
  text-align: center;
  gap: 0 !important;
}
.home:has(.cockpit) .clock .time {
  font-size: clamp(26px, 4.6vh, 44px) !important;
  line-height: 1 !important;
  text-shadow: 0 0 16px rgba(127, 230, 255, 0.45);
}
.home:has(.cockpit) .clock .date {
  margin-top: 4px !important;
  font-size: 10px !important;
  line-height: 1.1 !important;
  letter-spacing: 0.2em !important;
  text-transform: uppercase;
  color: #86bcd0 !important;
}

/* the two dials centred in their card */
.home:has(.cockpit) .widget.gauges {
  justify-content: center !important;
  align-content: center !important;
  align-items: center !important;
  /* two 104 px dials side by side on the narrowest gauges card (243 px): 104 + 12 + 104 + 2 x 8 */
  flex-wrap: nowrap !important;
  gap: 12px !important;
  padding-inline: 8px !important;
}

/* the Sweep ring centred in its column */
.home:has(.cockpit) .widget.sweep {
  display: flex !important;
  flex-direction: column;
  align-items: center !important;
  justify-content: center !important;
}
.home:has(.cockpit) .widget.sweep .ring-look {
  margin: 0 auto;
}

/* weather: Bitcount for its figures, the place in small spaced capitals */
.home:has(.cockpit) .weather .temp,
.home:has(.cockpit) .weather .range,
.home:has(.cockpit) .weather .facts dd,
.home:has(.cockpit) .weather .days .hi,
.home:has(.cockpit) .weather .days .lo {
  font-family: 'Cockpit Digits', ui-monospace, monospace !important;
  font-weight: 400 !important;
}
/* its sky glow is a rectangle: on a curved card with cut corners it would spill past the frame */
.home:has(.cockpit) .weather::before {
  display: none !important;
}
.home:has(.cockpit) .weather .place {
  font-size: 10px !important;
  letter-spacing: 0.2em !important;
  text-transform: uppercase;
  color: #86bcd0 !important;
}

/* every button on the cockpit's widgets is a plain rectangle (as agreed in the browser version) */
/* switches and checkboxes keep Castle's own shape (a square track around a round knob looked unfinished) */
:is(.home:has(.cockpit) .widget-slot, .home:has(.cockpit) > .terminal-panel, body:has(.cockpit.shown) :is(.gauge-panel, .weather-panel, .sweep-panel, .sweep-sheet))
  :is(button:not([role='switch']), input:not([type='checkbox']):not([type='radio']):not([type='range']), select) {
  border-radius: 0 !important;
}

/* v9's digits: Bitcount for the numbers */
.home:has(.cockpit) .clock .time,
.home:has(.cockpit) .gauge .value,
.home:has(.cockpit) .ring-look .middle strong,
.home:has(.cockpit) .usage .percent {
  font-family: 'Cockpit Digits', ui-monospace, monospace !important;
  font-weight: 400 !important;
  letter-spacing: 0.04em;
}

/* the gauges as v9's dials (104 px): short ticks every 11.25 degrees over 270, lit up to the load; long
   ticks every 45 degrees (Castle's own track circle, dashed); an inner ring, a hub and a needle */
.home:has(.cockpit) .gauge {
  width: 104px !important;
  height: 104px !important;
  background: radial-gradient(circle, #001018 0 3.5px, #7fe6ff 3.8px 5.5px, transparent 5.8px 23.5px, rgba(127, 230, 255, 0.15) 24px 25px, transparent 25.5px);
}
.home:has(.cockpit) .gauge svg {
  transform: scale(1.14) !important;
  overflow: visible;
}
.home:has(.cockpit) .gauge svg .fill {
  display: none;
}
.home:has(.cockpit) .gauge svg .track {
  stroke: rgba(127, 230, 255, 0.5) !important;
  stroke-width: 4 !important;
  stroke-dasharray: 1.6 21.96 1.6 45.52 1.6 21.96 1.6 21.96 1.6 21.96 1.6 21.96 1.6 21.96;
  stroke-dashoffset: 0.8;
}
.home:has(.cockpit) .gauge::before {
  content: '';
  position: absolute;
  inset: 0;
  background: conic-gradient(from -135deg, #7fe6ff calc(var(--load, 0) * 2.7deg), rgba(127, 230, 255, 0.22) 0 270deg, transparent 0);
  -webkit-mask: repeating-conic-gradient(from -135.7deg, #000 0 1.4deg, transparent 0 11.25deg), radial-gradient(circle, transparent 0 46px, #000 46.5px 52px, transparent 52.5px);
  -webkit-mask-composite: source-in;
  mask: repeating-conic-gradient(from -135.7deg, #000 0 1.4deg, transparent 0 11.25deg), radial-gradient(circle, transparent 0 46px, #000 46.5px 52px, transparent 52.5px);
  mask-composite: intersect;
}
.home:has(.cockpit) .gauge:has(.fill.hot)::before {
  background: conic-gradient(from -135deg, #ffb347 calc(var(--load, 0) * 2.7deg), rgba(127, 230, 255, 0.22) 0 270deg, transparent 0);
}
.home:has(.cockpit) .gauge::after {
  content: '';
  position: absolute;
  left: calc(50% - 1.1px);
  top: 21px;
  width: 2.2px;
  height: 31px;
  border-radius: 1px;
  background: #e8fbff;
  transform-origin: 50% 100%;
  transform: rotate(calc(-135deg + var(--load, 0) * 2.7deg));
  box-shadow: 0 0 4px rgba(127, 230, 255, 0.7);
  transition: transform 0.6s ease;
}
.home:has(.cockpit) .gauge .value {
  top: 70px !important;
  font-size: 14px !important;
  z-index: 1;
}
.home:has(.cockpit) .gauge .label {
  top: 90px !important;
  font-size: 9px !important;
  font-weight: 700;
  letter-spacing: 0.22em;
  z-index: 1;
}

/* usage as in v9: the name on its own line, then full-width rows: label, segmented bar, percent */
.home:has(.cockpit) .usage .cli {
  display: block !important;
  margin: 0 0 10px !important;
}
.home:has(.cockpit) .usage .name {
  display: flex !important;
  align-items: baseline;
  gap: 8px;
  margin: 0 0 4px !important;
}
.home:has(.cockpit) .usage .stale {
  color: #ffb347 !important;
  font-size: 10.5px !important;
  margin: 0 !important;
}
.home:has(.cockpit) .usage .bars {
  display: block !important;
  width: 100% !important;
}
.home:has(.cockpit) .usage .bar-row {
  display: grid !important;
  grid-template-columns: 26px 1fr 38px;
  align-items: center;
  gap: 8px;
  margin: 0 0 4px !important;
}
.home:has(.cockpit) .usage .note {
  display: none !important;
}
.home:has(.cockpit) .usage .percent {
  text-align: right;
}

/* disks as in v9: the name and the free space on one line, the segmented bar and the percent under */
.home:has(.cockpit) .disks .drives li {
  display: grid !important;
  grid-template-columns: 1fr auto;
  grid-template-areas: 'name line' 'bar percent';
  align-items: center;
  column-gap: 10px;
  row-gap: 4px;
  margin-bottom: 10px;
}
.home:has(.cockpit) .disks .top {
  display: contents !important;
}
.home:has(.cockpit) .disks .top strong {
  grid-area: name;
}
.home:has(.cockpit) .disks .extra {
  display: none !important;
}
.home:has(.cockpit) .disks .percent {
  grid-area: percent;
}
.home:has(.cockpit) .disks .bar {
  grid-area: bar;
}
.home:has(.cockpit) .disks .line {
  grid-area: line;
  text-align: right;
  color: #86bcd0;
}

/* the segmented bars (usage and disks): blocks of 6 px, lit cyan with a glow */
.home:has(.cockpit) .usage .track,
.home:has(.cockpit) .disks .bar {
  height: 7px !important;
  border-radius: 0 !important;
  background: rgba(127, 230, 255, 0.16) !important;
  -webkit-mask: repeating-linear-gradient(90deg, #000 0 6px, transparent 6px 8px);
  mask: repeating-linear-gradient(90deg, #000 0 6px, transparent 6px 8px);
}
.home:has(.cockpit) .usage .fill,
.home:has(.cockpit) .disks .fill {
  height: 100% !important;
  border-radius: 0 !important;
}
.home:has(.cockpit) .usage .bar-row.calm .fill,
.home:has(.cockpit) .disks .fill:not(.warn):not(.full):not(.high) {
  background: #7fe6ff !important;
}

/* sweep: v9's thicker, glowing ring and a small button */
.home:has(.cockpit) .ring-look > h3 {
  display: none;
}
.home:has(.cockpit) .ring-look .ring {
  width: 150px !important;
}
.home:has(.cockpit) .ring-look .ring svg {
  filter: drop-shadow(0 0 6px rgba(127, 230, 255, 0.65));
}
.home:has(.cockpit) .ring-look .ring circle {
  stroke-width: 11 !important;
  stroke-linecap: butt !important;
}
.home:has(.cockpit) .ring-look .ring .track {
  stroke: rgba(127, 230, 255, 0.13) !important;
}
.home:has(.cockpit) .ring-look .go {
  width: auto !important;
  display: block;
  margin: 6px auto 0;
  border-radius: 0;
  text-transform: uppercase;
  letter-spacing: 0.2em;
  font-size: 10px;
  font-weight: 700;
  padding: 6px 16px;
  color: #001018;
  background: linear-gradient(#8ff0ff, #3cc4f0);
  border: none;
}
.home:has(.cockpit) .ring-look .go::before {
  content: '✦ ';
}

/* the pop-ups (sheets, gauge settings) in the cockpit look while the cockpit is on and HOME is the
   room in view (.shown): HOME stays in the page in every room, so without it every room's sheets
   would wear the cockpit's look */
body:has(.cockpit.shown) .sheet-window,
body:has(.cockpit.shown) .gauge-panel,
body:has(.cockpit.shown) .weather-panel,
body:has(.cockpit.shown) .solat-panel,
body:has(.cockpit.shown) .pet-panel,
body:has(.cockpit.shown) .sweep-panel,
body:has(.cockpit.shown) .sweep-sheet {
  border-radius: 0 !important;
  background:
    linear-gradient(135deg, transparent calc(50% - 0.8px), rgba(110, 225, 255, 0.6) calc(50% - 0.8px) calc(50% + 0.8px), transparent calc(50% + 0.8px)) top left / 14px 14px no-repeat,
    linear-gradient(135deg, transparent calc(50% - 0.8px), rgba(110, 225, 255, 0.6) calc(50% - 0.8px) calc(50% + 0.8px), transparent calc(50% + 0.8px)) bottom right / 14px 14px no-repeat,
    rgba(3, 15, 30, 0.96) !important;
  background-origin: border-box !important;
  border: 1px solid rgba(110, 225, 255, 0.6) !important;
  box-shadow: 0 0 30px rgba(0, 0, 0, 0.6), inset 0 0 24px rgba(127, 230, 255, 0.06) !important;
  clip-path: polygon(14px 0, 100% 0, 100% calc(100% - 14px), calc(100% - 14px) 100%, 0 100%, 0 14px);
}
/* the pop-ups that open beside their widget sit in the centre instead: the widgets are bent onto
   curved cards, so "beside" lands far away */
body:has(.cockpit.shown) .gauge-panel,
body:has(.cockpit.shown) .weather-panel,
body:has(.cockpit.shown) .solat-panel,
body:has(.cockpit.shown) .pet-panel,
body:has(.cockpit.shown) .sweep-panel {
  position: fixed !important;
  left: 50% !important;
  top: 50% !important;
  right: auto !important;
  bottom: auto !important;
  translate: -50% -50%;
  max-height: 80vh;
  overflow: auto;
}
body:has(.cockpit.shown) .sheet-head {
  letter-spacing: 0.18em;
  text-transform: uppercase;
  border-bottom: 1px solid rgba(110, 225, 255, 0.2);
}
body:has(.cockpit.shown) .gauge-panel button {
  border-radius: 0 !important;
}
</style>
