<script setup>
// The stage: one still picture with live effects on it, and Castle's own cards in front. A theme's Scene.vue
// hands over its picture, its shader, where the subject stands and what happens over time (`show`).
// 30 frames a second at most; it rests off HOME and with the window hidden, and holds one still frame while
// Moving wallpapers is off or the system asks for less motion. The chat folds to a slim tab, and the cards
// step back when nobody touches Castle for a while, so the picture is seen.
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import * as THREE from 'three'
import './stage.css'

const VERTEX = 'varying vec2 vUv;void main(){vUv=uv;gl_Position=vec4(position.xy,0.,1.);}'
const FRAME_MS = 1000 / 30

// show: { id, photo, mask (or layers + tile), fragment, frame(w, h, grid), act(t), levels: {name: 0}, step(levels, dt, act, facts) }
const props = defineProps({
  show: { type: Object, required: true },
  visible: { type: Boolean, default: true },
  enabled: { type: Boolean, default: false },
})

const box = ref(null)
const canvas = ref(null)
const awake = ref(document.visibilityState === 'visible')
const calmQuery = window.matchMedia?.('(prefers-reduced-motion: reduce)')
const calm = ref(calmQuery?.matches ?? false)
const moving = computed(() => props.visible && props.enabled && awake.value && !calm.value)
const size = ref({ w: 1, h: 1 })

let home = null
let observer = null
let slots = null
let raf = 0
let last = 0
let renderer = null
let scene = null
let camera = null
let quad = null
let ready = false
let gone = false
let forced = null
const S = { t: 0, ...props.show.levels }

// ---------- the parts of HOME the stage works with ----------

// Castle's own grid: where it is now, so the subject stands beside the cards and moves over when the chat folds
let grid = null
let at = null
function findGrid() {
  const c = home?.querySelector('.grid-canvas')?.getBoundingClientRect()
  const b = box.value.getBoundingClientRect()
  const scrolled = home?.querySelector('.widget-grid')?.scrollTop ?? 0
  grid = c?.width ? { x: c.left - b.left, y: c.top - b.top + scrolled, w: c.width } : null
}

// the GAUGES card (it comes and goes with its switch) and the chat's own row of buttons
const gauges = shallowRef(null)
const tabs = shallowRef(null)
const panel = shallowRef(null)
function findParts() {
  gauges.value = home?.querySelector('.widget.gauges') ?? null
  panel.value = home?.querySelector('.terminal-panel') ?? null
  tabs.value = panel.value?.querySelector('.tabs') ?? null
}

// The dials stand on the bottom edge: a dial card in the lower part of HOME with nothing under it slides
// down (or up) the last bit, so no strip of picture is left below. Higher up it stays on its own cell, and in Arrange too.
const ROW = 124
function floor() {
  const slot = gauges.value?.closest('.widget-slot')
  const gridEl = home?.querySelector('.widget-grid')
  if (!slot || !gridEl) return
  const now = parseFloat(slot.style.translate?.split(' ')[1]) || 0
  const r = slot.getBoundingClientRect()
  const top = r.top - now
  const bottom = r.bottom - now
  const end = gridEl.getBoundingClientRect().bottom - 6
  let by = home.classList.contains('arranging') || gridEl.scrollTop > 2 ? 0 : end - bottom
  if (by > ROW && bottom < box.value.getBoundingClientRect().top + size.value.h * 0.6) by = 0
  for (const other of by ? home.querySelectorAll('.widget-slot') : []) {
    if (other === slot) continue
    const q = other.getBoundingClientRect()
    if (q.right <= r.left + 1 || q.left >= r.right - 1) continue
    if (by > 0 && q.top >= bottom - 1) by = 0
    if (by < 0 && q.bottom <= top + 1) by = Math.max(by, q.bottom + 12 - top)
  }
  if (by < 0 && by < -r.height) by = 0
  const want = Math.abs(by) < 1 ? '' : `0px ${Math.round(by)}px`
  if ((slot.style.translate || '') !== want) slot.style.translate = want
}
let floorRaf = 0
function floorSoon() {
  cancelAnimationFrame(floorRaf)
  floorRaf = requestAnimationFrame(floor)
}

// ---------- rest ----------

// After a quiet while the cards step back so the picture is seen; any move or key brings them back.
// The chat stays while a session is awake or something is being typed. Nothing rests during Arrange, or for
// someone who asks for less motion.
const REST_MS = 20000
const WAKE = ['pointermove', 'pointerdown', 'keydown', 'wheel', 'touchstart', 'focusin']
let restTimer = null
function canRest() {
  if (!props.visible || calm.value || !home || home.classList.contains('arranging')) return false
  const field = document.activeElement?.closest?.('input, textarea, [contenteditable]') ?? null
  return !home.contains(field)
}
function rest() {
  if (!canRest()) return wake()
  home.dataset.rest = home.querySelector('.terminal-panel .asleep') ? 'all' : 'cards'
}
function wake() {
  if (home?.dataset.rest) delete home.dataset.rest
  clearTimeout(restTimer)
  restTimer = setTimeout(rest, REST_MS)
}

// ---------- the folding chat ----------

// It folds to a slim tab, stays alive behind it and keeps its size, so the session and its Log never notice.
const KEY = `${props.show.id}.chat-folded`
const folded = ref(false)
const news = ref(false)
let listen = null
function fold(on, focus = true) {
  const p = panel.value
  if (!p || p.classList.contains('wide')) return
  if (on) p.style.setProperty('--stage-chat', `${p.clientWidth}px`)
  folded.value = on
  news.value = false
  if (on) home.dataset.folded = ''
  else delete home.dataset.folded
  try {
    localStorage.setItem(KEY, on ? '1' : '')
  } catch {
    /* not kept */
  }
  listen?.disconnect()
  const body = on ? p.querySelector('.body') : null
  if (body) {
    listen = new MutationObserver(() => (news.value = true))
    listen.observe(body, { childList: true, subtree: true })
  }
  if (focus) nextTick(() => p.querySelector(on ? '.stage-open' : '.stage-fold')?.focus({ preventScroll: true }))
}

// ---------- the picture ----------

// photo and mask, or a theme's own set of layers (`tile`: the ones that repeat sideways)
const pictures = () => Object.entries(props.show.layers ?? { photo: props.show.photo, mask: props.show.mask })

async function loadTexture(name, url) {
  const texture = await new THREE.TextureLoader().loadAsync(url)
  texture.wrapS = props.show.tile?.includes(name) ? THREE.RepeatWrapping : THREE.MirroredRepeatWrapping
  texture.wrapT = THREE.MirroredRepeatWrapping
  texture.minFilter = THREE.LinearFilter
  texture.generateMipmaps = false
  texture.colorSpace = THREE.NoColorSpace
  return texture
}

async function build() {
  renderer = new THREE.WebGLRenderer({ canvas: canvas.value, antialias: false, powerPreference: 'low-power', preserveDrawingBuffer: import.meta.env.DEV })
  renderer.setPixelRatio(Math.min(1.5, devicePixelRatio))
  renderer.outputColorSpace = THREE.LinearSRGBColorSpace // the picture's own colours go straight through
  scene = new THREE.Scene()
  camera = new THREE.OrthographicCamera(0, 1, 0, -1, -1, 1)
  const uniforms = { size: { value: new THREE.Vector2(1, 1) }, off: { value: new THREE.Vector2() }, scale: { value: 1 }, t: { value: 0 } }
  for (const [name] of pictures()) uniforms[name] = { value: null }
  for (const name in props.show.levels) uniforms[name] = { value: props.show.levels[name] }
  const material = new THREE.ShaderMaterial({ vertexShader: VERTEX, fragmentShader: props.show.fragment, depthTest: false, depthWrite: false, uniforms })
  quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), material)
  quad.frustumCulled = false
  scene.add(quad)
  const textures = await Promise.all(pictures().map(async ([name, url]) => [name, await loadTexture(name, url)]))
  for (const [name, texture] of textures) {
    if (gone) texture.dispose()
    else uniforms[name].value = texture
  }
  ready = !gone
}

function step(dt) {
  const act = forced ?? props.show.act(S.t)
  S.t += dt
  props.show.step(S, dt, act, { asleep: !!panel.value?.querySelector('.asleep') })
  const want = props.show.frame(size.value.w, size.value.h, grid)
  const glide = at && raf ? 1 - Math.exp(-dt * 5) : 1
  at = at
    ? { scale: at.scale + (want.scale - at.scale) * glide, x: at.x + (want.x - at.x) * glide, y: at.y + (want.y - at.y) * glide }
    : want
  const u = quad.material.uniforms
  u.size.value.set(size.value.w, size.value.h)
  u.off.value.set(at.x, at.y)
  u.scale.value = at.scale
  u.t.value = S.t % 2000
  for (const name in props.show.levels) u[name].value = S[name]
}
const paint = () => renderer.render(scene, camera)

function frame(now) {
  raf = requestAnimationFrame(frame)
  if (now - last < FRAME_MS - 2) return
  const dt = Math.min(0.06, (now - last) / 1000 || 0.033)
  last = now
  step(dt)
  paint()
}

// The still picture is always the same quiet moment, five seconds in: never half a flash or an explosion.
function still() {
  for (const name in S) delete S[name]
  Object.assign(S, { t: 0, ...props.show.levels })
  for (let i = 0; i < 150; i++) step(1 / 30)
  paint()
}

function play(on) {
  cancelAnimationFrame(raf)
  raf = 0
  if (!ready) return
  if (on) {
    last = performance.now()
    raf = requestAnimationFrame(frame)
  } else if (!S.t || calm.value || !props.enabled) still()
}

function resize() {
  floorSoon()
  const b = box.value.getBoundingClientRect()
  if (!b.width || !b.height) return
  findGrid()
  const w = Math.round(b.width)
  const h = Math.round(b.height)
  if (w !== size.value.w || h !== size.value.h) {
    size.value = { w, h }
    renderer.setSize(w, h, false)
    at = null
  }
  repaint()
}
// one frame while nothing plays; while it plays, the next frame does it
function repaint() {
  if (!ready || raf) return
  step(0.0001)
  paint()
}

const onVisible = () => (awake.value = document.visibilityState === 'visible')
const onCalm = (e) => {
  calm.value = e.matches
  wake()
}

onMounted(async () => {
  home = box.value.closest('.home')
  if (home) home.dataset.stage = props.show.id
  const loading = build()
  findParts()
  resize()

  const canvasEl = home?.querySelector('.grid-canvas')
  const gridEl = home?.querySelector('.widget-grid')
  observer = new ResizeObserver(resize)
  for (const el of [box.value, canvasEl, gridEl]) if (el) observer.observe(el)
  slots = new MutationObserver(() => {
    findParts()
    findGrid()
    floorSoon()
  })
  if (canvasEl) slots.observe(canvasEl, { childList: true, subtree: true, attributes: true, attributeFilter: ['style'] })
  if (home) slots.observe(home, { attributes: true, attributeFilter: ['class'] })
  if (gridEl) slots.observe(gridEl, { attributes: true, attributeFilter: ['style'] })

  let kept = ''
  try {
    kept = localStorage.getItem(KEY)
  } catch {
    /* starts open */
  }
  if (kept) nextTick(() => fold(true, false))

  for (const e of WAKE) window.addEventListener(e, wake, { passive: true })
  wake()
  document.addEventListener('visibilitychange', onVisible)
  calmQuery?.addEventListener?.('change', onCalm)
  // after a GPU reset or sleep, three.js sets the context up again before this runs; the still picture has
  // no next frame to bring it back, so it is painted here
  canvas.value.addEventListener('webglcontextrestored', repaint)

  // a picture that cannot load is an error for ThemeScene's fence: HOME keeps the theme's still wallpaper
  await loading
  if (!ready) return
  play(moving.value)
  // the harness (development only)
  if (import.meta.env.DEV) {
    const halt = () => {
      cancelAnimationFrame(raf)
      raf = 0
    }
    window.__stage = {
      rest,
      wake,
      restart: () => {
        halt()
        Object.assign(S, { t: 0, ...props.show.levels })
      },
      next: () => {
        halt()
        forced = null
        step(1 / 30)
        paint()
      },
      force: (act) => (forced = act),
      to: (act, seconds) => {
        halt()
        forced = act
        for (let i = 0; i < seconds * 30; i++) step(1 / 30)
        paint()
      },
      png: () => {
        paint()
        return canvas.value.toDataURL('image/jpeg', 0.92)
      },
      info: () => ({ calls: renderer.info.render.calls, playing: !!raf, act: props.show.act(S.t) }),
    }
  }
})

watch(moving, play)

onBeforeUnmount(() => {
  gone = true
  cancelAnimationFrame(raf)
  cancelAnimationFrame(floorRaf)
  clearTimeout(restTimer)
  observer?.disconnect()
  slots?.disconnect()
  listen?.disconnect()
  document.removeEventListener('visibilitychange', onVisible)
  calmQuery?.removeEventListener?.('change', onCalm)
  canvas.value?.removeEventListener('webglcontextrestored', repaint)
  for (const e of WAKE) window.removeEventListener(e, wake)
  // HOME goes back as it was
  const slot = gauges.value?.closest('.widget-slot')
  if (slot) slot.style.translate = ''
  panel.value?.style.removeProperty('--stage-chat')
  for (const name of ['stage', 'rest', 'folded']) delete home?.dataset[name]
  for (const [name] of pictures()) quad?.material.uniforms[name].value?.dispose()
  quad?.geometry.dispose()
  quad?.material.dispose()
  renderer?.dispose()
  renderer?.forceContextLoss()
})
</script>

<template>
  <div ref="box" class="stage-scene" aria-hidden="true"><canvas ref="canvas"></canvas></div>
  <Teleport v-if="gauges" :to="gauges"><div class="stage-dials"><slot /></div></Teleport>
  <Teleport v-if="tabs" :to="tabs">
    <button type="button" class="stage-fold" title="Minimise the chat" aria-label="Minimise the chat" @click="fold(true)">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14" /></svg>
    </button>
  </Teleport>
  <Teleport v-if="panel && folded" :to="panel">
    <button type="button" class="stage-open" title="Open the chat" :aria-label="news ? 'Open the chat, something new' : 'Open the chat'" @click="fold(false)">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v11H10l-5 4v-4H4z" /></svg>
      <span>CHAT</span><i v-if="news"></i>
    </button>
  </Teleport>
</template>
